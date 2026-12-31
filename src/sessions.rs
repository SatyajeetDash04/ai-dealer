use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub fn default_model() -> String {
    "qwen2.5-coder:3b".into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String, // "user" | "assistant" | "system"
    pub content: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub active: bool, // true = active, false = passive (rendered in gray)
    #[serde(default = "default_model")]
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip)]
    pub is_thinking: bool,
    #[serde(skip)]
    pub last_status: String,
}

pub fn data_root() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    let root = base.join("ai-dealer");
    let _ = fs::create_dir_all(root.join("sessions"));
    let _ = fs::create_dir_all(root.join("models"));
    let _ = fs::create_dir_all(root.join("workspace"));
    root
}

pub fn load_sessions() -> Vec<Session> {
    let dir = data_root().join("sessions");
    let mut sessions = Vec::new();

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(raw) = fs::read_to_string(entry.path()) {
                    if let Ok(mut s) = serde_json::from_str::<Session>(&raw) {
                        s.is_thinking = false;
                        s.last_status = "Ready".into();
                        sessions.push(s);
                    }
                }
            }
        }
    }

    if sessions.is_empty() {
        sessions.push(Session {
            id: "active-1".into(),
            title: "Current Agent Session".into(),
            active: true,
            model: default_model(),
            messages: vec![ChatMessage {
                role: "system".into(),
                content: format!("Isolated workspace ready at {}", data_root().display()),
            }],
            is_thinking: false,
            last_status: "Ready".into(),
        });
        sessions.push(Session {
            id: "old-1".into(),
            title: "Refactor notes (archived)".into(),
            active: false,
            model: default_model(),
            messages: vec![ChatMessage {
                role: "assistant".into(),
                content: "Previous session archived in read-only gray state.".into(),
            }],
            is_thinking: false,
            last_status: "Archived".into(),
        });
    }

    // Active sessions first, passive sessions below
    sessions.sort_by(|a, b| b.active.cmp(&a.active).then(a.title.cmp(&b.title)));
    sessions
}

pub fn save_session(session: &Session) {
    let path = data_root()
        .join("sessions")
        .join(format!("{}.json", session.id));
    if let Ok(json) = serde_json::to_string_pretty(session) {
        let _ = fs::write(path, json);
    }
}
