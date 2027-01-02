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

    let left_constraint = if app.left_collapsed {
        Constraint::Length(6)
    } else {
        Constraint::Percentage(cfg.left_col_pct)
    };
    let right_constraint = if app.right_collapsed {
        Constraint::Length(3)
    } else {
        Constraint::Percentage(cfg.right_col_pct)
    };

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            left_constraint,
            Constraint::Length(1),
            Constraint::Min(20),
            Constraint::Length(1),
            right_constraint,
        ])
        .split(root[0]);

    let (left_area, left_rail, center_area, right_rail, right_area) =
        (cols[0], cols[1], cols[2], cols[3], cols[4]);

    if app.left_collapsed {
        app.rects.sessions = Rect::default();
        app.rects.dir = Rect::default();
        app.rects.terminal = Rect::default();
        draw_left_collapsed(f, app, left_area, &cfg);
    } else if app.center_tab == CenterTab::LlmTerminal {
        let left = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(40), Constraint::Min(8)])
            .split(left_area);

        app.rects.sessions = left[0];
        app.rects.dir = Rect::default();
        app.rects.terminal = left[1];

        draw_sessions(f, app, left[0], &cfg);
        draw_terminal(f, app, left[1], &cfg);
    } else {
        let left = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(25),
                Constraint::Percentage(45),
                Constraint::Min(8),
            ])
            .split(left_area);

        app.rects.sessions = left[0];
        app.rects.dir = left[1];
        app.rects.terminal = left[2];

        draw_sessions(f, app, left[0], &cfg);
        draw_dir(f, app, left[1], &cfg);
        draw_terminal(f, app, left[2], &cfg);
    }

    draw_panel_rail(
        f,
        left_rail,
        app.left_collapsed,
        true,
        &cfg,
        &mut app.rects.left_toggle_btn,
    );
    draw_panel_rail(
        f,
        right_rail,
        app.right_collapsed,
        false,
        &cfg,
        &mut app.rects.right_toggle_btn,
    );

    draw_center_panel(f, app, center_area, &cfg);

    if app.right_collapsed {
        app.rects.system = Rect::default();
        app.rects.system_host_row = Rect::default();
        app.rects.models = Rect::default();
        app.rects.status = Rect::default();
        app.rects.editor_chat = Rect::default();
        app.rects.editor_chat_input = Rect::default();
        draw_right_collapsed(f, right_area, &cfg);
    } else if app.center_tab == CenterTab::LlmTerminal {
        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(cfg.system_height),
                Constraint::Percentage(cfg.models_pct),
                Constraint::Min(cfg.status_min_height),
            ])
            .split(right_area);

        app.rects.system = right[0];
        app.rects.models = right[1];
        app.rects.status = right[2];
        app.rects.editor_chat = Rect::default();
        app.rects.editor_chat_input = Rect::default();

        draw_system(f, app, right[0], &cfg);
        draw_models(f, app, right[1], &cfg);
        draw_status_panel(f, app, right[2], &cfg);
    } else {
        let right = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(cfg.system_height),
                Constraint::Percentage(30),
                Constraint::Min(10),
            ])
            .split(right_area);

        app.rects.system = right[0];
        app.rects.models = right[1];
        app.rects.status = Rect::default();

        draw_system(f, app, right[0], &cfg);
        draw_models(f, app, right[1], &cfg);
        draw_editor_chat(f, app, right[2], &cfg);
    }

    draw_status_bar(f, &cfg, root[1]);

    if app.picker.open {
        draw_file_picker(f, app, &cfg);
    }
}

fn draw_panel_rail(
    f: &mut Frame,
    area: Rect,
    collapsed: bool,
    is_left: bool,
    cfg: &UiConfig,
    out_rect: &mut Rect,
) {
    let border_color = UiConfig::parse_color(&cfg.border_color, Color::DarkGray);
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let mid_y = area.y + area.height / 2;

    *out_rect = Rect::new(
        area.x,
        mid_y.saturating_sub(1),
        area.width,
        3.min(area.height),
    );

    let glyph = match (is_left, collapsed) {
        (true, false) => "◀",
        (true, true) => "▶",
        (false, false) => "▶",
        (false, true) => "◀",
    };

    let mut rail_lines = Vec::with_capacity(area.height as usize);
    for y in area.y..area.y + area.height {
        if y == mid_y {
            rail_lines.push(Line::from(Span::styled(
                glyph,
                Style::default()
                    .fg(focus_color)
                    .add_modifier(Modifier::BOLD),
            )));
        } else {
            rail_lines.push(Line::from(Span::styled(
                "│",
                Style::default().fg(border_color),
            )));
        }
    }

    f.render_widget(Paragraph::new(rail_lines), area);
}

fn draw_left_collapsed(f: &mut Frame, app: &App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);

    let active_short = app
        .current_session()
        .map(|s| {
            if let Some(num) = s.title.strip_prefix("Session ") {
                format!("S{}", num.trim())
            } else {
                s.title.chars().take(4).collect()
            }
        })
        .unwrap_or_else(|| "—".into());

    let indicator = if app.current_is_thinking() {
        Span::styled(
            format!("{} ", app.spinner_char()),
            Style::default().fg(Color::Yellow),
        )
    } else {
        Span::styled("● ", Style::default().fg(accent))
    };

    let p = Paragraph::new(vec![
        Line::from(vec![indicator]),
        Line::from(Span::styled(
            active_short,
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(pane_border_style(false, cfg)),
    );
    f.render_widget(p, area);
}

fn draw_right_collapsed(f: &mut Frame, area: Rect, cfg: &UiConfig) {
    f.render_widget(
        Block::default()
            .borders(Borders::LEFT)
            .border_style(pane_border_style(false, cfg)),
        area,
    );
}

fn pane_border_style(focused: bool, cfg: &UiConfig) -> Style {
    if focused {
        Style::default().fg(UiConfig::parse_color(&cfg.focus_color, Color::Cyan))
    } else {
        Style::default().fg(UiConfig::parse_color(&cfg.border_color, Color::DarkGray))
    }
}

fn draw_sessions(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let spinner = app.spinner_char();
    let vis = app.visible_session_indices();
    let inner_h = area.height.saturating_sub(2) as usize;

    let max_scroll = vis.len().saturating_sub(inner_h.max(1));
    if app.sessions_scroll > max_scroll {
        app.sessions_scroll = max_scroll;
    }

    let items: Vec<ListItem> = vis
        .into_iter()
        .skip(app.sessions_scroll)
        .take(inner_h.max(1))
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
        format!(" Sessions ({}/{}) ", app.sessions.len(), cfg.max_sessions)
    } else {
        " Sessions (Active) ".to_string()
    };

    let list = List::new(items).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Sessions, cfg)),
    );
    f.render_widget(list, area);
}

fn draw_dir(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);

    let title = if let Some(ref folder) = app.opened_folder {
        let name = folder
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| folder.display().to_string());
        format!(" Dir: {name} ")
    } else {
        " Dir (Empty - Ctrl+O) ".to_string()
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(pane_border_style(app.focus == FocusPane::Dir, cfg));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    if app.dir_entries.is_empty() {
        f.render_widget(
            Paragraph::new("No folder opened.\nPress Ctrl+O or click [Open File/Dir].")
                .style(Style::default().fg(Color::DarkGray))
                .wrap(Wrap { trim: true }),
            inner,
        );
        return;
    }

    let inner_h = inner.height as usize;
    let max_scroll = app.dir_entries.len().saturating_sub(inner_h.max(1));
    if app.dir_scroll > max_scroll {
        app.dir_scroll = max_scroll;
    }

    let items: Vec<ListItem> = app
        .dir_entries
        .iter()
        .enumerate()
        .skip(app.dir_scroll)
        .take(inner_h.max(1))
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

    f.render_widget(List::new(items), inner);
}

fn draw_models(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);
    let active_model = app.active_model().to_string();
    let active_color = if active_model == "None" {
        Color::DarkGray
    } else {
        Color::White
    };

    let inner_h = area.height.saturating_sub(2) as usize;
    let list_h = inner_h.saturating_sub(1).max(1);
    let max_scroll = app.models.len().saturating_sub(list_h);
    if app.models_scroll > max_scroll {
        app.models_scroll = max_scroll;
    }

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
        for m in app.models.iter().skip(app.models_scroll).take(list_h) {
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

fn draw_status_panel(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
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

    let inner_h = area.height.saturating_sub(2);
    let max_scroll = (lines.len() as u16).saturating_sub(inner_h);
    if app.status_scroll > max_scroll {
        app.status_scroll = max_scroll;
    }

    let p = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .scroll((app.status_scroll, 0))
        .block(
            Block::default()
                .title(" Status ")
                .borders(Borders::ALL)
                .border_style(pane_border_style(false, cfg)),
        );
    f.render_widget(p, area);
}

fn draw_editor_chat(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(3)])
        .split(area);

    app.rects.editor_chat = chunks[0];
    app.rects.editor_chat_input = chunks[1];

    let inner_w = chunks[0].width.saturating_sub(2).max(1) as usize;
    let inner_h = chunks[0].height.saturating_sub(2);
    let content_w = inner_w.saturating_sub(2).max(1);

    let mut lines: Vec<Line> = Vec::new();
    for m in &app.editor_chat_messages {
        let (badge, tint) = match m.role.as_str() {
            "user" => (" YOU ", accent),
            "assistant" => (" AI ", focus_color),
            _ => (" SYS ", Color::Yellow),
        };

        lines.push(Line::from(Span::styled(
            badge,
            Style::default()
                .fg(Color::Black)
                .bg(tint)
                .add_modifier(Modifier::BOLD),
        )));

        let rail_style = Style::default().fg(tint);
        for raw_line in m.content.lines() {
            let trimmed = raw_line.trim();
            if trimmed == "---" || trimmed == "***" {
                let rule = "─".repeat(content_w.min(40));
                lines.push(Line::from(vec![
                    Span::styled("│ ", rail_style),
                    Span::styled(rule, Style::default().fg(Color::DarkGray)),
                ]));
            } else if trimmed.starts_with("```") {
                lines.push(Line::from(vec![
                    Span::styled("│ ", rail_style),
                    Span::styled(raw_line.to_string(), Style::default().fg(Color::DarkGray)),
                ]));
            } else {
                let md_spans = parse_markdown_line(raw_line, tint);
                for row_spans in wrap_spans(md_spans, content_w) {
                    let mut full = vec![Span::styled("│ ", rail_style)];
                    full.extend(row_spans);
                    lines.push(Line::from(full));
                }
            }
        }
        lines.push(Line::from(""));
    }

    if app.editor_chat_thinking {
        lines.push(Line::from(vec![
            Span::styled(
                " AI ",
                Style::default()
                    .fg(Color::Black)
                    .bg(focus_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {} Thinking...", app.spinner_char()),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]));
    }

    let max_scroll = (lines.len() as u16).saturating_sub(inner_h);
    if app.editor_chat_auto_scroll {
        app.editor_chat_scroll = max_scroll;
    } else if app.editor_chat_scroll > max_scroll {
        app.editor_chat_scroll = max_scroll;
    }

    let ctx_badge = if app.editor_folder_context {
        "ALL FILES"
    } else {
        "FILE"
    };
    let history = Paragraph::new(lines)
        .scroll((app.editor_chat_scroll, 0))
        .block(
            Block::default()
                .title(format!(" Editor AI [{ctx_badge}] "))
                .borders(Borders::ALL)
                .border_style(pane_border_style(app.focus == FocusPane::EditorChat, cfg)),
        );
    f.render_widget(history, chunks[0]);

    f.render_widget(Clear, chunks[1]);
    let max_visible = chunks[1].width.saturating_sub(2).max(1) as usize;
    let total_chars = app.editor_chat_input.chars().count();
    let cursor_pos = app.editor_chat_cursor.min(total_chars);

    if cursor_pos < app.editor_chat_input_scroll {
        app.editor_chat_input_scroll = cursor_pos;
    } else if cursor_pos >= app.editor_chat_input_scroll + max_visible {
        app.editor_chat_input_scroll = cursor_pos.saturating_sub(max_visible - 1);
    }
    if total_chars < max_visible {
        app.editor_chat_input_scroll = 0;
    } else if app.editor_chat_input_scroll > total_chars - max_visible + 1 {
        app.editor_chat_input_scroll = total_chars - max_visible + 1;
    }

    let visible_text: String = app
        .editor_chat_input
        .chars()
        .skip(app.editor_chat_input_scroll)
        .take(max_visible)
        .collect();

    let input = Paragraph::new(visible_text).block(
        Block::default()
            .title(" Ask about code (/context-all) ")
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::EditorChat, cfg)),
    );
    f.render_widget(input, chunks[1]);

    if app.focus == FocusPane::EditorChat {
        let visual_col = cursor_pos.saturating_sub(app.editor_chat_input_scroll) as u16;
        let x = chunks[1]
            .x
            .saturating_add(1)
            .saturating_add(visual_col)
            .min(chunks[1].x + chunks[1].width.saturating_sub(2));
        f.set_cursor_position((x, chunks[1].y.saturating_add(1)));
    }
}

fn draw_file_picker(f: &mut Frame, app: &mut App, cfg: &UiConfig) {
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    let area = f.area();
    let popup = Rect::new(
        area.width / 6,
        area.height / 6,
        (area.width * 2) / 3,
        (area.height * 2) / 3,
    );

    f.render_widget(Clear, popup);

    let items: Vec<ListItem> = app
        .picker
        .entries
        .iter()
        .enumerate()
        .skip(app.picker.scroll)
        .take(popup.height.saturating_sub(2) as usize)
        .map(|(i, (name, is_dir))| {
            let icon = if *is_dir { "▸ " } else { "  " };
            let mut style = if *is_dir {
                Style::default().fg(focus_color)
            } else {
                Style::default().fg(Color::White)
            };
            if i == app.picker.selected {
                style = style.add_modifier(Modifier::BOLD | Modifier::REVERSED);
            }
            ListItem::new(format!("{icon}{name}")).style(style)
        })
        .collect();

    let cwd_str = app.picker.cwd.display().to_string();
    let max_path_w = popup.width.saturating_sub(18) as usize;
    let short_cwd: String = if cwd_str.chars().count() > max_path_w && max_path_w > 3 {
        let tail: String = cwd_str
            .chars()
            .rev()
            .take(max_path_w - 3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("...{tail}")
    } else {
        cwd_str
    };

    f.render_widget(
        List::new(items).block(
            Block::default()
                .title(format!(" Open: {short_cwd} "))
                .title_bottom(" Enter: Open | f/Space: Select Dir | Esc: Cancel ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(focus_color)),
        ),
        popup,
    );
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

    let term_count = app.terminals.len();
    let term = &mut app.terminals[app.active_terminal];

    let header_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(chunks[0]);

    app.rects.term_new_btn = header_cols[1];
    app.rects.term_next_btn = header_cols[2];
    app.rects.term_close_btn = header_cols[3];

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
    f.render_widget(
        Paragraph::new("[x]").style(Style::default().fg(Color::Black).bg(Color::Red)),
        header_cols[3],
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

    let max_term_scroll = wrapped_lines.len().saturating_sub(inner_h) as u16;
    if term.scroll > max_term_scroll {
        term.scroll = max_term_scroll;
    }
    let skip = wrapped_lines
        .len()
        .saturating_sub(inner_h + term.scroll as usize);
    let visible_lines: Vec<Line> = wrapped_lines.into_iter().skip(skip).take(inner_h).collect();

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

    let tabs = Tabs::new(vec!["1: LLM Terminal", "2: LLM Code Editor"])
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
        CenterTab::LlmTerminal => {
            app.rects.open_picker_btn = Rect::default();
            app.rects.launch_ext_editor_btn = Rect::default();
            draw_chat(f, app, chunks[1], cfg);
        }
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
    app.chat_header_rows.clear();

    let mut lines: Vec<Line> = Vec::new();
    let mut header_line_indices: Vec<(usize, usize)> = Vec::new();

    let is_thinking = app.current_is_thinking();
    let active_model = app.active_model().to_string();
    let inner_width = chunks[0].width.saturating_sub(2).max(1) as usize;
    let inner_height = chunks[0].height.saturating_sub(2) as u16;

    if let Some(session) = app.sessions.get(app.selected_session) {
        for (msg_idx, msg) in session.messages.iter().enumerate() {
            let (label, fg_badge, body_tint) = match msg.role.as_str() {
                "user" => (" YOU ", Color::Black, accent),
                "assistant" => (" LLM ", Color::Black, focus_color),
                _ => (" SYS ", Color::Black, Color::Yellow),
            };

            let collapsed = app.is_message_collapsed(msg_idx);
            let arrow = if collapsed { "▶" } else { "▼" };
            let raw_lines: Vec<&str> = msg.content.lines().collect();
            let line_count = raw_lines.len().max(1);

            let header_idx = lines.len();
            header_line_indices.push((header_idx, msg_idx));

            let header_style = Style::default()
                .fg(fg_badge)
                .bg(body_tint)
                .add_modifier(Modifier::BOLD);

            let prefix_len = 3 + 1 + label.chars().count();
            let max_meta_w = inner_width.saturating_sub(prefix_len);
            let meta = if collapsed {
                let raw_preview = raw_lines.first().copied().unwrap_or("").trim();
                let suffix = format!("… ({line_count} lines)");
                let preview_budget = max_meta_w.saturating_sub(suffix.chars().count() + 1);
                let preview: String = raw_preview.chars().take(preview_budget).collect();
                if max_meta_w > suffix.chars().count() + 2 {
                    format!(" {preview}{suffix}")
                } else {
                    String::new()
                }
            } else {
                String::new()
            };

            lines.push(Line::from(vec![
                Span::styled(format!("[{arrow}]"), Style::default().fg(body_tint)),
                Span::raw(" "),
                Span::styled(label, header_style),
                Span::styled(meta, Style::default().fg(Color::DarkGray)),
            ]));

            if !collapsed {
                let rail_text = "│ ";
                let rail_style = Style::default().fg(body_tint);
                let content_w = inner_width.saturating_sub(2).max(1);

                for line in raw_lines {
                    let trimmed = line.trim();
                    if trimmed == "---" || trimmed == "***" {
                        let rule = "─".repeat(content_w.min(40));
                        lines.push(Line::from(vec![
                            Span::styled(rail_text, rail_style),
                            Span::styled(rule, Style::default().fg(Color::DarkGray)),
                        ]));
                    } else {
                        let md_spans = parse_markdown_line(line, body_tint);
                        let wrapped = wrap_spans(md_spans, content_w);
                        for row_spans in wrapped {
                            let mut full = vec![Span::styled(rail_text, rail_style)];
                            full.extend(row_spans);
                            lines.push(Line::from(full));
                        }
                    }
                }
            }

            lines.push(Line::from(""));
        }
    }

    if is_thinking {
        lines.push(Line::from(vec![
            Span::styled(
                " LLM ",
                Style::default()
                    .fg(Color::Black)
                    .bg(focus_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {} Thinking...", app.spinner_char()),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]));
    }

    let total_lines = lines.len() as u16;
    let max_scroll = total_lines.saturating_sub(inner_height);

    if app.auto_scroll {
        app.chat_scroll = max_scroll;
    } else if app.chat_scroll > max_scroll {
        app.chat_scroll = max_scroll;
    }

    let view_top = chunks[0].y.saturating_add(1);
    for (line_idx, msg_idx) in header_line_indices {
        let abs_y = line_idx as u16;
        if abs_y >= app.chat_scroll && abs_y < app.chat_scroll.saturating_add(inner_height) {
            let screen_y = view_top.saturating_add(abs_y - app.chat_scroll);
            app.chat_header_rows.push((screen_y, msg_idx));
        }
    }

    let history = Paragraph::new(lines).scroll((app.chat_scroll, 0)).block(
        Block::default()
            .title(format!(
                " LLM Terminal ({active_model}) — Ctrl+E: Fold All "
            ))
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
            " Prompt (Enter: Send | /help | /tricks | /models-dir | /model | /new) ",
            pane_border_style(app.focus == FocusPane::Center, cfg),
        )
    };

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

fn parse_markdown_line(line: &str, heading_color: Color) -> Vec<Span<'static>> {
    let trimmed = line.trim_start();

    if trimmed.starts_with('#') {
        return vec![Span::styled(
            trimmed.trim_start_matches('#').trim().to_string(),
            Style::default()
                .fg(heading_color)
                .add_modifier(Modifier::BOLD),
        )];
    }

    let mut spans = Vec::new();
    let mut bold = false;
    for part in line.split("**") {
        if !part.is_empty() {
            let style = if bold {
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            spans.push(Span::styled(part.to_string(), style));
        }
        bold = !bold;
    }

    if spans.is_empty() {
        spans.push(Span::raw(""));
    }
    spans
}

fn wrap_spans(spans: Vec<Span<'static>>, max_width: usize) -> Vec<Vec<Span<'static>>> {
    if max_width == 0 {
        return vec![spans];
    }

    let mut rows: Vec<Vec<Span<'static>>> = Vec::new();
    let mut current_row: Vec<Span<'static>> = Vec::new();
    let mut current_w = 0usize;

    let push_chunk = |row: &mut Vec<Span<'static>>, text: String, style: Style| {
        if !text.is_empty() {
            row.push(Span::styled(text, style));
        }
    };

    for span in spans {
        let style = span.style;
        let mut buf = String::new();

        for ch in span.content.chars() {
            if current_w >= max_width {
                push_chunk(&mut current_row, buf, style);
                buf = String::new();
                rows.push(current_row);
                current_row = Vec::new();
                current_w = 0;
            }
            buf.push(ch);
            current_w += 1;
        }
        push_chunk(&mut current_row, buf, style);
    }

    if !current_row.is_empty() || rows.is_empty() {
        rows.push(current_row);
    }
    rows
}

fn draw_editor(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(area);

    let open_label = " [Open File/Dir (Ctrl+O)] ";
    let edit_label = format!(" [Edit in {}] ", app.config.editor_cmd);
    let bar_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(open_label.chars().count() as u16),
            Constraint::Length(1),
            Constraint::Length(edit_label.chars().count() as u16),
            Constraint::Min(0),
        ])
        .split(chunks[0]);

    app.rects.open_picker_btn = bar_cols[0];
    app.rects.launch_ext_editor_btn = bar_cols[2];

    f.render_widget(
        Paragraph::new(open_label).style(
            Style::default()
                .fg(Color::Black)
                .bg(focus_color)
                .add_modifier(Modifier::BOLD),
        ),
        bar_cols[0],
    );
    f.render_widget(
        Paragraph::new(edit_label).style(if app.opened_file.is_some() {
            Style::default()
                .fg(Color::Black)
                .bg(accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        }),
        bar_cols[2],
    );

    if app.opened_file.is_none() {
        app.rects.center_body = chunks[1];
        f.render_widget(
            Paragraph::new(
                "No file open.\n\nClick [Open File/Dir (Ctrl+O)] to pick a file or folder.",
            )
            .style(Style::default().fg(Color::DarkGray))
            .block(
                Block::default()
                    .title(" Editor ")
                    .borders(Borders::ALL)
                    .border_style(pane_border_style(app.focus == FocusPane::Center, cfg)),
            ),
            chunks[1],
        );
        return;
    }

    let text = app.editor.lines.join("\n");
    let p = Paragraph::new(text).block(
        Block::default()
            .title(format!(" Editor: {} ", app.editor.filename))
            .borders(Borders::ALL)
            .border_style(pane_border_style(app.focus == FocusPane::Center, cfg)),
    );
    f.render_widget(p, chunks[1]);

    if app.focus == FocusPane::Center {
        let x = chunks[1]
            .x
            .saturating_add(1)
            .saturating_add(app.editor.cursor_x as u16)
            .min(chunks[1].x + chunks[1].width.saturating_sub(2));
        let y = chunks[1]
            .y
            .saturating_add(1)
            .saturating_add(app.editor.cursor_y as u16)
            .min(chunks[1].y + chunks[1].height.saturating_sub(2));
        f.set_cursor_position((x, y));
    }
}

fn draw_system(f: &mut Frame, app: &mut App, area: Rect, cfg: &UiConfig) {
    let accent = UiConfig::parse_color(&cfg.accent_color, Color::Green);
    let focus_color = UiConfig::parse_color(&cfg.focus_color, Color::Cyan);
    app.rects.system_host_row = Rect::default();

    let block = Block::default()
        .title(" System ")
        .borders(Borders::ALL)
        .border_style(pane_border_style(app.focus == FocusPane::System, cfg));
    f.render_widget(block, area);

    let inner = Rect::new(
        area.x.saturating_add(1),
        area.y.saturating_add(1),
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    );
    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let cpu_ratio = (app.stats.cpu_pct / 100.0).clamp(0.0, 1.0) as f64;
    let ram_ratio = if app.stats.ram_total_gb > 0.0 {
        (app.stats.ram_used_gb / app.stats.ram_total_gb).clamp(0.0, 1.0) as f64
    } else {
        0.0
    };
    let vram_ratio = if app.stats.vram_total_mb > 0 {
        (app.stats.vram_used_mb as f64 / app.stats.vram_total_mb as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let total_rows = 5u16;
    let max_scroll = total_rows.saturating_sub(inner.height);
    if app.system_scroll > max_scroll {
        app.system_scroll = max_scroll;
    }

    let mut row_y = inner.y;
    let end_y = inner.y + inner.height;
    let start = app.system_scroll;

    let items: Vec<(u16, &str)> = vec![
        (0, "host"),
        (1, "cpu"),
        (2, "ram"),
        (3, "vram"),
        (4, "budget"),
    ];

    for (idx, kind) in items {
        if idx < start || row_y >= end_y {
            continue;
        }
        let r = Rect::new(inner.x, row_y, inner.width, 1);
        match kind {
            "host" => {
                app.rects.system_host_row = r;
                f.render_widget(
                    Paragraph::new(Line::from(vec![
                        Span::styled("Host: ", Style::default().fg(Color::DarkGray)),
                        Span::styled("◀ ", Style::default().fg(focus_color)),
                        Span::styled(
                            app.host_name.clone(),
                            Style::default()
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(" ▶", Style::default().fg(focus_color)),
                    ])),
                    r,
                );
            }
            "cpu" => {
                f.render_widget(
                    Gauge::default()
                        .label(format!("CPU {:.1}%", app.stats.cpu_pct))
                        .ratio(cpu_ratio)
                        .gauge_style(Style::default().fg(accent)),
                    r,
                );
            }
            "ram" => {
                f.render_widget(
                    Gauge::default()
                        .label(format!(
                            "RAM {:.1}/{:.1}G",
                            app.stats.ram_used_gb, app.stats.ram_total_gb
                        ))
                        .ratio(ram_ratio)
                        .gauge_style(Style::default().fg(Color::Yellow)),
                    r,
                );
            }
            "vram" => {
                f.render_widget(
                    Gauge::default()
                        .label(format!(
                            "VRAM {}/{}M",
                            app.stats.vram_used_mb, app.stats.vram_total_mb
                        ))
                        .ratio(vram_ratio)
                        .gauge_style(Style::default().fg(focus_color)),
                    r,
                );
            }
            _ => {
                f.render_widget(
                    Paragraph::new(format!(
                        "Layers: {} | Cap: {}G",
                        app.gpu_layers, app.ram_limit_gb
                    )),
                    r,
                );
            }
        }
        row_y += 1;
    }
}

fn draw_status_bar(f: &mut Frame, cfg: &UiConfig, area: Rect) {
    let fg = UiConfig::parse_color(&cfg.status_bar_fg, Color::Black);
    let bg = UiConfig::parse_color(&cfg.status_bar_bg, Color::Cyan);
    let bar = Paragraph::new(
        " Tab: Pane | Ctrl+O: Open File/Dir | Ctrl+B/G: Fold L/R | Ctrl+E: Fold Chat | Ctrl+N: New | Ctrl+Q: Quit ",
    )
    .style(Style::default().fg(fg).bg(bg));
    f.render_widget(bar, area);
}
