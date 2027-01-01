# ai-dealer Help & Reference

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

## Mouse Controls
- Click **`Host: ◀ name ▶`** in the `System` pane to cycle local/remote SSH devices for the current session.
- Click **`◀` / `▶`** on the full-height divider rails to collapse/expand sidebars.
- Click **`[▼]` / `[▶]`** message headers to fold/unfold individual replies.
- Click **`Dir`** / **`Help`** tabs in the Directory pane to switch views.
- Hover over any pane and scroll the **mouse wheel** to scroll that pane independently.
