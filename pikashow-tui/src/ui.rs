use crate::app::{App, Screen};
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, Borders, List, ListItem, ListState, Paragraph, Wrap,
};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Length(2),
    ])
    .split(f.area());

    draw_header(f, app, chunks[0]);

    match app.screen {
        Screen::Browse => draw_browse(f, app, chunks[1]),
        Screen::Detail => draw_detail(f, app, chunks[1]),
        Screen::Help => draw_help(f, app, chunks[1]),
    }

    draw_footer(f, app, chunks[2]);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let mut title = vec![
        Span::styled(" PIKASHOW ", Style::new().fg(Color::Black).bg(app.accent).bold()),
        Span::raw(" "),
        Span::styled("TUI", Style::new().fg(app.accent).bold()),
    ];
    if app.demo {
        title.push(Span::raw("  "));
        title.push(Span::styled(
            " demo ",
            Style::new().fg(Color::Black).bg(Color::Yellow),
        ));
    }

    let search = if app.editing || !app.query.is_empty() {
        let cursor = if app.editing { "▏" } else { "" };
        Line::from(vec![
            Span::styled(" / ", Style::new().fg(app.accent).bold()),
            Span::styled(
                format!("{}{}", app.query, cursor),
                Style::new().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(Span::styled(
            " press / to search",
            Style::new().fg(Color::DarkGray),
        ))
    };

    let block = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(Style::new().fg(Color::DarkGray));

    let text = Text::from(vec![Line::from(title), search]);
    f.render_widget(Paragraph::new(text).block(block), area);
}

fn draw_browse(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(Span::styled(" Library ", Style::new().fg(app.accent).bold()))
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::DarkGray));

    if app.loading && app.videos.is_empty() {
        let p = Paragraph::new("Loading…")
            .style(Style::new().fg(Color::DarkGray))
            .block(block);
        f.render_widget(p, area);
        return;
    }

    if app.videos.is_empty() {
        let p = Paragraph::new(vec![
            Line::from("No videos found.").style(Style::new().fg(Color::Gray)),
            Line::from("Press / to search, r to refresh.").style(Style::new().fg(Color::DarkGray)),
        ])
        .block(block)
        .wrap(Wrap { trim: true });
        f.render_widget(p, area);
        return;
    }

    let items: Vec<ListItem> = app
        .videos
        .iter()
        .map(|v| {
            let mut meta = Vec::new();
            if !v.year.is_empty() {
                meta.push(v.year.clone());
            }
            if !v.duration.is_empty() {
                meta.push(v.duration.clone());
            }
            let meta = if meta.is_empty() {
                String::new()
            } else {
                format!("  ·  {}", meta.join("  ·  "))
            };
            ListItem::new(Line::from(vec![
                Span::styled(v.title.clone(), Style::new().fg(Color::White)),
                Span::styled(meta, Style::new().fg(Color::DarkGray)),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::new()
                .bg(app.accent)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    let mut state = ListState::default();
    state.select(Some(app.selected));
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_detail(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(Span::styled(" Details ", Style::new().fg(app.accent).bold()))
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::DarkGray));

    let Some(v) = &app.detail else {
        f.render_widget(Paragraph::new("No selection").block(block), area);
        return;
    };

    let mut lines = vec![
        Line::from(Span::styled(
            v.title.clone(),
            Style::new().fg(Color::White).bold().add_modifier(Modifier::UNDERLINED),
        )),
        Line::from(""),
    ];

    let mut meta = Vec::new();
    if !v.year.is_empty() {
        meta.push(format!("Year: {}", v.year));
    }
    if !v.duration.is_empty() {
        meta.push(format!("Duration: {}", v.duration));
    }
    if !v.id.is_empty() {
        meta.push(format!("ID: {}", v.id));
    }
    if !meta.is_empty() {
        lines.push(Line::from(Span::styled(
            meta.join("    "),
            Style::new().fg(Color::DarkGray),
        )));
        lines.push(Line::from(""));
    }

    if !v.description.is_empty() {
        lines.push(Line::from(Span::styled(
            "Synopsis",
            Style::new().fg(app.accent).bold(),
        )));
        for chunk in wrap(&v.description, area.width.saturating_sub(4) as usize) {
            lines.push(Line::from(chunk));
        }
        lines.push(Line::from(""));
    }

    if !v.stream_url.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("Stream: ", Style::new().fg(app.accent).bold()),
            Span::styled(v.stream_url.clone(), Style::new().fg(Color::Gray)),
        ]));
    }

    let p = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((app.detail_scroll, 0));
    f.render_widget(p, area);
}

fn draw_help(f: &mut Frame, app: &App, area: Rect) {
    let rows = [
        ("/", "search the library"),
        ("j / ↓, k / ↑", "move selection"),
        ("g / G", "jump to top / bottom"),
        ("Enter", "open details"),
        ("p", "play with external player"),
        ("r", "refresh library"),
        ("?", "toggle this help"),
        ("Esc", "back"),
        ("q", "quit"),
    ];
    let mut lines = vec![Line::from(Span::styled(
        "Keyboard shortcuts",
        Style::new().fg(app.accent).bold(),
    ))];
    lines.push(Line::from(""));
    for (k, d) in rows {
        lines.push(Line::from(vec![
            Span::styled(format!("  {k:<14}"), Style::new().fg(Color::White).bold()),
            Span::styled(d.to_string(), Style::new().fg(Color::Gray)),
        ]));
    }

    let block = Block::default()
        .title(Span::styled(" Help ", Style::new().fg(app.accent).bold()))
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(lines).block(block), area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let mut status = Span::styled(
        format!(" {} ", app.status),
        Style::new().fg(if app.status.starts_with("Error") {
            Color::Red
        } else {
            Color::Gray
        }),
    );
    if app.loading {
        status = Span::styled(
            format!(" ⏳ {} ", app.status),
            Style::new().fg(Color::Yellow),
        );
    }

    let hints = match app.screen {
        Screen::Browse => " / search  j/k move  Enter details  p play  ? help  q quit ",
        Screen::Detail => " j/k scroll  p play  Esc back  q quit ",
        Screen::Help => " any key to close ",
    };

    let line = Line::from(vec![
        status,
        Span::raw(" "),
        Span::styled(hints, Style::new().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(line), area.inner(Margin::new(1, 0)));
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(10);
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if line.is_empty() {
                line.push_str(word);
            } else if line.len() + 1 + word.len() <= width {
                line.push(' ');
                line.push_str(word);
            } else {
                out.push(std::mem::take(&mut line));
                line.push_str(word);
            }
        }
        out.push(line);
    }
    out
}
