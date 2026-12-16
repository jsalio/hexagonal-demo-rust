pub mod state;
mod ui;

use std::io;

use crossterm::event::{self, Event, KeyEventKind};

use crate::application::ports::agenda_repository::AgendaRespository;
use state::AppState;

/// Launches the Ratatui TUI against the given repository and restores the
/// terminal when exiting (including on panics).
pub fn run(agenda: &mut dyn AgendaRespository) -> io::Result<()> {
    install_panic_hook();
    let mut terminal = ratatui::init();
    let mut app = AppState::new(agenda);

    let result = loop {
        if let Err(err) = terminal.draw(|frame| ui::render(&mut app, frame)) {
            break Err(err);
        }
        if app.should_quit() {
            break Ok(());
        }
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if let Some(msg) = app.map_key(key) {
                    app.update(msg);
                }
            }
        }
    };

    ratatui::restore();
    result
}

fn install_panic_hook() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        ratatui::restore();
        original(info);
    }));
}
