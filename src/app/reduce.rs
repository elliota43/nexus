use super::{msg::Msg, state::{AppState, Board}};

pub fn reduce(state: &mut AppState, msg: Msg) {
    match msg {
        Msg::Quit => state.should_quit = true,
        Msg::NextBoard => state.board = next_board(state.board),
        Msg::PrevBoard => state.board = prev_board(state.board),
        Msg::SetBoard(i) => state.board = set_board(i),
        Msg::Metrics(m) => state.metrics = m,
        Msg::Tick | Msg::Resize(_, _) | Msg::Noop => {}
    }
}

fn next_board(current: Board) -> Board {
    let all = Board::ALL;
    let i = all.iter().position(|t| *t == current).unwrap_or(0);
    all[(i + 1) % all.len()]
}

fn prev_board(current: Board) -> Board {
    let all = Board::ALL;
    let i = all.iter().position(|t| *t == current).unwrap_or(0);
    all[(i + all.len() - 1) % all.len()]
}

fn set_board(i: usize) -> Board {
    Board::ALL.get(i).copied().unwrap_or(Board::Home)
}