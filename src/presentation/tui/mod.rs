pub mod state;
mod ui;

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};

use crate::application::ports::contact_base::ContactRepositoryStore;
use state::AppState;

/// How often the table is reloaded from the store while the user does nothing, so changes
/// made by other processes (CLI, API) show up without having to press a key.
const REFRESH_EVERY: Duration = Duration::from_secs(2);

/// Launches the Ratatui TUI against the given repository and restores the
/// terminal when exiting (including on panics).
pub fn run(store: &mut dyn ContactRepositoryStore) -> io::Result<()> {
    install_panic_hook();
    let mut terminal = ratatui::init();
    let mut app = AppState::new(store);

    let result = loop {
        if let Err(err) = terminal.draw(|frame| ui::render(&mut app, frame)) {
            break Err(err);
        }
        if app.should_quit() {
            break Ok(());
        }
        if !event::poll(REFRESH_EVERY)? {
            app.refresh();
            continue;
        }
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && let Some(msg) = app.map_key(key)
        {
            app.update(msg);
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
