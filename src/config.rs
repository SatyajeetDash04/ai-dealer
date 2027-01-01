use crate::sessions::data_root;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct DeviceConfig {
    pub name: String,
    pub ollama_url: String,
    #[serde(default)]
    pub ssh_target: String, // e.g. "win-user@192.168.1.50" (leave empty for local)
    #[serde(default = "default_local_port")]
    pub local_port: u16, // e.g. 11435 on Linux
    #[serde(default = "default_remote_port")]
    pub remote_port: u16, // e.g. 11434 on Windows
}

fn default_local_port() -> u16 {
    11435
}

fn default_remote_port() -> u16 {
    11434
}

#[derive(Serialize, Deserialize, Clone)]
pub struct UiConfig {
    #[serde(default = "default_models_dir")]
    pub models_dir: String,
    #[serde(default = "default_left_col_pct")]
    pub left_col_pct: u16,
    #[serde(default = "default_center_col_pct")]
    pub center_col_pct: u16,
    #[serde(default = "default_right_col_pct")]
    pub right_col_pct: u16,
    #[serde(default = "default_sessions_pct")]
    pub sessions_pct: u16,
    #[serde(default = "default_dir_pct")]
    pub dir_pct: u16,
    #[serde(default = "default_terminal_min_height")]
    pub terminal_min_height: u16,
    #[serde(default = "default_system_height")]
    pub system_height: u16,
    #[serde(default = "default_models_pct")]
    pub models_pct: u16,
    #[serde(default = "default_status_min_height")]
    pub status_min_height: u16,
    #[serde(default = "default_focus_color")]
    pub focus_color: String,
    #[serde(default = "default_border_color")]
    pub border_color: String,
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    #[serde(default = "default_status_bar_bg")]
    pub status_bar_bg: String,
    #[serde(default = "default_status_bar_fg")]
    pub status_bar_fg: String,
    #[serde(default = "default_ollama_url")]
    pub ollama_url: String,
    #[serde(default = "default_gpu_layers")]
    pub default_gpu_layers: i32,
    #[serde(default = "default_ram_limit_gb")]
    pub default_ram_limit_gb: u32,
    #[serde(default = "default_num_ctx")]
    pub default_num_ctx: u32,
    #[serde(default = "default_num_predict")]
    pub default_num_predict: i32,
    #[serde(default = "default_max_sessions")]
    pub max_sessions: usize,
    #[serde(default = "default_help_tab_position")]
    pub help_tab_position: String,
    #[serde(default = "default_dir_tabs")]
    pub dir_tabs: Vec<String>,
    #[serde(default = "default_devices")]
    pub devices: Vec<DeviceConfig>,
}

fn default_models_dir() -> String {
    data_root().join("models").display().to_string()
}
fn default_left_col_pct() -> u16 {
    24
}
fn default_center_col_pct() -> u16 {
    48
}
fn default_right_col_pct() -> u16 {
    28
}
fn default_sessions_pct() -> u16 {
    28
}
fn default_dir_pct() -> u16 {
    32
}
fn default_terminal_min_height() -> u16 {
    8
}
fn default_system_height() -> u16 {
    9
}
fn default_models_pct() -> u16 {
    45
}
fn default_status_min_height() -> u16 {
    7
}
fn default_focus_color() -> String {
    "cyan".into()
}
fn default_border_color() -> String {
    "darkgray".into()
}
fn default_accent_color() -> String {
    "green".into()
}
fn default_status_bar_bg() -> String {
    "cyan".into()
}
fn default_status_bar_fg() -> String {
    "black".into()
}
fn default_ollama_url() -> String {
    "http://127.0.0.1:11434".into()
}
fn default_gpu_layers() -> i32 {
    18
}
fn default_ram_limit_gb() -> u32 {
    8
}
fn default_num_ctx() -> u32 {
    2048
}
fn default_num_predict() -> i32 {
    512
}
fn default_max_sessions() -> usize {
    20
}
fn default_help_tab_position() -> String {
    "dir".to_string()
}
fn default_dir_tabs() -> Vec<String> {
    vec!["Dir".to_string(), "Help".to_string()]
}
fn default_devices() -> Vec<DeviceConfig> {
    let local_host = sysinfo::System::host_name().unwrap_or_else(|| "localhost".into());
    vec![
        DeviceConfig {
            name: local_host,
            ollama_url: default_ollama_url(),
            ssh_target: String::new(),
            local_port: 11434,
            remote_port: 11434,
        },
        DeviceConfig {
            name: "Windows-GPU".into(),
            ollama_url: "http://127.0.0.1:11435".into(),
            ssh_target: String::new(), // set to "user@windows-ip" in ui_config.json
            local_port: 11435,
            remote_port: 11434,
        },
    ]
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            models_dir: default_models_dir(),
            left_col_pct: default_left_col_pct(),
            center_col_pct: default_center_col_pct(),
            right_col_pct: default_right_col_pct(),
            sessions_pct: default_sessions_pct(),
            dir_pct: default_dir_pct(),
            terminal_min_height: default_terminal_min_height(),
            system_height: default_system_height(),
            models_pct: default_models_pct(),
            status_min_height: default_status_min_height(),
            focus_color: default_focus_color(),
            border_color: default_border_color(),
            accent_color: default_accent_color(),
            status_bar_bg: default_status_bar_bg(),
            status_bar_fg: default_status_bar_fg(),
            ollama_url: default_ollama_url(),
            default_gpu_layers: default_gpu_layers(),
            default_ram_limit_gb: default_ram_limit_gb(),
            default_num_ctx: default_num_ctx(),
            default_num_predict: default_num_predict(),
            max_sessions: default_max_sessions(),
            help_tab_position: default_help_tab_position(),
            dir_tabs: default_dir_tabs(),
            devices: default_devices(),
        }
    }
}

impl UiConfig {
    pub fn config_path() -> PathBuf {
        data_root().join("ui_config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<UiConfig>(&raw) {
                return cfg;
            }
        }
        let cfg = UiConfig::default();
        cfg.save();
        cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn resolved_models_dir(&self) -> PathBuf {
        let trimmed = self.models_dir.trim();
        if trimmed == "~" {
            return dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        }
        if let Some(rest) = trimmed
            .strip_prefix("~/")
            .or_else(|| trimmed.strip_prefix("~\\"))
        {
            if let Some(home) = dirs::home_dir() {
                return home.join(rest);
            }
        }
        PathBuf::from(trimmed)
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
