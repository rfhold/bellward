//! The Oath Ring, where two people fight for what both have put into a trade. In there nobody can be
//! hurt but by the one they agreed to fight, and the loser loses the stake and nothing else.
use super::{
    Actor, Body, Event, Pad, Play, Server, Snapshot,
    bell::Was,
    foot,
    items::{Pick, Thing},
    level,
    play::Action,
    stay, trade,
};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

pub const MIDDLE: Vec2 = vec2(-177., 137.);
/// Outside the gate, where both stand when it is over.
pub const GATE: Vec2 = vec2(-177., 157.);
/// The table of the steward.
pub const TABLE: Vec2 = vec2(-169., 155.6);
/// Metres from it at which a duel can be arranged.
pub const DESK: f32 = 9.;
/// Metres from the middle to the outer edge of the seats. Nobody is hurt in there without a duel.
const ARENA: f32 = 16.;
/// Whoever goes this far from the middle has left the ring. The line ends at 9.98.
pub const LINE: f32 = 10.4;
/// Where somebody is put back who was thrown over the line.
const EDGE: f32 = 9.;
/// Metres from the middle to where each of them begins. They see 9.45 m far, so each has the other in
/// the picture.
const MARK: f32 = 4.5;
/// Ticks that the herald counts down.
pub const COUNT: u32 = 180;
/// Ticks for reading after any change, before somebody can agree.
pub const READ: u32 = 180;
const MINUTE: u32 = 3600;

/// What both agree to fight with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    /// Without them only fists and shields are left.
    pub weapons: bool,
    /// Spells, wands and the powers of rings.
    pub magic: bool,
    /// Eating and drinking.
    pub food: bool,
    /// Until it is a draw.
    pub minutes: u8,
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            weapons: true,
            magic: true,
            food: false,
            minutes: 3,
        }
    }
}
impl Rules {
    pub const MOST: u8 = 10;
    pub fn good(self) -> bool {
        (1..=Self::MOST).contains(&self.minutes)
    }
    /// `weapons, no magic, no food, 3 minutes`
    pub fn text(self) -> String {
        let says = |yes, what| format!("{}{what}", if yes { "" } else { "no " });
        [
            says(self.weapons, "weapons"),
            says(self.magic, "magic"),
            says(self.food, "food"),
            minutes(self.minutes),
        ]
        .join(", ")
    }
    /// What is left of the wishes of somebody who fights by these rules. They wear what the other
    /// saw before agreeing, so nothing is put on, laid down or picked up.
    fn allow(self, pad: &mut Pad) {
        pad.action = pad.action.filter(|a| match a {
            Action::Cast(_) | Action::Wand => self.magic,
            Action::Punch | Action::Block | Action::Natural(_) => true,
            _ => self.weapons,
        });
        if !self.magic {
            (pad.own, pad.ring) = (None, None);
        }
        pad.quaff &= self.food;
        pad.pick = (pad.pick).filter(|p| self.food && matches!(p, Pick::Drink(_)));
        (pad.pickup, pad.hold, pad.drop) = (false, false, false);
        (pad.work, pad.make, pad.trade) = (None, None, None);
    }
}

pub fn minutes(n: u8) -> String {
    format!("{n} minute{}", if n == 1 { "" } else { "s" })
}

/// How it goes, for those who are in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Turn {
    /// Both stand on their marks.
    Called,
    Begun,
    Won,
    Lost,
    Drawn,
}
impl Turn {
    /// For scripts.
    pub fn word(self) -> &'static str {
        match self {
            Self::Called => "called",
            Self::Begun => "begun",
            Self::Won => "won",
            Self::Lost => "lost",
            Self::Drawn => "drawn",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Called => "Take your mark",
            Self::Begun => "Fight!",
            Self::Won => "You won the duel. Both stakes are yours",
            Self::Lost => "You lost the duel and your stake",
            Self::Drawn => "A draw. You have your stake back",
        }
    }
}

/// How the last duel ended, for whoever stands around.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    pub names: [String; 2],
    /// None after a draw.
    pub winner: Option<usize>,
    /// Ticks for which it is still told.
    pub left: u32,
}
/// Metres from the middle at which people hear how a duel goes.
pub const HEARD: f32 = 30.;
/// Ticks for which the end of a duel is told.
const TOLD: u32 = 600;

/// The one duel that goes on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Duel {
    /// First the one on the red mark in the west.
    pub who: [usize; 2],
    lives: [u32; 2],
    pub names: [String; 2],
    pub rules: Rules,
    /// It lies in the chest beside the steward for all to see.
    pub stake: [Vec<Thing>; 2],
    /// Ticks until they may fight.
    pub count: u32,
    /// Ticks until it is a draw.
    pub left: u32,
    /// Health and stamina from before, which both get back.
    #[serde(skip)]
    before: [(f32, f32); 2],
    /// Who took a blow that would have killed.
    #[serde(skip)]
    beaten: Option<usize>,
}
impl Duel {
    pub fn side(&self, id: usize) -> Option<usize> {
        self.who.iter().position(|w| *w == id)
    }
    pub fn fights(&self) -> bool {
        self.count == 0 && self.beaten.is_none()
    }
}

pub fn inside(p: Vec2) -> bool {
    p.distance(MIDDLE) < ARENA
}
pub fn at_table(at: Vec2, lift: f32) -> bool {
    at.distance(TABLE) <= DESK && level(lift, 0.)
}

/// Whether these two could walk into the ring now.
pub(super) fn open(s: &Snapshot, who: [usize; 2]) -> Result<(), &'static str> {
    let play = s.play.as_ref().ok_or("No ring here")?;
    if play.duel.is_some() {
        return Err("The ring is taken");
    }
    for id in who {
        let (a, f) = (&s.actors[id], &play.fighters[id]);
        if !at_table(a.at, a.lift) {
            return Err("Both must stand at the steward's table");
        }
        if f.saddle.is_some() || f.doll.is_some() || f.pupil.is_some() {
            return Err("Both must stand on their own feet");
        }
    }
    Ok(())
}
/// Both agreed, and the stakes have left their packs.
pub(super) fn begin(s: &mut Snapshot, who: [usize; 2], rules: Rules, stake: [Vec<Thing>; 2]) {
    let play = s.play.as_mut().unwrap();
    let mut before = [(0., 0.); 2];
    for (side, id) in who.into_iter().enumerate() {
        let west = if side == 0 { -1. } else { 1. };
        let at = MIDDLE + Vec2::X * (MARK * west);
        let lift = play.land.solid.map_or(0., |s| s.stand(at, 0.));
        before[side] = (s.actors[id].hp, play.fighters[id].stamina);
        s.actors[id].hp = play.most_health(id);
        s.actors[id].dir = Vec2::X * -west;
        play.fighters[id].stamina = play.balance.stamina.all;
        play.freshen(id, &mut s.actors[id]);
        play.hold(id, at, lift, &mut s.actors);
    }
    play.verdict = None;
    play.duel = Some(Duel {
        who,
        lives: who.map(|id| play.fighters[id].life),
        names: who.map(|id| play.fighters[id].name.clone()),
        rules,
        stake,
        count: COUNT,
        left: u32::from(rules.minutes) * MINUTE,
        before,
        beaten: None,
    });
}
/// The two in the ring do only what the rules allow, and nothing before the start.
pub(super) fn bridle(s: &Snapshot, pads: &mut [Pad]) {
    let Some(duel) = s.play.as_ref().and_then(|p| p.duel.as_ref()) else {
        return;
    };
    for id in duel.who {
        let Some(pad) = pads.get_mut(id) else {
            continue;
        };
        if duel.count > 0 {
            let (aim, ground) = (pad.aim, pad.ground);
            *pad = Pad {
                aim,
                ground,
                ..Pad::still(&s.actors[id])
            };
        } else {
            duel.rules.allow(pad);
        }
    }
}

impl Play {
    /// What is left of a blow that has to do with the ring, or None where it has not.
    pub(super) fn ring_blow(
        &mut self,
        by: usize,
        target: usize,
        hp: f32,
        damage: f32,
    ) -> Option<f32> {
        if let Some(duel) = &mut self.duel
            && let Some(side) = duel.side(target)
        {
            if !duel.fights() || by != target && duel.side(by).is_none() {
                return Some(0.);
            }
            if damage > 0. && damage >= hp - 1. {
                duel.beaten = Some(side);
                return Some((hp - 1.).max(0.));
            }
            return Some(damage);
        }
        self.parted(by, target, false).then_some(0.)
    }
    /// Whether nothing that one of them casts may touch the other. Healing is stopped only for those
    /// who fight a duel.
    pub(super) fn parted(&self, by: usize, target: usize, heals: bool) -> bool {
        if by == target {
            return false;
        }
        let (Some(a), Some(b)) = (self.fighters.get(by), self.fighters.get(target)) else {
            return false;
        };
        if let Some(duel) = &self.duel {
            match (duel.side(by), duel.side(target)) {
                (Some(_), Some(_)) => return !duel.fights(),
                (None, Some(_)) => return true,
                (Some(_), None) => return b.beast.is_none(),
                _ => {}
            }
        }
        let people = a.beast.is_none() && b.beast.is_none();
        !self.open_ring && !heals && people && (inside(a.previous_at) || inside(b.previous_at))
    }
    pub fn duels(&self, id: usize) -> bool {
        self.duel.as_ref().is_some_and(|d| d.side(id).is_some())
    }
    /// Nothing from before goes on in this body.
    fn freshen(&mut self, id: usize, a: &mut Actor) {
        let f = &mut self.fighters[id];
        f.cancel();
        f.ails = Default::default();
        (f.tether, f.travel, f.toil, f.making) = (None, None, None, None);
        (f.frozen, f.stagger, f.broken) = (0., 0, false);
        (a.heat, a.chill, a.shock) = (0., 0., 0.);
    }
    /// The steward hands out what it keeps for somebody, as far as there is room.
    fn pay(&mut self, actors: &[Actor]) {
        for id in 0..self.fighters.len() {
            let busy = self.duels(id);
            let (f, a) = (&mut self.fighters[id], &actors[id]);
            let able = a.hp > 0. && a.kind == Body::Person && f.trade.deal.is_none();
            if f.trade.owed.is_empty() || busy || !able {
                continue;
            }
            let pack = &mut f.gear.pack;
            (f.trade.owed).retain(|t| trade::put(pack, t.clone()).is_err());
        }
    }
}

impl Server {
    /// At the end of a tick: who left the ring, who is beaten, and who has no business in there.
    pub(super) fn referee(&mut self, was: &[Was]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        play.pay(&s.actors);
        if let Some(v) = &mut play.verdict {
            v.left -= 1;
        }
        play.verdict = play.verdict.take().filter(|v| v.left > 0);
        let Some(mut duel) = play.duel.take() else {
            return;
        };
        let mut lost = [false; 2];
        for (side, id) in duel.who.into_iter().enumerate() {
            let (f, a) = (&mut play.fighters[id], &s.actors[id]);
            if f.life != duel.lives[side] || a.hp <= 0. || duel.beaten == Some(side) {
                lost[side] = true;
                continue;
            }
            let turn = match duel.count {
                COUNT => Some(Turn::Called),
                1 => Some(Turn::Begun),
                _ => None,
            };
            f.events.extend(turn.map(Event::Duel));
            // Whoever lies outside is carried back once it is on its feet.
            if a.at.distance(MIDDLE) <= LINE || f.doll.is_some() {
                continue;
            }
            let thrown = was.get(id).is_some_and(|w| w.lay) || a.velocity.length() > 1.5;
            if !thrown {
                lost[side] = true;
                continue;
            }
            let at = MIDDLE + (a.at - MIDDLE).normalize_or(Vec2::X) * EDGE;
            let lift = play.land.solid.map_or(0., |s| s.stand(at, 0.));
            play.hold(id, at, lift, &mut s.actors);
        }
        if duel.count > 0 {
            duel.count -= 1;
        } else {
            duel.left = duel.left.saturating_sub(1);
        }
        let over = match lost {
            [false, false] if duel.left > 0 => None,
            [true, false] => Some(Some(1)),
            [false, true] => Some(Some(0)),
            _ => Some(None),
        };
        for (id, was) in was.iter().enumerate() {
            let (f, a) = (&play.fighters[id], &s.actors[id]);
            let near = a.at.distance(MIDDLE) <= LINE && level(a.lift, 0.);
            let nobody = f.beast.is_some() || f.wisp.is_some() || f.doll.is_some() || a.hp <= 0.;
            if !near || nobody || duel.side(id).is_some() {
                continue;
            }
            let (at, lift) = if was.at.distance(MIDDLE) > LINE {
                (was.at, was.lift)
            } else {
                let free = |p: Vec2| stay::room(p, 0., play, &s.actors);
                foot::nearest(GATE, free).unwrap_or((GATE, 0.))
            };
            if let Some(mount) = play.fighters[id].saddle {
                play.hold(mount, at, lift, &mut s.actors);
            }
            play.hold(id, at, lift, &mut s.actors);
        }
        play.duel = Some(duel);
        if let Some(winner) = over {
            self.end_duel(winner);
        }
    }
    /// Somebody goes out of the world. Before the start that calls the duel off, later it loses.
    pub(crate) fn forfeit(&mut self, id: usize) {
        let duel = self.state.play.as_ref().and_then(|p| p.duel.as_ref());
        if let Some(duel) = duel
            && let Some(side) = duel.side(id)
        {
            let winner = (duel.count == 0).then_some(1 - side);
            self.end_duel(winner);
        }
    }
    fn end_duel(&mut self, winner: Option<usize>) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let Some(duel) = play.duel.take() else { return };
        play.verdict = Some(Verdict {
            names: duel.names.clone(),
            winner,
            left: TOLD,
        });
        for (side, stake) in duel.stake.into_iter().enumerate() {
            let to = duel.who[winner.unwrap_or(side)];
            play.fighters[to].trade.owed.extend(stake);
        }
        for (side, id) in duel.who.into_iter().enumerate() {
            if let Some(physics) = &mut self.physics {
                physics.remove(id);
            }
            let (hp, stamina) = duel.before[side];
            let f = &mut play.fighters[id];
            (f.doll, f.ghost, f.down_ticks, f.rising) = (None, None, 0, 0);
            f.stamina = stamina;
            f.events.push(Event::Duel(match winner {
                None => Turn::Drawn,
                Some(w) if w == side => Turn::Won,
                Some(_) => Turn::Lost,
            }));
            s.actors[id].hp = hp.min(play.most_health(id));
            play.freshen(id, &mut s.actors[id]);
            let wish = GATE + Vec2::X * if side == 0 { -1.5 } else { 1.5 };
            let free = |p: Vec2| stay::room(p, 0., play, &s.actors);
            let (at, lift) = foot::nearest(wish, free).unwrap_or((wish, 0.));
            play.hold(id, at, lift, &mut s.actors);
        }
    }
}
