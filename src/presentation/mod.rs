#[cfg(feature = "api")]
pub mod api;
pub mod cli;
#[cfg(feature = "tui")]
pub mod tui;

use std::env;

use crate::infrastructure::repository::agenda::Agenda;

/// Available presentation drivers for the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentationMode {
    /// REST API server.
    #[cfg(feature = "api")]
    Api,
    /// Classic line-based CLI menu.
    Cli,
    /// Interactive terminal UI built with `ratatui`.
    #[cfg(feature = "tui")]
    Tui,
}

impl PresentationMode {
    /// Resolves the presentation mode from CLI arguments (`--cli`, `--api`)
    /// or the `UI` environment variable (`UI=cli`, `UI=api`; any other value selects the TUI).
    pub fn from_env_and_args() -> Self {
        let has_cli_arg = env::args().any(|arg| arg == "--cli");
        if has_cli_arg {
            return Self::Cli;
        }

        #[cfg(feature = "api")]
        if env::args().any(|arg| arg == "--api") || matches!(env::var("UI").as_deref(), Ok("api")) {
            return Self::Api;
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

/// Starts the selected presentation driver. Takes ownership of the agenda because the
/// API server must own it for as long as it runs; the CLI and TUI only borrow it.
pub fn run(mut agenda: Agenda) {
    match PresentationMode::from_env_and_args() {
        PresentationMode::Cli => cli::run(&mut agenda),
        #[cfg(feature = "tui")]
        PresentationMode::Tui => {
            if let Err(err) = tui::run(&mut agenda) {
                eprintln!("TUI error: {err}");
            }
        }
        #[cfg(feature = "api")]
        PresentationMode::Api => {
            if let Err(err) = api::run(agenda) {
                eprintln!("API error: {err}");
            }
        }
    }
}
