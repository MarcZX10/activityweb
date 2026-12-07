//! First-run import of the BuildWatch VI data set (research/buildwatch/builds.json).
//!
//! Everything is copied, including the score history rebuilt from websiteport's git log
//! and the builds BuildWatch removed, so actiVIty starts with the full record.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::HashMap;

pub const BUILDWATCH_JSON: &str = include_str!("../../research/buildwatch/builds.json");

pub fn to_utc(s: &str) -> String {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_else(|_| s.to_string())
}

/// "85%" -> 85, "27.3" -> 27.3, "N/A" -> None
pub fn metric(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().trim_end_matches('%').trim().parse::<f64>().ok(),
        _ => None,
    }
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

pub struct RepoRef {
    pub key: String,
    pub host: String,
    pub kind: &'static str,
    pub owner: String,
    pub name: String,
    pub web_url: String,
    pub untracked_reason: Option<String>,
}

/// Work out where a build's source lives and whether we can follow it.
pub fn repo_ref(url: &str) -> Option<RepoRef> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let host = parts.next()?.to_lowercase();
    let owner = parts.next().unwrap_or("").to_string();
    let name = parts.next().unwrap_or("").trim_end_matches(".git").to_string();
    let (kind, reason): (&'static str, Option<String>) = match host.as_str() {
        "github.com" if !owner.is_empty() && !name.is_empty() => ("github", None),
        "discord.gg" | "fluxer.gg" => (
            "untracked",
            Some(format!("Shared through an invite link on {host}, which has no public activity feed.")),
        ),
        "anonymous.4open.science" => ("untracked", Some("Hosted as an anonymous snapshot, which has no activity feed.".into())),
        _ if !owner.is_empty() && !name.is_empty() => ("gitea", None),
        _ => ("untracked", Some(format!("{host} has no repository API we can read."))),
    };
    let key = if kind == "untracked" { format!("{host}/{}", rest.split_once('/').map(|x| x.1).unwrap_or("")) } else { format!("{host}/{owner}/{name}") };
    let web_url = if kind == "untracked" { url.to_string() } else { format!("https://{host}/{owner}/{name}") };
    Some(RepoRef { key: key.trim_end_matches('/').to_string(), host, kind, owner, name, web_url, untracked_reason: reason })
}

struct Snap {
    at: String,
    source_ref: Option<String>,
    score: Option<i64>,
    status: String,
    verified: bool,
    fps: Option<f64>,
    stability: Option<f64>,
    graphics: Option<f64>,
    story: Option<f64>,
}

fn snap_from_history(h: &Value) -> Snap {
    Snap {
        at: to_utc(h["at"].as_str().unwrap_or_default()),
        source_ref: h["commit"].as_str().map(String::from),
        score: h["score"].as_i64(),
        status: h["status"].as_str().unwrap_or("Playable").to_string(),
        verified: h["verified"].as_bool().unwrap_or(false),
        fps: metric(h.get("fps")),
        stability: metric(h.get("stability")),
        graphics: metric(h.get("graphics")),
        story: metric(h.get("story")),
    }
}

fn snap_from_record(r: &Value, at: &str) -> Snap {
    let m = &r["metrics"];
    Snap {
        at: to_utc(at),
        source_ref: None,
        score: r["score"].as_i64(),
        status: r["status"].as_str().unwrap_or("Playable").to_string(),
        verified: r["verified"].as_bool().unwrap_or(false),
        fps: metric(m.get("fps")),
        stability: metric(m.get("stability")),
        graphics: metric(m.get("graphics")),
        story: metric(m.get("story")),
    }
}

fn same(a: &Snap, b: &Snap) -> bool {
    a.score == b.score && a.status == b.status && a.verified == b.verified && a.fps == b.fps
        && a.stability == b.stability && a.graphics == b.graphics && a.story == b.story
}

/// BuildWatch stored icons as `github.com/<user>.png` redirects or paths relative to its own site.
/// Store direct URLs instead: GitHub's avatar host, and the BuildWatch repo for relative files.
pub fn avatar(v: Option<&str>) -> Option<String> {
    let v = v?.trim();
    if v.is_empty() {
        return None;
    }
    if let Some(rest) = v.strip_prefix("https://github.com/") {
        if let Some((user, _)) = rest.split_once(".png") {
            if !user.contains('/') {
                return Some(format!("https://avatars.githubusercontent.com/{user}?s=96"));
            }
        }
    }
    if v.starts_with("http://") || v.starts_with("https://") {
        return Some(v.to_string());
    }
    Some(format!("https://raw.githubusercontent.com/Traizeryt/websiteport/main/{}", v.trim_start_matches("./")))
}

/// `vendor` is a string (`"nvidia"`, `"amd"`, `"both"`, `"nvidia+amd"`) or an array of them
/// (JAXE: `["nvidia", "amd"]`). Missing or empty means NVIDIA.
fn vendors(v: &Value) -> String {
    let mut list: Vec<&str> = Vec::new();
    let mut add = |s: &str| {
        let parts: &[&str] = match s.trim() { "both" | "nvidia+amd" => &["nvidia", "amd"], "nvidia" => &["nvidia"], "amd" => &["amd"], _ => &[] };
        for p in parts {
            if !list.contains(p) { list.push(p); }
        }
    };
    match v {
        Value::Array(items) => items.iter().filter_map(Value::as_str).for_each(&mut add),
        Value::String(s) => add(s),
        _ => {}
    }
    if list.is_empty() { list.push("nvidia"); }
    serde_json::to_string(&list).unwrap()
}

pub async fn seed_if_empty(pool: &SqlitePool) -> Result<bool> {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM builds").fetch_one(pool).await?;
    if n > 0 {
        return Ok(false);
    }
    seed(pool, BUILDWATCH_JSON).await?;
    Ok(true)
}

pub async fn seed(pool: &SqlitePool, json: &str) -> Result<()> {
    let data: Value = serde_json::from_str(json).context("builds.json is not valid JSON")?;
    let source_commit = data["source"]["commit"].as_str().unwrap_or("").chars().take(7).collect::<String>();
    let mut tx = pool.begin().await?;

    // Score history of builds that were renamed belongs to the new name.
    let mut inherited: HashMap<String, Vec<Value>> = HashMap::new();
    if let Some(removed) = data["removedBuilds"].as_object() {
        for (_, r) in removed {
            if let Some(to) = r["renamedTo"].as_str() {
                inherited.entry(to.to_string()).or_default().extend(r["scoreHistory"].as_array().cloned().unwrap_or_default());
            }
        }
    }

    let low_end: HashMap<String, (i64, i64)> = data["lowEndRanking"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| Some((x["url"].as_str()?.to_string(), (x["score"].as_i64()?, x["rank"].as_i64()?)))).collect())
        .unwrap_or_default();

    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);

    for p in data["projects"].as_array().context("projects missing")? {
        let id = p["id"].as_str().context("project without id")?.to_string();
        let name = p["name"].as_str().unwrap_or(&id).to_string();
        let url = p["url"].as_str().filter(|u| u.starts_with("http")).map(String::from);
        let updated = to_utc(p["updated"].as_str().unwrap_or(&now));
        let repo = url.as_deref().and_then(repo_ref);
        let (les, ler) = url.as_ref().and_then(|u| low_end.get(u)).map(|(s, r)| (Some(*s), Some(*r))).unwrap_or((None, None));

        let mut history: Vec<Snap> = inherited.get(&name).into_iter().flatten().map(snap_from_history).collect();
        history.extend(p["scoreHistory"].as_array().into_iter().flatten().map(snap_from_history));
        history.sort_by(|a, b| a.at.cmp(&b.at));
        let first_at = history.first().map(|s| s.at.clone()).unwrap_or_else(|| updated.clone());

        sqlx::query(
            "INSERT INTO builds (id,name,author,avatar_url,vendors,os,repo_url,releases_url,repo_host,summary,details,pros,cons,low_end_score,low_end_rank,origin,created_at,updated_at)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'buildwatch-import',?,?)",
        )
        .bind(&id).bind(&name).bind(p["author"].as_str().unwrap_or(""))
        .bind(avatar(p["avatar"].as_str()))
        .bind(vendors(&p["vendor"]))
        .bind(p["os"].as_str().unwrap_or("windows"))
        .bind(&url).bind(p["releasesUrl"].as_str())
        .bind(repo.as_ref().map(|r| r.host.clone()))
        .bind(p["desc"].as_str().unwrap_or("")).bind(p["details"].as_str().unwrap_or(""))
        .bind(p["pros"].to_string()).bind(p["cons"].to_string())
        .bind(les).bind(ler).bind(&first_at).bind(&updated)
        .execute(&mut *tx).await?;

        // History, then the current state if the last history row doesn't already match it.
        let current = snap_from_record(p, &updated);
        let needs_current = history.last().map(|l| !same(l, &current)).unwrap_or(true);
        for s in history.iter().chain(needs_current.then_some(&current)) {
            let reason = match &s.source_ref {
                Some(c) => format!("Imported from actiVIty v1 commit {c}."),
                None => format!("Imported from actiVIty v1 at commit {source_commit}."),
            };
            insert_snapshot(&mut tx, &id, s, &reason).await?;
        }

        if let Some(b) = p.get("benchmark").filter(|b| b.is_object()) {
            insert_benchmark(&mut tx, &id, b, &updated).await?;
        }

        for (i, img) in p["images"].as_array().into_iter().flatten().enumerate() {
            let src = img["rawUrl"].as_str().or(img["src"].as_str()).unwrap_or_default();
            if src.starts_with("http") {
                sqlx::query("INSERT INTO images (build_id,position,url,caption) VALUES (?,?,?,?)")
                    .bind(&id).bind(i as i64).bind(src).bind(img["caption"].as_str())
                    .execute(&mut *tx).await?;
            }
        }

        if let Some(r) = repo {
            insert_repo(&mut tx, &id, &r).await?;
        }
    }

    // Builds BuildWatch removed are kept, marked as retired.
    if let Some(removed) = data["removedBuilds"].as_object() {
        for (name, r) in removed {
            if r["renamedTo"].is_string() {
                continue;
            }
            let rec = &r["record"];
            let id = slug(name);
            let last = to_utc(r["lastSeenAt"].as_str().unwrap_or(&now));
            let url = rec["url"].as_str().filter(|u| u.starts_with("http")).map(String::from);
            let repo = url.as_deref().and_then(repo_ref);
            let mut history: Vec<Snap> = r["scoreHistory"].as_array().into_iter().flatten().map(snap_from_history).collect();
            history.sort_by(|a, b| a.at.cmp(&b.at));
            let first_at = history.first().map(|s| s.at.clone()).unwrap_or_else(|| last.clone());
            sqlx::query(
                "INSERT INTO builds (id,name,author,avatar_url,vendors,os,repo_url,repo_host,summary,details,pros,cons,origin,created_at,updated_at,removed_at,removed_note)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?,?,'buildwatch-import',?,?,?,?)",
            )
            .bind(&id).bind(rec["name"].as_str().unwrap_or(name)).bind(rec["author"].as_str().unwrap_or(""))
            .bind(avatar(rec["avatar"].as_str()))
            .bind(vendors(&rec["vendor"]))
            .bind(rec["os"].as_str().unwrap_or("windows"))
            .bind(&url).bind(repo.as_ref().map(|r| r.host.clone()))
            .bind(rec["desc"].as_str().unwrap_or("")).bind(rec["details"].as_str().unwrap_or(""))
            .bind(rec.get("pros").cloned().unwrap_or(Value::Array(vec![])).to_string())
            .bind(rec.get("cons").cloned().unwrap_or(Value::Array(vec![])).to_string())
            .bind(&first_at).bind(&last).bind(&last)
            .bind(format!("Removed from actiVIty v1 after commit {}.", r["lastSeenCommit"].as_str().unwrap_or("?")))
            .execute(&mut *tx).await?;
            let current = snap_from_record(rec, &last);
            let needs_current = history.last().map(|l| !same(l, &current)).unwrap_or(true);
            for s in history.iter().chain(needs_current.then_some(&current)) {
                let reason = s.source_ref.as_ref().map(|c| format!("Imported from actiVIty v1 commit {c}.")).unwrap_or_else(|| "Last actiVIty v1 record before removal.".into());
                insert_snapshot(&mut tx, &id, s, &reason).await?;
            }
            if let Some(b) = rec.get("benchmark").filter(|b| b.is_object()) {
                insert_benchmark(&mut tx, &id, b, &last).await?;
            }
            // Retired builds' repos are still followed: development often continues.
            if let Some(r) = repo {
                insert_repo(&mut tx, &id, &r).await?;
            }
        }
    }

    sqlx::query("INSERT OR REPLACE INTO meta (key,value) VALUES ('seeded_from', ?), ('seeded_at', ?)")
        .bind(format!("Traizeryt/websiteport@{source_commit}"))
        .bind(&now)
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

async fn insert_repo(tx: &mut sqlx::SqliteConnection, build_id: &str, r: &RepoRef) -> Result<()> {
    sqlx::query("INSERT OR IGNORE INTO repos (key,build_id,host,kind,owner,name,web_url,untracked_reason) VALUES (?,?,?,?,?,?,?,?)")
        .bind(&r.key).bind(build_id).bind(&r.host).bind(r.kind).bind(&r.owner).bind(&r.name).bind(&r.web_url).bind(&r.untracked_reason)
        .execute(tx).await?;
    Ok(())
}

async fn insert_snapshot(tx: &mut sqlx::SqliteConnection, build_id: &str, s: &Snap, reason: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO snapshots (build_id,recorded_at,source,source_ref,reason,reported_score,status,verified,fps,stability,graphics,story)
         VALUES (?,?,'buildwatch-import',?,?,?,?,?,?,?,?,?)",
    )
    .bind(build_id).bind(&s.at).bind(&s.source_ref).bind(reason).bind(s.score).bind(&s.status).bind(s.verified as i64)
    .bind(s.fps).bind(s.stability).bind(s.graphics).bind(s.story)
    .execute(tx).await?;
    Ok(())
}

/// BuildWatch used three benchmark shapes; fold them into one.
async fn insert_benchmark(tx: &mut sqlx::SqliteConnection, build_id: &str, b: &Value, at: &str) -> Result<()> {
    let perf = &b["performance"];
    let ft = &b["frameTime"];
    let specs = &b["specs"];
    let mut avg = metric(perf.get("avgFps"));
    let mut median = metric(perf.get("medianFps"));
    let mut max = metric(perf.get("maxFps"));
    let mut min = metric(perf.get("minFps"));
    let mut low1 = None;
    let mut low01 = None;
    for bar in perf["bars"].as_array().into_iter().flatten() {
        let v = metric(bar.get("value"));
        match bar["label"].as_str().unwrap_or("").to_lowercase().as_str() {
            "average" => avg = v,
            "median" => median = v,
            "1% low" => low1 = v,
            "0.1% low" => low01 = v,
            "max fps" | "highest sample" | "peak" => max = v,
            "min fps" | "lowest sample" | "low" | "min equiv" => min = v,
            _ => {}
        }
    }
    let s = |k: &str| specs[k].as_str().map(String::from);
    let mut detail = serde_json::Map::new();
    for k in ["performance", "vramGrowth", "memory", "memoryTables"] {
        if let Some(v) = b.get(k) {
            detail.insert(k.into(), v.clone());
        }
    }
    if let Some(sub) = ft.get("subtitle") {
        detail.insert("frameTimeSubtitle".into(), sub.clone());
    }
    detail.insert("specs".into(), specs.clone());
    let duration = perf["duration"].as_str().or(perf["footerRight"].as_str()).map(String::from);

    sqlx::query(
        "INSERT INTO benchmarks (build_id,recorded_at,source,title,verdict,gpu,cpu,ram,resolution,upscaling,frame_gen,ray_tracing,console_profile,
           target_fps,avg_fps,median_fps,low1_fps,low01_fps,min_fps,max_fps,total_frames,median_ms,p90_ms,p95_ms,p99_ms,over50_ms,over100_ms,longest_ms,duration,note,detail)
         VALUES (?,?,'buildwatch',?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(build_id).bind(to_utc(at))
    .bind(b["title"].as_str()).bind(b["verdict"].as_str())
    .bind(s("gpu")).bind(s("cpu").or(s("cpuRam"))).bind(s("ram")).bind(s("resolution")).bind(s("upscaling"))
    .bind(s("frameGen")).bind(s("rayTracing")).bind(s("consoleProfile"))
    .bind(metric(perf.get("targetFps"))).bind(avg).bind(median).bind(low1).bind(low01).bind(min).bind(max)
    .bind(ft["totalFrames"].as_i64()).bind(metric(ft.get("medianMs"))).bind(metric(ft.get("p90Ms")))
    .bind(metric(ft.get("p95Ms"))).bind(metric(ft.get("p99Ms")))
    .bind(ft["over50Ms"].as_i64()).bind(ft["over100Ms"].as_i64()).bind(metric(ft.get("longestMs")))
    .bind(duration).bind(b["note"].as_str())
    .bind(Value::Object(detail).to_string())
    .execute(tx).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_metrics() {
        assert_eq!(metric(Some(&Value::String("85%".into()))), Some(85.0));
        assert_eq!(metric(Some(&Value::String("N/A".into()))), None);
        assert_eq!(metric(Some(&Value::String("27.3".into()))), Some(27.3));
    }

    #[test]
    fn classifies_hosts() {
        assert_eq!(repo_ref("https://github.com/a/b").unwrap().kind, "github");
        assert_eq!(repo_ref("https://git.leonida.now/leonida/mandy/releases").unwrap().key, "git.leonida.now/leonida/mandy");
        assert_eq!(repo_ref("https://discord.gg/xyz").unwrap().kind, "untracked");
        assert_eq!(slug("KLBF Lab"), "klbf-lab");
    }

    #[test]
    fn reads_vendor_strings_and_arrays() {
        assert_eq!(vendors(&serde_json::json!(["nvidia", "amd"])), r#"["nvidia","amd"]"#);
        assert_eq!(vendors(&serde_json::json!("both")), r#"["nvidia","amd"]"#);
        assert_eq!(vendors(&serde_json::json!("amd")), r#"["amd"]"#);
        assert_eq!(vendors(&Value::Null), r#"["nvidia"]"#);
    }
}
