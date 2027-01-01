//! Characters and what they wear, hold and leave on the ground.
pub(crate) mod beast;
pub(crate) mod crafting;
#[cfg(feature = "native")]
pub mod dress;
pub(crate) mod gear;
#[cfg(feature = "native")]
pub mod loose;
#[cfg(feature = "native")]
pub mod models;
pub(crate) mod picking;
pub(crate) mod recoil;
#[cfg(feature = "native")]
mod smith;
pub mod stance;
pub(crate) mod strokes;
