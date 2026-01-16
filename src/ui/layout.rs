use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub struct Chrome {
    pub header: Rect,
    pub body: Rect,
    pub footer: Rect,
}

pub fn chrome(area: Rect) -> Chrome {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // top bar (brand + time)
            Constraint::Min(0),    // board content
            Constraint::Length(1), // footer
        ])
        .split(area);

    Chrome {
        header: chunks[0],
        body: chunks[1],
        footer: chunks[2],
    }
}
