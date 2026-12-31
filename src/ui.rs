use crate::app::{App, CenterTab, FocusPane};
use crate::config::UiConfig;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, List, ListItem, Paragraph, Tabs, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, app: &mut App) {
    let cfg = app.config.clone();

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(f.area());

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(cfg.left_col_pct),
            Constraint::Percentage(cfg.center_col_pct),
            Constraint::Percentage(cfg.right_col_pct),
        ])
        .split(root[0]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(cfg.sessions_pct),
            Constraint::Percentage(cfg.dir_pct),
            Constraint::Min(cfg.terminal_min_height),
        ])
        .split(cols[0]);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(cfg.system_height),
            Constraint::Percentage(cfg.models_pct),
            Constraint::Min(cfg.status_min_height),
        ])
        .split(cols[2]);

    app.rects.sessions = left[0];
    app.rects.dir = left[1];
    app.rects.terminal = left[2];
    app.rects.system = right[0];
    app.rects.models = right[1];
    app.rects.status = right[2];

    draw_sessions(f, app, left[0], &cfg);
    draw_dir(f, app, left[1], &cfg);
    draw_terminal(f, app, left[2], &cfg);
    draw_center_panel(f, app, cols[1], &cfg);
    draw_system(f, app, right[0], &cfg);
    draw_models(f, app, right[1], &cfg);
    draw_status_panel(f, app, right[2], &cfg);
    draw_status_bar(f, &cfg, root[1]);
}

fn pane_border_style(focused: bool, cfg: &UiConfig) -> Style {
    if focused {
        Style::default().fg(UiConfig::parse_color(&cfg.focus_color, Color::Cyan))
    } else {
        Style::default().fg(UiConfig::parse_color(&cfg.border_color, Color::DarkGray))
    }
}

fn draw_sessions(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let spinner = app.spinner_char();
    let items: Vec<ListItem> = app
        .visible_session_indices()
        .into_iter()
        .map(|i| {
            let s = &app.sessions[i];
            let prefix = if s.is_thinking {
                format!("{spinner} ")
            } else if s.active {
                "● ".into()
            } else {
                "○ ".into()
            };
            let mut style = if s.is_thinking {
                Style::default().fg(Color::Yellow)
            } else if s.active {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            if i == app.selected_session {
                style = style.add_modifier(Modifier::BOLD | Modifier::REVERSED);
            }
            ListItem::new(format!("{prefix}{}", s.title)).style(style)
        })
        .collect();

    let title = if app.show_history {
        " Sessions (Ctrl+R: Rename) "
    } else {
        " Sessions (Active) "
    };

    let list = List::new(items).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Sessions, cfg)),
    );
    f.render_widget(list, area);
}

fn draw_dir(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let items: Vec<ListItem> = app
        .dir_entries
        .iter()
        .enumerate()
        .map(|(i, (name, is_dir))| {
            let icon = if *is_dir { "▸ " } else { "  " };
            let mut style = if *is_dir {
                Style::default().fg(focus_color)
            } else {
                Style::default().fg(Color::White)
            };
            if i == app.selected_dir_idx && app.focus == FocusPane::Dir {
                style = style.add_modifier(Modifier::BOLD | Modifier::REVERSED);
            }
            ListItem::new(format!("{icon}{name}")).style(style)
        })
        .collect();

    let dir_name = app
        .current_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("/");

    let list = List::new(items).block(
        Block::default()
            .title(format!(" Dir: {dir_name} "))
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Dir, cfg)),
    );
    f.render_widget(list, area);
}

fn draw_models(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);
    let active_model = app.active_model().to_string();
    let active_color = if active_model == "None" {
        Color::DarkGray
    } else {
        Color::White
    };

    let mut items: Vec<ListItem> = vec![ListItem::new(Line::from(vec![
        Span::styled(
            "● ACTIVE: ",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            active_model.clone(),
            Style::default()
                .fg(active_color)
                .add_modifier(Modifier::BOLD),
        ),
    ]))];

    if app.models.is_empty() {
        items.push(ListItem::new("No models found.").style(Style::default().fg(Color::DarkGray)));
        items.push(
            ListItem::new(format!("{}", app.config.resolved_models_dir().display()))
                .style(Style::default().fg(Color::DarkGray)),
        );
    } else {
        for m in &app.models {
            let is_active = m.name == active_model;
            let prefix = if is_active { "★ " } else { "• " };
            let style = if is_active {
                Style::default().fg(accent)
            } else {
                Style::default().fg(Color::White)
            };
            items.push(
                ListItem::new(format!("{prefix}{} ({:.1}G)", m.name, m.size_gb)).style(style),
            );
        }
    }

    let list = List::new(items).block(
        Block::default()
            .title(" Models (Ctrl+P: Dir) ")
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Models, cfg)),
    );
    f.render_widget(list, area);
}

fn draw_status_panel(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);

    let ollama_span = if app.ollama_online {
        Span::styled(
            "ONLINE",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            "OFFLINE",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )
    };

    let think_span = if app.current_is_thinking() {
        Span::styled(
            format!("{} Thinking...", app.spinner_char()),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled("Idle", Style::default().fg(focus_color))
    };

    let session_title = app
        .current_session()
        .map(|s| s.title.clone())
        .unwrap_or_default();

    let lines = vec![
        Line::from(vec![Span::raw("Ollama:   "), ollama_span]),
        Line::from(format!("Session:  {session_title}")),
        Line::from(vec![
            Span::raw("Model:    "),
            Span::styled(
                app.active_model().to_string(),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![Span::raw("State:    "), think_span]),
        Line::from(format!(
            "Budget:   {}L | Cap {}G",
            app.gpu_layers, app.ram_limit_gb
        )),
        Line::from(vec![
            Span::raw("Last:     "),
            Span::styled(
                app.current_status().to_string(),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
    ];

    let p = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .title(" Status ")
            .borders(Borders::ALL)
            .border_style(pane_border_style(false, cfg)),
    );
    f.render_widget(p, area);
}

fn draw_terminal(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(area);

    let term = &app.terminals[app.active_terminal];
    let term_count = app.terminals.len();

    let header_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(chunks[0]);

    app.rects.term_new_btn = header_cols[1];
    app.rects.term_next_btn = header_cols[2];

    let title_style = if app.focus == FocusPane::Terminal {
        Style::default()
            .fg(focus_color)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };

    f.render_widget(
        Paragraph::new(format!(
            " {} ({}/{})",
            term.title,
            app.active_terminal + 1,
            term_count
        ))
        .style(title_style),
        header_cols[0],
    );
    f.render_widget(
        Paragraph::new("[+]").style(Style::default().fg(Color::Black).bg(accent)),
        header_cols[1],
    );
    f.render_widget(
        Paragraph::new("[⇄]").style(Style::default().fg(Color::Black).bg(focus_color)),
        header_cols[2],
    );

    f.render_widget(Clear, chunks[1]);

    let inner_w = chunks[1].width.saturating_sub(2).max(1) as usize;
    let inner_h = chunks[1].height.saturating_sub(1) as usize;

    let mut wrapped_lines: Vec<Line> = Vec::new();
    for raw in &term.output {
        if raw.is_empty() {
            wrapped_lines.push(Line::from(""));
            continue;
        }
        let chars: Vec<char> = raw.chars().collect();
        for chunk in chars.chunks(inner_w) {
            let s: String = chunk.iter().collect();
            wrapped_lines.push(Line::from(s));
        }
    }

    let skip = wrapped_lines.len().saturating_sub(inner_h);
    let visible_lines: Vec<Line> = wrapped_lines.into_iter().skip(skip).collect();

    let out_block = Paragraph::new(visible_lines).block(
        Block::default()
            .borders(Borders::LEFT | Borders::RIGHT | Borders::TOP)
            .border_style(pane_border_style(app.focus == FocusPane::Terminal, cfg)),
    );
    f.render_widget(out_block, chunks[1]);

    f.render_widget(Clear, chunks[2]);
    let max_input_w = chunks[2].width.saturating_sub(4).max(1) as usize;
    let display_input: String = term
        .input
        .chars()
        .rev()
        .take(max_input_w)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let input_widget = Paragraph::new(format!("$ {display_input}")).block(
        Block::default()
            .title(" Shell ")
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Terminal, cfg)),
    );
    f.render_widget(input_widget, chunks[2]);

    if app.focus == FocusPane::Terminal {
        let cursor_x = chunks[2]
            .x
            .saturating_add(3)
            .saturating_add(display_input.chars().count() as u16)
            .min(chunks[2].x + chunks[2].width.saturating_sub(2));
        let cursor_y = chunks[2].y.saturating_add(1);
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

fn draw_center_panel(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(3)])
        .split(area);

    app.rects.center_tabs = chunks[0];
    let half_w = chunks[0].width / 2;
    app.rects.center_tab_1 = Rect::new(chunks[0].x, chunks[0].y, half_w, chunks[0].height);
    app.rects.center_tab_2 = Rect::new(
        chunks[0].x + half_w,
        chunks[0].y,
        chunks[0].width.saturating_sub(half_w),
        chunks[0].height,
    );

    let selected_idx = match app.center_tab {
        CenterTab::LlmTerminal => 0,
        CenterTab::Editor => 1,
    };

    let tabs = Tabs::new(vec!["1: LLM Terminal", "2: Editor"])
        .select(selected_idx)
        .highlight_style(
            Style::default()
                .fg(focus_color)
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(pane_border_style(app.focus == FocusPane::Center, cfg)),
        );
    f.render_widget(tabs, chunks[0]);

    match app.center_tab {
        CenterTab::LlmTerminal => draw_chat(f, app, chunks[1], cfg),
        CenterTab::Editor => {
            app.rects.center_body = chunks[1];
            app.rects.chat_input = Rect::default();
            draw_editor(f, app, chunks[1], cfg);
        }
    }
}

fn draw_chat(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(3)])
        .split(area);

    app.rects.center_body = chunks[0];
    app.rects.chat_input = chunks[1];

    let mut lines: Vec<Line> = Vec::new();
    let is_thinking = app.current_is_thinking();
    let active_model = app.active_model().to_string();

    if let Some(session) = app.sessions.get(app.selected_session) {
        for msg in &session.messages {
            let (label, color) = match msg.role.as_str() {
                "user" => ("you> ", accent),
                "assistant" => ("llm> ", focus_color),
                _ => ("sys> ", Color::Yellow),
            };
            lines.push(Line::from(vec![
                Span::styled(
                    label,
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::raw(msg.content.clone()),
            ]));
            lines.push(Line::from(""));
        }
    }

    if is_thinking {
        lines.push(Line::from(vec![
            Span::styled(
                "llm> ",
                Style::default()
                    .fg(focus_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{} Thinking...", app.spinner_char()),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]));
    }

    let inner_width = chunks[0].width.saturating_sub(2).max(1) as usize;
    let inner_height = chunks[0].height.saturating_sub(2) as u16;
    let total_lines: u16 = lines
        .iter()
        .map(|l| {
            let len = l.width();
            if len == 0 {
                1
            } else {
                ((len + inner_width - 1) / inner_width) as u16
            }
        })
        .sum();
    let max_scroll = total_lines.saturating_sub(inner_height);

    if app.auto_scroll {
        app.chat_scroll = max_scroll;
    } else if app.chat_scroll > max_scroll {
        app.chat_scroll = max_scroll;
    }

    let history = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .scroll((app.chat_scroll, 0))
        .block(
            Block::default()
                .title(format!(" LLM Terminal ({active_model}) "))
                .borders(Borders::ALL)
                .border_style(pane_border_style(app.focus == FocusPane::Center, cfg)),
        );
    f.render_widget(history, chunks[0]);

    f.render_widget(Clear, chunks[1]);
    let (full_text, cursor_pos, prompt_title, border_style) = if app.renaming_session {
        (
            app.rename_buffer.as_str(),
            app.rename_buffer.chars().count(),
            " Rename Session (Enter: Save | Esc: Cancel) ",
            Style::default().fg(Color::Yellow),
        )
    } else if app.editing_models_dir {
        (
            app.models_dir_buffer.as_str(),
            app.models_dir_buffer.chars().count(),
            " Models Dir Path - Linux/Windows (Enter: Save | Esc: Cancel) ",
            Style::default().fg(Color::Yellow),
        )
    } else if is_thinking {
        (
            app.chat_input.as_str(),
            app.chat_cursor,
            " Prompt (This session is processing...) ",
            pane_border_style(app.focus == FocusPane::Center, cfg),
        )
    } else {
        (
            app.chat_input.as_str(),
            app.chat_cursor,
            " Prompt (Enter: Send | /models-dir | /model | /new | /rename | /close) ",
            pane_border_style(app.focus == FocusPane::Center, cfg),
        )
    };

    // Horizontal scrolling window for the prompt box
    let inner_w = chunks[1].width.saturating_sub(2).max(1) as usize;
    let total_chars = full_text.chars().count();
    let max_visible = inner_w;

    let scroll = if !app.renaming_session && !app.editing_models_dir {
        if cursor_pos < app.chat_input_scroll {
            app.chat_input_scroll = cursor_pos;
        } else if cursor_pos >= app.chat_input_scroll + max_visible {
            app.chat_input_scroll = cursor_pos.saturating_sub(max_visible - 1);
        }
        if total_chars < max_visible {
            app.chat_input_scroll = 0;
        } else if app.chat_input_scroll > total_chars - max_visible + 1 {
            app.chat_input_scroll = total_chars - max_visible + 1;
        }
        app.chat_input_scroll
    } else {
        total_chars.saturating_sub(max_visible - 1)
    };

    let visible_text: String = full_text.chars().skip(scroll).take(max_visible).collect();

    let input = Paragraph::new(visible_text).block(
        Block::default()
            .title(prompt_title)
            .borders(Borders::ALL)
            .border_style(border_style),
    );
    f.render_widget(input, chunks[1]);

    if app.focus == FocusPane::Center {
        let visual_col = cursor_pos.saturating_sub(scroll) as u16;
        let cursor_x = chunks[1]
            .x
            .saturating_add(1)
            .saturating_add(visual_col)
            .min(chunks[1].x + chunks[1].width.saturating_sub(2));
        let cursor_y = chunks[1].y.saturating_add(1);
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

fn draw_editor(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let text = app.editor.lines.join("\n");
    let p = Paragraph::new(text).block(
        Block::default()
            .title(format!(" Editor: {} ", app.editor.filename))
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Center, cfg)),
    );
    f.render_widget(p, area);

    if app.focus == FocusPane::Center {
        let x = area
            .x
            .saturating_add(1)
            .saturating_add(app.editor.cursor_x as u16)
            .min(area.x + area.width.saturating_sub(2));
        let y = area
            .y
            .saturating_add(1)
            .saturating_add(app.editor.cursor_y as u16)
            .min(area.y + area.height.saturating_sub(2));
        f.set_cursor_position((x, y));
    }
}

fn draw_system(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Min(0),
        ])
        .split(area);

    let block = Block::default()
        .title(" System ")
        .borders(Borders::ALL)
        .border_style(pane_border_style(app.focus == FocusPane::System, cfg));
    f.render_widget(block, area);

    let cpu_ratio = (app.stats.cpu_pct / 100.0).clamp(0.0, 1.0) as f64;
    f.render_widget(
        Gauge::default()
            .label(format!("CPU {:.1}%", app.stats.cpu_pct))
            .ratio(cpu_ratio)
            .gauge_style(Style::default().fg(accent)),
        inner[0],
    );

    let ram_ratio = if app.stats.ram_total_gb > 0.0 {
        (app.stats.ram_used_gb / app.stats.ram_total_gb).clamp(0.0, 1.0) as f64
    } else {
        0.0
    };
    f.render_widget(
        Gauge::default()
            .label(format!(
                "RAM {:.1}/{:.1}G",
                app.stats.ram_used_gb, app.stats.ram_total_gb
            ))
            .ratio(ram_ratio)
            .gauge_style(Style::default().fg(Color::Yellow)),
        inner[1],
    );

    let vram_ratio = if app.stats.vram_total_mb > 0 {
        (app.stats.vram_used_mb as f64 / app.stats.vram_total_mb as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    f.render_widget(
        Gauge::default()
            .label(format!(
                "VRAM {}/{}M",
                app.stats.vram_used_mb, app.stats.vram_total_mb
            ))
            .ratio(vram_ratio)
            .gauge_style(Style::default().fg(focus_color)),
        inner[2],
    );

    if inner[3].height > 0 {
        f.render_widget(
            Paragraph::new(format!(
                "Layers: {} | Cap: {}G",
                app.gpu_layers, app.ram_limit_gb
            )),
            inner[3],
        );
    }
}

fn draw_status_bar(f: &mut Frame, cfg: &UiConfig, area: Rect) {
    let fg = UiConfig::parse_color(&cfg.status_bar_fg, Color::Black);
    let bg = UiConfig::parse_color(&cfg.status_bar_bg, Color::Cyan);
    let bar = Paragraph::new(
        " Tab: Pane | Ctrl+N: New | Ctrl+D: Close | Ctrl+R: Rename | Ctrl+P: Models Dir | Ctrl+U: Reload | Ctrl+Q: Quit ",
    )
    .style(Style::default().fg(fg).bg(bg));
    f.render_widget(bar, area);
}
