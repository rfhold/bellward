//! What somebody suffers from for a while after a blow. It works in the same way on people and on
//! mobs.
use super::{
    DT, Server,
    play::{Action, Touch},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ail {
    /// Takes health twice a second.
    Poison,
    /// No step, no roll and no leap. Whoever pulls at it is free sooner, and fire frees at once.
    Hold,
    Slow,
    Blind,
    Falter,
}
impl Ail {
    pub const ALL: [Self; 5] = [
        Self::Poison,
        Self::Hold,
        Self::Slow,
        Self::Blind,
        Self::Falter,
    ];
    /// In `assets/balance.txt`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Poison => "poison",
            Self::Hold => "hold",
            Self::Slow => "slow",
            Self::Blind => "blind",
            Self::Falter => "falter",
        }
    }
}
/// Ticks that one pull takes off a hold.
const PULL: u32 = 16;
/// Ticks from one bite of the poison to the next.
const PAUSE: u32 = 30;

/// One of them on one body.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Bout {
    /// Ticks until it is over, and until it takes health again.
    pub left: u32,
    next: u32,
    /// Who gave it, and with what.
    pub by: usize,
    pub with: Action,
    /// Health that it takes in a second.
    pub takes: f32,
}
impl Bout {
    pub fn new(left: u32, by: usize, with: Action, takes: f32) -> Self {
        Self {
            left,
            next: PAUSE,
            by,
            with,
            takes,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Ails([Option<Bout>; Ail::ALL.len()]);
impl Ails {
    pub(super) fn pace(&self) -> f32 {
        if self.has(Ail::Slow) { 0.55 } else { 1. }
    }
    pub fn get(&self, ail: Ail) -> Option<Bout> {
        self.0[ail as usize]
    }
    pub fn has(&self, ail: Ail) -> bool {
        self.get(ail).is_some()
    }
    /// Of two the longer and the stronger one counts. The next bite of the poison comes no later.
    pub(crate) fn give(&mut self, ail: Ail, new: Bout) {
        let now = &mut self.0[ail as usize];
        let old = now.unwrap_or(Bout {
            left: 0,
            takes: 0.,
            ..new
        });
        *now = Some(Bout {
            left: new.left.max(old.left),
            takes: new.takes.max(old.takes),
            next: old.next,
            ..new
        });
    }
    pub(crate) fn end(&mut self, ail: Ail) {
        self.0[ail as usize] = None;
    }
    /// Pulls at what holds.
    pub(crate) fn pull(&mut self) {
        if let Some(hold) = &mut self.0[Ail::Hold as usize] {
            hold.left = hold.left.saturating_sub(PULL).max(1);
        }
    }
    /// Somebody left the world, and what they gave goes with them.
    pub(crate) fn forget(&mut self, id: usize) {
        for b in &mut self.0 {
            *b = b.filter(|b| b.by != id);
        }
    }
}

impl Server {
    /// A tick of everything that somebody suffers from.
    pub(super) fn suffer(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let n = play.balance.clone();
        let mobs = play.fighters.iter().filter_map(|f| f.beast.as_ref());
        let teeth: Vec<usize> = mobs.filter_map(|b| b.grip).collect();
        for (id, p) in s.actors.iter_mut().take(play.fighters.len()).enumerate() {
            let f = &mut play.fighters[id];
            if f.ails.0.iter().all(Option::is_none) {
                continue;
            }
            if p.hp <= 0. {
                f.ails = Ails::default();
                continue;
            }
            // Whoever is thrown is out of a web, but not out of somebody's teeth.
            let thrown = f.doll.is_some() && !teeth.contains(&id);
            if thrown || p.heat > 0. {
                f.ails.end(Ail::Hold);
            }
            let bite = PAUSE as f32 * DT * f.suffers(&n);
            let mut ails = std::mem::take(&mut f.ails);
            for slot in &mut ails.0 {
                let Some(b) = slot else { continue };
                b.left -= 1;
                b.next = b.next.checked_sub(1).filter(|n| *n > 0).unwrap_or(PAUSE);
                if b.takes > 0. && b.next == PAUSE {
                    let amount = p.hp.min(play.hostile(b.by, id, p.hp, b.takes * bite));
                    let old = p.hp;
                    p.hurt(amount);
                    play.trace
                        .health(id, old, p.hp, b.by, super::trace::Via::Poison(b.with));
                    play.touches.push(Touch {
                        id,
                        by: b.by,
                        with: b.with,
                        amount,
                    });
                }
                if b.left == 0 {
                    *slot = None;
                }
            }
            play.fighters[id].ails = ails;
        }
    }
}
