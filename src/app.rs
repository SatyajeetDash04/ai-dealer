use crate::config::{DeviceConfig, UiConfig};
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
    EditorChat,
}

#[derive(Clone, Copy, PartialEq)]
pub enum CenterTab {
    LlmTerminal,
    Editor,
}

pub struct FilePicker {
    pub open: bool,
    pub cwd: PathBuf,
    pub entries: Vec<(String, bool)>,
    pub selected: usize,
    pub scroll: usize,
}

impl Default for FilePicker {
    fn default() -> Self {
        Self {
            open: false,
            cwd: data_root(),
            entries: Vec::new(),
            selected: 0,
            scroll: 0,
        }
    }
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
    pub center_tabs: Rect,
    pub center_tab_1: Rect,
    pub center_tab_2: Rect,
    pub center_body: Rect,
    pub chat_input: Rect,
    pub open_picker_btn: Rect,
    pub launch_ext_editor_btn: Rect,
    pub system: Rect,
    pub system_host_row: Rect,
    pub models: Rect,
    pub status: Rect,
    pub editor_chat: Rect,
    pub editor_chat_input: Rect,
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
    pub active_device: usize,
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
    pub opened_folder: Option<PathBuf>,
    pub opened_file: Option<PathBuf>,
    pub picker: FilePicker,
    pub pending_external_editor: bool,
    pub editor_chat_messages: Vec<ChatMessage>,
    pub editor_chat_input: String,
    pub editor_chat_cursor: usize,
    pub editor_chat_input_scroll: usize,
    pub editor_chat_scroll: u16,
    pub editor_chat_auto_scroll: bool,
    pub editor_chat_thinking: bool,
    pub editor_chat_rx: Option<Receiver<String>>,
    pub editor_folder_context: bool,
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
        let initial_url = config
            .devices
            .first()
            .map(|d| d.ollama_url.as_str())
            .unwrap_or(config.ollama_url.as_str());
        let initial_host = config
            .devices
            .first()
            .map(|d| d.name.clone())
            .unwrap_or_else(|| sysinfo::System::host_name().unwrap_or_else(|| "localhost".into()));
        let models = scan_models(initial_url, &config.resolved_models_dir());
        let tricks = load_tricks();
        let gpu_layers = config.default_gpu_layers;
        let ram_limit_gb = config.default_ram_limit_gb;

        let mut app = Self {
            config,
            focus: FocusPane::Center,
            center_tab: CenterTab::LlmTerminal,
            active_device: 0,
            host_name: initial_host,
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
            opened_folder: None,
            opened_file: None,
            picker: FilePicker::default(),
            pending_external_editor: false,
            editor_chat_messages: vec![ChatMessage {
                role: "system".into(),
                content: "Editor AI ready. Open a file/folder or run /context-all.".into(),
            }],
            editor_chat_input: String::new(),
            editor_chat_cursor: 0,
            editor_chat_input_scroll: 0,
            editor_chat_scroll: 0,
            editor_chat_auto_scroll: true,
            editor_chat_thinking: false,
            editor_chat_rx: None,
            editor_folder_context: false,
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
        app.sync_device_from_session();
        app.check_ollama_status();
        app
    }

    pub fn active_ollama_url(&self) -> &str {
        self.config
            .devices
            .get(self.active_device)
            .map(|d| d.ollama_url.as_str())
            .unwrap_or(self.config.ollama_url.as_str())
    }

    fn push_system_note(&mut self, status: &str, msg: String) {
        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            session.last_status = status.into();
            session.messages.push(ChatMessage {
                role: "system".into(),
                content: msg,
            });
            save_session(session);
            self.auto_scroll = true;
        }
    }

    pub fn open_picker(&mut self) {
        self.picker.open = true;
        self.picker.cwd = self
            .opened_folder
            .clone()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| data_root()));
        self.refresh_picker();
    }

    pub fn refresh_picker(&mut self) {
        let mut entries = Vec::new();
        if self.picker.cwd.parent().is_some() {
            entries.push(("..".to_string(), true));
        }
        if let Ok(read) = fs::read_dir(&self.picker.cwd) {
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
        self.picker.entries = entries;
        self.picker.selected = 0;
        self.picker.scroll = 0;
    }

    pub fn picker_enter(&mut self) {
        let Some((name, is_dir)) = self.picker.entries.get(self.picker.selected).cloned() else {
            return;
        };
        if is_dir {
            if name == ".." {
                if let Some(p) = self.picker.cwd.parent() {
                    self.picker.cwd = p.to_path_buf();
                }
            } else {
                self.picker.cwd.push(name);
            }
            self.refresh_picker();
        } else {
            let file_path = self.picker.cwd.join(&name);
            self.open_file_in_editor(file_path);
            self.picker.open = false;
        }
    }

    pub fn picker_select_folder(&mut self) {
        let target = if let Some((name, true)) = self.picker.entries.get(self.picker.selected) {
            if name == ".." {
                self.picker.cwd.clone()
            } else {
                self.picker.cwd.join(name)
            }
        } else {
            self.picker.cwd.clone()
        };
        self.opened_folder = Some(target.clone());
        self.current_dir = target;
        self.refresh_dir();
        self.picker.open = false;
        self.center_tab = CenterTab::Editor;
        self.focus = FocusPane::Dir;
    }

    pub fn open_file_in_editor(&mut self, path: PathBuf) {
        if let Ok(content) = fs::read_to_string(&path) {
            self.opened_file = Some(path.clone());
            if let Some(parent) = path.parent() {
                let parent_buf = parent.to_path_buf();
                if self.opened_folder.as_ref() != Some(&parent_buf) {
                    self.opened_folder = Some(parent_buf.clone());
                    self.current_dir = parent_buf;
                    self.refresh_dir();
                }
            }
            self.editor.filename = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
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

    pub fn editor_chat_input_insert(&mut self, c: char) {
        let byte_idx = self
            .editor_chat_input
            .char_indices()
            .nth(self.editor_chat_cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.editor_chat_input.len());
        self.editor_chat_input.insert(byte_idx, c);
        self.editor_chat_cursor += 1;
    }

    pub fn editor_chat_input_backspace(&mut self) {
        if self.editor_chat_cursor > 0 {
            self.editor_chat_cursor -= 1;
            if let Some((byte_idx, _)) = self
                .editor_chat_input
                .char_indices()
                .nth(self.editor_chat_cursor)
            {
                self.editor_chat_input.remove(byte_idx);
            }
        }
    }

    pub fn editor_chat_input_delete(&mut self) {
        if let Some((byte_idx, _)) = self
            .editor_chat_input
            .char_indices()
            .nth(self.editor_chat_cursor)
        {
            self.editor_chat_input.remove(byte_idx);
        }
    }

    pub fn editor_chat_cursor_left(&mut self) {
        self.editor_chat_cursor = self.editor_chat_cursor.saturating_sub(1);
    }

    pub fn editor_chat_cursor_right(&mut self) {
        let len = self.editor_chat_input.chars().count();
        if self.editor_chat_cursor < len {
            self.editor_chat_cursor += 1;
        }
    }

    pub fn editor_chat_cursor_home(&mut self) {
        self.editor_chat_cursor = 0;
    }

    pub fn editor_chat_cursor_end(&mut self) {
        self.editor_chat_cursor = self.editor_chat_input.chars().count();
    }

    pub fn build_editor_context(&self) -> String {
        let mut ctx = String::new();
        if let Some(ref fpath) = self.opened_file {
            if let Ok(content) = fs::read_to_string(fpath) {
                let snippet: String = content.chars().take(6000).collect();
                ctx.push_str(&format!(
                    "Active file ({}):\n```\n{}\n```\n\n",
                    fpath.display(),
                    snippet
                ));
            }
        }
        if self.editor_folder_context {
            if let Some(ref folder) = self.opened_folder {
                ctx.push_str(&format!("Folder context ({}):\n", folder.display()));
                let mut total = 0usize;
                if let Ok(read) = fs::read_dir(folder) {
                    for entry in read.flatten() {
                        let p = entry.path();
                        if p.is_file() {
                            if let Ok(text) = fs::read_to_string(&p) {
                                let part: String = text.chars().take(2000).collect();
                                total += part.len();
                                ctx.push_str(&format!(
                                    "--- {} ---\n{}\n",
                                    p.file_name().unwrap_or_default().to_string_lossy(),
                                    part
                                ));
                                if total > 16000 {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        ctx
    }

    pub fn submit_editor_chat(&mut self) {
        let prompt = self.editor_chat_input.trim().to_string();
        if prompt.is_empty() || self.editor_chat_thinking {
            return;
        }
        self.editor_chat_input.clear();
        self.editor_chat_cursor = 0;
        self.editor_chat_input_scroll = 0;
        self.editor_chat_auto_scroll = true;

        if prompt == "/clear" {
            self.editor_chat_messages.clear();
            self.editor_chat_scroll = 0;
            return;
        }
        if prompt == "/context-all" || prompt == "/add-folder-context" {
            self.editor_folder_context = !self.editor_folder_context;
            let state = if self.editor_folder_context {
                "ENABLED (all folder files attached)"
            } else {
                "DISABLED (active file only)"
            };
            self.editor_chat_messages.push(ChatMessage {
                role: "system".into(),
                content: format!("Folder context: {state}"),
            });
            return;
        }

        self.editor_chat_messages.push(ChatMessage {
            role: "user".into(),
            content: prompt.clone(),
        });
        self.editor_chat_thinking = true;

        let ctx = self.build_editor_context();
        let system_msg = if ctx.is_empty() {
            "You are a concise coding assistant.".to_string()
        } else {
            format!("You are a concise coding assistant. Use this code context:\n\n{ctx}")
        };

        let model = self
            .current_session()
            .map(|s| s.model.clone())
            .unwrap_or_else(default_model);
        let session_device = self
            .current_session()
            .map(|s| s.device.clone())
            .unwrap_or_else(|| self.host_name.clone());
        let target_url = self
            .config
            .devices
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(&session_device))
            .map(|d| d.ollama_url.as_str())
            .unwrap_or_else(|| self.active_ollama_url());
        let chat_url = format!("{}/api/chat", target_url.trim_end_matches('/'));
        let gpu_layers = self.gpu_layers;
        let num_ctx = self.config.default_num_ctx;
        let num_predict = self.config.default_num_predict;

        let (tx, rx) = mpsc::channel();
        self.editor_chat_rx = Some(rx);

        thread::spawn(move || {
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(600))
                .build();
            let reply = match client {
                Ok(c) => {
                    let body = serde_json::json!({
                        "model": model,
                        "messages": [
                            { "role": "system", "content": system_msg },
                            { "role": "user", "content": prompt }
                        ],
                        "stream": false,
                        "options": {
                            "num_ctx": num_ctx,
                            "num_gpu": gpu_layers,
                            "num_predict": num_predict
                        }
                    });
                    match c.post(&chat_url).json(&body).send() {
                        Ok(res) => res
                            .json::<serde_json::Value>()
                            .ok()
                            .and_then(|v| v["message"]["content"].as_str().map(|s| s.to_string()))
                            .unwrap_or_else(|| "[Empty response]".into()),
                        Err(e) => format!("[Error]: {e}"),
                    }
                }
                Err(e) => format!("[Client error]: {e}"),
            };
            let _ = tx.send(reply);
        });
    }

    pub fn poll_editor_chat(&mut self) {
        if let Some(rx) = &self.editor_chat_rx {
            if let Ok(reply) = rx.try_recv() {
                self.editor_chat_thinking = false;
                self.editor_chat_messages.push(ChatMessage {
                    role: "assistant".into(),
                    content: reply,
                });
                self.editor_chat_rx = None;
                self.editor_chat_auto_scroll = true;
            }
        }
    }

    pub fn ensure_ssh_tunnel(&self, dev: &DeviceConfig) -> Result<(), String> {
        if dev.ssh_target.trim().is_empty() {
            return Ok(());
        }

        let tags_url = format!("{}/api/tags", dev.ollama_url.trim_end_matches('/'));
        if let Ok(c) = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_millis(300))
            .build()
        {
            if c.get(&tags_url)
                .send()
                .map(|r| r.status().is_success())
                .unwrap_or(false)
            {
                return Ok(());
            }
        }

        let forward = format!("127.0.0.1:{}:127.0.0.1:{}", dev.local_port, dev.remote_port);

        let out = Command::new("ssh")
            .args([
                "-f",
                "-N",
                "-T",
                "-o",
                "BatchMode=yes",
                "-o",
                "StrictHostKeyChecking=yes",
                "-o",
                "ExitOnForwardFailure=yes",
                "-L",
                &forward,
                dev.ssh_target.trim(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!("ssh spawn error: {e}"))?;

        if out.status.success() {
            std::thread::sleep(std::time::Duration::from_millis(400));
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("ssh tunnel failed for {}", dev.ssh_target)
            } else {
                format!("ssh failed: {err}")
            })
        }
    }

    pub fn sync_device_from_session(&mut self) {
        let target_dev = self
            .current_session()
            .map(|s| s.device.clone())
            .filter(|d| !d.trim().is_empty())
            .or_else(|| self.config.devices.first().map(|d| d.name.clone()))
            .unwrap_or_default();

        if target_dev.is_empty() {
            return;
        }

        if let Some(idx) = self
            .config
            .devices
            .iter()
            .position(|d| d.name.eq_ignore_ascii_case(&target_dev))
        {
            if idx != self.active_device {
                self.active_device = idx;
                let dev = self.config.devices[idx].clone();
                self.host_name = dev.name.clone();
                self.stats = SysStats::default();
                let _ = self.ensure_ssh_tunnel(&dev);
                self.models = scan_models(&dev.ollama_url, &self.config.resolved_models_dir());
                self.models_scroll = 0;
                self.check_ollama_status();
            }
        }
    }

    pub fn cycle_device(&mut self) {
        if self.config.devices.is_empty() {
            return;
        }
        self.active_device = (self.active_device + 1) % self.config.devices.len();
        let dev = self.config.devices[self.active_device].clone();
        self.host_name = dev.name.clone();
        self.stats = SysStats::default();

        if let Some(session) = self.sessions.get_mut(self.selected_session) {
            session.device = dev.name.clone();
            save_session(session);
        }

        let tunnel_note = match self.ensure_ssh_tunnel(&dev) {
            Ok(()) => {
                if dev.ssh_target.trim().is_empty() {
                    format!("Switched to {} (local)", dev.name)
                } else {
                    format!("Switched to {} via SSH tunnel", dev.name)
                }
            }
            Err(e) => format!("Switched to {} ({e})", dev.name),
        };

        self.models = scan_models(&dev.ollama_url, &self.config.resolved_models_dir());
        self.models_scroll = 0;
        self.check_ollama_status();
        self.push_system_note(&tunnel_note, tunnel_note.clone());
    }

    pub fn configure_add_device(&mut self, args: &str) {
        let parts: Vec<&str> = args.split_whitespace().collect();
        if parts.len() < 2 {
            self.push_system_note(
                "Invalid args",
                "Usage: /configure-add-device <name> <ollama_url> [ssh_target] [local_port] [remote_port]".into(),
            );
            return;
        }

        let name = parts[0].to_string();
        if self
            .config
            .devices
            .iter()
            .any(|d| d.name.eq_ignore_ascii_case(&name))
        {
            self.push_system_note(
                "Device exists",
                format!("Device '{name}' already exists. Use /configure-edit-device instead."),
            );
            return;
        }

        let ollama_url = parts[1].to_string();
        let ssh_target = parts
            .get(2)
            .filter(|s| **s != "-")
            .map(|s| s.to_string())
            .unwrap_or_default();
        let local_port = parts
            .get(3)
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(11435);
        let remote_port = parts
            .get(4)
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(11434);

        self.config.devices.push(DeviceConfig {
            name: name.clone(),
            ollama_url: ollama_url.clone(),
            ssh_target: ssh_target.clone(),
            local_port,
            remote_port,
        });
        self.config.save();

        self.push_system_note(
            "Added device",
            format!(
                "Added device '{name}' (url: {ollama_url}, ssh: '{}', ports: {local_port}->{remote_port}) to ui_config.json.",
                ssh_target
            ),
        );
    }

    pub fn configure_edit_device(&mut self, args: &str) {
        let parts: Vec<&str> = args.split_whitespace().collect();
        if parts.len() < 2 {
            self.push_system_note(
                "Invalid args",
                "Usage: /configure-edit-device <name> <ollama_url> [ssh_target] [local_port] [remote_port]".into(),
            );
            return;
        }

        let target_name = parts[0];
        let Some(idx) = self
            .config
            .devices
            .iter()
            .position(|d| d.name.eq_ignore_ascii_case(target_name))
        else {
            self.push_system_note("Not found", format!("Device '{target_name}' not found."));
            return;
        };

        let dev = &mut self.config.devices[idx];
        dev.ollama_url = parts[1].to_string();
        if let Some(ssh) = parts.get(2) {
            dev.ssh_target = if *ssh == "-" {
                String::new()
            } else {
                ssh.to_string()
            };
        }
        if let Some(lp) = parts.get(3).and_then(|s| s.parse::<u16>().ok()) {
            dev.local_port = lp;
        }
        if let Some(rp) = parts.get(4).and_then(|s| s.parse::<u16>().ok()) {
            dev.remote_port = rp;
        }

        let msg = format!(
            "Updated device '{}' (url: {}, ssh: '{}', ports: {}->{}).",
            dev.name, dev.ollama_url, dev.ssh_target, dev.local_port, dev.remote_port
        );
        self.config.save();

        if idx == self.active_device {
            let url = self.active_ollama_url().to_string();
            self.models = scan_models(&url, &self.config.resolved_models_dir());
            self.check_ollama_status();
        }
        self.push_system_note("Updated device", msg);
    }

    pub fn configure_remove_device(&mut self, args: &str) {
        let name = args.trim();
        if name.is_empty() {
            self.push_system_note(
                "Invalid args",
                "Usage: /configure-remove-device <name>".into(),
            );
            return;
        }
        if self.config.devices.len() <= 1 {
            self.push_system_note("Blocked", "Cannot remove the last remaining device.".into());
            return;
        }

        let Some(idx) = self
            .config
            .devices
            .iter()
            .position(|d| d.name.eq_ignore_ascii_case(name))
        else {
            self.push_system_note("Not found", format!("Device '{name}' not found."));
            return;
        };

        let removed = self.config.devices.remove(idx);
        self.config.save();

        if self.active_device >= self.config.devices.len() {
            self.active_device = 0;
        }
        if let Some(dev) = self.config.devices.get(self.active_device) {
            self.host_name = dev.name.clone();
            self.models = scan_models(&dev.ollama_url, &self.config.resolved_models_dir());
            self.check_ollama_status();
        }

        self.push_system_note(
            "Removed device",
            format!("Removed device '{}' from ui_config.json.", removed.name),
        );
    }

    pub fn load_or_create_help_md(&self) -> String {
        let path = data_root().join("help.md");
        if let Ok(existing) = fs::read_to_string(&path) {
            if !existing.trim().is_empty() {
                return existing;
            }
        }

        const DEFAULT_HELP: &str = include_str!("../resources/help_commands.md");
        let _ = fs::write(&path, DEFAULT_HELP);
        DEFAULT_HELP.to_string()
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
        } else if !self.left_collapsed
            && self.center_tab == CenterTab::Editor
            && in_rect(self.rects.dir)
        {
            let max_idx = self.dir_entries.len().saturating_sub(1);
            if delta < 0 {
                self.dir_scroll = self
                    .dir_scroll
                    .saturating_sub(delta.unsigned_abs() as usize);
            } else {
                self.dir_scroll = (self.dir_scroll + delta as usize).min(max_idx);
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
        } else if !self.right_collapsed
            && self.center_tab == CenterTab::Editor
            && in_rect(self.rects.editor_chat)
        {
            self.editor_chat_auto_scroll = false;
            if delta < 0 {
                self.editor_chat_scroll = self
                    .editor_chat_scroll
                    .saturating_sub(delta.unsigned_abs() as u16);
            } else {
                self.editor_chat_scroll = self.editor_chat_scroll.saturating_add(delta as u16);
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
        if self.active_device >= self.config.devices.len() {
            self.active_device = 0;
        }
        if let Some(dev) = self.config.devices.get(self.active_device) {
            self.host_name = dev.name.clone();
        }
        self.gpu_layers = self.config.default_gpu_layers;
        self.ram_limit_gb = self.config.default_ram_limit_gb;
        let url = self.active_ollama_url().to_string();
        self.models = scan_models(&url, &self.config.resolved_models_dir());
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
        let url = self.active_ollama_url().to_string();
        self.models = scan_models(&url, &resolved);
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

        self.push_system_note("Updated models_dir", msg);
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
        self.sync_device_from_session();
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
            session.device = self.host_name.clone();
            session.last_status = format!("Model set to {name} on {}", self.host_name);
            session.messages.push(ChatMessage {
                role: "system".into(),
                content: format!(
                    "Switched this session's model to '{name}' on '{}'",
                    self.host_name
                ),
            });
            save_session(session);
            self.auto_scroll = true;
        }
    }

    pub fn check_ollama_status(&mut self) {
        let tags_url = format!(
            "{}/api/tags",
            self.active_ollama_url().trim_end_matches('/')
        );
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
        if !self.llm_rxs.is_empty() || self.editor_chat_thinking {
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
                        self.opened_folder = Some(self.current_dir.clone());
                        self.refresh_dir();
                    }
                } else {
                    self.current_dir.push(name);
                    self.opened_folder = Some(self.current_dir.clone());
                    self.refresh_dir();
                }
            } else {
                let path = self.current_dir.join(&name);
                self.open_file_in_editor(path);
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
                self.sync_device_from_session();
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
            device: self.host_name.clone(),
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
        if self.picker.open {
            return;
        }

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
        if in_rect(self.rects.open_picker_btn) {
            self.open_picker();
            return;
        }
        if in_rect(self.rects.launch_ext_editor_btn) && self.opened_file.is_some() {
            self.pending_external_editor = true;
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
                        self.sync_device_from_session();
                        self.auto_scroll = true;
                    }
                }
                return;
            } else if self.center_tab == CenterTab::Editor && in_rect(self.rects.dir) {
                self.focus = FocusPane::Dir;
                if row > self.rects.dir.y {
                    let clicked_row = self.dir_scroll + (row - self.rects.dir.y - 1) as usize;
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
            } else if in_rect(self.rects.system_host_row) {
                self.focus = FocusPane::System;
                self.cycle_device();
                return;
            } else if in_rect(self.rects.system) {
                self.focus = FocusPane::System;
                return;
            } else if self.center_tab == CenterTab::Editor
                && (in_rect(self.rects.editor_chat) || in_rect(self.rects.editor_chat_input))
            {
                self.focus = FocusPane::EditorChat;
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
            self.push_system_note("Loaded help.md", docs);
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/configure-add-device") {
            self.configure_add_device(rest.trim());
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/configure-edit-device") {
            self.configure_edit_device(rest.trim());
            return;
        }
        if let Some(rest) = prompt.strip_prefix("/configure-remove-device") {
            self.configure_remove_device(rest.trim());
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
            self.push_system_note("Listed tricks", format!("Available Tricks:\n{list}"));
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
                self.push_system_note(
                    "Created trick",
                    format!("Created custom trick: {}", path.display()),
                );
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
                self.push_system_note(
                    "Trick not found",
                    format!(
                        "Trick '{trick_name}' not found. Run /tricks to list available tricks."
                    ),
                );
                return;
            }
        } else {
            (prompt, None)
        };

        let (session_id, model, session_device, mut messages) =
            if let Some(session) = self.sessions.get_mut(self.selected_session) {
                if session.is_thinking {
                    session.last_status = "Already processing in this session...".into();
                    return;
                }

                if session.device.trim().is_empty() {
                    session.device = self.host_name.clone();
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
                    session.device.clone(),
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
        let target_url = self
            .config
            .devices
            .iter()
            .find(|d| d.name.eq_ignore_ascii_case(&session_device))
            .map(|d| d.ollama_url.as_str())
            .unwrap_or_else(|| self.active_ollama_url());
        let chat_url = format!("{}/api/chat", target_url.trim_end_matches('/'));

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
