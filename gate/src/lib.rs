//! The MCP server through which AI sessions each lead one character.
//! It knows nothing of the game: asks go out through a [`Door`], happenings
//! come in through [`Gate::record`].

mod config;
mod door;
mod events;
mod front;
mod history;
mod load;
mod mcp;
mod pace;
mod server;
mod text;
mod tokens;
mod tools;

pub use config::{client_config, write_client_config};
pub use door::{
    Against, Ask, Asked, Door, Notes, Refusal, Reply, Script, ScriptChoice, SparResult, VersionInfo,
};
pub use events::EVENT;
pub use history::{Diary, Entry, Failure, Happening, History, Kind, Memory, PaceMark};
pub use server::{Gate, Handbook, Limits, Settings, Topic};
pub use tokens::{Token, TokenRow, Tokens};
