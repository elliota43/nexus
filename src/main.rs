mod app;
mod collectors;
mod config;
mod ui;

use std::{io, time::Duration};

use crossterm::{
    event::{self, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::{keymap, msg::Msg, reduce, state::AppState};

#[tokio::main]
async fn main() -> io::Result<()> {
    // Terminal init
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Channels
    let (tx, mut rx): (tokio::sync::mpsc::Sender<Msg>, tokio::sync::mpsc::Receiver<Msg>) = tokio::sync::mpsc::channel::<Msg>(256);

    // Spawn collectors
    tokio::spawn(collectors::sys::run_sys_collector(tx.clone()));

    // App state
    let mut state = AppState::default();

    // Render tick
    let mut tick = tokio::time::interval(state.tick_rate);

    // Main loop
    loop {
        // 1) Input (non-blocking)
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Key(k) => {
                    let msg = keymap::map_key(k);
                    reduce::reduce(&mut state, msg);
                }
                Event::Resize(w, h) => {
                    reduce::reduce(&mut state, Msg::Resize(w, h));
                }
                _ => {}
            }
        }

        // 2) Drain collector messages (don’t block)
        while let Ok(msg) = rx.try_recv() {
            reduce::reduce(&mut state, msg);
        }

        // 3) Draw
        terminal.draw(|f| ui::render(f, &state))?;

        // 4) Exit?
        if state.should_quit {
            break;
        }

        // 5) Maintain cadence
        tick.tick().await;
        reduce::reduce(&mut state, Msg::Tick);
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
