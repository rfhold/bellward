//! The teleport circles, and what their tablets do. A circle is a row in `assets/circles.txt`, with
//! its tablet, color and sigil, and a line in `assets/world.txt` or `assets/land/` for its place.
//!
//! Whoever has stood in a circle knows it and can go back with its tablet. `Pick::Travel` begins the
//! cast. The caster stands still for its time, and whatever else it does or suffers ends it. The
//! runes are paid on arrival, so a broken cast costs nothing. Those of its party who stand near
//! enough by then come along. The numbers are in the balance.
//!
//! The last row is the island in the sky. It has no ring of stones and nobody finds it: only a pupil
//! has its tablet, which takes nobody along and costs nothing but time. See `sim::bell`.
//!
//! What an interface shows, all public and read only:
//! - `CIRCLES`: name, tablet, color, sigil and place of each
//! - `Fighter::knows`: whether it has stood in a circle
//! - `Fighter::travel`: the cast that goes on, with `Travel::done` from 0 to 1
//! - `Play::can_travel`: Ok, or the `Why` that a wish would be refused with
//! - `Play::company`: who would come along at this moment
//! - `Refusal::Teleport`, `Event::NewCircle`, `Event::TeleportBroke` and `Event::Teleported`, each
//!   with its circle by place in `CIRCLES`, and `Why::words` for the reason
use super::{
    ails::Ail,
    doll::Physics,
    items::{self, Pick},
    land::{self, depth_at},
    solid::{self, Solid},
    *,
};
use crate::sim::items::ItemIndex;
use crate::terrain::TERRAIN;
use glam::{Vec3, Vec3Swizzles};
use std::sync::LazyLock;

const FILE: &str = include_str!("../../assets/circles.txt");
/// Whoever is nearer to the middle than this stands in the circle.
pub const INSIDE: f32 = 2.9;
/// The floor of a circle, and the ground round it where nothing grows.
pub(crate) const FLOOR: f32 = 2.8;
pub const CLEAR: f32 = 4.6;
/// How high its stones stand. Arrows count boulders as high as this too.
pub(crate) const STONE: f32 = 1.15;
/// Radius of the light round somebody who travels alone.
pub(crate) const ALONE: f32 = 1.3;
/// People arrive this near to the middle and this far apart. They stand as they stood, but closer.
const NEAR: f32 = 2.4;
const APART: f32 = 0.85;
const CLOSER: f32 = 0.55;
/// Metres to a body that lies there.
const LYING: f32 = 0.5;
/// Metres a second, and metres, from which a caster counts as pushed.
const PUSH: f32 = 0.3;
const SHIFT: f32 = 0.35;
/// Arcane and Wind, by place in `items::RUNES`.
const RUNES: [usize; 2] = [0, 5];

/// The stones of every circle, before it is turned: middle, way outward in degrees, and half their
/// depth and width. They are those of `art/world/circle/build.py`; a test compares them.
const STONES: [(Vec2, f32, Vec2); 7] = [
    (vec2(1.48, 2.86), 59., vec2(0.33, 0.53)),
    (vec2(3.04, 0.84), 21., vec2(0.3, 0.47)),
    (vec2(2.42, -2.17), -44., vec2(0.35, 0.56)),
    (vec2(0.08, -3.19), -85., vec2(0.33, 0.48)),
    (vec2(-2.6, -1.9), -143., vec2(0.33, 0.52)),
    (vec2(-3.12, 0.52), 177., vec2(0.33, 0.48)),
    (vec2(-1.35, 2.93), 112., vec2(0.34, 0.5)),
];

pub struct Circle {
    pub name: &'static str,
    /// Its tablet, by place in `items::ITEMS`.
    pub tablet: ItemIndex,
    /// As in 0xRRGGBB.
    pub color: u32,
    /// Closed outlines without holes in a square of 1 round its middle, x to the right and y down.
    pub sigil: Vec<Vec<Vec2>>,
    pub at: Vec2,
    turn: Vec2,
}
/// In the order of the file.
pub static CIRCLES: LazyLock<Vec<Circle>> = LazyLock::new(|| {
    let rows = FILE
        .lines()
        .filter(|r| !r.starts_with('#') && !r.is_empty());
    rows.map(|r| {
        Circle::read(r).unwrap_or_else(|| panic!("bad circle or missing terrain entry: {r}"))
    })
    .collect()
});

impl Circle {
    fn read(row: &'static str) -> Option<Self> {
        let mut cells = row.split('|').map(str::trim);
        let name = cells.next()?;
        let tablet = items::index(cells.next()?)?;
        let color = u32::from_str_radix(cells.next()?, 16).ok()?;
        let point = |t: &str| {
            let (x, y) = t.split_once(',')?;
            Some(vec2(x.parse().ok()?, y.parse().ok()?) / 100. - 0.5)
        };
        let outline = |t: &str| t.split_whitespace().map(point).collect();
        let sigil = cells
            .next()?
            .split(';')
            .map(outline)
            .collect::<Option<_>>()?;
        let key = name.replace(' ', "-");
        let ring = TERRAIN.circles.iter().find(|c| c.0 == key);
        let (at, turn) = match ring {
            Some((_, at, turn)) => (*at, *turn),
            None => (TERRAIN.piece("wake").filter(|_| is_island(tablet))?, 0.),
        };
        Some(Self {
            name,
            tablet,
            color,
            sigil,
            at,
            turn: Vec2::from_angle(-turn.to_radians()),
        })
    }
    /// From a ring as it was built to where this one stands.
    pub(crate) fn place(&self, p: Vec2) -> Vec2 {
        self.turn.rotate(p) + self.at
    }
    /// The feet of its stones.
    pub(crate) fn stones(&self) -> impl Iterator<Item = [Vec2; 8]> {
        STONES.iter().map(|&(middle, way, half)| {
            let out = Vec2::from_angle(way.to_radians());
            // The corners are knocked off.
            let (long, short) = (half - vec2(0.13, 0.), half - vec2(0., 0.13));
            let rim = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)];
            std::array::from_fn(|i| {
                let (x, y) = rim[i / 2];
                let first = (i % 2 == 0) == (x * y > 0.);
                let corner = if first { short } else { long } * vec2(x, y);
                self.place(middle + out * corner.x + out.perp() * corner.y)
            })
        })
    }
}
fn is_island(tablet: ItemIndex) -> bool {
    items::ITEMS[usize::from(tablet)].id == items::ISLAND
}
/// The place of the island in the sky in `CIRCLES`, after all that stand in the world.
pub fn island() -> usize {
    CIRCLES.len() - 1
}
/// The circles that one can stand in.
pub fn rings() -> &'static [Circle] {
    &CIRCLES[..island()]
}
/// The circle to which this item leads.
pub fn of(tablet: ItemIndex) -> Option<usize> {
    CIRCLES.iter().position(|c| c.tablet == tablet)
}
/// The circle of this name. Capital and small letters are the same.
pub fn named(name: &str) -> Option<usize> {
    CIRCLES
        .iter()
        .position(|c| c.name.eq_ignore_ascii_case(name))
}
/// Metres from here to the cleared ground of a circle, below 0 on it.
pub(crate) fn gap(p: Vec2) -> f32 {
    let gaps = rings().iter().map(|c| c.at.distance(p) - CLEAR);
    gaps.fold(f32::INFINITY, f32::min)
}
/// The circle in which somebody stands here on the ground.
pub fn inside(p: Vec2) -> Option<usize> {
    rings().iter().position(|c| c.at.distance(p) < INSIDE)
}

/// Why a teleport does not begin, or what ended it. Nothing was spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Why {
    Dead,
    /// Lying, frozen or staggering.
    Helpless,
    /// Something else was pressed with it.
    Busy,
    Walking,
    Water,
    Waste,
    Tablet,
    /// It has never stood in the circle.
    Unknown,
    /// Too few runes: so many of each kind are needed.
    Runes(u16),
    /// It wanted to take a party along and has none.
    Alone,
    /// To the island, of somebody who has rung the bell there, or who is there.
    Learned,
    There,
    Moved,
    Acted,
    Hit,
    Pushed,
    Fell,
    Froze,
}
impl Why {
    /// The reason in plain words. `to`: the circle that it was about.
    pub fn words(self, to: usize) -> String {
        let name = CIRCLES[to].name;
        match self {
            Why::Dead => "you are dead".into(),
            Why::Helpless => "you cannot act now".into(),
            Why::Busy => "your hands are busy".into(),
            Why::Walking => "you have to stand still".into(),
            Why::Water => "you stand in water".into(),
            Why::Waste if to == island() => "it stays dark in the wasteland".into(),
            Why::Waste => "you cannot teleport out of the wasteland".into(),
            Why::Tablet => format!("needs a {name} teleport tablet"),
            Why::Unknown => format!("you have never stood in the {name} circle"),
            Why::Runes(1) => "needs 1 Arcane rune and 1 Wind rune".into(),
            Why::Runes(n) => format!("needs {n} Arcane runes and {n} Wind runes"),
            Why::Alone => "you are in no party".into(),
            Why::Learned => "the island is behind you".into(),
            Why::There => "you are on the island".into(),
            Why::Moved => "you moved".into(),
            Why::Acted => "you did something else".into(),
            Why::Hit => "you were hit".into(),
            Why::Pushed => "you were pushed".into(),
            Why::Fell => "you fell".into(),
            Why::Froze => "you froze".into(),
        }
    }
}

/// A teleport while it is cast.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Travel {
    /// By place in `CIRCLES`.
    pub to: usize,
    /// With the party.
    pub party: bool,
    pub mounts: bool,
    /// Ticks so far, and in all.
    pub age: u32,
    pub span: u32,
    at: Vec2,
    dir: Vec2,
}
impl Travel {
    /// How much of the cast is done, from 0 to 1.
    pub fn done(&self) -> f32 {
        (self.age as f32 / self.span as f32).min(1.)
    }
}

impl Fighter {
    /// Has it stood in this circle?
    pub fn knows(&self, circle: usize) -> bool {
        self.circles >> circle & 1 != 0
    }
    /// A ghost or a wisp cannot travel, and is told so.
    pub(super) fn stays(&mut self, pad: &Pad) {
        if let Some(Pick::Travel { tablet, .. } | Pick::Caravan(tablet)) = pad.pick
            && let Some(to) = of(tablet)
        {
            let wisp = self.wisp.is_some();
            let why = if wisp { Why::Helpless } else { Why::Dead };
            let why = Refusal::Teleport(to, why);
            self.events.push(Event::Refused(why));
        }
    }
}
impl Play {
    /// Could this one travel there now, alone or with its party? Why not, in the order of the rule.
    pub fn can_travel(&self, id: usize, p: &Actor, to: usize, party: bool) -> Result<(), Why> {
        self.can_depart(id, p, to, party, false)
    }
    pub fn can_depart(
        &self,
        id: usize,
        p: &Actor,
        to: usize,
        party: bool,
        mounts: bool,
    ) -> Result<(), Why> {
        let f = &self.fighters[id];
        let island = to == island();
        let need = if island {
            0
        } else if mounts && !party {
            self.balance.teleport.mounts
        } else {
            self.balance.teleport.runes(party)
        };
        let runes = f.gear.runes();
        let helpless = f.doll.is_some() || f.frozen > 0. || f.stagger > 0 || f.recovery > 0;
        let reasons = [
            (p.hp <= 0. || f.ghost.is_some(), Why::Dead),
            (self.wasteland(p), Why::Waste),
            (helpless || f.saddle.is_some(), Why::Helpless),
            (f.bursting(), Why::Walking),
            (f.depth > 0.1, Why::Water),
            (island && f.pupil.is_none(), Why::Learned),
            (island && TERRAIN.sky(p.at), Why::There),
            (f.gear.count(CIRCLES[to].tablet) == 0, Why::Tablet),
            // The training field is not in the world.
            (
                !island && !f.knows(to) || self.land.solid.is_none(),
                Why::Unknown,
            ),
            (party && f.party == 0, Why::Alone),
            (
                !f.endless && RUNES.iter().any(|e| runes[*e] < need),
                Why::Runes(need),
            ),
        ];
        let why = reasons.into_iter().find(|r| r.0);
        why.map_or(Ok(()), |r| Err(r.1))
    }
    /// Who comes along if this one travels with its party now: whoever of it lives, stands near on
    /// the same storey and has no wall between.
    pub fn company(&self, id: usize, actors: &[Actor]) -> Vec<usize> {
        let (me, party) = (&actors[id], self.fighters[id].party);
        let open = |solid: &Solid, p: &Actor| {
            let len = me.at.distance(p.at);
            // A little higher than the stones of a circle, which part nobody.
            let high = me.lift.max(p.lift) + solid::AIM;
            len < 1e-3 || solid.ray(me.at, (p.at - me.at) / len, len, high).is_none()
        };
        let comes = |&j: &usize| {
            let (p, f) = (&actors[j], &self.fighters[j]);
            j != id
                && f.party == party
                && f.beast.is_none()
                && f.ghost.is_none()
                && f.pupil.is_none()
                && p.hp > 0.
                && level(p.lift, me.lift)
                && p.at.distance(me.at) <= self.balance.teleport.reach
                && !self.wasteland(p)
                && self.land.solid.is_none_or(|s| open(s, p))
        };
        let all = 0..if party == 0 { 0 } else { self.fighters.len() };
        all.filter(comes).collect()
    }
    /// Radius of the light round the caster.
    pub(crate) fn light(&self, t: &Travel) -> f32 {
        if t.party {
            self.balance.teleport.reach
        } else if t.mounts {
            super::mounts::TRAVEL
        } else {
            ALONE
        }
    }
    pub fn takes_mount(&self, id: usize, j: usize, a: &[Actor], t: &Travel) -> bool {
        let (p, animal) = (&a[id], &a[j]);
        t.mounts
            && self.owns_mount(id, j)
            && self.fighters[j].ridden.is_none()
            && animal.hp > 0.
            && !self.wasteland(animal)
            && animal.at.distance(p.at) <= self.light(t)
            && solid::reaches(self.land.solid, p.at, p.lift, animal.at, animal.lift)
    }

    /// Reads the wish to travel, and ends the cast of whoever moves or does something else. Says
    /// whether somebody is casting.
    pub(super) fn tablet(&mut self, id: usize, pad: &mut Pad, actors: &[Actor]) -> bool {
        let (p, f) = (&actors[id], &self.fighters[id]);
        let wish = match pad.pick {
            Some(Pick::Travel { tablet, party }) => {
                pad.pick = None;
                of(tablet).map(|to| (to, party, party))
            }
            Some(Pick::Caravan(tablet)) => {
                pad.pick = None;
                of(tablet).map(|to| (to, false, true))
            }
            _ => None,
        };
        // Nobody comes along to the island.
        let wish = wish.map(|w| {
            if w.0 == island() {
                (w.0, false, false)
            } else {
                w
            }
        });
        let moves = pad.movement != Vec2::ZERO || f.bursting() || f.blink_cd == rules::BLINK_TICKS;
        let acts = pad.action.is_some()
            || pad.own.is_some()
            || pad.pick.is_some()
            || pad.pickup
            || pad.drop
            || pad.quaff
            || pad.work.is_some()
            || pad.make.is_some();
        if moves || acts {
            self.halt(id, p, if moves { Why::Moved } else { Why::Acted });
        }
        let goes_on = |t: Travel| wish == Some((t.to, t.party, t.mounts));
        if let Some((to, party, mounts)) = wish
            && !self.fighters[id].travel.is_some_and(goes_on)
        {
            let ready = self
                .can_depart(id, p, to, party, mounts)
                .and(match (moves, acts) {
                    (true, _) => Err(Why::Walking),
                    (_, true) => Err(Why::Busy),
                    _ => Ok(()),
                });
            let n = self.balance.teleport;
            let span = if to == island() { n.island } else { n.cast };
            match ready {
                Ok(()) => {
                    self.halt(id, p, Why::Acted);
                    let f = &mut self.fighters[id];
                    f.cancel();
                    f.travel = Some(Travel {
                        mounts,
                        to,
                        party,
                        age: 0,
                        span,
                        at: p.at,
                        dir: p.dir,
                    });
                }
                Err(why) => {
                    let why = Event::Refused(Refusal::Teleport(to, why));
                    self.fighters[id].events.push(why);
                }
            }
        }
        let travel = self.fighters[id].travel;
        if let Some(t) = travel {
            pad.aim = p.at + t.dir * 10.;
        }
        travel.is_some()
    }
    /// Ends a cast before its time.
    pub(super) fn halt(&mut self, id: usize, p: &Actor, why: Why) {
        let Some(t) = self.fighters[id].travel.take() else {
            return;
        };
        let mut cue = Cue::new(CueKind::TeleportBroke(t.to as u8), id, p.at, p.at).on(p.lift);
        (cue.amount, cue.shown) = (self.light(&t), t.done());
        self.cues.push(cue);
        let f = &mut self.fighters[id];
        f.events.push(Event::TeleportBroke(t.to, why));
    }
    /// The end of a tick: what has befallen the casters, and who has come into a circle.
    pub(super) fn circles(&mut self, actors: &[Actor], before: &[(Vec2, f32)]) {
        if self.land.solid.is_none() {
            return;
        }
        for id in 0..self.fighters.len() {
            let (p, f) = (&actors[id], &self.fighters[id]);
            if let Some(t) = f.travel {
                let touched = self.touches.iter().any(|t| t.id == id && t.amount > 0.);
                let hit = f.hurt || touched || p.hp <= 0. || p.hp < before[id].1 - 1e-3;
                let pushed = p.velocity.length() > PUSH || p.at.distance(t.at) > SHIFT;
                let ends = [
                    (hit || f.stagger > 0, Why::Hit),
                    (f.doll.is_some(), Why::Fell),
                    (f.frozen > 0., Why::Froze),
                    (pushed, Why::Pushed),
                    (f.depth > 0.1, Why::Water),
                ];
                match ends.into_iter().find(|e| e.0) {
                    Some((_, why)) => self.halt(id, p, why),
                    None => self.fighters[id].travel.as_mut().unwrap().age += 1,
                }
            }
            let f = &mut self.fighters[id];
            if f.beast.is_none()
                && f.ghost.is_none()
                && p.hp > 0.
                && level(p.lift, 0.)
                && let Some(here) = inside(p.at)
                && !f.knows(here)
            {
                f.circles |= 1 << here;
                f.events.push(Event::NewCircle(here));
            }
        }
    }

    /// Where these arrive, the caster first: in the ring, or beside it when it is full. `search` is
    /// the one of this circle in this tick.
    fn places(
        &self,
        actors: &[Actor],
        to: usize,
        who: &[usize],
        search: &mut Search,
    ) -> Vec<(Vec2, f32)> {
        let (middle, from) = (CIRCLES[to].at, actors[who[0]].at);
        let near: Vec<_> =
            land::around(Some(&self.land), actors.len(), middle, middle, BESIDE + 2.)
                .into_iter()
                .filter(|j| !who.contains(j))
                .collect();
        let empty = |p: Vec2, lift: f32| {
            near.iter().all(|&j| {
                let a = &actors[j];
                if a.kind == Body::Gone || !level(a.lift, lift) {
                    return true;
                }
                if let Some(doll) = self.fighters.get(j).and_then(|f| f.doll.as_ref()) {
                    let limbs = doll.joints.iter().map(|q| q.xz());
                    return limbs.chain([a.at]).all(|q| q.distance(p) > LYING);
                }
                let stands = a.hp > 0. || self.land.falling(j);
                !stands || a.at.distance(p) > a.radius() + APART / 2.
            })
        };
        let mut taken: Vec<(Vec2, f32)> = vec![];
        for &j in who {
            let wish = middle + ((actors[j].at - from) * CLOSER).clamp_length_max(NEAR);
            let spiral = |at: Vec2, pace: f32, n: usize| {
                (0..n)
                    .map(move |i| at + Vec2::from_angle(i as f32 * 2.4) * pace * (i as f32).sqrt())
            };
            let stand = |p: Vec2| (p, self.land.solid.map_or(0., |s| s.stand(p, 0.)));
            let free = |&(p, lift): &(Vec2, f32)| {
                taken.iter().all(|(q, _)| q.distance(p) >= APART)
                    && empty(p, lift)
                    && depth_at(p, lift) == 0.
                    && self.land.solid.is_none_or(|s| s.room(p, lift))
            };
            let ring = spiral(wish, 0.1, if search.full { 0 } else { 2500 });
            let mut ring = ring.filter(|p| p.distance(middle) <= NEAR).map(stand);
            let place = ring.find(free).or_else(|| {
                search.full = true;
                let count = (BESIDE / 0.2).powi(2) as usize;
                let beside = spiral(middle, 0.2, count).enumerate().skip(search.next);
                let found = beside
                    .filter(|(_, p)| p.distance(middle) > CLEAR && foot::walkable(*p))
                    .map(|(i, p)| (i, stand(p)))
                    .find(|(_, place)| free(place));
                search.next = found.map_or(count, |(i, _)| i + 1);
                found.map(|(_, place)| place)
            });
            taken.push(place.unwrap_or(stand(wish)));
        }
        taken
    }
}
/// How far from the middle somebody still arrives when the ring is full.
const BESIDE: f32 = 14.;
/// Where the search for a free place goes on in a circle. What was taken stays so for the tick.
#[derive(Clone, Copy, Default)]
struct Search {
    /// Nobody else has room in the ring.
    full: bool,
    /// The first place beside it that nobody has looked at.
    next: usize,
}

/// The beginning of a tick: carries out the casts that are done. Gives everybody who arrived.
pub(super) fn arrive(
    s: &mut Snapshot,
    physics: &mut Option<Box<Physics>>,
    pads: &mut [Pad],
) -> Vec<usize> {
    let play = s.play.as_mut().unwrap();
    let (mut arrived, mut searches) = (vec![], vec![]);
    for id in 0..play.fighters.len() {
        let (to, light, who) = {
            let Some(t) = play.fighters[id].travel.filter(|t| t.age >= t.span) else {
                continue;
            };
            if let Err(why) = play.can_depart(id, &s.actors[id], t.to, t.party, t.mounts) {
                play.halt(id, &s.actors[id], why);
                continue;
            }
            let light = play.light(&t);
            let mut who = vec![id];
            if t.party {
                who.extend(play.company(id, &s.actors));
            }
            let people = who.len();
            for j in 0..play.fighters.len() {
                let f = &play.fighters[j];
                if f.mount.is_none() || !who[..people].iter().any(|&i| play.owns_mount(i, j)) {
                    continue;
                }
                let comes = play.takes_mount(id, j, &s.actors, &t);
                if comes {
                    who.push(j);
                }
                play.fighters[j].mount.as_mut().unwrap().following = !comes;
            }
            let need = if t.to == island() {
                0
            } else if t.mounts && !t.party {
                play.balance.teleport.mounts
            } else {
                play.balance.teleport.runes(t.party)
            };
            let f = &mut play.fighters[id];
            if t.to == island() {
                // The next jump ends here.
                f.back = Some((s.actors[id].at, s.actors[id].lift));
            }
            for element in RUNES.into_iter().filter(|_| !f.endless) {
                f.gear.spend_runes(element, need);
            }
            (t.to, light, who)
        };
        searches.resize(CIRCLES.len(), Search::default());
        let places = play.places(&s.actors, to, &who, &mut searches[to]);
        for (&j, (at, lift)) in who.iter().zip(places) {
            let p = &mut s.actors[j];
            let mut cue = Cue::new(CueKind::Teleport(to as u8), j, at, p.at).on(lift);
            // The light at the old place goes with the caster.
            (cue.height, cue.amount) = (p.lift, if j == id { light } else { 0. });
            play.cues.push(cue);
            pads[j].move_by(at - p.at);
            (p.at, p.lift, p.fall) = (at, lift, 0.);
            (p.velocity, p.locomotion) = (Vec2::ZERO, Vec2::ZERO);
            let f = &mut play.fighters[j];
            f.uproot(at, lift, pads[j].action);
            if f.doll.take().is_some()
                && let Some(physics) = physics
            {
                physics.remove(j);
            }
            f.events.push(Event::Teleported {
                to,
                by: (j != id).then_some(id),
            });
        }
        for &j in &who {
            play.land.stray(j);
        }
        arrived.extend(who);
    }
    if arrived.is_empty() {
        return arrived;
    }
    // Nobody holds on to somebody who is gone.
    for (id, f) in play.fighters.iter_mut().enumerate() {
        if f.tether.is_some_and(|t| arrived.contains(&t.target)) || arrived.contains(&id) {
            f.tether = None;
        }
    }
    // The strand of a link is drawn from the hand, wherever that is by now.
    let gone = |v: &Effect| matches!(v.kind, Kind::Ray(Spell::Link)) && arrived.contains(&v.owner);
    s.effects.retain(|v| !gone(v));
    s.stream_history.retain(|v| !gone(v));
    arrived
}
impl Pad {
    /// Of all wishes only what is held down goes along, and that does nothing until it is let go.
    pub(super) fn move_by(&mut self, way: Vec2) {
        *self = Self {
            aim: self.aim + way,
            ground: self.ground + way,
            action: self.action,
            off: self.off,
            power: self.power,
            ..Default::default()
        };
    }
}
impl Fighter {
    /// Ends everything that was tied to the old place. Work ends with the hands, in the same tick.
    pub(super) fn uproot(&mut self, at: Vec2, lift: f32, held: Option<Action>) {
        self.saddle = None;
        self.seat = None;
        (self.previous_at, self.fell, self.depth) = (at, (at, lift), 0.);
        (self.roll, self.dash, self.soon, self.shift) = (0, 0, [0; 2], 0);
        (self.reaching, self.recovery, self.down_ticks) = (0, 0, 0);
        (self.later, self.stale, self.travel, self.start_pose) = (None, None, None, None);
        self.impulse = Vec3::ZERO;
        // No teeth and no web reach that far.
        self.ails.end(Ail::Hold);
        self.denied = held;
        self.cancel();
    }
}

#[cfg(test)]
mod tests;
