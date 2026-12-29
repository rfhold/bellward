//! Dying and coming back: the ghost, the grave and whoever may open it.
//!
//! A body stays the `Actor` it was. The ghost has a place of its own in its `Fighter`, so no
//! rule of the fight ever finds it.
use super::{
    bell,
    items::Gear,
    land::{Land, around, depth},
    motion::{SPRINT, WALK, cadence, steer},
    play::Notice,
    *,
};
use crate::sim::items::ItemIndex;
use crate::{
    stance,
    terrain::{FALLS, TERRAIN, cave, to_rim},
};

/// Metres a ghost gets away from its body.
pub const TETHER: f32 = 3.;
/// Ticks the pick-up key is held to give up or to rise.
pub const HOLD_TICKS: u32 = 120;
/// Metres to the grave from which its owner can rise.
pub const GRAVE_REACH: f32 = 1.9;
/// From the middle of a grave to the place where its owner stands up.
const STAND: f32 = 1.25;
/// Ticks in which the pad still reaches the body, which does nothing with it.
pub(super) const LAST: u32 = 20;
/// Metres between two graves, and from a grave to trees, rocks and water.
const APART: f32 = 2.4;
const ROOM: f32 = 0.75;
/// Half the length and width of a grave.
const HALF: Vec2 = vec2(0.6, 0.9);

/// Somebody whose body lies dead or is buried.
#[derive(Clone, Debug)]
pub struct Ghost {
    /// Tied to the body. Only now somebody can revive it.
    pub bound: bool,
    /// Where it is and how it moves.
    pub me: Actor,
    /// Looks and pose. Its gear is a picture, the things themselves lie with the body.
    pub form: Box<Fighter>,
    /// Ticks the key has been held.
    pub held: u32,
    /// The key was down when this began and has to come up first.
    pub(crate) stale: bool,
    /// Ticks since it died or gave up.
    pub age: u32,
}
/// A body that nobody can revive any more, with all that it carried.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Grave {
    pub owner: usize,
    pub at: Vec2,
    /// To the foot.
    pub dir: Vec2,
    /// `Gear::worn`, `Gear::belt` and `Gear::pack` still tell what was worn.
    #[serde(skip)]
    pub(crate) gear: Gear,
    /// Ticks since it was dug.
    pub age: u32,
}
impl Grave {
    pub fn stand(&self) -> Vec2 {
        self.at + self.dir * STAND
    }
    fn things(&self) -> impl Iterator<Item = ItemIndex> + '_ {
        let worn = self.gear.worn.iter().flatten().copied();
        let belt = self.gear.belt.iter().flatten().copied();
        worn.chain(belt)
            .chain(self.gear.pack.iter().map(|t| t.item))
    }
}
/// The one rule about who gets what out of a grave.
pub(crate) fn may_take(grave: &Grave, taker: usize, _item: ItemIndex) -> bool {
    grave.owner == taker
}
/// Where ghosts without a body begin.
fn start_place(land: &Land, f: &Fighter) -> Vec2 {
    let start = f.pupil.map_or(start::START, |_| bell::WAKE);
    land.solid.map_or(Vec2::ZERO, |_| start)
}
/// Metres that a ghost keeps from a cliff, and that it sinks or climbs in a second.
const SHY: f32 = 0.3;
const FOLLOW: f32 = 7.5;
/// It does not follow a floor that ends deeper than this, as long as it is tied to a body up there.
const EDGE: f32 = 0.7;

impl Ghost {
    pub(crate) fn new(p: &Actor, f: &Fighter, at: Vec2, bound: bool) -> Self {
        let mut me = Actor::new(at, p.dir, Body::Person);
        (me.hp, me.lift) = (0., p.lift);
        let form = Fighter {
            previous_at: at,
            human: f.human,
            gear: f.gear.clone(),
            stamina: balance::Numbers::default().stamina.all,
            ..Default::default()
        };
        Self {
            bound,
            me,
            form: Box::new(form),
            held: 0,
            stale: true,
            age: 0,
        }
    }
    /// The floor under it. Graves lie under the open sky, so whoever is on the way to one floats
    /// over the mouth of a cave. Down there it would find no way on.
    fn floor(&self, solid: &Solid, at: Vec2) -> f32 {
        if self.bound {
            solid.stand(at, self.me.lift)
        } else {
            let floor = solid.stand(at, self.me.lift.max(0.));
            if cave::ramp(at).is_some() {
                floor.max(0.)
            } else {
                floor
            }
        }
    }
    /// The next place in the world. Walls, trees, people and water do not count, cliffs and the
    /// edge of the world do.
    fn drift(&self, solid: &Solid, body: Vec2) -> Vec2 {
        let (from, way) = (self.me.at, self.me.locomotion * DT);
        let tied = |p: Vec2| {
            let p = p.clamp(solid.low + SHY, solid.high - SHY);
            if self.bound {
                body + (p - body).clamp_length_max(TETHER)
            } else {
                p
            }
        };
        let cliffs = &TERRAIN.cliffs;
        let into = |p: Vec2| (cliffs.iter().map(|c| to_rim(&c.rim, p))).fold(f32::MIN, f32::max);
        let below = self.bound && cave::below(from, self.me.lift);
        let most = if below { 0. } else { into(from).max(-SHY) };
        // Along the cliff, if not straight on.
        [0., 0.5, -0.5, 1., -1., 1.4, -1.4]
            .map(|turn: f32| tied(from + Vec2::from_angle(turn).rotate(way) * turn.cos()))
            .into_iter()
            .find(|&p| {
                let floor = self.floor(solid, p);
                if below {
                    cave::PLAN.under(p) && floor <= self.me.lift + EDGE
                } else {
                    TERRAIN.ocean(p) < FALLS - SHY && into(p) <= most && floor > -EDGE
                }
            })
            .unwrap_or(from)
    }
    /// Walk through everything. `body` holds a bound one.
    pub(super) fn haunt(&mut self, pad: &Pad, body: &Actor, solid: Option<&Solid>, tick: u32) {
        let old = self.form.outline(&self.me, tick);
        let was = stance::Moment::of(&self.me, &self.form);
        let me = &mut self.me;
        let sprint = pad.sprint && pad.movement != Vec2::ZERO;
        let pace = if sprint { SPRINT } else { WALK };
        me.locomotion = steer(me.locomotion, pad.movement.clamp_length_max(1.) * pace, 1.);
        let from = me.at;
        if let Some(solid) = solid {
            let at = self.drift(solid, body.at);
            let ground = self.floor(solid, at);
            let me = &mut self.me;
            me.at = at;
            // Outside the wall of an upper floor it hangs in the air, or it could not come back.
            let hangs = self.bound && me.lift - ground > EDGE && me.lift < body.lift + EDGE;
            if !hangs {
                me.lift += (ground - me.lift).clamp(-FOLLOW * DT, FOLLOW * DT);
            }
        } else {
            me.at = (me.at + me.locomotion * DT).clamp(Vec2::splat(-21.), Vec2::splat(21.));
            if self.bound {
                me.at = body.at + (me.at - body.at).clamp_length_max(TETHER);
            }
        }
        let me = &mut self.me;
        me.speed = me.locomotion.length().min(me.at.distance(from) / DT) / WALK;
        me.stride += DT * cadence(me.speed);
        let look = if sprint {
            me.locomotion
        } else {
            pad.aim - me.at
        };
        let turn = me.dir.angle_to(look.normalize_or(me.dir));
        let most = play::VEER;
        me.dir = Vec2::from_angle(turn.clamp(-most, most)).rotate(me.dir);
        self.form.previous_at = from;
        self.form.settle(was, old, &self.me, tick + 1);
        self.age = self.age.saturating_add(1);
    }
}

/// Open ground for a grave and whoever stands in front of it: under the sky, off floors, stairs,
/// bridges and paving, away from walls, doors and cliffs, and where its owner can walk to.
fn open_ground(solid: &Solid, at: Vec2, dir: Vec2) -> bool {
    if !foot::walkable(at) || !foot::walkable(at + dir * STAND) {
        return false;
    }
    // So close together that not even a rail fits between them.
    let spots: [Vec2; 32] = std::array::from_fn(|i| {
        let along = -HALF.y + (i / 4) as f32 * (HALF.y + STAND + 0.2) / 7.;
        at + dir * along + dir.perp() * HALF.x * ((i % 4) as f32 / 1.5 - 1.)
    });
    let away = |p: Vec2, o: &solid::Opening| {
        let way = p - o.at;
        way.dot(o.way).abs() > DOORWAY || way.perp_dot(o.way).abs() > o.half + 0.5
    };
    spots.iter().all(|&p| {
        solid.floor(p, SKY) == 0.
            && solid.room(p, 0.)
            && !TERRAIN.cliffs.iter().any(|c| c.near(p, FOOT))
    }) && (crate::build::TOWN.iter())
        .filter(|t| t.is_building() && t.middle().distance(at) < t.reach + 2.)
        .all(|t| (0..t.site.plan.storeys.len()).all(|s| spots.iter().all(|p| !t.inside(*p, s))))
        && (solid.openings.iter())
            .filter(|o| o.low < 1.5 && o.at.distance(at) < 8.)
            .all(|o| spots.iter().all(|p| away(*p, o)))
}
/// Metres in front of a door that stay clear, and to the foot of a cliff.
const DOORWAY: f32 = 2.;
const FOOT: f32 = 1.5;
/// Above every roof.
const SKY: f32 = 90.;

/// The nearest place where a grave fits: dry, clear of trees, rocks and other graves, and on the
/// side of the wall of First Bell where its owner may walk.
pub(crate) fn grave_place(
    at: Vec2,
    dir: Vec2,
    actors: &[Actor],
    graves: &[Grave],
    land: &Land,
    learns: bool,
) -> Vec2 {
    let fits = |p: Vec2| {
        let side = dir.perp();
        let dry = || {
            (-1..=2).all(|k| {
                (-1..=1).all(|i| {
                    let corner = p + dir * (HALF.y * k as f32) + side * (HALF.x * i as f32);
                    depth(corner) == 0. && depth(p + (corner - p) * 1.3) == 0.
                })
            })
        };
        let free = |q: Vec2, r: f32| {
            // The nearest point of the grave and of the place in front of it.
            let along = (q - p).dot(dir).clamp(-HALF.y, STAND + 0.4);
            let across = (q - p).dot(side).clamp(-HALF.x, HALF.x);
            q.distance(p + dir * along + side * across) > r
        };
        let open = match land.solid {
            Some(solid) => open_ground(solid, p, dir),
            None => p.abs().max_element() < 18.5,
        };
        super::bell::inside(p) == learns
            && open
            && dry()
            && (around(Some(land), actors.len(), p, p, 4.).into_iter())
                .map(|i| &actors[i])
                .filter(|a| a.kind.rooted() && !cave::below(a.at, a.lift))
                .all(|a| free(a.at, a.radius() + ROOM - 0.4))
            && graves.iter().all(|g| g.at.distance(p) >= APART)
    };
    foot::around(at)
        .take(if land.solid.is_some() {
            usize::MAX
        } else {
            24_000
        })
        .find(|&p| fits(p))
        .unwrap_or(at)
}

impl Play {
    pub fn grave_of(&self, id: usize) -> Option<&Grave> {
        self.graves.iter().find(|g| g.owner == id)
    }
}
impl Snapshot {
    /// The character as its player sees it: the ghost of somebody who is dead.
    pub fn self_of(&self, id: usize) -> &Actor {
        let ghost = self.play.as_ref().and_then(|p| p.fighters.get(id));
        match ghost.and_then(|f| f.ghost.as_ref()) {
            Some(g) => &g.me,
            None => &self.actors[id],
        }
    }
}

impl Server {
    /// The current takes the body too. Release any trance before putting its things ashore.
    pub(super) fn waterfall(&mut self) -> Vec<usize> {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut fallen = vec![];
        let mut washed = vec![];
        if play.land.solid.is_none() {
            return fallen;
        }
        // Riders follow their mounts after this step. Both must go over the rim together.
        for (id, f) in play.fighters.iter().enumerate() {
            if let Some(j) = f.saddle
                && TERRAIN.ocean(s.actors[j].at) >= FALLS
            {
                s.actors[id].at = s.actors[j].at;
            }
        }
        for (id, (p, f)) in s.actors.iter_mut().zip(&mut play.fighters).enumerate() {
            if !p.kind.living() || TERRAIN.ocean(p.at) < FALLS {
                continue;
            }
            if f.ridden.is_none()
                && f.beast.as_ref().is_some_and(|b| {
                    b.kind == beasts::Beast::Dragon
                        && b.place == beasts::Place::Air
                        && b.coming.is_some_and(|c| c.age > 0 && c.age < 180)
                })
            {
                continue;
            }
            play.trace.health(id, p.hp, 0., id, trace::Via::Falls(p.at));
            p.hp = 0.;
            if f.mount.is_some() {
                p.at = TERRAIN.beach(p.at);
                (p.lift, p.fall, p.velocity, p.locomotion) = (0., 0., Vec2::ZERO, Vec2::ZERO);
                f.previous_at = p.at;
                f.doll = None;
                if let Some(physics) = &mut self.physics {
                    physics.remove(id);
                }
                play.land.stray(id);
            } else if let Some(b) = &mut f.beast {
                b.bones = beasts::Bones::Scattered;
                b.left = 0.;
                p.kind = Body::Gone;
                if let Some(thing) = b.holds.take() {
                    washed.push((thing, TERRAIN.beach(p.at)));
                }
            } else {
                fallen.push(id);
            }
        }
        for (thing, at) in washed {
            play.shed(thing, at, 0., &s.actors);
        }
        fallen
    }
    /// Let ghosts walk, give up and rise. `pads` are the wishes of everybody.
    pub(super) fn ghosts(&mut self, pads: &[Pad]) {
        let tick = self.state.tick;
        let play = self.state.play.as_mut().unwrap();
        let solid = play.land.solid;
        for g in &mut play.graves {
            g.age = g.age.saturating_add(1);
        }
        let (mut quit, mut back) = (vec![], vec![]);
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let p = &self.state.actors[id];
            if p.hp > 0. {
                f.ghost = None;
                continue;
            }
            if f.ghost.is_none() {
                if f.led && p.kind == Body::Person {
                    f.ghost = Some(Ghost::new(p, f, p.at, true));
                }
                continue;
            }
            let g = f.ghost.as_mut().unwrap();
            let pad = pads.get(id).copied().unwrap_or(Pad {
                aim: g.me.at + g.me.dir,
                ..Pad::default()
            });
            g.haunt(&pad, p, solid, tick - 1);
            let beside = g.me.at.distance(p.at) <= GRAVE_REACH;
            let near = g.bound || beside && solid::level(g.me.lift, p.lift);
            g.stale &= pad.hold;
            g.held = if pad.hold && !g.stale && near {
                g.held + 1
            } else {
                0
            };
            if g.held >= HOLD_TICKS {
                if g.bound { &mut quit } else { &mut back }.push(id);
            }
        }
        for id in quit {
            self.bury(id);
        }
        for id in back {
            self.return_from_grave(id);
        }
    }
    /// Nobody can revive this one any more. The things go into a grave.
    pub(crate) fn bury(&mut self, id: usize) {
        if let Some(physics) = &mut self.physics {
            physics.remove(id);
        }
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let dir = Vec2::Y;
        let mut at = s.actors[id].at;
        if play.land.solid.is_some() && TERRAIN.ocean(at) >= FALLS {
            at = TERRAIN.beach(at);
        }
        let at = grave_place(
            at,
            dir,
            &s.actors,
            &play.graves,
            &play.land,
            play.fighters[id].pupil.is_some(),
        );
        let start = start_place(&play.land, &play.fighters[id]);
        let ground = play.land.solid.map_or(0., |s| s.stand(start, 0.));
        let f = &mut play.fighters[id];
        let mut ghost = Ghost::new(&s.actors[id], f, start, false);
        (ghost.me.dir, ghost.me.lift) = (Vec2::Y, ground);
        let gear = std::mem::take(&mut f.gear);
        f.reset(at);
        f.ghost = Some(ghost);
        s.actors[id] = Actor {
            hp: 0.,
            ..Actor::new(at, dir, Body::Gone)
        };
        play.graves.push(Grave {
            owner: id,
            at,
            dir,
            gear,
            age: 0,
        });
        play.cues.push(Cue::new(CueKind::Grave, id, at, at + dir));
    }
    fn return_from_grave(&mut self, id: usize) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let Some(i) = (play.graves.iter())
            .position(|g| g.owner == id && g.things().all(|item| may_take(g, id, item)))
        else {
            return;
        };
        let grave = play.graves.remove(i);
        let taken = |p: Vec2| {
            let body = |(j, a): (usize, &Actor)| {
                j != id
                    && a.hp > 0.
                    && solid::level(a.lift, 0.)
                    && a.at.distance(p) < a.radius() + 0.4
            };
            let walled = |s: &Solid| !s.room(p, 0.) || !s.clear(grave.at, p, 0.);
            depth(p) > 0.
                || play.land.solid.is_some_and(walled)
                || s.actors.iter().enumerate().any(body)
        };
        let at = (0..2000)
            .map(|i| grave.stand() + Vec2::from_angle(i as f32 * 2.4) * (0.1 * (i as f32).sqrt()))
            .find(|&p| !taken(p))
            .unwrap_or(grave.stand());
        let dir = play.fighters[id]
            .ghost
            .as_ref()
            .map_or(grave.dir, |g| g.me.dir);
        s.actors[id] = Actor {
            hp: play.balance.healing.grave,
            lift: play.land.solid.map_or(0., |s| s.stand(at, 0.)),
            ..Actor::new(at, dir, Body::Person)
        };
        let f = &mut play.fighters[id];
        f.reset(at);
        f.gear = grave.gear;
        play.cues.push(Cue::new(CueKind::Back, id, at, grave.at));
    }
}
impl Fighter {
    /// As new, but still the same one.
    fn reset(&mut self, at: Vec2) {
        // The chest is not on the body, so death takes nothing out of it.
        let trade = super::trade::Trade {
            deal: None,
            revision: self.trade.revision.wrapping_add(1),
            ..std::mem::take(&mut self.trade)
        };
        *self = Self {
            previous_at: at,
            human: self.human,
            name: std::mem::take(&mut self.name),
            life: self.life,
            led: self.led,
            was_ridden: self.was_ridden,
            endless: self.endless,
            events: std::mem::take(&mut self.events),
            skills: self.skills,
            circles: self.circles,
            party: self.party,
            admin: self.admin,
            pupil: self.pupil,
            keeper: self.keeper,
            outlaw: self.outlaw,
            reputation: self.reputation,
            trade,
            stamina: balance::Numbers::default().stamina.all,
            notice: None::<Notice>,
            ..Default::default()
        };
    }
}

/// The ghosts of a picture between two ticks.
pub(super) fn blend(old: &Play, new: &mut Play, tick: u32, jump: f32, t: f32) {
    for (f, was) in new.fighters.iter_mut().zip(&old.fighters) {
        let (Some(g), Some(w)) = (&mut f.ghost, &was.ghost) else {
            continue;
        };
        if g.bound != w.bound || w.me.at.distance(g.me.at) > jump {
            continue;
        }
        let (p, q) = (w.form.joints(&w.me, tick - 1), g.form.joints(&g.me, tick));
        let nod = |f: &Fighter, a: &Actor, tick| stance::plan_nod(a, f, tick);
        let nods = [nod(&w.form, &w.me, tick - 1), nod(&g.form, &g.me, tick)];
        g.form.shown = Some((
            std::array::from_fn(|k| p[k].lerp(q[k], t)),
            nods[0] + (nods[1] - nods[0]) * t,
        ));
        g.me = blend::between(&w.me, &g.me, t);
        for (yaw, from) in g.form.feet.iter_mut().zip(w.form.feet) {
            *yaw = from + (*yaw - from) * t;
        }
    }
}

#[cfg(test)]
mod tests;
