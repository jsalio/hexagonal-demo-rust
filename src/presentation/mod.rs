pub mod cli;
#[cfg(feature = "tui")]
pub mod tui;

use std::env;

use crate::application::ports::agenda_repository::AgendaRespository;

/// Available presentation drivers for the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentationMode {
    /// Classic line-based CLI menu.
    Cli,
    /// Interactive terminal UI built with `ratatui`.
    #[cfg(feature = "tui")]
    Tui,
}

impl PresentationMode {
    /// Resolves the presentation mode from CLI arguments (`--cli`)
    /// or the `UI` environment variable (`UI=cli`; any other value selects the TUI).
    pub fn from_env_and_args() -> Self {
        let has_cli_arg = env::args().any(|arg| arg == "--cli");
        if has_cli_arg {
            return Self::Cli;
        }

        #[cfg(feature = "tui")]
        {
            if matches!(env::var("UI").as_deref(), Ok("cli")) {
                return Self::Cli;
            }
            Self::Tui
        }

        #[cfg(not(feature = "tui"))]
        {
            Self::Cli
        }
    }
}

/// Starts the selected presentation driver using the given repository.
pub fn run(agenda: &mut dyn AgendaRespository) {
    match PresentationMode::from_env_and_args() {
        PresentationMode::Cli => cli::run(agenda),
        #[cfg(feature = "tui")]
        PresentationMode::Tui => {
            if let Err(err) = tui::run(agenda) {
                eprintln!("TUI error: {err}");
            }
        }
    }
}
