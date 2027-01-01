//! What only some kinds do while nothing is the matter. A raven carries things home, a spider hangs
//! over the way, a crocodile hides in the water.
use super::{
    Clip, Fierce, Temper,
    mind::{Me, Mind, Thought, Wish},
    moves::{Button, What},
    pose::Place,
};
use crate::sim::{items::Loose, level};
use glam::Vec2;

/// Metres from its home in which a thief looks for things, and around it where its hoard lies.
const LOOKS: f32 = 30.;
const HOARD: f32 = 3.;
/// Metres around a thing in which nobody may be, or it is watched.
const WATCHED: f32 = 9.;
/// Share of its quiet moments in which a thief looks for something, and in which one that wants to
/// hang on a thread looks for a tree.
const GREED: f32 = 0.35;
const CLIMBS: f32 = 0.6;
/// Places at home that it looks at for such a tree.
const PERCHES: usize = 64;
/// Metres to somebody from which it hides in the water from what they throw.
const DIVES: f32 = 4.;

impl Me<'_> {
    pub(super) fn number(&self, mine: impl Fn(What) -> bool) -> Option<usize> {
        self.row.moves.iter().position(|m| mine(m.what))
    }
    /// The key that takes it to this place.
    pub(super) fn key(&self, to: Place) -> Option<Button> {
        let there = |w: What| matches!(w, What::Go(place) if place == to);
        self.number(there).map(|i| self.row.moves[i].button)
    }
    /// The key that brings it down from the air. For the dragon that is a blow.
    pub(super) fn down(&self) -> Option<Button> {
        let mut moves = self.row.moves.iter();
        let lands = moves.find(|m| m.from == Place::Air && m.clip == Clip::Landing);
        let key = self.key(Place::Ground).or(lands.map(|m| m.button));
        key.filter(|_| self.clears())
    }
    /// Nothing stands below it where it would come down. Only the dragon is big enough to care.
    pub(super) fn clears(&self) -> bool {
        let solid = self.scene.play.land.solid;
        let flies = self.b.kind == super::Beast::Dragon && self.b.place == Place::Air;
        !flies || solid.is_none_or(|s| s.room(self.p.at, self.b.base()))
    }
    /// Metres around the end of its thread on which it can drop.
    pub(super) fn drop_range(&self) -> f32 {
        let moves = self.row.moves.iter().filter(|m| m.from == Place::Thread);
        let far = moves.filter_map(|m| match m.what {
            What::Blow(blow) => Some(blow.far),
            _ => None,
        });
        far.fold(0., f32::max)
    }
    /// Somebody who does not belong to the wild is this close.
    fn company(&self, at: Vec2, near: f32) -> bool {
        let mut people = self.scene.people.iter().filter(|q| !q.wild);
        people.any(|q| q.at.distance(at) < self.scene.play.fighters[q.id].noticed(near))
    }
    /// Metres from the middle of its body to the bill as that closes.
    fn bill(&self) -> f32 {
        self.b
            .model()
            .tip(if self.b.kind == super::Beast::Goblin {
                Clip::Grab
            } else {
                Clip::Snatch
            })
            .unwrap_or(0.4)
    }
}
impl Mind {
    /// How much a place is against its habits, in metres of a longer way.
    pub(super) fn dislikes(&self, me: &Me, at: Vec2) -> f32 {
        let mut out = 0.;
        if me.row.flies.is_some() && me.company(at, WATCHED) {
            out += 60.;
        }
        if me.key(Place::Thread).is_some() && !me.bough(at) {
            out += 12.;
        }
        out
    }
    /// What a hunter does with nobody around.
    pub(super) fn prowl(&mut self, me: &Me, how: &Fierce) {
        if self.steals(me) {
            return;
        }
        let away = me.p.at.distance(me.herd.at) > me.herd.radius;
        let ground = me.b.place == Place::Ground;
        let spins = me.key(Place::Thread).is_some() && me.b.kind != super::Beast::SpiderQueen;
        let hangs = spins && me.leads(Place::Thread);
        let perch = if ground && spins && !hangs && self.roll() < CLIMBS {
            self.perch(me)
        } else {
            None
        };
        if let Some(at) = perch {
            (self.wish, self.left) = (Wish::Go(at), self.ticks(8., 14.));
            self.towards(me, at);
        } else if me.b.place == Place::Air || ground && (away || self.roll() < how.roams) {
            self.walk_on(me);
        } else if hangs || !ground {
            (self.wish, self.left) = (Wish::Lurk, self.ticks(40., 90.));
        } else {
            (self.wish, self.left) = (Wish::Rest, self.ticks(4., 12.));
        }
    }
    /// A place at home where its thread would hold.
    fn perch(&mut self, me: &Me) -> Option<Vec2> {
        let spots = &me.herd.spots;
        (0..PERCHES).find_map(|_| {
            let k = (self.roll() * spots.len() as f32) as usize;
            spots.get(k).copied().filter(|at| me.bough(*at))
        })
    }
    /// Goes up its thread, and stays there or under water until its time is over.
    pub(super) fn lurks(&mut self, me: &Me, out: &mut Thought) {
        let b = me.b;
        if b.place == Place::Ground && b.free() && b.rest == 0 {
            if std::mem::take(&mut self.hide) {
                out.pad.press = me.key(Place::Under);
            } else if b.kind.strong() {
                // It climbs only in a fight, and is down for something else.
                self.left = 0;
            } else if self.left > 60 && me.leads(Place::Thread) {
                out.pad.press = me.key(Place::Thread);
            }
        }
        if b.place == Place::Under {
            // Off to where they do not look for it.
            out.pad.movement = self.way * 0.6;
            out.pad.press = me.key(Place::Under).filter(|_| self.left < 3);
        }
    }
    /// Whoever can hides under water from somebody who is not close.
    pub(super) fn dives(&mut self, me: &Me, far: f32) -> bool {
        let Some(i) = me.number(|w| matches!(w, What::Go(Place::Under))) else {
            return false;
        };
        let can = me.b.place == Place::Ground && me.b.free() && me.b.rests[i] == 0;
        if far < DIVES || !can || !me.leads(Place::Under) {
            return false;
        }
        (self.wish, self.left) = (Wish::Lurk, self.ticks(4., 8.));
        self.way = self.passage(me, true, |way| way.dot(me.p.dir));
        self.hide = true;
        true
    }
    /// Whether it goes for a thing now, or brings one home.
    pub(super) fn steals(&mut self, me: &Me) -> bool {
        if !matches!(me.row.temper, Temper::Thief) && me.b.kind != super::Beast::Goblin {
            return false;
        }
        let home = me.herd.at;
        if me.b.holds.is_some() {
            (self.wish, self.left) = (Wish::Go(home), self.ticks(20., 30.));
            self.towards(me, home);
            return true;
        }
        if self.roll() > GREED {
            return false;
        }
        let there = |l: &&Loose| {
            let far = l.at.distance(home);
            (HOARD..LOOKS).contains(&far)
                && level(l.lift, me.floor())
                && me.ground.free(l.at)
                && !me.company(l.at, WATCHED)
        };
        let far = |l: &Loose| l.at.distance(me.p.at);
        let all = me
            .scene
            .play
            .items
            .nearby(home, LOOKS)
            .map(|(_, l)| l)
            .filter(there);
        let Some(l) = all.min_by(|a, b| far(a).total_cmp(&far(b))) else {
            return false;
        };
        (self.wish, self.left) = (Wish::Fetch(l.at), self.ticks(15., 25.));
        self.towards(me, l.at);
        true
    }
    /// Whether the thing still lies there and nobody has come close to it.
    pub(super) fn fetches(&self, me: &Me, at: Vec2) -> bool {
        let there = |l: &Loose| l.at.distance(at) < 0.3;
        me.b.holds.is_none()
            && me.scene.play.items.nearby(at, 0.3).any(|(_, l)| there(l))
            && !me.company(at, WATCHED * 0.6)
    }
    /// Closes its bill on the thing that lies there.
    pub(super) fn picks(&mut self, me: &Me, at: Vec2, out: &mut Thought) {
        let to = at - me.p.at;
        if me.b.place != Place::Ground || (to.length() - me.bill()).abs() > 0.3 && to.length() > 0.3
        {
            return;
        }
        out.pad.movement = to.normalize_or(me.p.dir) * 0.05;
        out.pad.aim = at;
        if to.normalize_or(me.p.dir).dot(me.p.dir) > 0.9 && me.b.free() && me.b.rest == 0 {
            out.pad.press = me
                .number(|w| matches!(w, What::Take))
                .map(|i| me.row.moves[i].button);
        }
    }
    /// Opens its bill at home.
    pub(super) fn lays_down(&mut self, me: &Me, goal: Vec2, out: &mut Thought) {
        let home = goal.distance(me.p.at) < HOARD * 0.5;
        if me.b.holds.is_some() && home && me.b.place == Place::Ground && me.b.free() {
            out.pad.movement = Vec2::ZERO;
            if me.b.rest == 0 {
                out.pad.press = me
                    .number(|w| matches!(w, What::Take))
                    .map(|i| me.row.moves[i].button);
            }
        }
    }
}
