# ai-dealer

A Rust-based, mouse-friendly, multi-pane terminal UI (TUI) for running and managing local LLMs via Ollama—designed for isolated workspaces, per-session models, and hybrid Nvidia VRAM + system RAM offloading on Linux.

## Features

- **Isolated Per-Session Chats:** Run multiple independent sessions side by side without state bleeding across chats.
  - **Independent History & Model:** Each session tracks its own conversation log and assigned model (persisted as JSON under `sessions/`).
  - **Background Status:** Processing indicators (`⠋ Thinking...`) and `last_status` stay scoped strictly to the session running the prompt.
- **Non-Blocking Background Inference:** Prompts execute on background threads via `std::sync::mpsc`, keeping the UI responsive while models generate.
  - **Concurrent Workspace Access:** Switch tabs, browse files, run shell commands, or chat in another session without waiting for inference to finish.
  - **Live Spinner & Timeouts:** Displays an animated spinner in both the chat pane and `Status` panel, with a `600s` request timeout so long reasoning runs do not prematurely fail as `OFFLINE`.
- **Per-Session Model Switching:** Assign a different local model to each session from the **Models** pane or via `/model <name>`.
  - **Friendly Model Names:** Queries `http://127.0.0.1:11434/api/tags` to display readable names (e.g., `deepseek-r1:8b`, `qwen2.5-coder:3b`) instead of raw SHA-256 blob hashes.
- **Hybrid VRAM + RAM Offloading & Context Caps:** Sends explicit Ollama options on every request so models spill into system RAM instead of exhausting limited GPU VRAM (e.g., 4 GB laptop GPUs).
  - **Context Cap:** `num_ctx: 2048` prevents context windows from growing unchecked.
  - **GPU Layer Budget:** `num_gpu` (default `18` in `src/app.rs`) splits layers between VRAM and RAM.
  - **Output Cap:** `num_predict: 512` bounds single-turn generation length.
  - **Sliding Window:** Only the last `10` user/assistant messages are sent per turn.
- **Multi-Pane Cockpit Layout:**
  - **Left Column:** Active & archived (gray) **Sessions**, interactive **File Directory** browser, and tabbed **Mini Terminal** (`[+]` new, `[⇄]` switch).
  - **Center Column:** Tabbed `1: LLM Terminal` and `2: Editor` with visible cursors and arrow-key navigation.
  - **Right Column:** Live **System Usage** (`CPU`, `RAM`, Nvidia `VRAM` via `nvidia-smi`), clickable **Models** list, and **Status** panel (`ONLINE`/`OFFLINE`, active model, thinking state, GPU/RAM budget, last status).
- **Full Mouse & Keyboard Support:** Click panes, tabs, sessions, directories, files (opens directly in `Editor`), models, and terminal buttons; scroll chat history with the mouse wheel or arrow/page keys.
- **SSD Isolation:** All sessions, workspace files, and local `.gguf` model references live under `~/.local/share/ai-dealer/`.

## Prerequisites

- **Linux** with **Rust & Cargo** (to build from source)
- **[Ollama](https://ollama.com/)** installed and running locally (`http://127.0.0.1:11434`)
- **Nvidia GPU + `nvidia-smi`** *(optional — required for live VRAM telemetry)*
- **Terminal Emulator** supporting Unicode box drawing and mouse capture

## Installation

### Build and install with Cargo (recommended)

```bash
git clone [https://github.com/MrHyde04/ai-dealer.git](https://github.com/MrHyde04/ai-dealer.git)
cd ai-dealer
cargo install --path .
```

This compiles the release binary and installs it to `~/.cargo/bin/ai-dealer`. When pulling updates, run `cargo install --path . --force` to overwrite the previous binary.

### System-wide install (`/usr/local/bin`)

If `~/.cargo/bin` is not in your `PATH` or you want the command available for all users:

```bash
git clone [https://github.com/MrHyde04/ai-dealer.git](https://github.com/MrHyde04/ai-dealer.git)
cd ai-dealer
cargo build --release
sudo cp target/release/ai-dealer /usr/local/bin/ai-dealer
```

### Run directly without installing

```bash
cargo run --release
```

## Usage

Make sure Ollama is running, then launch:

```bash
ai-dealer
```

## Slash Commands

| Command | Action | Scope |
| --- | --- | --- |
| `/model <name>` | Switch the active Ollama model | Current session only |
| `/new [title]` | Create and switch to a new isolated session | Workspace |
| `/rename <title>` | Rename the current session | Current session |
| `/clear` | Clear chat history | Current session only |

## Controls

| Shortcut / Action | Description | Scope |
| --- | --- | --- |
| `Tab` | Cycle focus across panes (`Sessions` → `Dir` → `Center` → `System` → `Models` → `Terminal`) | Global |
| `1` / `2` | Switch center pane between `LLM Terminal` and `Editor` | When not typing in `Center`/`Terminal` |
| `Ctrl+N` | Create a new session | Global |
| `Ctrl+R` or `F2` | Rename the current session inline (`Enter` to save, `Esc` to cancel) | Global |
| `Ctrl+H` | Toggle historical (archived gray) sessions | `Sessions` pane |
| `Ctrl+L` | Clear the current session's chat terminal | Current session |
| `Ctrl+T` | Create a new mini terminal tab | `Terminal` pane |
| `Ctrl+]` | Switch between open mini terminals | `Terminal` pane |
| `↑` / `↓` / `PgUp` / `PgDn` | Scroll chat history or move cursor | `LLM Terminal` / `Editor` |
| `Mouse Click / Wheel` | Focus panes, switch tabs/models/sessions, open files, create/switch terminals, scroll chat | Global |
| `Ctrl+Q` | Quit cleanly | Global |

## Configuration & Storage

| Path / Parameter | Default | Purpose |
| --- | --- | --- |
| `~/.local/share/ai-dealer/` | Data root | Isolated root directory for all app state |
| `sessions/` | JSON files | Stores each session's history, title, and assigned model |
| `models/` | Optional | Directory for standalone `.gguf` files |
| `workspace/` | Isolated dir | Default working directory |
| `gpu_layers` | `18` | Number of layers offloaded to GPU (`src/app.rs`); lower for larger models on 4 GB VRAM |
| `ram_limit_gb` | `8` | Display budget / RAM offload cap (`src/app.rs`) |

## Notes on the Mini Terminal

The built-in mini terminal runs non-interactive shell commands (`stdin` is closed and control characters are stripped so output does not corrupt the TUI). Run password-prompting commands like `sudo systemctl restart ollama` in an external terminal window.

## Troubleshooting

- **`Ollama unreachable` / `OFFLINE` on long prompts:** Check `journalctl -u ollama -n 50 --no-pager`. If you see a timeout instead of a crash, raise the client timeout or lower `num_predict` in `src/app.rs`.
- **Inspect VRAM vs. RAM split:** Run `ollama ps` inside the mini terminal to see what percentage of the loaded model is running on GPU vs. CPU/RAM.
- **Check running Ollama processes:** Run `pgrep -af ollama` to check for duplicate servers competing for port `11434`.

## License

Original Rust source code in this repository is intended to be shared under the MIT License (add a `LICENSE` file if not yet included).
