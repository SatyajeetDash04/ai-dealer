use crate::config::UiConfig;
use crate::editor::SimpleEditor;
use crate::models::{scan_models, LocalModel};
use crate::sessions::{
    data_root, default_model, load_sessions, save_session, ChatMessage, Session,
};
use crate::sysmon::SysStats;
use crate::tricks::{load_tricks, user_defined_dir, Trick};
use ratatui::layout::Rect;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq)]
pub enum FocusPane {
    Sessions,
    Dir,
    Center,
    System,
    Models,
    Terminal,
}

#[derive(Clone, Copy, PartialEq)]
pub enum CenterTab {
    LlmTerminal,
    Editor,
}

#[derive(Clone, Copy, PartialEq)]
pub enum DirTab {
    Files,
    Help,
}

pub struct LlmResponse {
    pub session_id: String,
    pub reply: String,
    pub online: bool,
    pub status: String,
}

pub struct MiniTerminal {
    pub title: String,
    pub cwd: PathBuf,
    pub output: Vec<String>,
    pub input: String,
    pub scroll: u16,
}

impl MiniTerminal {
    pub fn new(index: usize, cwd: PathBuf) -> Self {
        Self {
            title: format!("Term {index}"),
            cwd,
            output: vec!["Shell ready. Type a command and press Enter.".into()],
            input: String::new(),
            scroll: 0,
        }
    }

    pub fn run_input(&mut self) {
        let cmd = self.input.trim().to_string();
        self.input.clear();
        if cmd.is_empty() {
            return;
        }
        if cmd == "clear" || cmd == "cls" {
            self.output.clear();
            self.scroll = 0;
            return;
        }

        self.output.push(format!("$ {cmd}"));

        if let Some(rest) = cmd.strip_prefix("cd ") {
            let target = rest.trim();
            let new_path = if target == "~" {
                dirs::home_dir().unwrap_or_else(|| self.cwd.clone())
            } else {
                self.cwd.join(target)
            };
            if new_path.is_dir() {
                self.cwd = new_path.canonicalize().unwrap_or(new_path);
                self.output.push(self.cwd.display().to_string());
            } else {
                self.output.push(format!("cd: no such directory: {target}"));
            }
            return;
        }

        #[cfg(target_os = "windows")]
        let output = Command::new("cmd")
            .args(["/C", &cmd])
            .current_dir(&self.cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        #[cfg(not(target_os = "windows"))]
        let output = Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .current_dir(&self.cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                for line in stdout.lines() {
                    let clean: String = line.chars().filter(|c| !c.is_control()).collect();
                    self.output.push(clean);
                }
                for line in stderr.lines() {
                    let clean: String = line.chars().filter(|c| !c.is_control()).collect();
                    self.output.push(format!("! {clean}"));
                }
            }
            Err(e) => self.output.push(format!("error: {e}")),
        }
        self.scroll = 0;
    }
}

#[derive(Default, Clone, Copy)]
pub struct UiRects {
    pub sessions: Rect,
    pub dir: Rect,
    pub dir_tab_1: Rect,
    pub dir_tab_2: Rect,
    pub center_tabs: Rect,
    pub center_tab_1: Rect,
    pub center_tab_2: Rect,
    pub center_body: Rect,
    pub chat_input: Rect,
    pub system: Rect,
    pub models: Rect,
    pub status: Rect,
    pub terminal: Rect,
    pub term_new_btn: Rect,
    pub term_next_btn: Rect,
    pub term_close_btn: Rect,
    pub left_toggle_btn: Rect,
    pub right_toggle_btn: Rect,
}

pub struct App {
    pub config: UiConfig,
    pub focus: FocusPane,
    pub center_tab: CenterTab,
    pub dir_tab: DirTab,
    pub help_scroll: u16,
    pub host_name: String,
    pub left_collapsed: bool,
    pub right_collapsed: bool,
    pub sessions: Vec<Session>,
    pub selected_session: usize,
    pub sessions_scroll: usize,
    pub show_history: bool,
    pub renaming_session: bool,
    pub rename_buffer: String,
    pub editing_models_dir: bool,
    pub models_dir_buffer: String,
    pub chat_scroll: u16,
    pub auto_scroll: bool,
    pub chat_input: String,
    pub chat_cursor: usize,
    pub chat_input_scroll: usize,
    pub collapsed_messages: HashSet<(String, usize)>,
    pub chat_header_rows: Vec<(u16, usize)>,
    pub models: Vec<LocalModel>,
    pub models_scroll: usize,
    pub tricks: Vec<Trick>,
    pub ollama_online: bool,
    pub spinner_tick: usize,
    pub llm_rxs: HashMap<String, Receiver<LlmResponse>>,
    pub current_dir: PathBuf,
    pub dir_entries: Vec<(String, bool)>,
    pub selected_dir_idx: usize,
    pub dir_scroll: usize,
    pub ram_limit_gb: u32,
    pub gpu_layers: i32,
    pub stats: SysStats,
    pub system_scroll: u16,
    pub status_scroll: u16,
    pub editor: SimpleEditor,
    pub terminals: Vec<MiniTerminal>,
    pub active_terminal: usize,
    pub rects: UiRects,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let config = UiConfig::load();
        let start_dir = data_root();
        let first_term = MiniTerminal::new(1, start_dir.clone());
        let models = scan_models(&config.ollama_url, &config.resolved_models_dir());
        let tricks = load_tricks();
        let gpu_layers = config.default_gpu_layers;
        let ram_limit_gb = config.default_ram_limit_gb;

        let mut app = Self {
            config,
            focus: FocusPane::Center,
            center_tab: CenterTab::LlmTerminal,
            dir_tab: DirTab::Files,
            help_scroll: 0,
            host_name: sysinfo::System::host_name().unwrap_or_else(|| "localhost".into()),
            left_collapsed: false,
            right_collapsed: false,
            sessions: load_sessions(),
            selected_session: 0,
            sessions_scroll: 0,
            show_history: true,
            renaming_session: false,
            rename_buffer: String::new(),
            editing_models_dir: false,
            models_dir_buffer: String::new(),
            chat_scroll: 0,
            auto_scroll: true,
            chat_input: String::new(),
            chat_cursor: 0,
            chat_input_scroll: 0,
            collapsed_messages: HashSet::new(),
            chat_header_rows: Vec::new(),
            models,
            models_scroll: 0,
            tricks,
            ollama_online: false,
            spinner_tick: 0,
            llm_rxs: HashMap::new(),
            current_dir: start_dir,
            dir_entries: Vec::new(),
            selected_dir_idx: 0,
            dir_scroll: 0,
            ram_limit_gb,
            gpu_layers,
            stats: SysStats::default(),
            system_scroll: 0,
            status_scroll: 0,
            editor: SimpleEditor::default(),
            terminals: vec![first_term],
            active_terminal: 0,
            rects: UiRects::default(),
            should_quit: false,
        };
        app.refresh_dir();
        app.check_ollama_status();
        app
    }

    pub fn toggle_help_tab(&mut self) {
        self.left_collapsed = false;
        self.dir_tab = match self.dir_tab {
            DirTab::Files => DirTab::Help,
            DirTab::Help => DirTab::Files,
        };
        self.focus = FocusPane::Dir;
    }

    pub fn load_or_create_help_md(&self) -> String {
        let path = data_root().join("help.md");
        if let Ok(existing) = fs::read_to_string(&path) {
            if !existing.trim().is_empty() {
                return existing;
            }
        }

        let content = r#"# ai-dealer Help & Reference

## Keyboard Shortcuts
- **Tab** — Cycle focus across panes
- **F1 / Ctrl+K** — Toggle **Help** tab in the Directory pane
- **Ctrl+B** — Collapse / expand **Left** panel
- **Ctrl+G** — Collapse / expand **Right** panel
- **Ctrl+E** — Collapse / expand all chat messages
- **Ctrl+N** — New isolated session
- **Ctrl+R / F2** — Rename current session
- **Ctrl+D** — Close & delete current session
- **Ctrl+L** — Clear current session chat
- **Ctrl+H** — Toggle archived session history
- **Ctrl+T** — New mini terminal tab
- **Ctrl+]** — Switch to next mini terminal
- **Ctrl+W** — Close active mini terminal
- **Ctrl+P** — Edit `models_dir` path inline
- **Ctrl+U** — Reload `ui_config.json` & Tricks
- **Ctrl+Q** — Quit `ai-dealer`

## Slash Commands (LLM Terminal)
- `/help` — Show this documentation (stored in `help.md`)
- `/new [title]` — Create a new isolated session
- `/rename <title>` — Rename the current session
- `/close` — Close & delete the current session
- `/clear` — Clear chat history in the current session
- `/model <name>` — Switch the active model for this session
- `/models-dir <path>` — Set & save custom `*.gguf` models folder
- `/tricks` — List all House (`predefined`) and Custom (`user-defined`) Tricks
- `/trick <name> [task]` — Run a Trick workflow as a system prompt
- `/new-trick <name>` — Create a custom Trick `.md` template

## Mouse Controls
- Click **`◀` / `▶`** on the full-height divider rails to collapse/expand sidebars.
- Click **`[▼]` / `[▶]`** message headers to fold/unfold individual replies.
- Click **`Dir`** / **`Help`** tabs in the Directory pane to switch views.
- Hover over any pane and scroll the **mouse wheel** to scroll that pane independently.
"#;

        let _ = fs::write(&path, content);
        content.to_string()
    }

    pub fn session_name_exists(&self, name: &str, exclude_idx: Option<usize>) -> bool {
        let target = name.trim().to_lowercase();
        self.sessions
            .iter()
            .enumerate()
            .any(|(i, s)| Some(i) != exclude_idx && s.title.trim().to_lowercase() == target)
    }

    pub fn next_unique_session_title(&self) -> String {
        let mut n = 1usize;
        loop {
            let candidate = format!("Session {n}");
            if !self.session_name_exists(&candidate, None) {
                return candidate;
            }
            n += 1;
        }
    }

    pub fn toggle_left_panel(&mut self) {
        self.left_collapsed = !self.left_collapsed;
    }

    pub fn toggle_right_panel(&mut self) {
        self.right_collapsed = !self.right_collapsed;
    }

    pub fn scroll_pane_at(&mut self, col: u16, row: u16, delta: i32) {
        let in_rect =
            |r: Rect| col >= r.x && col < r.x + r.width && row >= r.y && row < r.y + r.height;

        if !self.left_collapsed && in_rect(self.rects.sessions) {
            let max_idx = self.visible_session_indices().len().saturating_sub(1);
            if delta < 0 {
                self.sessions_scroll = self
                    .sessions_scroll
                    .saturating_sub(delta.unsigned_abs() as usize);
            } else {
                self.sessions_scroll = (self.sessions_scroll + delta as usize).min(max_idx);
            }
        } else if !self.left_collapsed && in_rect(self.rects.dir) {
            if self.dir_tab == DirTab::Help {
                if delta < 0 {
                    self.help_scroll = self.help_scroll.saturating_sub(delta.unsigned_abs() as u16);
                } else {
                    self.help_scroll = self.help_scroll.saturating_add(delta as u16);
                }
            } else {
                let max_idx = self.dir_entries.len().saturating_sub(1);
                if delta < 0 {
                    self.dir_scroll = self
                        .dir_scroll
                        .saturating_sub(delta.unsigned_abs() as usize);
                } else {
                    self.dir_scroll = (self.dir_scroll + delta as usize).min(max_idx);
                }
            }
        } else if !self.left_collapsed && in_rect(self.rects.terminal) {
            if let Some(term) = self.terminals.get_mut(self.active_terminal) {
                if delta < 0 {
                    term.scroll = term.scroll.saturating_add(delta.unsigned_abs() as u16);
                } else {
                    term.scroll = term.scroll.saturating_sub(delta as u16);
                }
            }
        } else if !self.right_collapsed && in_rect(self.rects.system) {
            if delta < 0 {
                self.system_scroll = self
                    .system_scroll
                    .saturating_sub(delta.unsigned_abs() as u16);
            } else {
                self.system_scroll = self.system_scroll.saturating_add(delta as u16);
            }
        } else if !self.right_collapsed && in_rect(self.rects.models) {
            let max_idx = self.models.len();
            if delta < 0 {
                self.models_scroll = self
                    .models_scroll
                    .saturating_sub(delta.unsigned_abs() as usize);
            } else {
                self.models_scroll = (self.models_scroll + delta as usize).min(max_idx);
            }
        } else if !self.right_collapsed && in_rect(self.rects.status) {
            if delta < 0 {
                self.status_scroll = self
                    .status_scroll
                    .saturating_sub(delta.unsigned_abs() as u16);
            } else {
                self.status_scroll = self.status_scroll.saturating_add(delta as u16);
            }
        } else if delta < 0 {
            self.scroll_up(delta.unsigned_abs() as u16);
        } else {
            self.scroll_down(delta as u16);
        }
    }

    pub fn is_message_collapsed(&self, msg_idx: usize) -> bool {
        self.current_session()
            .map(|s| self.collapsed_messages.contains(&(s.id.clone(), msg_idx)))
            .unwrap_or(false)
    }

    pub fn toggle_message_collapse(&mut self, msg_idx: usize) {
        let Some(sid) = self.current_session().map(|s| s.id.clone()) else {
            return;
        };
        let key = (sid, msg_idx);
        if !self.collapsed_messages.remove(&key) {
            self.collapsed_messages.insert(key);
        }
        self.auto_scroll = false;
    }

    pub fn toggle_all_messages_collapse(&mut self) {
        let Some(session) = self.current_session() else {
            return;
        };
        let sid = session.id.clone();
        let count = session.messages.len();
        let all_collapsed = (0..count).all(|i| self.collapsed_messages.contains(&(sid.clone(), i)));

        if all_collapsed {
            self.collapsed_messages.retain(|(s, _)| s != &sid);
        } else {
            for i in 0..count {
                self.collapsed_messages.insert((sid.clone(), i));
            }
        }
        self.auto_scroll = false;
    }

    pub fn chat_input_insert(&mut self, c: char) {
        let byte_idx = self
            .chat_input
            .char_indices()
            .nth(self.chat_cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.chat_input.len());
        self.chat_input.insert(byte_idx, c);
        self.chat_cursor += 1;
    }

    pub fn chat_input_backspace(&mut self) {
        if self.chat_cursor > 0 {
            self.chat_cursor -= 1;
            if let Some((byte_idx, _)) = self.chat_input.char_indices().nth(self.chat_cursor) {
                self.chat_input.remove(byte_idx);
            }
        }
    }

    pub fn chat_input_delete(&mut self) {
        if let Some((byte_idx, _)) = self.chat_input.char_indices().nth(self.chat_cursor) {
            self.chat_input.remove(byte_idx);
        }
    }

    pub fn chat_cursor_left(&mut self) {
        self.chat_cursor = self.chat_cursor.saturating_sub(1);
    }

    pub fn chat_cursor_right(&mut self) {
        let len = self.chat_input.chars().count();
        if self.chat_cursor < len {
            self.chat_cursor += 1;
        }
    }

    pub fn chat_cursor_home(&mut self) {
        self.chat_cursor = 0;
    }

    pub fn chat_cursor_end(&mut self) {
        self.chat_cursor = self.chat_input.chars().count();
    }

    pub fn reload_config(&mut self) {
        self.config = UiConfig::load();
        self.gpu_layers = self.config.default_gpu_layers;
        self.ram_limit_gb = self.config.default_ram_limit_gb;
        self.models = scan_models(&self.config.ollama_url, &self.config.resolved_models_dir());
        self.tricks = load_tricks();
        self.check_ollama_status();
        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            session.last_status = "Reloaded ui_config.json & tricks".into();
        }
    }

    pub fn current_session(&self) -> Option<&Session> {
        self.sessions.get(self.selected_session)
    }

    pub fn active_model(&self) -> &str {
        if self.models.is_empty() {
            return "None";
        }
        self.current_session()
            .map(|s| s.model.as_str())
            .filter(|m| self.models.iter().any(|local| local.name == *m))
            .unwrap_or("None")
    }

    pub fn current_is_thinking(&self) -> bool {
        self.current_session()
            .map(|s| s.is_thinking)
            .unwrap_or(false)
    }

    pub fn current_status(&self) -> &str {
        self.current_session()
            .map(|s| s.last_status.as_str())
            .unwrap_or("Ready")
    }

    pub fn start_rename(&mut self) {
        if let Some(session) = self.current_session() {
            self.rename_buffer = session.title.clone();
            self.renaming_session = true;
            self.editing_models_dir = false;
            self.focus = FocusPane::Center;
            self.center_tab = CenterTab::LlmTerminal;
        }
    }

    pub fn finish_rename(&mut self) {
        let new_title = self.rename_buffer.trim().to_string();
        self.renaming_session = false;
        self.rename_buffer.clear();
        if new_title.is_empty() {
            return;
        }
        if self.session_name_exists(&new_title, Some(self.selected_session)) {
            if let Some(session) = self.sessions.get_mut(self.selected_session) {
                session.last_status = format!("Cannot rename: '{new_title}' already exists.");
            }
            return;
        }
        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            session.title = new_title.clone();
            session.last_status = format!("Renamed to '{new_title}'");
            save_session(session);
        }
    }

    pub fn cancel_rename(&mut self) {
        self.renaming_session = false;
        self.rename_buffer.clear();
    }

    pub fn start_edit_models_dir(&mut self) {
        self.models_dir_buffer = self.config.models_dir.clone();
        self.editing_models_dir = true;
        self.renaming_session = false;
        self.focus = FocusPane::Center;
        self.center_tab = CenterTab::LlmTerminal;
    }

    pub fn finish_edit_models_dir(&mut self) {
        let raw = self.models_dir_buffer.trim().to_string();
        self.editing_models_dir = false;
        self.models_dir_buffer.clear();
        if !raw.is_empty() {
            self.set_models_dir(&raw);
        }
    }

    pub fn cancel_edit_models_dir(&mut self) {
        self.editing_models_dir = false;
        self.models_dir_buffer.clear();
    }

    pub fn set_models_dir(&mut self, new_path: &str) {
        let trimmed = new_path.trim().trim_matches('"').trim_matches('\'');
        if trimmed.is_empty() {
            return;
        }

        self.config.models_dir = trimmed.to_string();
        self.config.save();

        let resolved = self.config.resolved_models_dir();
        self.models = scan_models(&self.config.ollama_url, &resolved);
        self.models_scroll = 0;

        let msg = if resolved.is_dir() {
            format!(
                "Saved models_dir to ui_config.json: {} ({} model(s) loaded)",
                resolved.display(),
                self.models.len()
            )
        } else {
            format!(
                "Saved models_dir: {} (warning: directory not found yet)",
                resolved.display()
            )
        };

        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            session.last_status = "Updated models_dir".into();
            session.messages.push(ChatMessage {
                role: "system".into(),
                content: msg,
            });
            save_session(session);
            self.auto_scroll = true;
        }
    }

    pub fn close_session(&mut self) {
        if self.sessions.len() <= 1 {
            if let Some(session) = self.sessions.get_mut(0) {
                session.last_status = "Cannot close the last session".into();
            }
            return;
        }

        let removed = self.sessions.remove(self.selected_session);
        self.llm_rxs.remove(&removed.id);
        self.collapsed_messages.retain(|(s, _)| s != &removed.id);

        let path = data_root()
            .join("sessions")
            .join(format!("{}.json", removed.id));
        let _ = fs::remove_file(path);

        if self.selected_session >= self.sessions.len() {
            self.selected_session = self.sessions.len() - 1;
        }
        self.chat_scroll = 0;
        self.auto_scroll = true;
    }

    pub fn set_session_model(&mut self, model_name: &str) {
        let name = model_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            session.model = name.clone();
            session.last_status = format!("Model set to {name}");
            session.messages.push(ChatMessage {
                role: "system".into(),
                content: format!("Switched this session's model to '{name}'"),
            });
            save_session(session);
            self.auto_scroll = true;
        }
    }

    pub fn check_ollama_status(&mut self) {
        let tags_url = format!("{}/api/tags", self.config.ollama_url.trim_end_matches('/'));
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_millis(600))
            .build();
        self.ollama_online = match client {
            Ok(c) => c
                .get(&tags_url)
                .send()
                .map(|r| r.status().is_success())
                .unwrap_or(false),
            Err(_) => false,
        };
    }

    pub fn poll_llm(&mut self) {
        if !self.llm_rxs.is_empty() {
            self.spinner_tick = self.spinner_tick.wrapping_add(1);
        }

        let mut finished: Vec<LlmResponse> = Vec::new();
        self.llm_rxs.retain(|_sid, rx| match rx.try_recv() {
            Ok(resp) => {
                finished.push(resp);
                false
            }
            Err(mpsc::TryRecvError::Empty) => true,
            Err(mpsc::TryRecvError::Disconnected) => false,
        });

        for resp in finished {
            self.ollama_online = resp.online;
            let is_current = self
                .current_session()
                .map(|s| s.id == resp.session_id)
                .unwrap_or(false);

            if let Some(session) = self.sessions.iter_mut().find(|s| s.id == resp.session_id) {
                session.is_thinking = false;
                session.last_status = resp.status;
                session.messages.push(ChatMessage {
                    role: "assistant".into(),
                    content: resp.reply,
                });
                save_session(session);
            }
            if is_current {
                self.auto_scroll = true;
            }
        }
    }

    pub fn spinner_char(&self) -> char {
        const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
        FRAMES[self.spinner_tick % FRAMES.len()]
    }

    pub fn new_terminal(&mut self) {
        let idx = self.terminals.len() + 1;
        self.terminals
            .push(MiniTerminal::new(idx, self.current_dir.clone()));
        self.active_terminal = self.terminals.len() - 1;
        self.focus = FocusPane::Terminal;
    }

    pub fn next_terminal(&mut self) {
        if !self.terminals.is_empty() {
            self.active_terminal = (self.active_terminal + 1) % self.terminals.len();
            self.focus = FocusPane::Terminal;
        }
    }

    pub fn close_terminal(&mut self) {
        if self.terminals.len() <= 1 {
            if let Some(term) = self.terminals.get_mut(0) {
                term.output.push("Cannot close the last terminal.".into());
            }
            return;
        }

        self.terminals.remove(self.active_terminal);
        if self.active_terminal >= self.terminals.len() {
            self.active_terminal = self.terminals.len() - 1;
        }
    }

    pub fn refresh_dir(&mut self) {
        let mut entries = Vec::new();
        if self.current_dir.parent().is_some() {
            entries.push(("..".to_string(), true));
        }
        if let Ok(read) = fs::read_dir(&self.current_dir) {
            let mut items: Vec<(String, bool)> = read
                .flatten()
                .map(|e| {
                    let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
                    let name = e.file_name().to_string_lossy().to_string();
                    (name, is_dir)
                })
                .collect();
            items.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            entries.extend(items);
        }
        self.dir_entries = entries;
        self.selected_dir_idx = 0;
        self.dir_scroll = 0;
    }

    pub fn activate_dir_entry(&mut self, idx: usize) {
        if let Some((name, is_dir)) = self.dir_entries.get(idx).cloned() {
            if is_dir {
                if name == ".." {
                    if let Some(parent) = self.current_dir.parent() {
                        self.current_dir = parent.to_path_buf();
                        self.refresh_dir();
                    }
                } else {
                    self.current_dir.push(name);
                    self.refresh_dir();
                }
            } else {
                let path = self.current_dir.join(&name);
                if let Ok(content) = fs::read_to_string(&path) {
                    self.editor.filename = name;
                    self.editor.lines = content.lines().map(|s| s.to_string()).collect();
                    if self.editor.lines.is_empty() {
                        self.editor.lines.push(String::new());
                    }
                    self.editor.cursor_y = 0;
                    self.editor.cursor_x = 0;
                    self.center_tab = CenterTab::Editor;
                    self.focus = FocusPane::Center;
                }
            }
        }
    }

    pub fn visible_session_indices(&self) -> Vec<usize> {
        self.sessions
            .iter()
            .enumerate()
            .filter(|(_, s)| self.show_history || s.active)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn toggle_history(&mut self) {
        self.show_history = !self.show_history;
        let visible = self.visible_session_indices();
        if !visible.contains(&self.selected_session) {
            if let Some(&first) = visible.first() {
                self.selected_session = first;
                self.auto_scroll = true;
            }
        }
        self.sessions_scroll = 0;
    }

    pub fn new_session(&mut self, custom_title: Option<&str>) {
        if self.sessions.len() >= self.config.max_sessions {
            if let Some(session) = self.sessions.get_mut(self.selected_session) {
                session.last_status = format!(
                    "Max sessions reached ({}). Delete one or raise max_sessions in ui_config.json.",
                    self.config.max_sessions
                );
            }
            return;
        }

        let title = match custom_title.map(|t| t.trim()).filter(|t| !t.is_empty()) {
            Some(t) => {
                if self.session_name_exists(t, None) {
                    if let Some(session) = self.sessions.get_mut(self.selected_session) {
                        session.last_status = format!("Session '{t}' already exists.");
                    }
                    return;
                }
                t.to_string()
            }
            None => self.next_unique_session_title(),
        };

        let mut ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);

        let mut id = format!("active-{ts}");
        while self.sessions.iter().any(|s| s.id == id) {
            ts += 1;
            id = format!("active-{ts}");
        }

        let session = Session {
            id,
            title,
            active: true,
            model: default_model(),
            messages: vec![ChatMessage {
                role: "system".into(),
                content: "New isolated session started.".into(),
            }],
            is_thinking: false,
            last_status: "Ready".into(),
        };
        save_session(&session);
        self.sessions.insert(0, session);
        self.selected_session = 0;
        self.sessions_scroll = 0;
        self.chat_scroll = 0;
        self.auto_scroll = true;
        self.center_tab = CenterTab::LlmTerminal;
        self.focus = FocusPane::Center;
    }

    pub fn clear_chat(&mut self) {
        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            let sid = session.id.clone();
            self.collapsed_messages.retain(|(s, _)| s != &sid);
            session.messages = vec![ChatMessage {
                role: "system".into(),
                content: "Terminal cleared.".into(),
            }];
            save_session(session);
        }
        self.chat_scroll = 0;
        self.auto_scroll = true;
    }

    pub fn scroll_up(&mut self, lines: u16) {
        self.auto_scroll = false;
        self.chat_scroll = self.chat_scroll.saturating_sub(lines);
    }

    pub fn scroll_down(&mut self, lines: u16) {
        self.auto_scroll = false;
        self.chat_scroll = self.chat_scroll.saturating_add(lines);
    }

    pub fn handle_click(&mut self, col: u16, row: u16) {
        let in_rect =
            |r: Rect| col >= r.x && col < r.x + r.width && row >= r.y && row < r.y + r.height;

        if in_rect(self.rects.left_toggle_btn) {
            self.toggle_left_panel();
            return;
        }
        if in_rect(self.rects.right_toggle_btn) {
            self.toggle_right_panel();
            return;
        }

        if !self.left_collapsed {
            if in_rect(self.rects.term_new_btn) {
                self.new_terminal();
                return;
            } else if in_rect(self.rects.term_next_btn) {
                self.next_terminal();
                return;
            } else if in_rect(self.rects.term_close_btn) {
                self.close_terminal();
                return;
            } else if in_rect(self.rects.sessions) {
                self.focus = FocusPane::Sessions;
                if row > self.rects.sessions.y {
                    let clicked_row =
                        self.sessions_scroll + (row - self.rects.sessions.y - 1) as usize;
                    let vis = self.visible_session_indices();
                    if let Some(&idx) = vis.get(clicked_row) {
                        self.selected_session = idx;
                        self.auto_scroll = true;
                    }
                }
                return;
            } else if in_rect(self.rects.dir_tab_1) {
                self.dir_tab = DirTab::Files;
                self.focus = FocusPane::Dir;
                return;
            } else if in_rect(self.rects.dir_tab_2) {
                self.dir_tab = DirTab::Help;
                self.focus = FocusPane::Dir;
                return;
            } else if in_rect(self.rects.dir) {
                self.focus = FocusPane::Dir;
                if self.dir_tab == DirTab::Files && row > self.rects.dir.y + 1 {
                    let clicked_row = self.dir_scroll + (row - self.rects.dir.y - 2) as usize;
                    if clicked_row < self.dir_entries.len() {
                        self.selected_dir_idx = clicked_row;
                        self.activate_dir_entry(clicked_row);
                    }
                }
                return;
            } else if in_rect(self.rects.terminal) {
                self.focus = FocusPane::Terminal;
                return;
            }
        }

        if !self.right_collapsed {
            if in_rect(self.rects.models) {
                self.focus = FocusPane::Models;
                if row > self.rects.models.y + 1 {
                    let clicked = (row - self.rects.models.y - 2) as usize;
                    let model_idx = self.models_scroll + clicked;
                    if let Some(m) = self.models.get(model_idx).map(|m| m.name.clone()) {
                        self.set_session_model(&m);
                    }
                }
                return;
            } else if in_rect(self.rects.system) {
                self.focus = FocusPane::System;
                return;
            } else if in_rect(self.rects.status) {
                return;
            }
        }

        if in_rect(self.rects.center_tab_1) {
            self.center_tab = CenterTab::LlmTerminal;
            self.focus = FocusPane::Center;
        } else if in_rect(self.rects.center_tab_2) {
            self.center_tab = CenterTab::Editor;
            self.focus = FocusPane::Center;
        } else if in_rect(self.rects.center_body) {
            self.focus = FocusPane::Center;
            if self.center_tab == CenterTab::LlmTerminal {
                if let Some(&(_, msg_idx)) = self.chat_header_rows.iter().find(|(y, _)| *y == row) {
                    self.toggle_message_collapse(msg_idx);
                }
            }
        } else if in_rect(self.rects.chat_input) {
            self.focus = FocusPane::Center;
        }
    }

    pub fn submit_chat(&mut self) {
        let prompt = self.chat_input.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        self.chat_input.clear();
        self.chat_cursor = 0;
        self.chat_input_scroll = 0;
        self.auto_scroll = true;

        if prompt == "/help" {
            let docs = self.load_or_create_help_md();
            if let Some(session) = self.sessions.get_mut(self.selected_session) {
                session.messages.push(ChatMessage {
                    role: "system".into(),
                    content: docs,
                });
                session.last_status = "Loaded help.md".into();
                save_session(session);
            }
            return;
        }
        if prompt == "/clear" {
            self.clear_chat();
            return;
        }
        if prompt == "/close" {
            self.close_session();
            return;
        }
        if prompt == "/tricks" {
            let list = if self.tricks.is_empty() {
                "No tricks found.".to_string()
            } else {
                self.tricks
                    .iter()
                    .map(|t| format!("[{}] {} — {}", t.source.label(), t.name, t.description))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            if let Some(session) = self.sessions.get_mut(self.selected_session) {
                session.messages.push(ChatMessage {
                    role: "system".into(),
                    content: format!("Available Tricks:\n{list}"),
                });
                save_session(session);
            }
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/new-trick ") {
            let name = rest.trim().replace(' ', "-");
            if !name.is_empty() {
                let path = user_defined_dir().join(format!("{name}.md"));
                if !path.exists() {
                    let template = format!(
                        "Short description of what '{name}' does.\n\n\
                         Follow this flow:\n\
                         1. **Context**: Understand the input.\n\
                         2. **Steps**: Break down the approach.\n\
                         3. **Output**: Format the final response clearly.\n"
                    );
                    let _ = fs::write(&path, template);
                }
                self.tricks = load_tricks();
                if let Some(session) = self.sessions.get_mut(self.selected_session) {
                    session.messages.push(ChatMessage {
                        role: "system".into(),
                        content: format!("Created custom trick: {}", path.display()),
                    });
                    save_session(session);
                }
            }
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/models-dir ") {
            self.set_models_dir(rest);
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/new") {
            let title = rest.trim();
            self.new_session(if title.is_empty() { None } else { Some(title) });
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/rename ") {
            let new_title = rest.trim().to_string();
            if !new_title.is_empty() {
                if self.session_name_exists(&new_title, Some(self.selected_session)) {
                    if let Some(session) = self.sessions.get_mut(self.selected_session) {
                        session.last_status =
                            format!("Cannot rename: '{new_title}' already exists.");
                    }
                } else if let Some(session) = self.sessions.get_mut(self.selected_session) {
                    session.title = new_title.clone();
                    session.last_status = format!("Renamed to '{new_title}'");
                    save_session(session);
                }
            }
            return;
        }
        if let Some(name) = prompt.strip_prefix("/model ") {
            self.set_session_model(name);
            return;
        }

        let (trick_prompt, active_trick_body) = if let Some(rest) = prompt.strip_prefix("/trick ") {
            let mut parts = rest.trim().splitn(2, char::is_whitespace);
            let trick_name = parts.next().unwrap_or("").trim();
            let user_task = parts.next().unwrap_or("").trim();
            if let Some(trick) = self.tricks.iter().find(|t| t.name == trick_name) {
                (
                    if user_task.is_empty() {
                        format!("Apply the '{}' trick workflow.", trick.name)
                    } else {
                        user_task.to_string()
                    },
                    Some(trick.body.clone()),
                )
            } else {
                if let Some(session) = self.sessions.get_mut(self.selected_session) {
                    session.messages.push(ChatMessage {
                        role: "system".into(),
                        content: format!(
                            "Trick '{trick_name}' not found. Run /tricks to list available tricks."
                        ),
                    });
                    save_session(session);
                }
                return;
            }
        } else {
            (prompt, None)
        };

        let (session_id, model, mut messages) =
            if let Some(session) = self.sessions.get_mut(self.selected_session) {
                if session.is_thinking {
                    session.last_status = "Already processing in this session...".into();
                    return;
                }

                session.messages.push(ChatMessage {
                    role: "user".into(),
                    content: trick_prompt,
                });
                session.is_thinking = true;
                session.last_status = "Processing prompt...".into();
                save_session(session);

                let all_msgs: Vec<serde_json::Value> = session
                    .messages
                    .iter()
                    .filter(|m| m.role == "user" || m.role == "assistant")
                    .map(|m| serde_json::json!({ "role": m.role, "content": m.content }))
                    .collect();
                let skip = all_msgs.len().saturating_sub(10);
                (
                    session.id.clone(),
                    session.model.clone(),
                    all_msgs[skip..].to_vec(),
                )
            } else {
                return;
            };

        if let Some(system_flow) = active_trick_body {
            messages.insert(
                0,
                serde_json::json!({ "role": "system", "content": system_flow }),
            );
        }

        let (tx, rx) = mpsc::channel();
        self.llm_rxs.insert(session_id.clone(), rx);

        let gpu_layers = self.gpu_layers;
        let num_ctx = self.config.default_num_ctx;
        let num_predict = self.config.default_num_predict;
        let chat_url = format!("{}/api/chat", self.config.ollama_url.trim_end_matches('/'));

        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(600))
                .build();

            let resp = match client {
                Ok(c) => {
                    let body = serde_json::json!({
                        "model": model,
                        "messages": messages,
                        "stream": false,
                        "options": {
                            "num_ctx": num_ctx,
                            "num_gpu": gpu_layers,
                            "num_predict": num_predict
                        }
                    });
                    match c.post(&chat_url).json(&body).send() {
                        Ok(res) => match res.json::<serde_json::Value>() {
                            Ok(val) => {
                                let reply = val["message"]["content"]
                                    .as_str()
                                    .map(|s| s.to_string())
                                    .unwrap_or_else(|| format!("[Unexpected response]: {val}"));
                                LlmResponse {
                                    session_id,
                                    reply,
                                    online: true,
                                    status: "OK (replied)".into(),
                                }
                            }
                            Err(e) => LlmResponse {
                                session_id,
                                reply: format!("[JSON error]: {e}"),
                                online: true,
                                status: "JSON parse error".into(),
                            },
                        },
                        Err(e) => {
                            let is_timeout = e.is_timeout();
                            LlmResponse {
                                session_id,
                                reply: if is_timeout {
                                    "[Timed out waiting for response — try a shorter prompt or smaller model]".into()
                                } else {
                                    format!(
                                        "[Ollama unreachable — is `ollama serve` running?]: {e}"
                                    )
                                },
                                online: is_timeout,
                                status: if is_timeout {
                                    "Timed out".into()
                                } else {
                                    "Ollama unreachable".into()
                                },
                            }
                        }
                    }
                }
                Err(e) => LlmResponse {
                    session_id,
                    reply: format!("[HTTP client error]: {e}"),
                    online: false,
                    status: "Client error".into(),
                },
            };

            let _ = tx.send(resp);
        });
    }
}
