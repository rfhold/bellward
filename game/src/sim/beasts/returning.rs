//! While a body is gone, its way back stays in the world. The arriving mob uses its usual pad.
use super::{Animal, Beast, Clip, Doing, Herd, Place, mind::Thought};
use crate::{
    bots::point,
    sim::{
        Actor, Balance, Effect, Kind, Play, Spell, WORLD, flame::Parcel, flow::Frost, items::Loose,
        land::depth_at, play::Melee, solid::reaches, ward_hit,
    },
    terrain::TERRAIN,
};
use glam::{Vec2, Vec3Swizzles};
use serde::{Deserialize, Serialize};

mod doors;
pub(super) use doors::by_gate;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Coming {
    #[serde(with = "point")]
    pub at: Vec2,
    pub lift: f32,
    #[serde(with = "point")]
    pub way: Vec2,
    /// Ticks until the next life, then ticks since it began.
    pub wait: u32,
    pub age: u32,
    pub delayed: bool,
    #[serde(
        default,
        with = "point::maybe",
        skip_serializing_if = "Option::is_none"
    )]
    pub skull: Option<Vec2>,
}

impl Beast {
    pub fn door(self) -> bool {
        !matches!(self, Self::Stag | Self::Sheep | Self::Chicken)
    }
    pub fn arrives_by_air(self) -> bool {
        matches!(
            self,
            Self::Owl | Self::Parrot | Self::Pigeon | Self::Raven | Self::Dragon
        )
    }
}

impl Coming {
    pub(super) fn new(b: &Animal, p: &Actor, herd: &Herd, world: bool, wait: u32) -> Self {
        use Beast::*;
        let k = b.kind;
        let floor = |at| {
            if world {
                WORLD.stand(at, herd.lift)
            } else {
                0.
            }
        };
        let score = |point: &Vec2| {
            let q = *point;
            let distance = q.distance(herd.at);
            match k {
                Skeleton => q.distance(p.at),
                Crab if world => TERRAIN.shore(q).abs(),
                Crocodile => -depth_at(q, floor(q)),
                Goat | Ibex | Camel => -floor(q) + distance * 0.002,
                Werewolf if world => TERRAIN.trail(q),
                Unicorn | SpiderQueen | Troll | Dracula => distance,
                _ => -distance + q.distance(b.born) * 0.45,
            }
        };
        let at = herd
            .spots
            .iter()
            .min_by(|a, b| score(a).total_cmp(&score(b)))
            .copied()
            .unwrap_or(herd.at);
        let (at, lift) = if k == Dragon && world && herd.at == crate::terrain::CRATER {
            (Vec2::new(herd.at.x, WORLD.low.y + 2.), 0.)
        } else if k == Skeleton
            && (!world || WORLD.room(p.at, p.lift) && depth_at(p.at, p.lift) == 0.)
        {
            (p.at, p.lift)
        } else {
            (at, floor(at))
        };
        let exit = world.then(|| doors::exit(herd, at)).flatten();
        let (at, lift, home) = exit.unwrap_or((at, lift, (herd.at - at).normalize_or(p.dir)));
        let way = if !world || k.arrives_by_air() || exit.is_some() {
            home
        } else {
            (0..16)
                .map(|i| {
                    Vec2::from_angle(
                        (i / 2 + 1) as f32 * 0.3926991 * if i % 2 == 0 { 1. } else { -1. },
                    )
                })
                .map(|d| home.rotate(d))
                .chain([home])
                .filter(|d| WORLD.clear(at, at + *d * 2.5, lift))
                .max_by(|a, b| a.dot(home).total_cmp(&b.dot(home)))
                .unwrap_or(home)
        };
        Self {
            at,
            lift,
            way,
            wait,
            delayed: false,
            age: 0,
            skull: None,
        }
    }

    fn delay(&mut self, n: &Balance, kind: Beast) {
        if !self.delayed && self.age == 0 {
            self.delayed = true;
            self.wait = self
                .wait
                .saturating_add(n.animal(kind).back.saturating_mul(30));
        }
    }

    fn blocked(
        self,
        kind: Beast,
        play: &Play,
        effects: &[Effect],
        fire: &[Parcel],
        frost: &[Frost],
    ) -> bool {
        if self.delayed {
            return false;
        }
        let near = |at: Vec2, lift| {
            self.at.distance(at) <= 1.1 && reaches(play.land.solid, self.at, self.lift, at, lift)
        };
        match kind {
            Beast::Goblin | Beast::Vampire => {
                play.items.nearby(self.at, 1.1).any(|(_, l)| {
                    let right = match kind {
                        Beast::Vampire => l.info().id == "R07",
                        _ => matches!(l.info().id, "U06" | "Z37" | "Y16" | "Y17" | "Y18"),
                    };
                    right && near(l.at, l.lift)
                }) || kind == Beast::Goblin
                    && play
                        .land
                        .drops
                        .nearby(self.at, 1.1)
                        .any(|(_, d)| !d.wood && near(d.at.xz(), d.at.y))
            }
            Beast::Zombie
                if fire
                    .iter()
                    .any(|p| !p.quenched && p.stopped.is_none() && near(p.ray.b, p.ray.lift)) =>
            {
                true
            }
            Beast::Imp if frost.iter().any(|f| f.amount > 0. && near(f.at, f.lift)) => true,
            Beast::Zombie | Beast::Imp => effects.iter().any(|v| {
                use Spell::*;
                let (spell, at) = match v.kind {
                    Kind::Hit(s) | Kind::Wave(s) => (s, v.a),
                    Kind::Ray(s) | Kind::Tail(s) => (s, v.b),
                    _ => return false,
                };
                v.power > 0.
                    && near(at, v.lift)
                    && match kind {
                        Beast::Zombie => matches!(spell, Fire | Breath | Spark | Inferno),
                        _ => matches!(spell, Ice | Lance | Flash),
                    }
            }),
            _ => false,
        }
    }

    pub(super) fn tick(
        &mut self,
        kind: Beast,
        play: &Play,
        effects: &[Effect],
        fire: &[Parcel],
        frost: &[Frost],
    ) {
        if self.blocked(kind, play, effects, fire, frost) {
            self.delay(&play.balance, kind);
        }
        self.wait = self.wait.saturating_sub(1);
    }

    pub(super) fn space(mut self, kind: Beast, play: &Play, actors: &[Actor]) -> Option<Self> {
        if kind.arrives_by_air() {
            return Some(self);
        }
        let r = kind.model().radius;
        let clear = |at, lift| {
            actors.iter().all(|a| {
                a.hp <= 0.
                    || !super::super::level(a.lift, lift)
                    || a.at.distance(at) >= a.radius() + r
            })
        };
        if clear(self.at, self.lift) {
            return Some(self);
        }
        for step in 1..=3 {
            for i in 0..12 {
                let at = self.at
                    + self
                        .way
                        .rotate(Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.))
                        * (0.5 + r)
                        * step as f32;
                let mut lift = self.lift;
                if let Some(w) = play.land.solid {
                    lift = w.stand(at, self.lift);
                    if !w.room(at, lift)
                        || !reaches(Some(w), self.at, self.lift, at, lift)
                        || depth_at(at, lift) > 0. && kind != Beast::Crocodile
                    {
                        continue;
                    }
                }
                if clear(at, lift) {
                    (self.at, self.lift) = (at, lift);
                    return Some(self);
                }
            }
        }
        None
    }

    pub(super) fn enter(mut self, p: &mut Actor, b: &mut Animal) {
        use Beast::*;
        (p.at, p.lift, p.dir) = (self.at, self.lift, self.way);
        self.age = 1;
        b.coming = Some(self);
        b.base = self.lift;
        let clip = match b.kind {
            k if k.arrives_by_air() => {
                b.place = Place::Air;
                p.lift += k.row().flies.unwrap().height;
                return;
            }
            Crocodile => {
                b.place = Place::Under;
                p.lift -= depth_at(p.at, self.lift).min(1.4);
                b.back = true;
                return;
            }
            Scorpion => Clip::Emerge,
            Zombie => Clip::Unearth,
            Spider | SpiderQueen | Troll | Vampire | Dracula | Goblin | Imp => Clip::Rising,
            _ => return,
        };
        if b.model().has(clip) {
            b.begin(clip);
        }
    }

    pub(super) fn walk(self, b: &Animal, p: &Actor, home: &Herd, play: &Play, out: &mut Thought) {
        let flying = b.place == Place::Air;
        let to = if flying && p.at.distance(home.at) < 4. && !Animal::lands(p, play.land.solid) {
            home.spots
                .iter()
                .min_by(|a, b| {
                    a.distance_squared(p.at)
                        .total_cmp(&b.distance_squared(p.at))
                })
                .copied()
                .unwrap_or(home.at)
        } else {
            home.at
        };
        let dir = if flying && (b.kind != Beast::Owl || self.age > 24) {
            (to - p.at).normalize_or(p.dir)
        } else {
            self.way
        };
        out.pad.aim = p.at + dir * 5.;
        if b.free() {
            out.doing = Doing::Walking;
            if flying && p.at.distance(home.at) < 4. && Animal::lands(p, play.land.solid) {
                out.pad.press = Some(super::Button::Space);
            } else {
                out.pad.movement = dir * if flying { 1. } else { 0.65 };
            }
        }
    }
}

impl Play {
    pub(crate) fn took_skull(&mut self, l: &Loose) {
        if l.info().id != "Z33" {
            return;
        }
        for f in &mut self.fighters {
            if let Some(b) = &mut f.beast
                && let Some(c) = &mut b.coming
                && c.skull == Some(l.at)
                && super::super::level(c.lift, l.lift)
            {
                c.delay(&self.balance, Beast::Skeleton);
                c.skull = None;
                break;
            }
        }
    }

    pub(in crate::sim) fn strike_sac(
        &mut self,
        id: usize,
        p: &Actor,
        hit: &Melee,
        wards: &[Effect],
        nearest: f32,
    ) -> bool {
        let in_reach = |c: &Coming| {
            let d = c.at - p.at;
            let dist = d.length();
            !c.delayed
                && c.age == 0
                && dist <= hit.range + 0.28
                && dist < nearest
                && d.dot(p.dir) > dist * hit.cos
                && reaches(self.land.solid, p.at, p.lift, c.at, c.lift)
                && !wards.iter().any(|w| {
                    matches!(w.kind, Kind::Ward(_))
                        && w.owner != id
                        && ward_hit(p.at, d.normalize_or(p.dir), p.lift, *w)
                            .is_some_and(|(t, _)| t < dist)
                })
        };
        let sacs = self
            .fighters
            .iter_mut()
            .filter_map(|f| f.beast.as_deref_mut())
            .filter(|b| b.kind == Beast::Spider)
            .filter_map(|b| b.coming.as_mut())
            .filter(|c| in_reach(c));
        if let Some(c) = sacs.min_by(|a, b| {
            a.at.distance_squared(p.at)
                .total_cmp(&b.at.distance_squared(p.at))
        }) {
            c.delay(&self.balance, Beast::Spider);
            return true;
        }
        false
    }
}
