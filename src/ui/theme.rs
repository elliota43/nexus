use ratatui::style::{Color, Style};

#[derive(Clone, Copy)]
pub struct Theme {
    pub fg: Color,
    pub muted: Color,
    pub accent: Color,
    pub border: Color,
    pub panel_bg: Color,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            fg: Color::Gray,
            muted: Color::DarkGray,
            accent: Color::Cyan,
            border: Color::DarkGray,
            panel_bg: Color::Rgb(16, 16, 16),
        }
    }

    pub fn fg(self) -> Style { Style::default().fg(self.fg) }
    pub fn muted(self) -> Style { Style::default().fg(self.muted) }
    pub fn accent(self) -> Style { Style::default().fg(self.accent) }
    pub fn panel(self) -> Style { Style::default().bg(self.panel_bg) }
}
