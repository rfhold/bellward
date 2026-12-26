//! The MCP server through which AI sessions each lead one character.
//! It knows nothing of the game: asks go out through a [`Door`], happenings
//! come in through [`Gate::record`].

mod calls;
mod config;
mod door;
mod events;
mod front;
mod history;
mod kept;
mod load;
mod mcp;
mod pace;
mod resources;
mod server;
mod skills;
mod text;
mod tokens;
mod tools;

pub use config::{Mind, TASK_MOST, client_config, system_text, write_client_config};
pub use door::{
    Against, Ask, Asked, Door, Notes, Refusal, Reply, Script, ScriptChoice, SparResult, VersionInfo,
};
pub use events::EVENT;
pub use history::{Diary, Entry, Failure, Happening, History, Kind, Memory, PaceMark};
pub use kept::{Attention, Keepsakes, Kept, Lesson, Spar};
pub use resources::Shelf;
pub use server::{Gate, Limits, Settings};
pub use skills::{Handbook, Topic};
pub use tokens::{Token, TokenRow, Tokens};
