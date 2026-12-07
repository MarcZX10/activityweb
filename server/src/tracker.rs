//! The repo tracker. Replaces BuildWatch's GitHub Action (tools/monitor-github.js):
//! same endpoints and de-duplication, plus Gitea/Forgejo hosts, ETags, repo stats over
//! time, and a record of every run so the site can say when it last synced.

use anyhow::{anyhow, Result};
use chrono::Utc;
use reqwest::{header, StatusCode};
use serde_json::Value;
use sqlx::SqlitePool;
use std::time::Duration;

use crate::seed::to_utc;

#[derive(Clone)]
pub struct Tracker {
    pool: SqlitePool,
    http: reqwest::Client,
    github_token: Option<String>,
}

#[derive(sqlx::FromRow)]
struct RepoRow {
    key: String,
    host: String,
    kind: String,
    owner: String,
    name: String,
    last_ok_at: Option<String>,
}

enum Fetch {
    Fresh(Value),
    NotModified,
    Gone(u16),
}

struct NewEvent {
    id: String,
    kind: &'static str,
    actor: Option<String>,
    title: String,
    body: Option<String>,
    url: Option<String>,
    created_at: String,
    time_is_estimate: bool,
    baseline: bool,
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn s(v: &Value) -> Option<String> {
    v.as_str().filter(|x| !x.is_empty()).map(String::from)
}

fn first_line(msg: &str) -> (String, Option<String>) {
    let mut it = msg.splitn(2, '\n');
    let title = it.next().unwrap_or("").trim().to_string();
    let body = it.next().map(|b| b.trim().to_string()).filter(|b| !b.is_empty()).map(|b| b.chars().take(600).collect());
    (title, body)
}

impl Tracker {
    pub fn new(pool: SqlitePool, github_token: Option<String>) -> Self {
        let http = reqwest::Client::builder()
            .user_agent("actiVIty-tracker")
            .timeout(Duration::from_secs(20))
            .build()
            .expect("http client");
        Self { pool, http, github_token }
    }

    pub fn spawn(self, every: Duration) {
        tokio::spawn(async move {
            loop {
                if let Err(e) = self.run_once().await {
                    tracing::warn!("tracker run failed: {e:#}");
                }
                tokio::time::sleep(every).await;
            }
        });
    }

    pub async fn run_once(&self) -> Result<()> {
        let started = now();
        let run_id = sqlx::query("INSERT INTO tracker_runs (started_at) VALUES (?)")
            .bind(&started).execute(&self.pool).await?.last_insert_rowid();
        let repos: Vec<RepoRow> = sqlx::query_as("SELECT key,host,kind,owner,name,last_ok_at FROM repos WHERE kind != 'untracked' ORDER BY key")
            .fetch_all(&self.pool).await?;
        let mut added = 0i64;
        let mut checked = 0i64;
        let mut errors: Vec<String> = vec![];
        for r in &repos {
            checked += 1;
            let res = match r.kind.as_str() {
                "github" => self.github(r).await,
                _ => self.gitea(r).await,
            };
            let t = now();
            match res {
                Ok(n) => {
                    added += n;
                    sqlx::query("UPDATE repos SET last_checked_at=?, last_ok_at=?, last_error=NULL WHERE key=?")
                        .bind(&t).bind(&t).bind(&r.key).execute(&self.pool).await?;
                }
                Err(e) => {
                    let msg = format!("{e:#}");
                    tracing::warn!(repo = %r.key, "{msg}");
                    errors.push(format!("{}: {msg}", r.key));
                    sqlx::query("UPDATE repos SET last_checked_at=?, last_error=? WHERE key=?")
                        .bind(&t).bind(&msg).bind(&r.key).execute(&self.pool).await?;
                    if msg.contains("rate limit") {
                        break;
                    }
                }
            }
        }
        sqlx::query("UPDATE tracker_runs SET finished_at=?, repos_checked=?, events_added=?, errors=? WHERE id=?")
            .bind(now()).bind(checked).bind(added).bind(serde_json::to_string(&errors)?).bind(run_id)
            .execute(&self.pool).await?;
        tracing::info!(checked, added, errors = errors.len(), "tracker run finished");
        Ok(())
    }

    async fn get(&self, url: &str, github: bool) -> Result<Fetch> {
        let etag: Option<(Option<String>,)> = sqlx::query_as("SELECT etag FROM http_cache WHERE url=?").bind(url).fetch_optional(&self.pool).await?;
        let mut req = self.http.get(url).header(header::ACCEPT, "application/json");
        if github {
            req = req.header(header::ACCEPT, "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28");
            if let Some(t) = &self.github_token {
                req = req.bearer_auth(t);
            }
        }
        if let Some((Some(e),)) = etag {
            req = req.header(header::IF_NONE_MATCH, e);
        }
        let mut attempt = 0;
        let resp = loop {
            attempt += 1;
            let r = req.try_clone().unwrap().send().await;
            match r {
                Ok(r) if r.status().is_server_error() && attempt < 3 => {}
                Ok(r) => break r,
                Err(_) if attempt < 3 => {}
                Err(e) => return Err(e.into()),
            }
            tokio::time::sleep(Duration::from_secs(2u64.pow(attempt))).await;
        };
        let status = resp.status();
        if status == StatusCode::NOT_MODIFIED {
            return Ok(Fetch::NotModified);
        }
        if status == StatusCode::NOT_FOUND || status.as_u16() == 451 {
            return Ok(Fetch::Gone(status.as_u16()));
        }
        if status == StatusCode::FORBIDDEN || status == StatusCode::TOO_MANY_REQUESTS {
            if resp.headers().get("x-ratelimit-remaining").and_then(|v| v.to_str().ok()) == Some("0") || status == StatusCode::TOO_MANY_REQUESTS {
                return Err(anyhow!("hit the {} rate limit", if github { "GitHub" } else { "host" }));
            }
        }
        if !status.is_success() {
            return Err(anyhow!("{url} answered {status}"));
        }
        let new_etag = resp.headers().get(header::ETAG).and_then(|v| v.to_str().ok()).map(String::from);
        let body: Value = resp.json().await.map_err(|_| anyhow!("{url} did not return JSON"))?;
        sqlx::query("INSERT INTO http_cache (url,etag,updated_at) VALUES (?,?,?) ON CONFLICT(url) DO UPDATE SET etag=excluded.etag, updated_at=excluded.updated_at")
            .bind(url).bind(new_etag).bind(now()).execute(&self.pool).await?;
        Ok(Fetch::Fresh(body))
    }

    async fn record_stats(&self, key: &str, v: &Value, gitea: bool) -> Result<()> {
        let n = |k: &str| v[k].as_i64();
        let (stars, forks, issues, watchers) = if gitea {
            (n("stars_count"), n("forks_count"), n("open_issues_count"), n("watchers_count"))
        } else {
            (n("stargazers_count"), n("forks_count"), n("open_issues_count"), n("subscribers_count").or(n("watchers_count")))
        };
        let pushed = s(&v["pushed_at"]).or(s(&v["updated_at"])).map(|p| to_utc(&p));
        let last: Option<(Option<i64>, Option<i64>, Option<i64>, Option<i64>, Option<String>)> = sqlx::query_as(
            "SELECT stars,forks,open_issues,watchers,pushed_at FROM repo_stats WHERE repo_key=? ORDER BY observed_at DESC LIMIT 1",
        ).bind(key).fetch_optional(&self.pool).await?;
        if last == Some((stars, forks, issues, watchers, pushed.clone())) {
            return Ok(());
        }
        sqlx::query("INSERT OR IGNORE INTO repo_stats (repo_key,observed_at,stars,forks,open_issues,watchers,size_kb,default_branch,pushed_at) VALUES (?,?,?,?,?,?,?,?,?)")
            .bind(key).bind(now()).bind(stars).bind(forks).bind(issues).bind(watchers).bind(n("size")).bind(s(&v["default_branch"])).bind(pushed)
            .execute(&self.pool).await?;
        Ok(())
    }

    async fn insert_events(&self, key: &str, evs: Vec<NewEvent>) -> Result<i64> {
        let seen = now();
        let mut added = 0;
        for e in evs {
            let r = sqlx::query(
                "INSERT OR IGNORE INTO events (id,repo_key,kind,actor,title,body,url,created_at,seen_at,time_is_estimate,baseline) VALUES (?,?,?,?,?,?,?,?,?,?,?)",
            )
            .bind(&e.id).bind(key).bind(e.kind).bind(&e.actor).bind(&e.title).bind(&e.body).bind(&e.url)
            .bind(&e.created_at).bind(&seen).bind(e.time_is_estimate as i64).bind(e.baseline as i64)
            .execute(&self.pool).await?;
            added += r.rows_affected() as i64;
        }
        Ok(added)
    }

    async fn mark_gone(&self, key: &str, code: u16) -> Result<i64> {
        sqlx::query("UPDATE repos SET unavailable_status=? WHERE key=?").bind(code as i64).bind(key).execute(&self.pool).await?;
        Ok(0)
    }

    async fn github(&self, r: &RepoRow) -> Result<i64> {
        let base = format!("https://api.github.com/repos/{}/{}", r.owner, r.name);
        let first_run = r.last_ok_at.is_none();
        match self.get(&base, true).await? {
            Fetch::Gone(code) => return self.mark_gone(&r.key, code).await,
            Fetch::Fresh(v) => {
                // Follow renames: GitHub redirects and reports the new full name.
                if let Some(full) = v["full_name"].as_str() {
                    if let Some((o, n)) = full.split_once('/') {
                        if o != r.owner || n != r.name {
                            sqlx::query("UPDATE repos SET owner=?, name=?, web_url=? WHERE key=?")
                                .bind(o).bind(n).bind(format!("https://github.com/{full}")).bind(&r.key).execute(&self.pool).await?;
                        }
                    }
                }
                sqlx::query("UPDATE repos SET unavailable_status=NULL WHERE key=?").bind(&r.key).execute(&self.pool).await?;
                self.record_stats(&r.key, &v, false).await?;
            }
            Fetch::NotModified => {}
        }
        let mut evs = vec![];

        if let Fetch::Fresh(Value::Array(list)) = self.get(&format!("{base}/commits?per_page=50"), true).await? {
            for c in list {
                let sha = c["sha"].as_str().unwrap_or_default();
                let (title, body) = first_line(c["commit"]["message"].as_str().unwrap_or(""));
                evs.push(NewEvent {
                    id: format!("{}:commit:{sha}", r.key),
                    kind: "commit",
                    actor: s(&c["author"]["login"]).or(s(&c["commit"]["author"]["name"])),
                    title, body,
                    url: s(&c["html_url"]),
                    created_at: to_utc(c["commit"]["committer"]["date"].as_str().or(c["commit"]["author"]["date"].as_str()).unwrap_or_default()),
                    time_is_estimate: false, baseline: false,
                });
            }
        }

        let mut release_tags = std::collections::HashSet::new();
        if let Fetch::Fresh(Value::Array(list)) = self.get(&format!("{base}/releases?per_page=30"), true).await? {
            for rel in list {
                if rel["draft"].as_bool() == Some(true) { continue; }
                let tag = s(&rel["tag_name"]).unwrap_or_default();
                release_tags.insert(tag.clone());
                evs.push(NewEvent {
                    id: format!("{}:release:{}", r.key, rel["id"]),
                    kind: "release",
                    actor: s(&rel["author"]["login"]),
                    title: s(&rel["name"]).unwrap_or_else(|| tag.clone()),
                    body: s(&rel["body"]).map(|b| b.chars().take(600).collect()),
                    url: s(&rel["html_url"]),
                    created_at: to_utc(rel["published_at"].as_str().or(rel["created_at"].as_str()).unwrap_or_default()),
                    time_is_estimate: false, baseline: false,
                });
            }
        }

        if let Fetch::Fresh(Value::Array(list)) = self.get(&format!("{base}/tags?per_page=100"), true).await? {
            for t in list {
                let name = s(&t["name"]).unwrap_or_default();
                if release_tags.contains(&name) { continue; }
                let sha = t["commit"]["sha"].as_str().unwrap_or_default();
                evs.push(NewEvent {
                    id: format!("{}:tag:{name}:{sha}", r.key),
                    kind: "tag",
                    actor: None,
                    title: name.clone(),
                    body: None,
                    url: Some(format!("https://github.com/{}/{}/releases/tag/{name}", r.owner, r.name)),
                    // Tags carry no date; we use the time we first saw it and say so.
                    created_at: now(),
                    time_is_estimate: true,
                    baseline: first_run,
                });
            }
        }

        if let Fetch::Fresh(Value::Array(list)) = self.get(&format!("{base}/forks?sort=newest&per_page=30"), true).await? {
            for f in list {
                evs.push(NewEvent {
                    id: format!("{}:fork:{}", r.key, f["id"]),
                    kind: "fork",
                    actor: s(&f["owner"]["login"]),
                    title: s(&f["full_name"]).unwrap_or_default(),
                    body: None,
                    url: s(&f["html_url"]),
                    created_at: to_utc(f["created_at"].as_str().unwrap_or_default()),
                    time_is_estimate: false, baseline: false,
                });
            }
        }
        self.insert_events(&r.key, evs).await
    }

    /// Gitea and Forgejo share the /api/v1 shape (git.gtahub.st, git.leonida.now ...).
    async fn gitea(&self, r: &RepoRow) -> Result<i64> {
        let base = format!("https://{}/api/v1/repos/{}/{}", r.host, r.owner, r.name);
        match self.get(&base, false).await {
            Ok(Fetch::Gone(code)) => return self.mark_gone(&r.key, code).await,
            Ok(Fetch::Fresh(v)) => {
                if v.get("full_name").is_none() {
                    return Err(anyhow!("{} does not look like a Gitea or Forgejo server", r.host));
                }
                sqlx::query("UPDATE repos SET unavailable_status=NULL WHERE key=?").bind(&r.key).execute(&self.pool).await?;
                self.record_stats(&r.key, &v, true).await?;
            }
            Ok(Fetch::NotModified) => {}
            Err(e) => return Err(e),
        }
        let web = format!("https://{}/{}/{}", r.host, r.owner, r.name);
        let mut evs = vec![];
        if let Ok(Fetch::Fresh(Value::Array(list))) = self.get(&format!("{base}/commits?limit=50&stat=false&verification=false&files=false"), false).await {
            for c in list {
                let sha = c["sha"].as_str().unwrap_or_default();
                let (title, body) = first_line(c["commit"]["message"].as_str().unwrap_or(""));
                evs.push(NewEvent {
                    id: format!("{}:commit:{sha}", r.key),
                    kind: "commit",
                    actor: s(&c["author"]["login"]).or(s(&c["commit"]["author"]["name"])),
                    title, body,
                    url: s(&c["html_url"]).or(Some(format!("{web}/commit/{sha}"))),
                    created_at: to_utc(c["commit"]["committer"]["date"].as_str().or(c["created"].as_str()).unwrap_or_default()),
                    time_is_estimate: false, baseline: false,
                });
            }
        }
        if let Ok(Fetch::Fresh(Value::Array(list))) = self.get(&format!("{base}/releases?limit=30"), false).await {
            for rel in list {
                if rel["draft"].as_bool() == Some(true) { continue; }
                evs.push(NewEvent {
                    id: format!("{}:release:{}", r.key, rel["id"]),
                    kind: "release",
                    actor: s(&rel["author"]["login"]),
                    title: s(&rel["name"]).or(s(&rel["tag_name"])).unwrap_or_default(),
                    body: s(&rel["body"]).map(|b| b.chars().take(600).collect()),
                    url: s(&rel["html_url"]),
                    created_at: to_utc(rel["published_at"].as_str().or(rel["created_at"].as_str()).unwrap_or_default()),
                    time_is_estimate: false, baseline: false,
                });
            }
        }
        if let Ok(Fetch::Fresh(Value::Array(list))) = self.get(&format!("{base}/forks?limit=30"), false).await {
            for f in list {
                evs.push(NewEvent {
                    id: format!("{}:fork:{}", r.key, f["id"]),
                    kind: "fork",
                    actor: s(&f["owner"]["login"]),
                    title: s(&f["full_name"]).unwrap_or_default(),
                    body: None,
                    url: s(&f["html_url"]),
                    created_at: to_utc(f["created_at"].as_str().unwrap_or_default()),
                    time_is_estimate: false, baseline: false,
                });
            }
        }
        self.insert_events(&r.key, evs).await
    }
}
