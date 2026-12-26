//! Runs the behavior scripts of characters: one text of Luau, one machine per character.
//! The game hands in a view and events and gets orders back. Nothing here knows the game;
//! `prelude.luau` and `guide/` are the only places that name its verbs and senses.
mod book;
mod draft;
mod failure;
mod guide;
mod help;
mod machine;
mod mind;
mod spent;
mod state;
mod tape;
mod watch;

pub use book::{Book, know};
pub use draft::{Draft, Problem, TEXT_MOST};
pub use failure::Failure;
pub use guide::{TOPICS, guide};
pub use mind::{Line, Mind, Saved, Thought, Version};
pub use spent::Spent;
pub use watch::{MEMORY_MOST, STEPS_MOST, TIME_MOST};
