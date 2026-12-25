//! Rules are tested on numbers of their own, `tests/data/balance.txt`, so that a new balance of
//! the game breaks none of them.
#![allow(dead_code)]
use bellward_effects::sim::{Balance, Numbers, Server, Spell};
use std::sync::LazyLock;

pub const STAMINA: f32 = 100.;
pub const ROLL_COST: f32 = 30.;
pub const DASH_COST: f32 = 15.;
pub const STAMINA_RETURN: f32 = 22.;
pub const WIND_DELAY: f32 = 0.7;
pub const STREAM_TICKS: u32 = 60;
pub const UPKEEP_TICKS: u32 = 120;
pub const CAST_REST: u32 = 9;
pub const PUSH_TICKS: u32 = 54;
pub const GUST_TICKS: u32 = 36;
pub const CHARGE_TICKS: u32 = 51;
pub const SELF_HEAL: [f32; 3] = [8., 13., 20.];

static NUMBERS: LazyLock<Numbers> = LazyLock::new(|| {
    let fixed = Balance::read(include_str!("../data/balance.txt")).unwrap();
    let fixed = Numbers::from(fixed);
    fixed.play_by();
    fixed
});
/// Everything in this program goes by the fixed numbers from the first call on.
pub fn numbers() -> &'static Numbers {
    &NUMBERS
}
pub fn new(scene: usize) -> Server {
    numbers();
    Server::new(scene)
}
pub fn sandbox(seed: u32) -> Server {
    numbers();
    Server::sandbox(seed)
}
pub fn grounds(seed: u32) -> Server {
    numbers();
    Server::grounds(seed)
}
pub fn world() -> Server {
    numbers();
    Server::world()
}
pub fn rune_cost(power: u8) -> u16 {
    numbers().rune_cost(power)
}
pub fn cast_ticks(spell: Spell, power: u8) -> u32 {
    numbers().cast_ticks(spell, power)
}
