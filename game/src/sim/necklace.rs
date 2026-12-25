//! What a worn necklace does to the damage that its wearer deals.
use super::{
    Snapshot, Spell,
    balance::Balance,
    items::{NECKLACE, THREEFOLD},
    play::{Fighter, Play},
};

impl Fighter {
    /// How many times its damage somebody deals. Healing, pushes and work do not ask for it.
    pub(crate) fn harm(&self, n: &Balance) -> f32 {
        match self.gear.item(NECKLACE) {
            Some(item) if item.id == THREEFOLD => n.threefold,
            _ => 1.,
        }
    }
}
impl Play {
    /// The same for somebody by number.
    pub(crate) fn harm(&self, id: usize) -> f32 {
        (self.fighters.get(id)).map_or(1., |f| f.harm(&self.balance))
    }
    /// What practice and necklace make of the damage of a spell.
    pub(crate) fn sting(&self, id: usize, spell: Spell) -> f32 {
        self.gain(id, spell) * self.harm(id)
    }
}
impl Snapshot {
    pub(super) fn sting(&self, caster: usize, spell: Spell) -> f32 {
        self.play.as_ref().map_or(1., |p| p.sting(caster, spell))
    }
}
