use crate::sessions::data_root;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub fn default_models_dir() -> String {
    data_root().join("models").to_string_lossy().to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UiConfig {
    /// Column width percentages (should sum to ~100)
    pub left_col_pct: u16,
    pub center_col_pct: u16,
    pub right_col_pct: u16,

    /// Left column vertical percentages / min heights
    pub sessions_pct: u16,
    pub dir_pct: u16,
    pub terminal_min_height: u16,

    /// Right column vertical sizes
    pub system_height: u16,
    pub models_pct: u16,
    pub status_min_height: u16,

    /// Theme colors: "cyan", "green", "yellow", "red", "blue", "magenta", "white", "gray", or "#RRGGBB"
    pub focus_color: String,
    pub border_color: String,
    pub accent_color: String,
    pub status_bar_bg: String,
    pub status_bar_fg: String,

    /// Inference & backend defaults
    pub ollama_url: String,
    #[serde(default = "default_models_dir")]
    pub models_dir: String,
    pub default_gpu_layers: i32,
    pub default_ram_limit_gb: u32,
    pub default_num_ctx: u32,
    pub default_num_predict: u32,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            left_col_pct: 24,
            center_col_pct: 48,
            right_col_pct: 28,
            sessions_pct: 28,
            dir_pct: 32,
            terminal_min_height: 8,
            system_height: 9,
            models_pct: 45,
            status_min_height: 7,
            focus_color: "cyan".into(),
            border_color: "darkgray".into(),
            accent_color: "green".into(),
            status_bar_bg: "cyan".into(),
            status_bar_fg: "black".into(),
            ollama_url: "http://127.0.0.1:11434".into(),
            models_dir: default_models_dir(),
            default_gpu_layers: 18,
            default_ram_limit_gb: 8,
            default_num_ctx: 2048,
            default_num_predict: 512,
        }
    }
}

impl UiConfig {
    pub fn path() -> PathBuf {
        data_root().join("ui_config.json")
    }

    pub fn load() -> Self {
        let path = Self::path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<UiConfig>(&raw) {
                return cfg;
            }
        }
        let default = Self::default();
        default.save();
        default
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    /// Expands `~` and resolves Windows/Linux paths cleanly.
    pub fn resolved_models_dir(&self) -> PathBuf {
        let raw = self.models_dir.trim();
        if raw.is_empty() {
            return data_root().join("models");
        }
        if raw == "~" {
            return dirs::home_dir().unwrap_or_else(|| data_root().join("models"));
        }
        if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
            if let Some(home) = dirs::home_dir() {
                return home.join(rest);
            }
        }
        PathBuf::from(raw)
    }

    pub fn parse_color(name: &str, fallback: Color) -> Color {
        let s = name.trim().to_lowercase();
        if let Some(hex) = s.strip_prefix('#') {
            if hex.len() == 6 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    u8::from_str_radix(&hex[0..2], 16),
                    u8::from_str_radix(&hex[2..4], 16),
                    u8::from_str_radix(&hex[4..6], 16),
                ) {
                    return Color::Rgb(r, g, b);
                }
            }
        }
        match s.as_str() {
            "black" => Color::Black,
            "red" => Color::Red,
            "green" => Color::Green,
            "yellow" => Color::Yellow,
            "blue" => Color::Blue,
            "magenta" => Color::Magenta,
            "cyan" => Color::Cyan,
            "gray" | "grey" => Color::Gray,
            "darkgray" | "darkgrey" => Color::DarkGray,
            "white" => Color::White,
            _ => fallback,
        }
    }
}
