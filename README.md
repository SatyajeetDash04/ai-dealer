# ai-dealer

A Rust-based, cross-platform, mouse-friendly, multi-pane terminal UI (TUI) for running and managing local LLMs via Ollama and standalone `.gguf` model folders—designed for isolated workspaces, per-session models, reusable **Tricks** workflows, JSON-driven UI customization, and hybrid Nvidia VRAM + system RAM offloading on Linux and Windows.

## Features

- **Collapsible Sidebars with Full-Height Divider Rails:** Reclaim center workspace width whenever needed.
  - **Left & Right Panel Toggling:** Press **`Ctrl+B`** (Left) or **`Ctrl+G`** (Right), or click the centered **`◀`** / **`▶`** arrows on the full-height vertical divider rails.
  - **Minimal Collapsed Left Strip:** When collapsed, the Left panel shrinks to a compact 6-column rail showing the active session badge (e.g., `S14`) and thinking spinner indicator.
- **System Host Name Telemetry:** Displays `Host: <hostname>` above the CPU, RAM, and VRAM gauges in the `System` pane (preparing for multi-host session management).
- **Per-Pane Mouse & Keyboard Scrolling:** Hover over any pane (`Sessions`, `Dir`, `Help`, `Terminal`, `System`, `Models`, `Status`, or `Center`) and scroll the mouse wheel independently—with scroll-aware click hit-testing across lists.
- **Built-in Help Tab & `/help` Documentation:**
  - **Tabbed Directory Pane (`Dir` | `Help`):** Click **`Help`** or press **`F1`** / **`Ctrl+K`** to toggle a scrollable Controls & `/` Commands cheat sheet (labels and placement configurable in `ui_config.json`).
  - **`/help` Command:** Auto-generates and loads `help.md` inside your data directory and renders it cleanly in the chat pane.
- **Collision-Safe, Unique Sessions:**
  - **Unique Names & Nanosecond IDs:** Enforces case-insensitive unique session names on creation and rename, fills the lowest unused `Session N` slot, and uses nanosecond timestamps (`active-<nanos>`) so rapid `Ctrl+N` presses never overwrite existing JSON files.
  - **Configurable Session Cap:** Limits total sessions via `max_sessions` (default `20`) in `ui_config.json`.
  - **Background Status:** Processing indicators (`⠋ Thinking...`) and `last_status` stay scoped strictly to the session running the prompt.
  - **Session Management:** Create (`Ctrl+N` / `/new`), rename inline (`Ctrl+R` or `F2` / `/rename`), clear (`Ctrl+L` / `/clear`), or close and delete (`Ctrl+D` / `/close`) sessions directly inside the TUI.
- **Tricks Workflow System (Predefined & User-Defined):** Markdown-based workflows that define a flow and structure instead of rigid terminal commands.
  - **Two-Tier Folders:** Stores built-in House Tricks under `tricks/predefined/` (auto-seeds `architect.md`, `code-review.md`, and `debug-flow.md`) and custom flows under `tricks/user-defined/`.
  - **Slash Commands:** List all tricks (`/tricks`), create a new custom trick template (`/new-trick <name>`), or run a trick's workflow as a system prompt for the current turn (`/trick <name> [task]`).
- **Collapsible Chat & Markdown Formatting:**
  - **Distinct Badges & Left Rails:** Renders color-coded `[▼] YOU`, `[▼] LLM`, and `[▼] SYS` header bars with matching vertical `│` rails down the left edge of each message body.
  - **Reliable Click-to-Fold:** Pre-wraps lines via `wrap_spans` (`1 Line = 1 exact terminal row`) so clicking any `[▼]` / `[▶]` header toggles that single message consistently—even when scrolled or after collapsing messages above it.
  - **Fold All (`Ctrl+E`):** Collapse or expand every message in the current session at once. State is tracked per session via a `HashSet<(String, usize)>`.
  - **Lightweight Markdown Rendering:** Splits newlines properly and styles `#` headings, `**bold**` text, and `---` / `***` horizontal dividers.
- **Scrollable Prompt Input & Cursor Navigation:** Long prompts never clip against the terminal border. Supports `←` / `→`, `Home` / `End`, `Backspace`, and `Delete` with horizontal scrolling.
- **Configurable Model Directory (`models_dir`):** Press `Ctrl+P` or run `/models-dir <path>` to enter a Linux or Windows folder containing `*.gguf` files (supports `~` expansion). Displays `None` when no models are installed.
- **JSON-Driven UI Configuration:** Automatically generates and reads `ui_config.json` to customize layout proportions, theme colors, Ollama endpoint, model directory, `max_sessions`, tab labels, and default inference parameters. Press **`Ctrl+U`** to live-reload.
- **Non-Blocking Background Inference:** Executes Ollama requests on background threads via `std::sync::mpsc` with a `600s` timeout and hybrid VRAM + RAM offloading (`num_ctx: 2048`, `num_gpu: 18`, `num_predict: 512`, sliding window of the last 10 messages).
- **Cross-Platform Support (Linux & Windows):** Uses `dirs::data_local_dir()` for OS-native storage, filters `KeyEventKind::Press` to prevent double keystrokes on Windows, and runs `sh -c` (Linux) or `cmd /C` (Windows) in the embedded mini terminal (`Ctrl+T` / `[+]` new, `Ctrl+]` / `[⇄]` switch, `Ctrl+W` / `[x]` close).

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

When pulling updates, run `cargo install --path . --force` to overwrite the previous binary.

### System-wide install on Linux (`/usr/local/bin`)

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
git add README.md src/main.rs src/app.rs src/ui.rs src/config.rs src/tricks.rs
git commit -m "Add collapsible sidebar rails, host telemetry, per-pane scrolling, Help tab, /help, and unique session IDs"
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
| `/help` | Show documentation (auto-creates & loads `help.md`) | Global |
| `/tricks` | List all House (`predefined`) and Custom (`user-defined`) Tricks | Global |
| `/trick <name> [task]` | Run a Trick's Markdown workflow as a system prompt | Current turn |
| `/new-trick <name>` | Create a new custom Trick template in `tricks/user-defined/` | Global |
| `/model <name>` | Switch the active Ollama model | Current session only |
| `/models-dir <path>` | Set & save the custom `*.gguf` models folder (Linux or Windows path) | Global (`ui_config.json`) |
| `/new [title]` | Create and switch to a new isolated session | Workspace |
| `/rename <title>` | Rename the current session (enforces unique names) | Current session |
| `/close` | Close and delete the current session | Current session |
| `/clear` | Clear chat history | Current session only |

### Controls

| Shortcut / Action | Description | Scope |
| :--- | :--- | :--- |
| `Tab` | Cycle focus across panes (`Sessions` → `Dir` → `Center` → `System` → `Models` → `Terminal`) | Global |
| `F1` / `Ctrl+K` | Toggle `Help` tab in the Directory pane (auto-expands left panel) | Global |
| `Ctrl+B` / `Ctrl+G` | Collapse or expand Left / Right sidebars | Global |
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
| `↑` / `↓` / `PgUp` / `PgDn` | Scroll chat/help/terminal history or move cursor | Active pane |
| Mouse Click / Wheel | Focus panes, switch tabs/models/sessions, open files, toggle sidebar rails, fold/unfold messages, scroll hovered pane | Global |
| `Ctrl+Q` | Quit cleanly | Global |

## Configuration & Storage

### Data Directories

| OS | Path |
| :--- | :--- |
| **Linux** | `~/.local/share/ai-dealer/` |
| **Windows** | `%LOCALAPPDATA%\ai-dealer\` |

Inside the data root:

- `ui_config.json` — Layout percentages, theme colors (named colors or `#RRGGBB`), Ollama URL, `models_dir`, `max_sessions`, tab settings, and default inference limits.
- `help.md` — Markdown reference documentation loaded by `/help`.
- `sessions/` — JSON files storing each session's history, title, and assigned model.
- `models/` — Default directory for standalone `*.gguf` files.
- `tricks/predefined/` — Built-in House Tricks (`architect.md`, `code-review.md`, `debug-flow.md`).
- `tricks/user-defined/` — Custom user-created Trick `.md` workflows.
- `workspace/` — Default isolated working directory.

### Key `ui_config.json` Parameters

| Parameter | Default | Purpose |
| :--- | :--- | :--- |
| `models_dir` | `<data_root>/models` | Custom Linux or Windows path scanned for `*.gguf` files |
| `max_sessions` | `20` | Maximum number of allowed sessions |
| `help_tab_position` | `"dir"` | Configured placement for the Help tab |
| `dir_tabs` | `["Dir", "Help"]` | Labels for the Directory pane tabs |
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
