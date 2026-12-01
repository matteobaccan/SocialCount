// SocialCount - Real-time YouTube Channel Statistics
// by Matteo Baccan
// https://github.com/matteobaccan/SocialCount

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const CONFIG_FILENAME: &str = "channels.toml";
pub const SECRETS_FILENAME: &str = "secrets.toml";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_channels")]
    pub channels: Vec<String>,

    #[serde(default = "default_refresh_interval")]
    pub refresh_interval_secs: u64,

    #[serde(default = "default_card_opacity")]
    pub card_opacity: u8,

    #[serde(default = "default_compact_mode")]
    pub compact_mode: bool,

    #[serde(default = "default_window_width")]
    pub window_width: f32,

    #[serde(default = "default_window_height")]
    pub window_height: f32,

    #[serde(default)]
    pub youtube_api_key: Option<String>,

    #[serde(skip)]
    pub effective_api_key: Option<String>,

    #[serde(default = "default_true")]
    pub show_subscribers: bool,

    #[serde(default = "default_true")]
    pub show_views: bool,

    #[serde(default = "default_true")]
    pub show_videos: bool,

    #[serde(default = "default_true")]
    pub show_comments: bool,

    #[serde(default = "default_true")]
    pub show_likes: bool,

    #[serde(default = "default_true")]
    pub check_updates: bool,
}

fn default_true() -> bool {
    true
}

fn default_channels() -> Vec<String> {
    vec!["@matteobaccan".to_string()]
}

fn default_refresh_interval() -> u64 {
    300
}

fn default_card_opacity() -> u8 {
    190
}

fn default_compact_mode() -> bool {
    false
}

fn default_window_width() -> f32 {
    360.0
}

fn default_window_height() -> f32 {
    440.0
}

impl Default for Config {
    fn default() -> Self {
        let mut cfg = Self {
            channels: default_channels(),
            refresh_interval_secs: default_refresh_interval(),
            card_opacity: default_card_opacity(),
            compact_mode: default_compact_mode(),
            window_width: default_window_width(),
            window_height: default_window_height(),
            youtube_api_key: None,
            effective_api_key: None,
            show_subscribers: true,
            show_views: true,
            show_videos: true,
            show_comments: true,
            show_likes: true,
            check_updates: true,
        };
        cfg.resolve_effective_api_key();
        cfg
    }
}

impl Config {
    pub fn resolve_effective_api_key(&mut self) {
        let env_key = std::env::var("YOUTUBE_API_KEY").ok().and_then(|k| {
            let trimmed = k.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });

        let secrets_key = if Path::new(SECRETS_FILENAME).exists() {
            fs::read_to_string(SECRETS_FILENAME)
                .ok()
                .and_then(|content| {
                    #[derive(Deserialize)]
                    struct Secrets {
                        youtube_api_key: Option<String>,
                    }
                    toml::from_str::<Secrets>(&content).ok().and_then(|s| {
                        s.youtube_api_key.and_then(|k| {
                            let trimmed = k.trim().to_string();
                            if trimmed.is_empty() {
                                None
                            } else {
                                Some(trimmed)
                            }
                        })
                    })
                })
        } else {
            None
        };

        let config_key = self.youtube_api_key.as_ref().and_then(|k| {
            let trimmed = k.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });

        self.effective_api_key = env_key.or(secrets_key).or(config_key);
    }

    pub fn to_toml_string(&self) -> String {
        let channels_formatted = self
            .channels
            .iter()
            .map(|c| format!("    \"{}\"", c))
            .collect::<Vec<_>>()
            .join(",\n");

        let api_key_line = match &self.youtube_api_key {
            Some(key) if !key.trim().is_empty() => {
                format!("youtube_api_key = \"{}\"\n", key.trim())
            }
            _ => "# youtube_api_key = \"YOUR_YOUTUBE_DATA_API_KEY\"\n".to_string(),
        };

        format!(
            r#"# SocialCount configuration file
# List of YouTube channels to monitor (handles with or without @)
channels = [
{channels_formatted}
]

# Optional YouTube Data API v3 key (leave commented to use public HTML scraping)
{api_key_line}
# Automatic refresh interval in seconds (default: 300 = 5 minutes)
refresh_interval_secs = {refresh}

# Background opacity (0 = fully transparent, 255 = opaque, default: 190)
card_opacity = {opacity}

# Compact mode (true = compact widget, false = full view)
compact_mode = {compact}

# Check GitHub for a newer release (default: true)
check_updates = {check_updates}

# Window dimensions (width and height in logical pixels)
window_width = {width:.1}
window_height = {height:.1}

# Displayed metrics (set to false to hide in cards and widgets)
show_subscribers = {show_subscribers}
show_views = {show_views}
show_videos = {show_videos}
show_comments = {show_comments}
show_likes = {show_likes}
"#,
            channels_formatted = channels_formatted,
            api_key_line = api_key_line,
            refresh = self.refresh_interval_secs,
            opacity = self.card_opacity,
            compact = self.compact_mode,
            check_updates = self.check_updates,
            width = self.window_width.max(200.0),
            height = self.window_height.max(50.0),
            show_subscribers = self.show_subscribers,
            show_views = self.show_views,
            show_videos = self.show_videos,
            show_comments = self.show_comments,
            show_likes = self.show_likes,
        )
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        fs::write(Path::new(CONFIG_FILENAME), self.to_toml_string())
    }

    pub fn load_or_create() -> Self {
        let path = Path::new(CONFIG_FILENAME);
        if !path.exists() {
            let default_cfg = Config::default();
            let _ = default_cfg.save();
            return default_cfg;
        }

        match fs::read_to_string(path) {
            Ok(content) => match toml::from_str::<Config>(&content) {
                Ok(mut cfg) => {
                    // Normalize handles
                    cfg.channels = cfg
                        .channels
                        .into_iter()
                        .map(|ch| {
                            let trimmed = ch.trim();
                            if !trimmed.starts_with('@') && !trimmed.starts_with("UC") {
                                format!("@{}", trimmed)
                            } else {
                                trimmed.to_string()
                            }
                        })
                        .filter(|ch| !ch.is_empty())
                        .collect();
                    if cfg.window_width < 200.0 {
                        cfg.window_width = 360.0;
                    }
                    if cfg.window_height < 50.0 {
                        cfg.window_height = 440.0;
                    }
                    cfg.resolve_effective_api_key();
                    cfg
                }
                Err(err) => {
                    eprintln!(
                        "Error parsing {}: {}. Using default values.",
                        CONFIG_FILENAME, err
                    );
                    let mut default_cfg = Config::default();
                    default_cfg.resolve_effective_api_key();
                    default_cfg
                }
            },
            Err(err) => {
                eprintln!(
                    "Error reading {}: {}. Using default values.",
                    CONFIG_FILENAME, err
                );
                let mut default_cfg = Config::default();
                default_cfg.resolve_effective_api_key();
                default_cfg
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_updates_round_trip() {
        let mut cfg = Config::default();
        assert!(cfg.check_updates);

        let serialized_true = cfg.to_toml_string();
        assert!(serialized_true.contains("check_updates = true"));
        let parsed_true: Config = toml::from_str(&serialized_true)
            .expect("failed to parse config with check_updates=true");
        assert!(parsed_true.check_updates);

        cfg.check_updates = false;
        let serialized_false = cfg.to_toml_string();
        assert!(serialized_false.contains("check_updates = false"));
        let parsed_false: Config = toml::from_str(&serialized_false)
            .expect("failed to parse config with check_updates=false");
        assert!(!parsed_false.check_updates);
    }
}
