# ai-dealer Help & Reference

## Modes
- **1: LLM Terminal** — Clean chat workspace (Sessions + Mini Terminal)
- **2: LLM Code Editor** — Directory + Editor + Bottom-right Editor AI Assistant

## Keyboard Shortcuts
- **Tab** — Cycle focus across panes in the current mode
- **Ctrl+B / Ctrl+G** — Collapse / expand Left / Right sidebars
- **Ctrl+O** — Open File/Folder picker popup (Editor Mode)
- **Ctrl+E** — Collapse / expand all chat messages
- **Ctrl+N** — New isolated session
- **Ctrl+R / F2** — Rename current session
- **Ctrl+D** — Close & delete current session
- **Ctrl+L** — Clear current session chat
- **Ctrl+H** — Toggle archived session history
- **Ctrl+T / Ctrl+] / Ctrl+W** — New / Next / Close mini terminal
- **Ctrl+P** — Edit `models_dir` path inline
- **Ctrl+U** — Reload `ui_config.json` & Tricks
- **Ctrl+Q** — Quit `ai-dealer`

## Slash Commands (LLM Terminal & Editor AI)
- `/help` — Show this documentation (stored in `help.md`)
- `/context-all` or `/add-folder-context` — Toggle including all files in the opened folder as context (Editor AI)
- `/configure-add-device <name> <url> [ssh_target] [local_port] [remote_port]` — Add a device to `ui_config.json`
- `/configure-edit-device <name> <url> [ssh_target] [local_port] [remote_port]` — Edit an existing device
- `/configure-remove-device <name>` — Remove a device from `ui_config.json`
- `/new [title]` — Create a new isolated session
- `/rename <title>` — Rename the current session
- `/close` — Close & delete the current session
- `/clear` — Clear chat history in the current session
- `/model <name>` — Switch the active model for this session
- `/models-dir <path>` — Set & save custom `*.gguf` models folder
- `/tricks` — List all House (`predefined`) and Custom (`user-defined`) Tricks
- `/trick <name> [task]` — Run a Trick workflow as a system prompt
- `/new-trick <name>` — Create a custom Trick `.md` template

## Editor Picker Popup (`Ctrl+O`)
- `↑` / `↓` — Move selection
- `Enter` — Open highlighted file, or enter highlighted directory
- `f` / `Space` — Open the currently highlighted **folder** (or current folder if on `..`)
- `Esc` — Close popup
