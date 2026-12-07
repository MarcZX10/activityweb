//! Discord invite card: the server's name, icon and member counts, read from Discord's public
//! invite endpoint (no token needed) and refreshed every half hour.

use serde_json::{json, Value};
use std::{sync::Arc, time::Duration};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct Discord {
    http: reqwest::Client,
    pub code: String,
    info: Arc<RwLock<Value>>,
}

impl Discord {
    pub fn new(code: String) -> Self {
        let http = reqwest::Client::builder()
            .user_agent("actiVIty (https://github.com/exiledddev/activityweb)")
            .timeout(Duration::from_secs(15))
            .build()
            .expect("http client");
        Self { http, code, info: Arc::new(RwLock::new(Value::Null)) }
    }

    pub fn spawn(self, every: Duration) {
        tokio::spawn(async move {
            loop {
                if let Err(e) = self.refresh().await {
                    tracing::warn!("discord invite refresh failed: {e:#}");
                }
                tokio::time::sleep(every).await;
            }
        });
    }

    async fn refresh(&self) -> anyhow::Result<()> {
        let url = format!("https://discord.com/api/v10/invites/{}?with_counts=true", self.code);
        let res = self.http.get(&url).send().await?;
        if !res.status().is_success() {
            anyhow::bail!("Discord answered {}", res.status());
        }
        let v: Value = res.json().await?;
        let g = &v["guild"];
        let icon = match (g["id"].as_str(), g["icon"].as_str()) {
            (Some(id), Some(hash)) => {
                let ext = if hash.starts_with("a_") { "gif" } else { "png" };
                Some(format!("https://cdn.discordapp.com/icons/{id}/{hash}.{ext}?size=128"))
            }
            _ => None,
        };
        *self.info.write().await = json!({
            "name": g["name"],
            "iconUrl": icon,
            "members": v["approximate_member_count"],
            "online": v["approximate_presence_count"],
            "fetchedAt": chrono::Utc::now().to_rfc3339(),
        });
        Ok(())
    }

    pub async fn snapshot(&self) -> Value {
        let info = self.info.read().await;
        json!({
            "inviteUrl": format!("https://discord.gg/{}", self.code),
            "name": info["name"],
            "iconUrl": info["iconUrl"],
            "members": info["members"],
            "online": info["online"],
        })
    }
}
