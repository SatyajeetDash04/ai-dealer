# ai-dealer

A Rust-based, cross-platform, mouse-friendly, multi-pane terminal UI (TUI) for running and managing local LLMs via Ollama and standalone `.gguf` model folders—designed for isolated workspaces, per-session models, reusable **Tricks** workflows, JSON-driven UI customization, and hybrid Nvidia VRAM + system RAM offloading on Linux and Windows.

## Features

- **Tricks Workflow System (Predefined & User-Defined):** Markdown-based workflows (similar to reusable skills/commands) that define a flow and structure instead of rigid terminal commands.
  - **Two-Tier Folders:** Stores built-in House Tricks under `tricks/predefined/` (auto-seeds `architect.md`, `code-review.md`, and `debug-flow.md`) and custom flows under `tricks/user-defined/`.
  - **Slash Commands:** List all tricks (`/tricks`), create a new custom trick template (`/new-trick <name>`), or run a trick's workflow as a system prompt for the current turn (`/trick <name> [task]`).
- **Collapsible Chat & Markdown Formatting:** Better visual separation between user and LLM replies without endless scrolling.
  - **Distinct Badges & Left Rails:** Renders color-coded `[▼] YOU`, `[▼] LLM`, and `[▼] SYS` header bars with matching vertical `│` rails down the left edge of each message body.
  - **Reliable Click-to-Fold:** Pre-wraps lines via `wrap_spans` (`1 Line = 1 exact terminal row`) so clicking any `[▼]` / `[▶]` header toggles that single message consistently—even when scrolled or after collapsing messages above it.
  - **Fold All (`Ctrl+E`):** Collapse or expand every message in the current session at once. State is tracked per session via a `HashSet<(String, usize)>`.
  - **Lightweight Markdown Rendering:** Splits newlines properly and styles `#` headings, `**bold**` text, and `---` / `***` horizontal dividers.
- **Isolated Per-Session Chats:** Run multiple independent sessions side by side without state bleeding across chats.
  - **Independent History & Model:** Each session tracks its own conversation log and assigned model (persisted as JSON under `sessions/`).
  - **Background Status:** Processing indicators (`⠋ Thinking...`) and `last_status` stay scoped strictly to the session running the prompt.
  - **Session Management:** Create (`Ctrl+N` / `/new`), rename inline (`Ctrl+R` or `F2` / `/rename`), clear (`Ctrl+L` / `/clear`), or close and delete (`Ctrl+D` / `/close`) sessions directly inside the TUI.
- **Scrollable Prompt Input & Cursor Navigation:** Long prompts never clip against the terminal border.
  - **Horizontal Scrolling Window:** Keeps the visible slice of your prompt centered around the cursor as you type past the right edge.
  - **Full Mid-Line Editing:** Move back and forth with `←` / `→`, jump with `Home` / `End`, and insert or remove characters anywhere using `Backspace` and `Delete`.
- **Configurable Model Directory (`models_dir`):** Point `ai-dealer` at any Linux or Windows folder containing standalone `*.gguf` files.
  - **Inline Path Input (`Ctrl+P`):** Press `Ctrl+P` or run `/models-dir <path>` to enter a path (supports `~` expansion on both Linux and Windows).
  - **Persistent & Immediate Rescan:** Saves the path to `ui_config.json` and immediately rescans the folder alongside Ollama's API models.
  - **Clean Empty State:** Displays `None` for the active model when no local or Ollama models are installed instead of a hardcoded fallback.
- **JSON-Driven UI Configuration:** Automatically generates and reads `ui_config.json` to customize layout proportions, theme colors, Ollama endpoint, model directory, and default inference parameters.
  - **Live Reload (`Ctrl+U`):** Edit column widths, pane heights, border/accent hex colors, GPU/RAM defaults, or Trick `.md` files and reload without restarting.
- **Non-Blocking Background Inference:** Prompts execute on background threads via `std::sync::mpsc`, keeping the UI responsive while models generate.
  - **Concurrent Workspace Access:** Switch tabs, browse files, run shell commands, or chat in another session without waiting for inference to finish.
  - **Timeout Protection:** Uses a `600s` request timeout so long reasoning runs do not prematurely fail as `OFFLINE`.
- **Per-Session Model Switching:** Assign a different local model to each session from the Models pane or via `/model <name>`.
  - **Friendly Model Names:** Queries `<ollama_url>/api/tags` to display readable names (e.g., `deepseek-r1:8b`, `qwen2.5-coder:3b`) instead of raw SHA-256 blob hashes.
- **Hybrid VRAM + RAM Offloading & Context Caps:** Sends explicit Ollama options on every request so models spill cleanly into system RAM instead of exhausting limited GPU VRAM (e.g., 4 GB laptop GPUs).
  - **Configurable Defaults:** `num_ctx: 2048`, `num_gpu: 18`, and `num_predict: 512` (adjustable in `ui_config.json`).
  - **Sliding Window:** Only the last 10 user/assistant messages are sent per turn.
- **Cross-Platform Support (Linux & Windows):**
  - Uses `dirs::data_local_dir()` for OS-native storage (`~/.local/share/ai-dealer/` on Linux, `%LOCALAPPDATA%\ai-dealer\` on Windows).
  - Filters for `KeyEventKind::Press` to prevent double keystrokes on Windows consoles.
  - Built-in mini terminal automatically uses `sh -c` on Linux and `cmd /C` on Windows (both `clear` and `cls` clear output), and supports creating (`Ctrl+T` / `[+]`), switching (`Ctrl+]` / `[⇄]`), and closing (`Ctrl+W` / red `[x]`) terminal tabs.
- **Multi-Pane Cockpit Layout:**
  - **Left Column:** Active & archived (gray) Sessions, interactive File Directory browser, and tabbed Mini Terminal (`[+]` new, `[⇄]` switch, `[x]` close).
  - **Center Column:** Tabbed `1: LLM Terminal` and `2: Editor` with visible cursors and arrow-key navigation.
  - **Right Column:** Live System Usage (CPU, RAM, Nvidia VRAM via `nvidia-smi`), clickable Models list, and Status panel (`ONLINE`/`OFFLINE`, active model, thinking state, GPU/RAM budget, last status).
- **Full Mouse & Keyboard Support:** Click panes, tabs, sessions, directories, files (opens directly in Editor), models, terminal buttons, and message fold arrows; scroll chat history with the mouse wheel or arrow/page keys.

## Prerequisites

- **Linux or Windows** with **Rust & Cargo** (to build from source)
- **Ollama** installed and running locally (`http://127.0.0.1:11434` by default)
- **Nvidia GPU + `nvidia-smi`** (optional — required for live VRAM telemetry)
- **Terminal Emulator** supporting Unicode box drawing and mouse capture

## Installation

### Build and install with Cargo (recommended — Linux & Windows)

```bash
git clone [https://github.com/SatyajeetDash04/ai-dealer.git](https://github.com/SatyajeetDash04/ai-dealer.git)
cd ai-dealer
cargo install --path .
```

This compiles the release binary and installs it to `~/.cargo/bin/ai-dealer` (or `%USERPROFILE%\.cargo\bin\ai-dealer.exe` on Windows). When pulling updates, run `cargo install --path . --force` to overwrite the previous binary.

### System-wide install on Linux (`/usr/local/bin`)

If `~/.cargo/bin` is not in your `PATH` or you want the command available for all users:

```bash
git clone [https://github.com/SatyajeetDash04/ai-dealer.git](https://github.com/SatyajeetDash04/ai-dealer.git)
cd ai-dealer
cargo build --release
sudo cp target/release/ai-dealer /usr/local/bin/ai-dealer
```

### Run directly without installing

```bash
cargo run --release
```

## Updating via Git & GitHub

### Push local changes to GitHub

```bash
git status
cargo install --path . --force
git add README.md src/main.rs src/app.rs src/ui.rs src/tricks.rs
git commit -m "Add Tricks system, collapsible markdown chat, terminal close, and Windows fixes"
git push
```

### Pull and rebuild on Windows (PowerShell)

```powershell
cd path\to\ai-dealer
git pull
cargo install --path . --force
ai-dealer
```

*(If `git pull` reports local conflicts on Windows and you want to match GitHub cleanly: `git fetch --all && git reset --hard origin/master` — or `origin/main` depending on your default branch.)*

## Usage

Make sure Ollama is running, then launch:

```bash
ai-dealer
```

### Slash Commands

| Command | Action | Scope |
| :--- | :--- | :--- |
| `/tricks` | List all House (`predefined`) and Custom (`user-defined`) Tricks | Global |
| `/trick <name> [task]` | Run a Trick's Markdown workflow as a system prompt | Current turn |
| `/new-trick <name>` | Create a new custom Trick template in `tricks/user-defined/` | Global |
| `/model <name>` | Switch the active Ollama model | Current session only |
| `/models-dir <path>` | Set & save the custom `*.gguf` models folder (Linux or Windows path) | Global (`ui_config.json`) |
| `/new [title]` | Create and switch to a new isolated session | Workspace |
| `/rename <title>` | Rename the current session | Current session |
| `/close` | Close and delete the current session | Current session |
| `/clear` | Clear chat history | Current session only |

### Controls

| Shortcut / Action | Description | Scope |
| :--- | :--- | :--- |
| `Tab` | Cycle focus across panes (`Sessions` → `Dir` → `Center` → `System` → `Models` → `Terminal`) | Global |
| `1` / `2` | Switch center pane between `LLM Terminal` and `Editor` | When not typing in Center/Terminal |
| `←` / `→` / `Home` / `End` | Move cursor inside the prompt box (auto-scrolls horizontally) | LLM Terminal prompt |
| `Backspace` / `Delete` | Delete character before / at cursor | LLM Terminal prompt |
| `Ctrl+E` | Collapse or expand all messages in the current session | Current session |
| `Ctrl+N` | Create a new session | Global |
| `Ctrl+D` | Close and delete the current session | Global |
| `Ctrl+R` or `F2` | Rename the current session inline (`Enter` to save, `Esc` to cancel) | Global |
| `Ctrl+P` | Edit `models_dir` path inline (`Enter` to save to JSON & rescan, `Esc` to cancel) | Global |
| `Ctrl+U` | Reload `ui_config.json`, Tricks, and refresh Ollama models/status | Global |
| `Ctrl+H` | Toggle historical (archived gray) sessions | Sessions pane |
| `Ctrl+L` | Clear the current session's chat terminal | Current session |
| `Ctrl+T` | Create a new mini terminal tab | Terminal pane |
| `Ctrl+W` | Close the active mini terminal tab | Terminal pane |
| `Ctrl+]` | Switch between open mini terminals | Terminal pane |
| `↑` / `↓` / `PgUp` / `PgDn` | Scroll chat history or move cursor | LLM Terminal / Editor |
| Mouse Click / Wheel | Focus panes, switch tabs/models/sessions, open files, create/switch/close terminals, fold/unfold messages, scroll chat | Global |
| `Ctrl+Q` | Quit cleanly | Global |

## Configuration & Storage

### Data Directories

| OS | Path |
| :--- | :--- |
| **Linux** | `~/.local/share/ai-dealer/` |
| **Windows** | `%LOCALAPPDATA%\ai-dealer\` |

Inside the data root:

- `ui_config.json` — Layout percentages, theme colors (named colors or `#RRGGBB`), Ollama URL, `models_dir`, and default inference limits.
- `sessions/` — JSON files storing each session's history, title, and assigned model.
- `models/` — Default directory for standalone `*.gguf` files.
- `tricks/predefined/` — Built-in House Tricks (`architect.md`, `code-review.md`, `debug-flow.md`).
- `tricks/user-defined/` — Custom user-created Trick `.md` workflows.
- `workspace/` — Default isolated working directory.

### Key `ui_config.json` Parameters

| Parameter | Default | Purpose |
| :--- | :--- | :--- |
| `models_dir` | `<data_root>/models` | Custom Linux or Windows path scanned for `*.gguf` files |
| `left_col_pct` / `center_col_pct` / `right_col_pct` | `24` / `48` / `28` | Horizontal column width percentages |
| `sessions_pct` / `dir_pct` / `terminal_min_height` | `28` / `32` / `8` | Left column vertical layout |
| `system_height` / `models_pct` / `status_min_height` | `9` / `45` / `7` | Right column vertical layout |
| `focus_color` / `border_color` / `accent_color` | `"cyan"` / `"darkgray"` / `"green"` | Pane borders and highlight colors |
| `status_bar_bg` / `status_bar_fg` | `"cyan"` / `"black"` | Bottom shortcut bar colors |
| `ollama_url` | `"http://127.0.0.1:11434"` | Local or remote Ollama server URL |
| `default_gpu_layers` | `18` | Layers offloaded to GPU (`num_gpu`) |
| `default_ram_limit_gb` | `8` | Displayed RAM offload cap |
| `default_num_ctx` | `2048` | Context window token limit |
| `default_num_predict` | `512` | Max tokens generated per reply |

### Example `models_dir` Paths

- **Linux:** `~/models` or `/mnt/data/llm-models`
- **Windows:** `C:\Users\YourName\models` or `D:/AI/models`

## Notes on the Mini Terminal

The built-in mini terminal runs non-interactive shell commands (`stdin` is closed and control characters are stripped so output does not corrupt the TUI). Run password-prompting commands like `sudo systemctl restart ollama` in an external terminal window. On Windows, both `clear` and `cls` clear the mini terminal.

## Troubleshooting

- **Ollama unreachable / `OFFLINE` on long prompts:** Check `journalctl -u ollama -n 50 --no-pager` (Linux). If you see a timeout instead of a crash, lower `default_num_predict` in `ui_config.json` and press `Ctrl+U`.
- **Inspect VRAM vs. RAM split:** Run `ollama ps` inside the mini terminal to see what percentage of the loaded model is running on GPU vs. CPU/RAM.
- **Custom `models_dir` shows no local models:** Verify the path exists, contains `*.gguf` files (case-insensitive), and press `Ctrl+U` to reload.
- **Check running Ollama processes:** Run `pgrep -af ollama` (Linux) or check Task Manager (Windows) to ensure no duplicate servers are competing for port `11434`.

## License

Original Rust source code in this repository is intended to be shared under the MIT License (add a `LICENSE` file if not yet included).
