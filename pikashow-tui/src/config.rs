use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub api: ApiConfig,
    pub player: PlayerConfig,
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ApiConfig {
    /// Base URL of your backend.
    pub base_url: String,
    /// When true the app uses bundled sample data instead of the network.
    pub demo: bool,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
    /// Endpoint path templates. `{query}` and `{id}` are substituted.
    pub endpoints: Endpoints,
    /// Secrets used to HMAC-sign requests (recovered from libpika.so).
    pub secret: String,
    pub secret_alt: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Endpoints {
    pub list: String,
    pub search: String,
    pub detail: String,
    pub stream: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct PlayerConfig {
    /// External player binary used for streaming.
    pub command: String,
    /// Extra arguments passed before the URL.
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct UiConfig {
    pub accent: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api: ApiConfig::default(),
            player: PlayerConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            base_url: "https://manoda.co/".to_string(),
            demo: true,
            timeout_secs: 20,
            endpoints: Endpoints::default(),
            secret: "picashow-api-secret-2025".to_string(),
            secret_alt: "picashow-api-secret-key".to_string(),
        }
    }
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            list: "/api/videos".to_string(),
            search: "/api/videos/search?q={query}".to_string(),
            detail: "/api/videos/{id}".to_string(),
            stream: "/api/videos/{id}/stream".to_string(),
        }
    }
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            command: "mpv".to_string(),
            args: vec!["--force-window=yes".to_string()],
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            accent: "cyan".to_string(),
        }
    }
}

impl Config {
    pub fn default_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("pikashow-tui").join("config.toml"))
    }

    /// Load config from an explicit path, or the default location, falling back
    /// to built-in defaults (demo mode) when no file exists.
    pub fn load(explicit: Option<&Path>) -> Result<Self> {
        let path = match explicit {
            Some(p) => Some(p.to_path_buf()),
            None => Self::default_path().filter(|p| p.exists()),
        };

        let Some(path) = path else {
            return Ok(Self::default());
        };

        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading config {}", path.display()))?;
        let cfg: Config = toml::from_str(&text)
            .with_context(|| format!("parsing config {}", path.display()))?;
        Ok(cfg)
    }

    pub fn write_example(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(self)?;
        std::fs::write(path, text)?;
        Ok(())
    }
}
