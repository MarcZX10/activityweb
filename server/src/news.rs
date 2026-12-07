//! Creator news: the latest posts from the creators' X accounts.
//!
//! Reading posts through the X API is paid per post returned, so this polls rarely, asks only for
//! posts newer than the last one it has (`since_id`), and keeps a small in-memory list. Without
//! `X_BEARER_TOKEN` it stays off and the site falls back to X's own embedded timelines.

use serde::Serialize;
use serde_json::Value;
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::sync::RwLock;

const API: &str = "https://api.x.com/2";
const KEEP: usize = 12;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    pub id: String,
    pub handle: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub text: String,
    pub created_at: String,
    pub url: String,
    pub likes: u64,
    pub reposts: u64,
    pub replies: u64,
}

#[derive(Default)]
struct Account {
    id: Option<String>,
    name: Option<String>,
    avatar: Option<String>,
    since_id: Option<String>,
}

#[derive(Default)]
struct Feed {
    accounts: HashMap<String, Account>,
    posts: Vec<Post>,
    last_ok: Option<String>,
}

#[derive(Clone)]
pub struct News {
    http: reqwest::Client,
    token: Option<String>,
    pub handles: Vec<String>,
    feed: Arc<RwLock<Feed>>,
}

impl News {
    pub fn new(token: Option<String>, handles: Vec<String>) -> Self {
        let http = reqwest::Client::builder()
            .user_agent("actiVIty-news")
            .timeout(Duration::from_secs(20))
            .build()
            .expect("http client");
        Self { http, token, handles, feed: Arc::default() }
    }

    pub fn enabled(&self) -> bool {
        self.token.is_some()
    }

    pub fn spawn(self, every: Duration) {
        if !self.enabled() {
            return;
        }
        tokio::spawn(async move {
            loop {
                if let Err(e) = self.refresh().await {
                    tracing::warn!("creator news refresh failed: {e:#}");
                }
                tokio::time::sleep(every).await;
            }
        });
    }

    async fn get(&self, url: &str) -> anyhow::Result<Value> {
        let token = self.token.as_deref().unwrap_or_default();
        let res = self.http.get(url).bearer_auth(token).send().await?;
        let status = res.status();
        if !status.is_success() {
            anyhow::bail!("X API {status} for {url}");
        }
        Ok(res.json().await?)
    }

    async fn refresh(&self) -> anyhow::Result<()> {
        for handle in &self.handles {
            // Look the account up once; ids and names rarely change.
            let (id, since) = {
                let feed = self.feed.read().await;
                let acc = feed.accounts.get(handle);
                (acc.and_then(|a| a.id.clone()), acc.and_then(|a| a.since_id.clone()))
            };
            let id = match id {
                Some(id) => id,
                None => {
                    let v = self.get(&format!("{API}/users/by/username/{handle}?user.fields=profile_image_url,name")).await?;
                    let d = &v["data"];
                    let id = d["id"].as_str().unwrap_or_default().to_string();
                    let mut feed = self.feed.write().await;
                    let acc = feed.accounts.entry(handle.clone()).or_default();
                    acc.id = Some(id.clone());
                    acc.name = d["name"].as_str().map(str::to_string);
                    acc.avatar = d["profile_image_url"].as_str().map(|u| u.replace("_normal.", "_200x200."));
                    id
                }
            };

            let mut url = format!(
                "{API}/users/{id}/tweets?max_results=5&exclude=replies,retweets&tweet.fields=created_at,public_metrics"
            );
            if let Some(s) = &since {
                url.push_str(&format!("&since_id={s}"));
            }
            let v = self.get(&url).await?;
            let Some(items) = v["data"].as_array() else { continue };

            let mut feed = self.feed.write().await;
            let (name, avatar) = {
                let acc = feed.accounts.entry(handle.clone()).or_default();
                if let Some(newest) = v["meta"]["newest_id"].as_str() {
                    acc.since_id = Some(newest.to_string());
                }
                (acc.name.clone().unwrap_or_else(|| handle.clone()), acc.avatar.clone())
            };
            for t in items {
                let id = t["id"].as_str().unwrap_or_default().to_string();
                if id.is_empty() || feed.posts.iter().any(|p| p.id == id) {
                    continue;
                }
                let m = &t["public_metrics"];
                feed.posts.push(Post {
                    url: format!("https://x.com/{handle}/status/{id}"),
                    id,
                    handle: handle.clone(),
                    name: name.clone(),
                    avatar_url: avatar.clone(),
                    text: t["text"].as_str().unwrap_or_default().to_string(),
                    created_at: t["created_at"].as_str().unwrap_or_default().to_string(),
                    likes: m["like_count"].as_u64().unwrap_or(0),
                    reposts: m["retweet_count"].as_u64().unwrap_or(0),
                    replies: m["reply_count"].as_u64().unwrap_or(0),
                });
            }
        }
        let mut feed = self.feed.write().await;
        feed.posts.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        feed.posts.truncate(KEEP);
        feed.last_ok = Some(chrono::Utc::now().to_rfc3339());
        Ok(())
    }

    pub async fn snapshot(&self) -> Value {
        let feed = self.feed.read().await;
        serde_json::json!({
            "enabled": self.enabled(),
            "handles": self.handles,
            "lastFetchedAt": feed.last_ok,
            "posts": feed.posts,
        })
    }
}
