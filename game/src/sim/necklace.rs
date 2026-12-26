//! What a spell does in the hands of its owner: its damage by the balance, or by the table of a mob,
//! and what runes, practice and a worn necklace make of that.
use super::{
    DT, Effect, Snapshot, Spell,
    balance::Balance,
    items::{NECKLACE, THREEFOLD},
    play::{Fighter, Play},
};

/// The parts of the damage of one hit, or of one tick of a stream.
#[derive(Clone, Copy, Debug)]
pub(super) struct Power {
    /// With a single rune.
    pub blow: f32,
    /// What more runes make of it.
    pub might: f32,
    /// What practice and necklace make of it.
    pub sting: f32,
}
impl Power {
    pub fn whole(self) -> f32 {
        self.blow * self.might * self.sting
    }
}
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
    pub(super) fn power(&self, v: &Effect, spell: Spell) -> Power {
        let n = &self.balance;
        let beast = (self.fighters.get(v.owner)).and_then(|f| f.beast.as_ref());
        if let Some(own) = beast.and_then(|b| b.kind.own(spell, n)) {
            return Power {
                blow: if spell.stream() { own * DT } else { own },
                might: 1.,
                sting: self.harm(v.owner),
            };
        }
        Power {
            blow: n.blow(spell, v.charge),
            might: v.might(n),
            sting: self.gain(v.owner, spell) * self.harm(v.owner),
        }
    }
}
impl Snapshot {
    /// The same, also on a field without a game.
    pub(super) fn power(&self, v: &Effect, spell: Spell, n: &Balance) -> Power {
        let plain = || Power {
            blow: n.blow(spell, v.charge),
            might: v.might(n),
            sting: 1.,
        };
        (self.play.as_ref()).map_or_else(plain, |p| p.power(v, spell))
    }
}
