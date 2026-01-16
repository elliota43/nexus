pub mod layout;
pub mod theme;
pub mod widgets;

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::state::{AppState, Board};

pub fn render(f: &mut Frame, state: &AppState) {
    let theme = theme::Theme::dark();
    let r = layout::chrome(f.area());

    render_top_bar(f, r.header, state, theme);

    match state.board {
        Board::Home => render_board_home(f, r.body, state, theme),
        Board::System => render_board_system(f, r.body, state, theme),
        Board::Network => render_board_network(f, r.body, state, theme),
        Board::Dev => render_board_dev(f, r.body, state, theme),
    }

    render_footer(f, r.footer, state, theme);
}

fn render_top_bar(f: &mut Frame, area: Rect, state: &AppState, theme: theme::Theme) {
    // Header is 3 lines now:
    // line 1: brand/workspace + time
    // line 2: tabs strip (prominent)
    // line 3: empty padding (or we could later add alerts)

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

    // Row 1: brand/workspace (left) + clock (right)
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(rows[0]);

    let left = Line::from(vec![
        Span::styled(" DEV.STATION ", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled("| ", theme.muted()),
        Span::styled("workspace://mainframe", theme.fg()),
    ]);
    f.render_widget(Paragraph::new(left).alignment(Alignment::Left), cols[0]);

    let right = Line::from(vec![
        Span::styled(clock_hms(), theme.accent().add_modifier(Modifier::BOLD)),
    ]);
    f.render_widget(Paragraph::new(right).alignment(Alignment::Right), cols[1]);

    // Row 2: tabs strip
    let tab_strip = Paragraph::new(Line::from(render_board_tabs(state, theme)))
        .style(theme.panel()) // subtle background strip
        .alignment(Alignment::Left);

    f.render_widget(tab_strip, rows[1]);

    // Row 3: padding (keep it calm)
    f.render_widget(Paragraph::new(" ").style(theme.panel()), rows[2]);
}

fn render_board_tabs(state: &AppState, theme: theme::Theme) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();

    // Leading space so the strip breathes
    spans.push(Span::styled(" ", theme.panel()));

    for (i, b) in Board::ALL.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  ", theme.panel()));
        }

        let key = match i {
            0 => "1",
            1 => "2",
            2 => "3",
            3 => "4",
            _ => "?",
        };

        let title = b.title().to_uppercase();

        if *b == state.board {
            // Active pill: inverted-ish look (accent bg via fg/bg swap simulation)
            // We'll do: [ 1 HOME ] with bold + accent, plus "▌" markers.
            spans.push(Span::styled("▌", Style::default().fg(theme.accent).bg(theme.panel_bg)));
            spans.push(Span::styled(
                format!(" {} {} ", key, title),
                Style::default()
                    .fg(theme.panel_bg)     // dark text
                    .bg(theme.accent)       // accent background
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled("▐", Style::default().fg(theme.accent).bg(theme.panel_bg)));
        } else {
            // Inactive: muted but readable, with key hint
            spans.push(Span::styled(
                format!("{} {}", key, title),
                theme.fg().add_modifier(Modifier::BOLD),
            ));
        }
    }

    spans.push(Span::styled(" ", theme.panel()));
    spans
}

fn render_footer(f: &mut Frame, area: Rect, state: &AppState, theme: theme::Theme) {
    let hint = Line::from(vec![
        Span::styled("1", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled(" Home  ", theme.muted()),
        Span::styled("2", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled(" System  ", theme.muted()),
        Span::styled("3", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled(" Network  ", theme.muted()),
        Span::styled("4", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled(" Dev  ", theme.muted()),
        Span::styled("• ", theme.muted()),
        Span::styled("Tab", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled(" cycle  ", theme.muted()),
        Span::styled("• ", theme.muted()),
        Span::styled("q", theme.accent().add_modifier(Modifier::BOLD)),
        Span::styled(" quit", theme.muted()),
    ]);

    let p = Paragraph::new(hint)
        .alignment(Alignment::Left)
        .style(theme.muted());

    f.render_widget(p, area);
}

/* ------------------------- Boards ------------------------- */

fn render_board_home(f: &mut Frame, area: Rect, state: &AppState, theme: theme::Theme) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7), // CPU/MEM
            Constraint::Length(7), // NETWORK strip
            Constraint::Min(0),    // PROCS + ALERTS
        ])
        .split(area);

    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(rows[0]);

    render_metric_simple(
        f,
        top[0],
        "CPU",
        format!("{:.1}%", state.metrics.cpu_usage),
        theme,
    );

    let mem_pct = percent(state.metrics.mem_used_mb, state.metrics.mem_total_mb);
    render_metric_simple(
        f,
        top[1],
        "MEMORY",
        format!(
            "{} / {} MiB ({}%)",
            state.metrics.mem_used_mb, state.metrics.mem_total_mb, mem_pct
        ),
        theme,
    );

    render_placeholder_card(f, rows[1], "NETWORK", "DL/UL + sparklines next", theme);

    let bottom = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(rows[2]);

    render_placeholder_card(f, bottom[0], "PROCESSES", "Top CPU preview next", theme);
    render_placeholder_card(f, bottom[1], "ALERTS", "Hot signals (disk low, high load) next", theme);
}

fn render_board_system(f: &mut Frame, area: Rect, state: &AppState, theme: theme::Theme) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let left_text = vec![
        Line::from(format!("CPU:  {:.1}%", state.metrics.cpu_usage)),
        Line::from(format!(
            "MEM:  {} / {} MiB",
            state.metrics.mem_used_mb, state.metrics.mem_total_mb
        )),
        Line::from(format!("LOAD: {:.2}", state.metrics.load_1)),
        Line::from("TEMP: (coming)"),
        Line::from("BAT:  (coming)"),
    ];

    let left = Paragraph::new(left_text)
        .style(theme.fg())
        .block(card_block("SYSTEM", theme));
    f.render_widget(left, cols[0]);

    let right = Paragraph::new("Storage mounts + usage bars (coming next)")
        .style(theme.muted())
        .block(card_block("STORAGE", theme));
    f.render_widget(right, cols[1]);
}

fn render_board_network(f: &mut Frame, area: Rect, _state: &AppState, theme: theme::Theme) {
    render_placeholder_card(
        f,
        area,
        "NETWORK",
        "Big throughput graphs + listeners + connections (coming next)",
        theme,
    );
}

fn render_board_dev(f: &mut Frame, area: Rect, _state: &AppState, theme: theme::Theme) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    render_placeholder_card(f, cols[0], "GIT WORKSPACES", "Repo list + status pills next", theme);
    render_placeholder_card(f, cols[1], "RECENT COMMITS", "Commit feed next", theme);
}

/* ------------------------- Components ------------------------- */

fn card_block(title: &str, theme: theme::Theme) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border))
        .title(Span::styled(
            format!(" {} ", title),
            theme.fg().add_modifier(Modifier::BOLD),
        ))
}

fn render_metric_simple(f: &mut Frame, area: Rect, title: &str, value: String, theme: theme::Theme) {
    let p = Paragraph::new(value)
        .alignment(Alignment::Left)
        .style(theme.fg())
        .block(card_block(title, theme));

    f.render_widget(p, area);
}

fn render_placeholder_card(f: &mut Frame, area: Rect, title: &str, body: &str, theme: theme::Theme) {
    let p = Paragraph::new(body)
        .style(theme.muted())
        .block(card_block(title, theme));
    f.render_widget(p, area);
}

fn percent(used: u64, total: u64) -> u16 {
    if total == 0 {
        return 0;
    }
    ((used as f64 / total as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u16
}

fn clock_hms() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let s = secs % 86400;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let ss = s % 60;
    format!("{:02}:{:02}:{:02}", h, m, ss)
}
