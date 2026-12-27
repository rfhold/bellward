//! Leading another body. Whoever has the mark of the world and a Possession tablet points at a
//! creature and plays it on the own keys, while the own body stands there in a trance.
//!
//! Nobody changes places in the list. In each tick the pad of the leader goes to the led body, and
//! the own one gets a pad that does nothing. A mob obeys the keys that its mind would press, so all
//! of its moves are there. The mind, the script or the author of the led body rests meanwhile.
//!
//! What an interface shows, all public and read only:
//! - `Fighter::trance`: whom it leads, and `Fighter::ridden`: who leads it
//! - `Play::can_possess`: Ok, or the `Why` that a wish would be refused with
//! - `Refusal::Possess`, `Event::Possessed` and `Event::Woke`
use super::{
    items::{self, Pick, Thing},
    *,
};

/// Why somebody cannot use a thing that asks for the mark of the world. Nothing happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Why {
    Dead,
    /// It does not carry the thing.
    Missing,
    /// The world has not marked it.
    Mark,
    /// Lying, frozen or staggering.
    Helpless,
    /// There is no living creature.
    Nobody,
    /// Somebody leads that one already, or it leads somebody itself.
    Taken,
    /// It leads another body, and that one has no such thing.
    Leads,
}
impl Why {
    /// The reason in plain words. `thing`: the name of what it needs.
    pub fn words(self, thing: &str) -> String {
        match self {
            Why::Dead => "you are dead".into(),
            Why::Missing => format!("needs a {thing}"),
            Why::Mark => format!("the {thing} does not answer to you"),
            Why::Helpless => "you cannot act now".into(),
            Why::Nobody => "there is no creature to lead".into(),
            Why::Taken => "somebody leads that one already".into(),
            Why::Leads => "you lead another body now".into(),
        }
    }
}
/// What ended a trance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    /// The leader wanted it.
    Wish,
    /// The led body died.
    Died,
    /// Something befell the own body.
    Hurt,
    /// One of the two is not in the world any more.
    Gone,
}
impl End {
    /// What whoever comes back is told.
    pub fn words(self) -> &'static str {
        match self {
            End::Wish => "You are back in your own body",
            End::Died => "The body that you led is dead. You are back in your own",
            End::Hurt => "Something befell your own body. You are back in it",
            End::Gone => "The body that you led is gone. You are back in your own",
        }
    }
}

/// The start of a tick: who begins or ends a trance, and the pads of those who are in one.
pub(super) fn lead(s: &mut Snapshot, pads: &mut Vec<Pad>) {
    let play = s.play.as_mut().unwrap();
    for id in 0..pads.len() {
        // Whoever is led has no wishes.
        if play.fighters[id].ridden.is_some() {
            continue;
        }
        // The other one has left, and somebody else may have its number by now.
        let led = play.fighters[id].trance;
        if led.is_some_and(|led| play.fighters[led].ridden != Some(id)) {
            play.wake(id, End::Gone);
            pads[id] = Pad::still(&s.actors[id]);
            continue;
        }
        if let Some(Pick::Possess(whom)) = pads[id].pick {
            pads[id].pick = None;
            if play.fighters[id].trance.is_some() {
                play.wake(id, End::Wish);
                pads[id] = Pad::still(&s.actors[id]);
            } else {
                let whom = whom.ok_or(Why::Nobody);
                match whom.and_then(|j| play.can_possess(id, j, &s.actors).map(|_| j)) {
                    Ok(whom) => {
                        play.enter(id, whom, &mut s.actors);
                        pads[id] = Pad::still(&s.actors[whom]);
                    }
                    Err(why) => {
                        let why = Event::Refused(Refusal::Possess(why));
                        play.fighters[id].events.push(why);
                    }
                }
            }
        }
        if let Some(led) = play.fighters[id].trance {
            for p in s.actors.iter().take(led + 1).skip(pads.len()) {
                pads.push(Pad::still(p));
            }
            pads[led] = pads[id];
            pads[id] = Pad::still(&s.actors[id]);
        }
    }
}
impl Snapshot {
    /// The body at the controls of this window.
    pub fn you(&self) -> usize {
        self.leads(self.local)
    }
    pub fn controlled(&self) -> &Fighter {
        &self.play.as_ref().unwrap().fighters[self.you()]
    }
    pub fn own_health(&self) -> f32 {
        self.controlled()
            .wisp
            .map_or_else(|| self.actors[self.you()].hp.max(0.), |w| w.health)
    }
    /// Whom this one moves with its keys: itself, or the body that it leads.
    pub fn leads(&self, id: usize) -> usize {
        let f = self.play.as_ref().and_then(|p| p.fighters.get(id));
        f.and_then(|f| f.trance).unwrap_or(id)
    }
}
impl Pad {
    /// Of somebody who only stands there.
    pub fn still(p: &Actor) -> Self {
        Self {
            aim: p.at + p.dir * 10.,
            ..Default::default()
        }
    }
}

impl Fighter {
    pub(crate) fn unaware(&self) -> bool {
        self.ridden.is_some() || self.was_ridden
    }
    pub(super) fn let_go(&mut self) {
        self.gathering = None;
        self.cancel();
        self.shift = 0;
        self.soon = [0; 2];
        self.later = None;
        self.stale = None;
    }
}
impl Play {
    /// Gives somebody the mark of the world with the things that ask for it, or takes all of it
    /// away. False: the pack has no room for them.
    pub fn mark(&mut self, id: usize, on: bool) -> bool {
        let f = &mut self.fighters[id];
        f.admin = on;
        // All that a dead one owns lies in its grave.
        let grave = self.graves.iter_mut().find(|g| g.owner == id);
        let gear = grave.map_or(&mut f.gear, |g| &mut g.gear);
        let mut room = true;
        for item in items::RELICS.into_iter().filter_map(items::index) {
            if !on {
                gear.pack.retain(|t| t.item != item);
            } else if gear.count(item) == 0 {
                room &= gear.stow(Thing::new(item)).is_ok();
            }
        }
        room
    }
    /// Could this one lead that one now? Why not, in the order of the rule.
    pub fn can_possess(&self, id: usize, whom: usize, actors: &[Actor]) -> Result<(), Why> {
        self.may(id, items::POSSESSION, actors)?;
        let lives = |p: &Actor| p.hp > 0. && p.kind.living();
        let Some(f) = (self.fighters.get(whom)).filter(|_| whom != id && lives(&actors[whom]))
        else {
            return Err(Why::Nobody);
        };
        let taken = f.ridden.is_some() || f.trance.is_some();
        if taken { Err(Why::Taken) } else { Ok(()) }
    }
    /// Whether this one may use a thing that asks for the mark of the world.
    pub(super) fn may(&self, id: usize, thing: &str, actors: &[Actor]) -> Result<(), Why> {
        let (p, f) = (&actors[id], &self.fighters[id]);
        let has = items::index(thing).is_some_and(|item| f.gear.count(item) > 0);
        let reasons = [
            (f.ridden.is_some(), Why::Leads),
            (p.hp <= 0. && f.wisp.is_none(), Why::Dead),
            (!has, Why::Missing),
            (!f.admin, Why::Mark),
            (
                f.doll.is_some() || f.frozen > 0. || f.stagger > 0,
                Why::Helpless,
            ),
        ];
        let why = reasons.into_iter().find(|r| r.0);
        why.map_or(Ok(()), |r| Err(r.1))
    }
    fn enter(&mut self, id: usize, whom: usize, actors: &mut [Actor]) {
        self.halt(id, &actors[id], teleport::Why::Acted);
        self.rest(id, None);
        let f = &mut self.fighters[id];
        f.let_go();
        f.roll = 0;
        f.dash = 0;
        actors[id].locomotion = Vec2::ZERO;
        f.trance = Some(whom);
        f.events.push(Event::Possessed(whom));
        let f = &mut self.fighters[whom];
        f.let_go();
        f.ridden = Some(id);
        f.was_ridden = true;
        if let Some(b) = &mut f.beast {
            b.rouse();
        }
    }
    /// The leader is back in the own body, and the other one is its own master again.
    fn wake(&mut self, id: usize, end: End) {
        let Some(led) = self.fighters[id].trance.take() else {
            return;
        };
        self.fighters[id].events.push(Event::Woke(end));
        let f = &mut self.fighters[led];
        if f.ridden == Some(id) {
            f.ridden = None;
            f.let_go();
        }
    }
    /// It leaves the world. Whoever leads it is told so in the next tick.
    pub(crate) fn unbind(&mut self, id: usize) {
        self.wake(id, End::Gone);
        self.fighters[id].ridden = None;
    }
    /// The end of a tick: what has befallen those in a trance, and the bodies that they lead.
    pub(super) fn trances(&mut self, actors: &[Actor], before: &[(Vec2, f32)]) {
        for id in 0..self.fighters.len() {
            let (p, f) = (&actors[id], &self.fighters[id]);
            let Some(led) = f.trance else {
                continue;
            };
            let touched = self.touches.iter().any(|t| t.id == id && t.amount > 0.);
            let hurt = f.hurt || touched || p.hp < before[id].1 - 1e-3;
            let dead = p.hp <= 0. && f.wisp.is_none();
            let falls = dead || f.doll.is_some() || f.frozen > 0. || f.stagger > 0;
            let other = &actors[led];
            if hurt || falls {
                self.wake(id, End::Hurt);
            } else if other.hp <= 0. || !other.kind.living() {
                self.wake(id, End::Died);
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
