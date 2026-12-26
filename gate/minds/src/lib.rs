//! Sets up AI sessions that lead characters, and stops them when the day's
//! money is spent. OpenCode does the waking; nothing here stays running.

mod add;
mod api;
mod check;
mod clean;
mod first;
mod ledger;
mod remove;
mod state;
mod tell;
mod timer;
mod watch;

pub use add::Wish;
pub use api::{Api, Fault, OpenCode};
pub use state::{Mind, Paused, State, Store};

use std::{path::PathBuf, time::Duration};

pub type Done<T = String> = Result<T, String>;

/// What every command needs.
pub struct Minds<'a> {
    pub api: &'a dyn Api,
    pub store: Store,
    /// The local day, `2026-12-25`.
    pub today: String,
    /// Between two looks at something that takes a while.
    pub step: Duration,
}

/// `XDG_DATA_HOME` or `~/.local/share`, and `bellward/minds` in it.
pub fn usual_folder() -> Done<PathBuf> {
    let set = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    set("XDG_DATA_HOME")
        .or_else(|| set("HOME").map(|h| h.join(".local/share")))
        .map(|p| p.join("bellward/minds"))
        .ok_or_else(|| "No home folder. Name one with --folder.".into())
}

/// Text of others for one line of a terminal.
pub(crate) fn tame(text: &str) -> String {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect();
    words.join(" ").chars().take(200).collect()
}
