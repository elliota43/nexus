use super::state::{MetricsSnapshot};

#[derive(Debug)]
pub enum Msg {
    Quit,
    NextBoard,
    PrevBoard,
    SetBoard(usize),
    Metrics(MetricsSnapshot),
    Tick,
    Resize(u16, u16),
    Noop,
}