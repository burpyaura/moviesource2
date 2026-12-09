use crate::config::Config;
use anyhow::{bail, Context, Result};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Video {
    #[serde(default, alias = "video_id", alias = "_id")]
    pub id: String,
    #[serde(default, alias = "name", alias = "title_text")]
    pub title: String,
    #[serde(default, alias = "desc", alias = "synopsis")]
    pub description: String,
    #[serde(default, alias = "length", alias = "runtime")]
    pub duration: String,
    #[serde(default, alias = "year", alias = "release_year")]
    pub year: String,
    #[serde(default, alias = "thumb", alias = "poster", alias = "thumbnail_url")]
    pub thumbnail: String,
    #[serde(default, alias = "url", alias = "stream", alias = "play_url")]
    pub stream_url: String,
}

#[derive(Clone)]
pub struct ApiClient {
    cfg: Config,
    http: reqwest::Client,
}

impl ApiClient {
    pub fn new(cfg: Config) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(cfg.api.timeout_secs))
            .user_agent(concat!("pikashow-tui/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self { cfg, http })
    }

    pub fn is_demo(&self) -> bool {
        self.cfg.api.demo
    }

    pub async fn list(&self) -> Result<Vec<Video>> {
        if self.is_demo() {
            return Ok(demo_videos());
        }
        let path = self.cfg.api.endpoints.list.clone();
        self.get_videos(&path).await
    }

    pub async fn search(&self, query: &str) -> Result<Vec<Video>> {
        if self.is_demo() {
            let q = query.to_lowercase();
            return Ok(demo_videos()
                .into_iter()
                .filter(|v| v.title.to_lowercase().contains(&q))
                .collect());
        }
        let encoded = urlencode(query);
        let path = self
            .cfg
            .api
            .endpoints
            .search
            .replace("{query}", &encoded);
        self.get_videos(&path).await
    }

    pub async fn detail(&self, id: &str) -> Result<Video> {
        if self.is_demo() {
            return demo_videos()
                .into_iter()
                .find(|v| v.id == id)
                .context("video not found");
        }
        let path = self.cfg.api.endpoints.detail.replace("{id}", id);
        let body = self.get_json(&path).await?;
        parse_single(&body).context("could not parse video detail")
    }

    pub async fn stream_url(&self, video: &Video) -> Result<String> {
        if !video.stream_url.is_empty() {
            return Ok(video.stream_url.clone());
        }
        if self.is_demo() {
            bail!("this sample has no stream url");
        }
        let path = self.cfg.api.endpoints.stream.replace("{id}", &video.id);
        let body = self.get_json(&path).await?;
        if let Some(s) = body
            .get("stream_url")
            .or_else(|| body.get("url"))
            .or_else(|| body.get("play_url"))
            .and_then(|v| v.as_str())
        {
            return Ok(s.to_string());
        }
        bail!("stream endpoint returned no url")
    }

    async fn get_videos(&self, path: &str) -> Result<Vec<Video>> {
        let body = self.get_json(path).await?;
        Ok(parse_list(&body))
    }

    async fn get_json(&self, path: &str) -> Result<serde_json::Value> {
        let url = self.join(path);
        let req_path = path.split('?').next().unwrap_or(path);
        let (ts, sig) = self.sign("GET", req_path);

        let resp = self
            .http
            .get(&url)
            .header("X-Timestamp", ts)
            .header("X-Signature", sig)
            .header("X-Api-Secret", &self.cfg.api.secret)
            .header("Accept", "application/json")
            .send()
            .await
            .with_context(|| format!("requesting {url}"))?;

        let status = resp.status();
        let text = resp.text().await.context("reading response body")?;
        if !status.is_success() {
            bail!("HTTP {status}: {}", truncate(&text, 300));
        }
        serde_json::from_str(&text).with_context(|| format!("invalid JSON from {url}"))
    }

    fn join(&self, path: &str) -> String {
        let base = self.cfg.api.base_url.trim_end_matches('/');
        if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else if path.starts_with('/') {
            format!("{base}{path}")
        } else {
            format!("{base}/{path}")
        }
    }

    /// HMAC-SHA256 over `METHOD\nPATH\nTIMESTAMP`, matching the native
    /// `hmac_sha256` helper shipped in libpika.so. Adjust the canonical string
    /// here if your backend expects a different layout.
    fn sign(&self, method: &str, path: &str) -> (String, String) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            .to_string();
        let canonical = format!("{method}\n{path}\n{ts}");
        let mut mac = HmacSha256::new_from_slice(self.cfg.api.secret.as_bytes())
            .expect("hmac accepts any key length");
        mac.update(canonical.as_bytes());
        let sig = hex::encode(mac.finalize().into_bytes());
        (ts, sig)
    }
}

fn parse_list(v: &serde_json::Value) -> Vec<Video> {
    let arr = v
        .as_array()
        .cloned()
        .or_else(|| v.get("data").and_then(|d| d.as_array()).cloned())
        .or_else(|| v.get("videos").and_then(|d| d.as_array()).cloned())
        .or_else(|| v.get("results").and_then(|d| d.as_array()).cloned())
        .or_else(|| {
            v.get("data")
                .and_then(|d| d.get("videos"))
                .and_then(|d| d.as_array())
                .cloned()
        })
        .unwrap_or_default();

    arr.iter().filter_map(|item| parse_single(item).ok()).collect()
}

fn parse_single(v: &serde_json::Value) -> Result<Video> {
    // Accept either a flat video object or `{ "data": { ... } }`.
    let obj = v.get("data").unwrap_or(v);
    let mut video: Video = serde_json::from_value(obj.clone())?;
    if video.id.is_empty() {
        if let Some(id) = obj.get("id").and_then(|x| x.as_str()) {
            video.id = id.to_string();
        }
    }
    if video.title.is_empty() {
        video.title = "Untitled".to_string();
    }
    Ok(video)
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n).collect::<String>() + "…"
    }
}

/// Bundled public-domain sample clips so the UI is usable without a backend.
fn demo_videos() -> Vec<Video> {
    let base = "https://commondatastorage.googleapis.com/gtv-videos-bucket/sample";
    vec![
        Video {
            id: "bunny".into(),
            title: "Big Buck Bunny".into(),
            description: "A giant rabbit takes revenge on three bullying rodents. Open movie by the Blender Foundation.".into(),
            duration: "9m 56s".into(),
            year: "2008".into(),
            thumbnail: String::new(),
            stream_url: format!("{base}/BigBuckBunny.mp4"),
        },
        Video {
            id: "sintel".into(),
            title: "Sintel".into(),
            description: "A lonely young woman searches for the dragon she once nursed back to health.".into(),
            duration: "14m 48s".into(),
            year: "2010".into(),
            thumbnail: String::new(),
            stream_url: format!("{base}/Sintel.mp4"),
        },
        Video {
            id: "elephants-dream".into(),
            title: "Elephants Dream".into(),
            description: "Two strangers explore a strange mechanical world. The first Blender open movie.".into(),
            duration: "10m 53s".into(),
            year: "2006".into(),
            thumbnail: String::new(),
            stream_url: format!("{base}/ElephantsDream.mp4"),
        },
        Video {
            id: "tears-of-steel".into(),
            title: "Tears of Steel".into(),
            description: "A team of scientists try to save the world from destructive robots.".into(),
            duration: "12m 14s".into(),
            year: "2012".into(),
            thumbnail: String::new(),
            stream_url: format!("{base}/TearsOfSteel.mp4"),
        },
        Video {
            id: "escapes".into(),
            title: "For Bigger Escapes".into(),
            description: "Short sample clip used for player testing.".into(),
            duration: "0m 15s".into(),
            year: "2013".into(),
            thumbnail: String::new(),
            stream_url: format!("{base}/ForBiggerEscapes.mp4"),
        },
        Video {
            id: "blazes".into(),
            title: "For Bigger Blazes".into(),
            description: "Short sample clip used for player testing.".into(),
            duration: "0m 15s".into(),
            year: "2013".into(),
            thumbnail: String::new(),
            stream_url: format!("{base}/ForBiggerBlazes.mp4"),
        },
    ]
}
