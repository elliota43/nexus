use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::msg::Msg;

pub fn map_key(key: KeyEvent) -> Msg {
    match (key.code, key.modifiers) {
        (KeyCode::Char('q'), _) => Msg::Quit,
        (KeyCode::Esc, _) => Msg::Quit,
        (KeyCode::Char('c'), KeyModifiers::CONTROL) => Msg::Quit,

        (KeyCode::Tab, _) => Msg::NextBoard,
        (KeyCode::BackTab, _) => Msg::PrevBoard,
        (KeyCode::Right, _) => Msg::NextBoard,
        (KeyCode::Left, _) => Msg::PrevBoard,

        // Direct board jumps
        (KeyCode::Char('1'), _) => Msg::SetBoard(0), // Home
        (KeyCode::Char('2'), _) => Msg::SetBoard(1), // System
        (KeyCode::Char('3'), _) => Msg::SetBoard(2), // Network
        (KeyCode::Char('4'), _) => Msg::SetBoard(3), // Dev

        _ => Msg::Noop,
    }
}
