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

        if last_poll.elapsed() >= Duration::from_millis(1000) {
            app.stats = sysmon::poll_stats(&mut sys);
            last_poll = Instant::now();
        }

        terminal.draw(|f| ui::draw(f, &mut app))?;

        if event::poll(Duration::from_millis(80))? {
            match event::read()? {
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::Down(MouseButton::Left) => {
                        app.handle_click(mouse.column, mouse.row);
                    }
                    MouseEventKind::ScrollUp => app.scroll_up(3),
                    MouseEventKind::ScrollDown => app.scroll_down(3),
                    _ => {}
                },
                Event::Key(key) => {
                    // Prevent double keystrokes on Windows (ignore Release/Repeat events)
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    // Handle inline session rename mode
                    if app.renaming_session {
                        match key.code {
                            KeyCode::Enter => app.finish_rename(),
                            KeyCode::Esc => app.cancel_rename(),
                            KeyCode::Backspace => {
                                app.rename_buffer.pop();
                            }
                            KeyCode::Char(c) => app.rename_buffer.push(c),
                            _ => {}
                        }
                        continue;
                    }

                    // Handle inline models_dir path input mode
                    if app.editing_models_dir {
                        match key.code {
                            KeyCode::Enter => app.finish_edit_models_dir(),
                            KeyCode::Esc => app.cancel_edit_models_dir(),
                            KeyCode::Backspace => {
                                app.models_dir_buffer.pop();
                            }
                            KeyCode::Char(c) => app.models_dir_buffer.push(c),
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
                            app.focus = match app.focus {
                                FocusPane::Sessions => FocusPane::Dir,
                                FocusPane::Dir => FocusPane::Center,
                                FocusPane::Center => FocusPane::System,
                                FocusPane::System => FocusPane::Models,
                                FocusPane::Models => FocusPane::Terminal,
                                FocusPane::Terminal => FocusPane::Sessions,
                            };
                        }
                        KeyCode::Char('1')
                            if app.focus != FocusPane::Center
                                && app.focus != FocusPane::Terminal =>
                        {
                            app.center_tab = CenterTab::LlmTerminal;
                            app.focus = FocusPane::Center;
                        }
                        KeyCode::Char('2')
                            if app.focus != FocusPane::Center
                                && app.focus != FocusPane::Terminal =>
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
                                            app.auto_scroll = true;
                                        }
                                    }
                                }
                                KeyCode::Down => {
                                    let vis = app.visible_session_indices();
                                    if let Some(pos) =
                                        vis.iter().position(|&i| i == app.selected_session)
                                    {
                                        if pos + 1 < vis.len() {
                                            app.selected_session = vis[pos + 1];
                                            app.auto_scroll = true;
                                        }
                                    }
                                }
                                _ => {}
                            },
                            FocusPane::Dir => match key.code {
                                KeyCode::Up => {
                                    app.selected_dir_idx = app.selected_dir_idx.saturating_sub(1);
                                }
                                KeyCode::Down => {
                                    if app.selected_dir_idx + 1 < app.dir_entries.len() {
                                        app.selected_dir_idx += 1;
                                    }
                                }
                                KeyCode::Enter => app.activate_dir_entry(app.selected_dir_idx),
                                _ => {}
                            },
                            FocusPane::Terminal => {
                                let term = &mut app.terminals[app.active_terminal];
                                match key.code {
                                    KeyCode::Enter => term.run_input(),
                                    KeyCode::Backspace => {
                                        term.input.pop();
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
                                CenterTab::Editor => match key.code {
                                    KeyCode::Enter => app.editor.newline(),
                                    KeyCode::Backspace => app.editor.backspace(),
                                    KeyCode::Left => {
                                        if app.editor.cursor_x > 0 {
                                            app.editor.cursor_x -= 1;
                                        }
                                    }
                                    KeyCode::Right => {
                                        let line_len = app.editor.lines[app.editor.cursor_y].len();
                                        if app.editor.cursor_x < line_len {
                                            app.editor.cursor_x += 1;
                                        }
                                    }
                                    KeyCode::Up => {
                                        if app.editor.cursor_y > 0 {
                                            app.editor.cursor_y -= 1;
                                            let line_len =
                                                app.editor.lines[app.editor.cursor_y].len();
                                            app.editor.cursor_x = app.editor.cursor_x.min(line_len);
                                        }
                                    }
                                    KeyCode::Down => {
                                        if app.editor.cursor_y + 1 < app.editor.lines.len() {
                                            app.editor.cursor_y += 1;
                                            let line_len =
                                                app.editor.lines[app.editor.cursor_y].len();
                                            app.editor.cursor_x = app.editor.cursor_x.min(line_len);
                                        }
                                    }
                                    KeyCode::Char(c) => app.editor.insert_char(c),
                                    _ => {}
                                },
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
