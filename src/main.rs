mod app;
mod config;
mod editor;
mod models;
mod sessions;
mod sysmon;
mod tricks;
mod ui;

use app::{App, CenterTab, FocusPane};
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
        MouseButton, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    io::{self, stdout},
    time::{Duration, Instant},
};
use sysinfo::System;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let mut sys = System::new_all();
    let mut last_poll = Instant::now() - Duration::from_secs(5);

    while !app.should_quit {
        app.poll_llm();
        app.poll_editor_chat();

        if app.pending_external_editor {
            app.pending_external_editor = false;
            if let Some(fpath) = app.opened_file.clone() {
                let editor_cmd = app.config.editor_cmd.clone();
                let _ = disable_raw_mode();
                let _ = execute!(
                    terminal.backend_mut(),
                    LeaveAlternateScreen,
                    DisableMouseCapture
                );
                let _ = terminal.show_cursor();

                let status = std::process::Command::new(&editor_cmd).arg(&fpath).status();

                let _ = enable_raw_mode();
                let _ = execute!(
                    terminal.backend_mut(),
                    EnterAlternateScreen,
                    EnableMouseCapture
                );
                let _ = terminal.clear();

                if status.map(|s| s.success()).unwrap_or(false) {
                    app.open_file_in_editor(fpath);
                } else {
                    app.editor_chat_messages.push(sessions::ChatMessage {
                        role: "system".into(),
                        content: format!("Could not launch '{editor_cmd}'. Using built-in editor."),
                    });
                    app.editor_chat_auto_scroll = true;
                }
            }
        }

        if last_poll.elapsed() >= Duration::from_millis(1000) {
            let ssh_target = app
                .config
                .devices
                .get(app.active_device)
                .map(|d| d.ssh_target.trim().to_string())
                .unwrap_or_default();

            if ssh_target.is_empty() {
                app.stats = sysmon::poll_stats(&mut sys);
            } else if let Some(remote_stats) = sysmon::poll_remote_stats(&ssh_target) {
                app.stats = remote_stats;
            } else {
                app.stats = sysmon::SysStats::default();
            }
            last_poll = Instant::now();
        }

        terminal.draw(|f| ui::draw(f, &mut app))?;

        if event::poll(Duration::from_millis(80))? {
            match event::read()? {
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::Down(MouseButton::Left) => {
                        app.handle_click(mouse.column, mouse.row);
                    }
                    MouseEventKind::ScrollUp => app.scroll_pane_at(mouse.column, mouse.row, -3),
                    MouseEventKind::ScrollDown => app.scroll_pane_at(mouse.column, mouse.row, 3),
                    _ => {}
                },
                Event::Key(key) => {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    if app.picker.open {
                        match key.code {
                            KeyCode::Esc => app.picker.open = false,
                            KeyCode::Up => {
                                app.picker.selected = app.picker.selected.saturating_sub(1);
                                if app.picker.selected < app.picker.scroll {
                                    app.picker.scroll = app.picker.selected;
                                }
                            }
                            KeyCode::Down => {
                                if app.picker.selected + 1 < app.picker.entries.len() {
                                    app.picker.selected += 1;
                                }
                            }
                            KeyCode::Enter => app.picker_enter(),
                            KeyCode::Char('f') | KeyCode::Char(' ') => app.picker_select_folder(),
                            _ => {}
                        }
                        continue;
                    }

                    if app.renaming_session {
                        match key.code {
                            KeyCode::Enter => app.finish_rename(),
                            KeyCode::Esc => app.cancel_rename(),
                            KeyCode::Backspace => {
                                app.rename_buffer.pop();
                            }
                            KeyCode::Char(c)
                                if !key.modifiers.contains(KeyModifiers::CONTROL)
                                    && !key.modifiers.contains(KeyModifiers::ALT) =>
                            {
                                app.rename_buffer.push(c);
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if app.editing_models_dir {
                        match key.code {
                            KeyCode::Enter => app.finish_edit_models_dir(),
                            KeyCode::Esc => app.cancel_edit_models_dir(),
                            KeyCode::Backspace => {
                                app.models_dir_buffer.pop();
                            }
                            KeyCode::Char(c)
                                if !key.modifiers.contains(KeyModifiers::CONTROL)
                                    && !key.modifiers.contains(KeyModifiers::ALT) =>
                            {
                                app.models_dir_buffer.push(c);
                            }
                            _ => {}
                        }
                        continue;
                    }

                    if key.modifiers.contains(KeyModifiers::CONTROL) {
                        match key.code {
                            KeyCode::Char('q') => {
                                app.should_quit = true;
                                continue;
                            }
                            KeyCode::Char('o') => {
                                app.open_picker();
                                continue;
                            }
                            KeyCode::Char('b') => {
                                app.toggle_left_panel();
                                continue;
                            }
                            KeyCode::Char('g') => {
                                app.toggle_right_panel();
                                continue;
                            }
                            KeyCode::Char('e') => {
                                app.toggle_all_messages_collapse();
                                continue;
                            }
                            KeyCode::Char('u') => {
                                app.reload_config();
                                continue;
                            }
                            KeyCode::Char('p') => {
                                app.start_edit_models_dir();
                                continue;
                            }
                            KeyCode::Char('l') => {
                                app.clear_chat();
                                continue;
                            }
                            KeyCode::Char('h') => {
                                app.toggle_history();
                                continue;
                            }
                            KeyCode::Char('n') => {
                                app.new_session(None);
                                continue;
                            }
                            KeyCode::Char('d') => {
                                app.close_session();
                                continue;
                            }
                            KeyCode::Char('r') => {
                                app.start_rename();
                                continue;
                            }
                            KeyCode::Char('t') => {
                                app.new_terminal();
                                continue;
                            }
                            KeyCode::Char('w') => {
                                app.close_terminal();
                                continue;
                            }
                            KeyCode::Char(']') => {
                                app.next_terminal();
                                continue;
                            }
                            _ => {}
                        }
                    }

                    if key.code == KeyCode::F(2) {
                        app.start_rename();
                        continue;
                    }

                    match key.code {
                        KeyCode::Tab => {
                            app.focus = match (app.center_tab, app.focus) {
                                (CenterTab::LlmTerminal, FocusPane::Sessions) => FocusPane::Center,
                                (CenterTab::LlmTerminal, FocusPane::Center) => FocusPane::System,
                                (CenterTab::LlmTerminal, FocusPane::System) => FocusPane::Models,
                                (CenterTab::LlmTerminal, FocusPane::Models) => FocusPane::Terminal,
                                (CenterTab::LlmTerminal, _) => FocusPane::Sessions,

                                (CenterTab::Editor, FocusPane::Sessions) => FocusPane::Dir,
                                (CenterTab::Editor, FocusPane::Dir) => FocusPane::Center,
                                (CenterTab::Editor, FocusPane::Center) => FocusPane::System,
                                (CenterTab::Editor, FocusPane::System) => FocusPane::Models,
                                (CenterTab::Editor, FocusPane::Models) => FocusPane::EditorChat,
                                (CenterTab::Editor, FocusPane::EditorChat) => FocusPane::Terminal,
                                (CenterTab::Editor, FocusPane::Terminal) => FocusPane::Sessions,
                            };
                        }
                        KeyCode::Char('1')
                            if app.focus != FocusPane::Center
                                && app.focus != FocusPane::Terminal
                                && app.focus != FocusPane::EditorChat =>
                        {
                            app.center_tab = CenterTab::LlmTerminal;
                            app.focus = FocusPane::Center;
                        }
                        KeyCode::Char('2')
                            if app.focus != FocusPane::Center
                                && app.focus != FocusPane::Terminal
                                && app.focus != FocusPane::EditorChat =>
                        {
                            app.center_tab = CenterTab::Editor;
                            app.focus = FocusPane::Center;
                        }
                        _ => match app.focus {
                            FocusPane::Sessions => match key.code {
                                KeyCode::Up => {
                                    let vis = app.visible_session_indices();
                                    if let Some(pos) =
                                        vis.iter().position(|&i| i == app.selected_session)
                                    {
                                        if pos > 0 {
                                            app.selected_session = vis[pos - 1];
                                            app.sync_device_from_session();
                                            if pos - 1 < app.sessions_scroll {
                                                app.sessions_scroll = pos - 1;
                                            }
                                            app.auto_scroll = true;
                                        }
                                    }
                                }
                                KeyCode::Down => {
                                    let vis = app.visible_session_indices();
                                    let vis_h =
                                        app.rects.sessions.height.saturating_sub(2) as usize;
                                    if let Some(pos) =
                                        vis.iter().position(|&i| i == app.selected_session)
                                    {
                                        if pos + 1 < vis.len() {
                                            app.selected_session = vis[pos + 1];
                                            app.sync_device_from_session();
                                            if vis_h > 0 && pos + 1 >= app.sessions_scroll + vis_h {
                                                app.sessions_scroll = (pos + 1) + 1 - vis_h;
                                            }
                                            app.auto_scroll = true;
                                        }
                                    }
                                }
                                _ => {}
                            },
                            FocusPane::Dir => match key.code {
                                KeyCode::Up => {
                                    app.selected_dir_idx = app.selected_dir_idx.saturating_sub(1);
                                    if app.selected_dir_idx < app.dir_scroll {
                                        app.dir_scroll = app.selected_dir_idx;
                                    }
                                }
                                KeyCode::Down => {
                                    let vis_h = app.rects.dir.height.saturating_sub(2) as usize;
                                    if app.selected_dir_idx + 1 < app.dir_entries.len() {
                                        app.selected_dir_idx += 1;
                                        if vis_h > 0
                                            && app.selected_dir_idx >= app.dir_scroll + vis_h
                                        {
                                            app.dir_scroll = app.selected_dir_idx + 1 - vis_h;
                                        }
                                    }
                                }
                                KeyCode::Enter => {
                                    app.activate_dir_entry(app.selected_dir_idx);
                                }
                                _ => {}
                            },
                            FocusPane::EditorChat => match key.code {
                                KeyCode::Enter => app.submit_editor_chat(),
                                KeyCode::Backspace => app.editor_chat_input_backspace(),
                                KeyCode::Delete => app.editor_chat_input_delete(),
                                KeyCode::Left => app.editor_chat_cursor_left(),
                                KeyCode::Right => app.editor_chat_cursor_right(),
                                KeyCode::Home => app.editor_chat_cursor_home(),
                                KeyCode::End => app.editor_chat_cursor_end(),
                                KeyCode::Up => {
                                    app.editor_chat_auto_scroll = false;
                                    app.editor_chat_scroll =
                                        app.editor_chat_scroll.saturating_sub(2);
                                }
                                KeyCode::Down => {
                                    app.editor_chat_auto_scroll = false;
                                    app.editor_chat_scroll =
                                        app.editor_chat_scroll.saturating_add(2);
                                }
                                KeyCode::Char(c) => app.editor_chat_input_insert(c),
                                _ => {}
                            },
                            FocusPane::Terminal => {
                                let term = &mut app.terminals[app.active_terminal];
                                match key.code {
                                    KeyCode::Enter => term.run_input(),
                                    KeyCode::Backspace => {
                                        term.input.pop();
                                    }
                                    KeyCode::PageUp => {
                                        term.scroll = term.scroll.saturating_add(5);
                                    }
                                    KeyCode::PageDown => {
                                        term.scroll = term.scroll.saturating_sub(5);
                                    }
                                    KeyCode::Char(c) => term.input.push(c),
                                    _ => {}
                                }
                            }
                            FocusPane::Center => match app.center_tab {
                                CenterTab::LlmTerminal => match key.code {
                                    KeyCode::Enter => app.submit_chat(),
                                    KeyCode::Backspace => app.chat_input_backspace(),
                                    KeyCode::Delete => app.chat_input_delete(),
                                    KeyCode::Left => app.chat_cursor_left(),
                                    KeyCode::Right => app.chat_cursor_right(),
                                    KeyCode::Home => app.chat_cursor_home(),
                                    KeyCode::End => app.chat_cursor_end(),
                                    KeyCode::Up => app.scroll_up(2),
                                    KeyCode::Down => app.scroll_down(2),
                                    KeyCode::PageUp => app.scroll_up(10),
                                    KeyCode::PageDown => app.scroll_down(10),
                                    KeyCode::Char(c) => app.chat_input_insert(c),
                                    _ => {}
                                },
                                CenterTab::Editor => {
                                    if app.opened_file.is_some() {
                                        match key.code {
                                            KeyCode::Enter => app.editor.newline(),
                                            KeyCode::Backspace => app.editor.backspace(),
                                            KeyCode::Left => {
                                                if app.editor.cursor_x > 0 {
                                                    app.editor.cursor_x -= 1;
                                                }
                                            }
                                            KeyCode::Right => {
                                                let line_len =
                                                    app.editor.lines[app.editor.cursor_y].len();
                                                if app.editor.cursor_x < line_len {
                                                    app.editor.cursor_x += 1;
                                                }
                                            }
                                            KeyCode::Up => {
                                                if app.editor.cursor_y > 0 {
                                                    app.editor.cursor_y -= 1;
                                                    let line_len =
                                                        app.editor.lines[app.editor.cursor_y].len();
                                                    app.editor.cursor_x =
                                                        app.editor.cursor_x.min(line_len);
                                                }
                                            }
                                            KeyCode::Down => {
                                                if app.editor.cursor_y + 1 < app.editor.lines.len()
                                                {
                                                    app.editor.cursor_y += 1;
                                                    let line_len =
                                                        app.editor.lines[app.editor.cursor_y].len();
                                                    app.editor.cursor_x =
                                                        app.editor.cursor_x.min(line_len);
                                                }
                                            }
                                            KeyCode::Char(c) => app.editor.insert_char(c),
                                            _ => {}
                                        }
                                    }
                                }
                            },
                            _ => {}
                        },
                    }
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
