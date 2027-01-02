# ai-dealer

A Rust-based, cross-platform, mouse-friendly, multi-pane terminal UI (TUI) for running and managing local and **remote SSH-tunneled LLMs** via Ollama and standalone `.gguf` model folders—designed for isolated workspaces, per-session host/model pairings, reusable **Tricks** workflows, JSON-driven UI customization, and hybrid Nvidia VRAM + system RAM offloading on Linux and Windows.

## Features

- **Multi-Device Switching & Encrypted SSH Tunnels (Option A):**
  - **Per-Session Host & Model Isolation:** Each session stores its own `device` and `model` in its session JSON file. Switching sessions automatically switches `Host:`, reconnects the SSH tunnel if needed, clears stale telemetry, and loads that host's models without affecting other sessions.
  - **Automatic SSH Local Port Forwarding:** Keep Ollama bound strictly to `127.0.0.1:11434` on your remote Windows/Linux PC. When you select a remote device, `ai-dealer` automatically opens an encrypted SSH tunnel (`ssh -f -N -T -o BatchMode=yes -o StrictHostKeyChecking=yes -o ExitOnForwardFailure=yes -L 127.0.0.1:<local_port>:127.0.0.1:<remote_port> <ssh_target>`) and surfaces any SSH `stderr` error directly in chat.
  - **Runtime Device Configuration:** Add, edit, or remove devices directly from the LLM Terminal using `/configure-add-device`, `/configure-edit-device`, and `/configure-remove-device` (saved to `ui_config.json`).
  - **Remote Telemetry:** Displays `Host: ◀ <name> ▶` in the `System` pane. Polls local CPU/RAM/VRAM via `sysinfo` + `nvidia-smi`, and polls remote Windows CPU/RAM/VRAM over SSH via PowerShell (gracefully reporting `0/0M` VRAM on CPU-only machines and clearing stale stats if a poll fails).
- **Centralized Help Resource (`resources/help_commands.md`):**
  - **Single Source of Truth:** All shortcuts,gslash commands, and mouse controls live in `resources/help_commands.md` and are embedded at compile time via `include_str!`.
  - **Tabbed Directory Pane (`Dir` | `Help`):** Click **`Help`** or press **`F1`** / **`Ctrl+K`** to toggle the scrollable Help cheat sheet.
  - **`/help` Command:** Auto-generates and loads `help.md` inside your data directory and renders it cleanly in the chat pane.
- **Collapsible Sidebars with Full-Height Divider Rails:**
  - Press **`Ctrl+B`** (Left) or **`Ctrl+G`** (Right), or click the centered **`◀`** / **`▶`** arrows on the full-height vertical divider rails.
  - When collapsed, the Left panel shrinks to a compact 6-column rail showing the active session badge (e.g., `S14`) and thinking spinner indicator.
- **Per-Pane Mouse & Keyboard Scrolling:** Hover over any pane (`Sessions`, `Dir`, `Help`, `Terminal`, `System`, `Models`, `Status`, or `Center`) and scroll the mouse wheel independently—with scroll-aware click hit-testing across lists.
- **Collision-Safe, Unique Sessions:**
  - Enforces case-insensitive unique session names on creation and rename, fills the lowest unused `Session N` slot, and uses nanosecond timestamps (`active-<nanos>`) plus a collision check so rapid `Ctrl+N` presses never overwrite existing JSON files.
  - Configurable total session limit via `max_sessions` (default `20`) in `ui_config.json`.
  - Background processing indicators (`⠋ Thinking...`) and `last_status` stay scoped strictly to the session running the prompt.
- **Tricks Workflow System (Predefined & User-Defined):** Markdown-based workflows under `tricks/predefined/` (auto-seeds `architect.md`, `code-review.md`, `debug-flow.md`) and `tricks/user-defined/`.
- **Collapsible Chat & Markdown Formatting:**
  - Color-coded `[▼] YOU`, `[▼] LLM`, and `[▼] SYS` header bars with matching vertical `│` rails, click-to-fold headers, **`Ctrl+E`** Fold All, and lightweight Markdown rendering (`#`, `**bold**`, `---`).
- **Scrollable Prompt Input & Cursor Navigation:** Supports `←` / `→`, `Home` / `End`, `Backspace`, and `Delete` with horizontal scrolling.
- **Configurable Model Directory (`models_dir`):** Press `Ctrl+P` or run `/models-dir <path>` to enter a Linux or Windows folder containing `*.gguf` files (supports `~` expansion). Displays `None` when no models are installed.
- **Non-Blocking Background Inference:** Executes Ollama requests on background threads via `std::sync::mpsc` with a `600s` timeout and hybrid VRAM + RAM offloading (`num_ctx: 2048`, `num_gpu: 18`, `num_predict: 512`, sliding window of the last 10 messages).
- **Cross-Platform Support (Linux & Windows):** Uses `dirs::data_local_dir()` for OS-native storage, filters `KeyEventKind::Press` to prevent double keystrokes on Windows, and runs `sh -c` (Linux) or `cmd /C` (Windows) in the embedded mini terminal (`Ctrl+T` / `[+]` new, `Ctrl+]` / `[⇄]` switch, `Ctrl+W` / `[x]` close).

## Prerequisites

- **Linux or Windows** with **Rust & Cargo** (to build from source)
- **Ollama** installed and running locally (`http://127.0.0.1:11434` by default)
- **OpenSSH** (for remote Windows/Linux device tunneling with passwordless Ed25519 keys)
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

## Remote Device Setup (Linux → Windows via SSH Tunnel)

1. **Confirm Ollama is running on Windows** (it usually starts automatically on boot):
   ```cmd
   curl [http://127.0.0.1:11434/api/tags](http://127.0.0.1:11434/api/tags)
   ```
2. **Find your Windows IPv4 address** (avoids DNS/mDNS hostname lookup failures):
   ```cmd
   ipconfig
   ```
3. **Ensure passwordless SSH works from Linux** (required because `ai-dealer` spawns SSH with `BatchMode=yes`):
   ```bash
   ssh-copy-id <win-user>@<WINDOWS_IP>
   ssh -o BatchMode=yes <win-user>@<WINDOWS_IP> "echo ok"
   ```
   *(If the Windows user is an Administrator, Windows OpenSSH typically reads `C:\ProgramData\ssh\administrators_authorized_keys` instead of `~/.ssh/authorized_keys`.)*
4. **Register the device inside `ai-dealer`:**
   ```text
   /configure-add-device NIGHTDEW [http://127.0.0.1:11435](http://127.0.0.1:11435) <win-user>@<WINDOWS_IP> 11435 11434
   ```
5. Click **`Host: ◀ ... ▶`** in the `System` pane to switch the current session to `NIGHTDEW`.

## Usage

Make sure Ollama is running, then launch:

```bash
ai-dealer
```

### Slash Commands

| Command | Action | Scope |
| :--- | :--- | :--- |
| `/help` | Show documentation (auto-creates & loads `help.md` from `resources/help_commands.md`) | Global |
| `/configure-add-device <name> <url> [ssh_target] [local_port] [remote_port]` | Add a local or remote SSH-tunneled device to `ui_config.json` | Global (`ui_config.json`) |
| `/configure-edit-device <name> <url> [ssh_target] [local_port] [remote_port]` | Update an existing device (use `-` to clear `ssh_target`) | Global (`ui_config.json`) |
| `/configure-remove-device <name>` | Remove a device from `ui_config.json` (blocks removing the last device) | Global (`ui_config.json`) |
| `/tricks` | List all House (`predefined`) and Custom (`user-defined`) Tricks | Global |
| `/trick <name> [task]` | Run a Trick's Markdown workflow as a system prompt | Current turn |
| `/new-trick <name>` | Create a new custom Trick template in `tricks/user-defined/` | Global |
| `/model <name>` | Switch the active Ollama model and pair it with the current host | Current session only |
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
| Mouse Click / Wheel | Focus panes, cycle `Host:` device, switch tabs/models/sessions, open files, toggle sidebar rails, fold/unfold messages, scroll hovered pane | Global |
| `Ctrl+Q` | Quit cleanly | Global |

## Configuration & Storage

### Data Directories

| OS | Path |
| :--- | :--- |
| **Linux** | `~/.local/share/ai-dealer/` |
| **Windows** | `%LOCALAPPDATA%\ai-dealer\` |

Inside the data root:

- `ui_config.json` — Layout percentages, theme colors, `devices` list, Ollama URL, `models_dir`, `max_sessions`, tab settings, and default inference limits.
- `help.md` — Markdown reference documentation generated from `resources/help_commands.md` and loaded by `/help`.
- `sessions/` — JSON files storing each session's history, title, assigned `model`, and assigned `device`.
- `models/` — Default directory for standalone `*.gguf` files.
- `tricks/predefined/` — Built-in House Tricks (`architect.md`, `code-review.md`, `debug-flow.md`).
- `tricks/user-defined/` — Custom user-created Trick `.md` workflows.
- `workspace/` — Default isolated working directory.

### Key `ui_config.json` Parameters

| Parameter | Default | Purpose |
| :--- | :--- | :--- |
| `devices` | `[<local_host>, Windows-GPU]` | List of `{ name, ollama_url, ssh_target, local_port, remote_port }` entries |
| `models_dir` | `<data_root>/models` | Custom Linux or Windows path scanned for `*.gguf` files |
| `max_sessions` | `20` | Maximum number of allowed sessions |
| `help_tab_position` | `"dir"` | Configured placement for the Help tab |
| `dir_tabs` | `["Dir", "Help"]` | Labels for the Directory pane tabs |
| `left_col_pct` / `center_col_pct` / `right_col_pct` | `24` / `48` / `28` | Horizontal column width percentages |
| `sessions_pct` / `dir_pct` / `terminal_min_height` | `28` / `32` / `8` | Left column vertical layout |
| `system_height` / `models_pct` / `status_min_height` | `9` / `45` / `7` | Right column vertical layout |
| `focus_color` / `border_color` / `accent_color` | `"cyan"` / `"darkgray"` / `"green"` | Pane borders and highlight colors |
| `status_bar_bg` / `status_bar_fg` | `"cyan"` / `"black"` | Bottom shortcut bar colors |
| `ollama_url` | `"http://127.0.0.1:11434"` | Fallback local Ollama server URL |
| `default_gpu_layers` | `18` | Layers offloaded to GPU (`num_gpu`) |
| `default_ram_limit_gb` | `8` | Displayed RAM offload cap |
| `default_num_ctx` | `2048` | Context window token limit |
| `default_num_predict` | `512` | Max tokens generated per reply |

## Troubleshooting

- **SSH tunnel fails with `Could not resolve hostname`:** Replace the hostname with the Windows PC's IPv4 address using `/configure-edit-device <name> http://127.0.0.1:11435 <user>@<IPv4> 11435 11434`, or add the mapping to `/etc/hosts`.
- **SSH tunnel fails with `Permission denied (publickey)`:** Ensure passwordless SSH works (`ssh -o BatchMode=yes <user>@<IPv4> "echo ok"`).
- **Port `11435` already in use:** Clear stale tunnels with `pkill -f "11435:127.0.0.1:11434"` on Linux, then switch devices again.
- **Old `help.md` missing new commands:** Delete `~/.local/share/ai-dealer/help.md` once and run `/help` so it regenerates from `resources/help_commands.md`.
- **Ollama unreachable / `OFFLINE` on long prompts:** Check `journalctl -u ollama -n 50 --no-pager` (Linux). If you see a timeout, lower `default_num_predict` in `ui_config.json` and press `Ctrl+U`.

## License

Original Rust source code in this repository is intended to be shared under the MIT License (add a `LICENSE` file if not yet included).

