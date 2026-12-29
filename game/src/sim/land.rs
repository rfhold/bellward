use super::{
    Actor, Balance, Body, DT, Effect, Kind::*, Near, Solid, Sort, Spell::*, Wards, play::Action,
    rules, solid::reaches, ward_hit,
};
use crate::sim::items::ItemIndex;
use crate::terrain::TERRAIN;
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub(crate) const POND: Vec2 = vec2(1., -6.);
const RADII: Vec2 = vec2(4.65, 3.55);

fn shore(angle: f32) -> f32 {
    1. + 0.085 * (3. * angle + 0.6).sin()
        + 0.055 * (5. * angle).cos()
        + 0.025 * (9. * angle + 1.).sin()
}

/// The shore of the pond at an angle. Scale 1 is the water line.
pub fn contour(angle: f32, scale: f32) -> Vec2 {
    POND + Vec2::from_angle(angle) * RADII * (shore(angle) * scale)
}

fn fraction(at: Vec2) -> f32 {
    let p = (at - POND) / RADII;
    if p.length_squared() > 2. {
        return 2.;
    }
    p.length() / shore(p.to_angle())
}

/// Depth of the water: pond, river and sea.
pub fn depth(at: Vec2) -> f32 {
    ((1. - fraction(at)) * 3.4)
        .clamp(0., 2.)
        .max(TERRAIN.depth(at))
}

/// The same for feet at a height. On a bridge or a floor the water below does not count.
pub fn depth_at(at: Vec2, lift: f32) -> f32 {
    if lift < -1.75 {
        crate::terrain::cave::depth_at(at, lift)
    } else if lift < 0.03 {
        depth(at)
    } else {
        0.
    }
}

/// The items a log and a stone become when taken.
const CHUNKS: [&str; 2] = ["U05", "U06"];
/// Whether an item is a log, or a stone, or neither.
pub(crate) fn chunk_kind(item: ItemIndex) -> Option<bool> {
    let id = super::items::ITEMS[usize::from(item)].id;
    CHUNKS.iter().position(|c| *c == id).map(|i| i == 0)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Drop {
    pub at: Vec3,
    pub wood: bool,
    pub heat: f32,
    pub angle: f32,
    /// Seconds it has lain there. Only saved worlds count them.
    pub age: u32,
    velocity: Vec3,
    spin: f32,
    /// Ticks for which it has not left `rest`. After `ASLEEP` it is no longer worked out.
    still: u8,
    rest: Vec3,
}
const ASLEEP: u8 = 60;
/// Metres from `rest` that do not count as moving.
const STIR: f32 = 0.002;
/// Metres around one in which it looks for others to bump into. Two logs touch at 0.58 m, the rest
/// is for what they move in a tick.
const BESIDE: f32 = 1.5;

impl Drop {
    pub(crate) fn resting(wood: bool, at: Vec3) -> Self {
        Self {
            at,
            wood,
            heat: 0.,
            angle: 0.,
            age: 0,
            velocity: Vec3::ZERO,
            spin: 0.,
            still: 0,
            rest: at,
        }
    }
    /// It has not moved for a while.
    fn sleeps(&self) -> bool {
        self.still >= ASLEEP && self.at.distance_squared(self.rest) < STIR * STIR
    }
    /// After its step: has it moved?
    fn settle(&mut self) {
        if self.heat > 0. || self.at.distance_squared(self.rest) >= STIR * STIR {
            (self.still, self.rest) = (0, self.at);
        } else if self.still < ASLEEP {
            self.still += 1;
        } else {
            (self.velocity, self.spin) = (Vec3::ZERO, 0.);
        }
    }
    fn collide(&mut self, other: &mut Self) {
        let delta = other.at - self.at;
        let gap = if self.wood { 0.29 } else { 0.18 } + if other.wood { 0.29 } else { 0.18 };
        if delta.length_squared() >= gap * gap {
            return;
        }
        let normal = vec3(delta.x, 0., delta.z).normalize_or(Vec3::X);
        let correction = normal * (0.5 * (gap - delta.length()));
        self.at -= correction;
        other.at += correction;
        let impulse = normal * (0.65 * (self.velocity - other.velocity).dot(normal).max(0.));
        self.velocity -= impulse;
        other.velocity += impulse;
    }

    fn step(&mut self, actors: &[Actor], effects: &[Effect], land: Option<&Land>) {
        let solid = land.and_then(|l| l.solid);
        let mut p = vec2(self.at.x, self.at.z);
        let mut v = vec2(self.velocity.x, self.velocity.z);
        let r = if self.wood { 0.145 } else { 0.18 };
        for &fx in effects {
            let delta = p - fx.a;
            let dist = delta.length();
            let outward = delta.normalize_or_zero();
            let kick = match fx.kind {
                Hit(Orb | Inferno | Spark | Strike)
                    if fx.age == 0. && fx.power > 0. && fx.struck.is_none() =>
                {
                    outward * 5. * (1. - dist / fx.radius()).max(0.)
                }
                Wave(Gust | Nova) if crossed(fx, dist, dist) => outward * 4. * fx.force(),
                Wave(Vortex) => {
                    if dist > 6. || !reaches(solid, fx.a, fx.lift, p, self.at.y - r) {
                        continue;
                    }
                    let flow = fx.circulation(p);
                    v += flow * (22. * DT);
                    self.spin += flow.length() * 9. * DT;
                    continue;
                }
                Ray(Push) if fx.age < 0.4 => {
                    let axis = (fx.b - fx.a).normalize_or_zero();
                    let along = delta.dot(axis);
                    if along <= fx.flight
                        || along > fx.a.distance(fx.b)
                        || delta.perp_dot(axis).abs() > 0.62 * fx.size()
                    {
                        continue;
                    }
                    axis * 5. * fx.force()
                }
                _ => continue,
            };
            if !reaches(solid, fx.a, fx.lift, p, self.at.y - r) {
                continue;
            }
            v += kick;
            self.velocity.y += 0.4 * kick.length();
        }
        p += v.clamp_length_max(12.) * DT;
        for a in around(land, actors.len(), p, p, 1.4)
            .into_iter()
            .map(|j| &actors[j])
        {
            let above = self.at.y - a.lift;
            if a.hp <= 0. || above < -0.5 || above > 1.6 && a.kind != Body::Post {
                continue;
            }
            let delta = p - a.at;
            let gap = a.radius() + r;
            if delta.length_squared() < gap * gap {
                let n = delta.normalize_or(Vec2::X);
                p = a.at + n * gap;
                let approach = (a.velocity - v).dot(n).max(0.);
                v += n * (1.3 * approach);
                self.spin += n.perp_dot(v) * 0.6;
            }
        }
        let edge = 21. - r;
        let (bounded, ground);
        if let Some(solid) = solid {
            // Out of walls and furniture, and down on the floor below it.
            let under = self.at.y - r;
            let (at, out) = solid.clear_of(p, r, under + 0.12, under + 2. * r);
            if let Some(n) = out {
                v -= n * (1.38 * v.dot(n).min(0.));
            }
            (bounded, ground) = (at, solid.floor(at, under + 0.14));
        } else {
            bounded = p.clamp(Vec2::splat(-edge), Vec2::splat(edge));
            ground = 0.;
            if bounded.x != p.x {
                v.x *= -0.38;
            }
            if bounded.y != p.y {
                v.y *= -0.38;
            }
        }
        let water = depth_at(bounded, ground);
        let submerged = ((water.min(ground + r - self.at.y)) / (2. * r)).clamp(0., 1.);
        self.heat = (self.heat - DT * (0.53 + 8. * submerged)).max(0.);
        self.velocity.y += DT
            * (if self.wood {
                19. * submerged
            } else {
                4. * submerged
            } - 9.81);
        self.velocity.y *= 1. - submerged * 0.23;
        v *= 1. - submerged * 0.15;
        self.at = vec3(bounded.x, self.at.y + self.velocity.y * DT, bounded.y);
        if self.at.y <= r + ground - water {
            self.at.y = r + ground - water;
            self.velocity.y = if self.velocity.y < -0.65 {
                -0.33 * self.velocity.y
            } else {
                0.
            };
            v *= 0.84;
            self.spin *= 0.86;
        }
        self.angle += self.spin * DT;
        self.spin *= 0.99 - submerged * 0.16;
        self.velocity = vec3(v.x, self.velocity.y, v.y);
    }
}

pub(crate) const LANDING: u16 = 55;
pub(crate) const BREAKUP: u16 = LANDING + 12;
pub(crate) const IGNITION: f32 = 0.56;
const ROCK_HEATING: f32 = 0.075;
/// Of its 100 health, what a boulder has left after each of its four pieces.
const CRACKS: [f32; 4] = [78., 46., 18., 0.];
pub(crate) const ROCK_CONTACT: f32 = 0.74;
// Each cut removes the material beyond dot(out, local.xz) + slope * y = offset.
pub(crate) const CUT_PLANES: [(f32, f32); 3] = [(0.46, 0.95), (0.25, 0.55), (0.64, 0.22)];

#[derive(Default, Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub(crate) struct Damage {
    pub heat: f32,
    pub charred: f32,
    pub fall: u16,
    #[serde(skip)]
    pub logs: usize,
    /// Tick after the last Nova that hit it, 0 for none.
    pub rung: u32,
    /// Seconds since it was felled.
    pub gone: u32,
    /// Quarters that are off a rock.
    pub pieces: u8,
    pub cuts: [Vec2; 3],
}

#[derive(Default, Clone, Debug)]
pub struct Land {
    pub(crate) drops: super::Ground<Drop>,
    pub(crate) damage: Vec<Damage>,
    /// Walls, floors and the bounds of the world. The small field for rule tests has none.
    pub(crate) solid: Option<&'static Solid>,
    pub(crate) grove: Option<Arc<Grove>>,
    /// Where the living are. None while nobody noted it: then everybody counts as near.
    pub(crate) crowd: Option<Near>,
    /// Trees and rocks of the world that are no common tree and no boulder, by actor.
    pub(crate) special: Arc<BTreeMap<usize, Sort>>,
}

/// Trees and boulders by place. They never move.
#[derive(Debug)]
pub(crate) struct Grove {
    /// How many places in the list of actors come before them.
    living: usize,
    trees: Near,
}
impl Grove {
    pub(crate) fn new(actors: &[Actor]) -> Self {
        let living = actors.iter().take_while(|a| !a.kind.rooted()).count();
        let mut trees = Near::default();
        let wide = |(i, a): (usize, &Actor)| (i, a.at - a.radius(), a.at + a.radius());
        trees.fill(actors.iter().enumerate().skip(living).map(wide));
        Self { living, trees }
    }
}
/// The actors that can touch a line or something `by` wide round it, in their order, and some that
/// are further away. Without a grove these are all.
pub(crate) fn around(land: Option<&Land>, count: usize, a: Vec2, b: Vec2, by: f32) -> Vec<usize> {
    let Some((land, grove)) = land.and_then(|l| Some((l, l.grove.as_deref()?))) else {
        return (0..count).collect();
    };
    let mut out = vec![];
    match &land.crowd {
        Some(crowd) => crowd.find(a, b, by, &mut out),
        None => out.extend(0..grove.living),
    }
    grove.trees.find(a, b, by, &mut out);
    out.retain(|i| *i < count);
    out
}

/// Where a ray touches a body, if no wall stands between that place and the body.
pub(super) fn ray_actor(
    land: Option<&Land>,
    id: usize,
    actor: &Actor,
    from: Vec2,
    dir: Vec2,
    radius: f32,
) -> Option<f32> {
    let near = touched(land, id, actor, from, dir, radius)?;
    let solid = land.and_then(|l| l.solid);
    solid
        .is_none_or(|s| s.clear(from + dir * near, actor.at, actor.lift))
        .then_some(near)
}
fn touched(
    land: Option<&Land>,
    id: usize,
    actor: &Actor,
    from: Vec2,
    dir: Vec2,
    radius: f32,
) -> Option<f32> {
    if let Body::Beast(kind) = actor.kind {
        // A long body is as wide at the hips and at the chest as in the middle.
        let [back, front] = kind.model().reach;
        return [back, (back + front) / 2., front]
            .into_iter()
            .filter_map(|k| super::ray_disk(from, dir, actor.at + actor.dir * k, radius))
            .min_by(f32::total_cmp);
    }
    let mut near = super::ray_disk(from, dir, actor.at, radius)?;
    let Some(damage) = land.and_then(|l| l.damage.get(id)) else {
        return Some(near);
    };
    if actor.kind != Body::Rock || damage.cuts[0] == Vec2::ZERO {
        return Some(near);
    }
    let local = from - actor.at;
    let mut far = -local.dot(dir)
        + (radius * radius - local.perp_dot(dir).powi(2))
            .max(0.)
            .sqrt();
    for (n, (slope, offset)) in damage.cuts.into_iter().zip(CUT_PLANES) {
        if n == Vec2::ZERO {
            break;
        }
        let along = dir.dot(n);
        let padding = (radius - actor.radius()).max(0.);
        let left = offset + padding - slope * ROCK_CONTACT - local.dot(n);
        if along < -0.00001 {
            near = near.max(left / along);
        } else if along > 0.00001 {
            far = far.min(left / along);
        } else if left < 0. {
            return None;
        }
    }
    (near <= far).then_some(near)
}

/// `ray_actor` for a ray widened by `extra`. A graze ends beside the body it touches.
/// The extra width opens up with distance, so it clears bodies next to the caster.
pub(super) fn wide_ray(
    land: Option<&Land>,
    id: usize,
    actor: &Actor,
    from: Vec2,
    dir: Vec2,
    radius: f32,
    extra: f32,
    travelled: f32,
) -> Option<f32> {
    if let Some(t) = ray_actor(land, id, actor, from, dir, radius) {
        return Some(t);
    }
    if extra <= 0. {
        return None;
    }
    let along = (actor.at - from).dot(dir);
    if along <= 0. {
        return None;
    }
    ray_actor(
        land,
        id,
        actor,
        from,
        dir,
        radius + extra.min(along + travelled),
    )?;
    Some(along)
}

/// The corners of the box in which an effect can throw a log or a stone.
fn blast(fx: &Effect) -> Option<(Vec2, Vec2)> {
    match fx.kind {
        Hit(_) | Wave(_) => Some((fx.a - fx.radius(), fx.a + fx.radius())),
        Ray(Push) => {
            let by = 0.62 * fx.size();
            Some((fx.a.min(fx.b) - by, fx.a.max(fx.b) + by))
        }
        _ => None,
    }
}
pub(super) fn crossed(fx: Effect, previous_distance: f32, distance: f32) -> bool {
    let mut prev = fx;
    prev.age = (fx.age - DT).max(0.);
    let (before, now) = (prev.radius(), fx.radius());
    distance <= now && (fx.age == 0. || now > before && previous_distance > before)
}

impl Land {
    /// Note where the living are now. The boxes leave room for what one moves in a tick.
    pub(crate) fn note(&mut self, actors: &[Actor]) {
        const STEP: f32 = 0.5;
        let Some(grove) = &self.grove else { return };
        let living = actors.iter().take(grove.living).enumerate();
        let wide = |(i, a): (usize, &Actor)| {
            let long = a.kind.beast().map_or(0., |b| {
                let [back, front] = b.model().reach;
                front.max(-back)
            });
            let half = a.radius() + long + STEP;
            (i, a.at - half, a.at + half)
        };
        let here = living.filter(|(_, a)| a.kind != Body::Gone).map(wide);
        self.crowd.get_or_insert_default().fill(here);
    }
    /// This one jumped since then.
    pub(crate) fn stray(&mut self, id: usize) {
        if let Some(crowd) = &mut self.crowd {
            crowd.stray(id);
        }
    }
    pub(super) fn falling(&self, id: usize) -> bool {
        self.damage
            .get(id)
            .is_some_and(|d| (1..LANDING).contains(&d.fall))
    }

    /// The closest log or stone on the ground within reach.
    pub(crate) fn nearest(&self, at: Vec2, lift: f32) -> Option<(usize, f32)> {
        self.drops
            .nearby(at, super::items::PICKUP_REACH)
            .map(|(i, d)| (i, d, d.at.xz().distance(at)))
            .filter(|(_, _, far)| *far <= super::items::PICKUP_REACH)
            .filter(|(_, d, _)| (-2.2..0.7).contains(&(d.at.y - lift)))
            .filter(|(_, d, _)| reaches(self.solid, at, lift, d.at.xz(), d.at.y.max(lift)))
            .map(|(i, _, far)| (i, far))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Its catalog item and place.
    pub(crate) fn chunk(&self, i: usize) -> (ItemIndex, Vec3) {
        let d = &self.drops[i];
        let id = CHUNKS[usize::from(!d.wood)];
        let radius = if d.wood { 0.145 } else { 0.18 };
        let lift = if self.solid.is_some() {
            d.at.y - radius
        } else {
            0.
        };
        (
            super::items::index(id).unwrap(),
            vec3(
                d.at.x,
                if lift < -1.75 { lift } else { lift.max(0.) },
                d.at.z,
            ),
        )
    }
    pub(crate) fn pick(&mut self, i: usize) {
        self.drops.remove(i);
    }
    /// Let a log or stone fall from hand height.
    pub(crate) fn lay(&mut self, wood: bool, at: Vec2, lift: f32) {
        self.drops.push(Drop {
            angle: at.x * 7. + at.y * 3.,
            ..Drop::resting(wood, vec3(at.x, lift + 0.45, at.y))
        });
    }
    pub fn populate(&mut self, actors: &mut Vec<Actor>, mut seed: u32) {
        self.drops.clear();
        self.damage.clear();
        let mut roll = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        let mut place = |at: Vec2, kind, clearance| {
            if actors.len() >= 63
                || fraction(at) < 1.27
                || actors.iter().any(|a| a.at.distance(at) < clearance)
            {
                return;
            }
            actors.push(Actor::new(at, Vec2::X, kind));
        };
        place(vec2(-3., 1.), Body::Post, 1.6);
        place(vec2(3., 2.), Body::Rock, 1.7);
        let (first, later): (Vec<_>, Vec<_>) = super::items::layout()
            .into_iter()
            .filter(|l| l.at.y <= super::items::LAST_CLEARING)
            .partition(|l| l.at.y < super::items::LATER_ROWS);
        // Keep canopies and boulders off the laid-out items, and out of the view of them from the south.
        let covers = |p: Vec2, at: Vec2| {
            let d = p - at;
            d.length() < 2.2 || d.x.abs() < 1.4 && (0. ..4.2).contains(&d.y)
        };
        for _ in 0..240 {
            let p = vec2(roll(), roll()) * 39. - Vec2::splat(19.5);
            if p.length() < 5.8 || first.iter().any(|l| covers(p, l.at)) {
                continue;
            }
            place(
                p,
                if roll() < 0.69 {
                    Body::Post
                } else {
                    Body::Rock
                },
                3.5,
            );
        }
        // Cleared afterwards, so that the rest of the wood is the one this seed always had.
        actors.retain(|a| !a.kind.rooted() || !later.iter().any(|l| covers(a.at, l.at)));
    }

    /// Wear something down. Tells how many pieces the right tool took off: of a rock one for each
    /// step, of a tree all of them when it falls. What spells break lies on the ground.
    pub fn hit(
        &mut self,
        actors: &mut [Actor],
        id: usize,
        tool: Action,
        dir: Vec2,
        amount: f32,
        n: &Balance,
    ) -> usize {
        let a = &mut actors[id];
        let Some(sort) = self.sort(id, a.kind).filter(|_| a.hp > 0. && amount > 0.) else {
            return 0;
        };
        if sort == Sort::Ancient && tool != Action::Axe {
            return 0;
        }
        let wood = sort.tree();
        if self.damage.len() <= id {
            self.damage.resize(id + 1, Damage::default());
        }
        let damage = &mut self.damage[id];
        if wood && matches!(tool, Action::Cast(Fire | Breath | Inferno | Spark)) {
            if damage.heat == 0. {
                a.dir = dir.normalize_or(Vec2::X);
            }
            damage.heat = (damage.heat + amount * 0.022).min(1.);
            a.heat = damage.heat;
            return 0;
        }
        let harvest = matches!(
            (a.kind, tool),
            (Body::Post, Action::Axe) | (Body::Rock, Action::Pick)
        );
        // Fire makes stone glow but never wears it down.
        if !wood && matches!(tool, Action::Cast(Fire | Breath | Inferno | Spark | Beam)) {
            damage.heat = (damage.heat + amount * ROCK_HEATING).min(1.);
            a.heat = damage.heat;
        }
        if !(harvest || matches!(tool, Action::Cast(Beam | Orb | Nova))) {
            return 0;
        }
        let before = a.hp;
        a.hp = (before - amount).max(0.);
        a.dir = dir.normalize_or(Vec2::X);
        a.flinch = 0.18;
        if wood {
            if a.hp == 0. {
                damage.fall = 1;
                damage.logs = if harvest { 0 } else { n.wear.logs };
                return if harvest { n.work(sort).pieces } else { 0 };
            }
            return 0;
        }
        let pieces = n.work(sort).pieces;
        let mut off = 0;
        for i in 0..pieces {
            let threshold = if sort == Sort::Boulder && pieces == CRACKS.len() {
                CRACKS[i]
            } else {
                100. * (pieces - 1 - i) as f32 / pieces as f32
            };
            if before <= threshold || a.hp > threshold {
                continue;
            }
            off += 1;
            damage.pieces = ((i + 1) * 4 / pieces) as u8;
            if sort != Sort::Boulder {
                continue;
            }
            let out = Vec2::from_angle([0.43, -0.52, 0.12, -1.05][i % 4]).rotate(-a.dir);
            if let Some(cut) = damage.cuts.get_mut(i) {
                *cut = out;
            }
            if harvest {
                continue;
            }
            let at = a.at + out * (a.radius() + 0.17);
            let v = out * (1.65 + 0.31 * i as f32);
            self.drops.push(Drop {
                heat: damage.heat,
                angle: out.to_angle(),
                velocity: vec3(v.x, 2.4 + i as f32 * 0.23, v.y),
                spin: 7. - 4. * i as f32,
                ..Drop::resting(wood, vec3(at.x, a.lift + 0.99 - 0.13 * i as f32, at.y))
            });
        }
        if harvest { off } else { 0 }
    }

    pub fn step(&mut self, actors: &mut [Actor], effects: &[Effect], tick: u32, n: &Balance) {
        self.damage.resize(actors.len(), Damage::default());
        let solid = self.solid;
        // Only few effects act on trees and boulders, and only few of those are touched at a time.
        let acting: Vec<Effect> = effects
            .iter()
            .copied()
            .filter(|fx| fx.struck.is_none() && fx.power > 0. && !fx.quenched)
            .filter(|fx| match fx.kind {
                Ray(Beam | Fire | Breath | Ice) | Tail(Beam | Fire | Breath | Ice) => {
                    fx.direct.is_some_and(|j| !actors[j].kind.living())
                }
                Hit(Spark | Inferno | Orb) => fx.age == 0.,
                Wave(Nova) => true,
                _ => false,
            })
            .collect();
        // Which effect can act on which of them, in the order of both.
        let mut pairs: Vec<(usize, usize)> = vec![];
        for (k, fx) in acting.iter().enumerate() {
            pairs.extend(fx.direct.map(|id| (id, k)));
            if matches!(fx.kind, Wave(_) | Hit(_)) {
                let mut near = vec![];
                match &self.grove {
                    Some(grove) => grove.trees.find(fx.a, fx.a, fx.radius(), &mut near),
                    None => near.extend(0..actors.len()),
                }
                pairs.extend(near.into_iter().map(|id| (id, k)));
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        let wards = Wards::of(effects);
        let mut next = 0;
        for id in 0..actors.len() {
            let a = actors[id];
            if !a.kind.rooted() {
                continue;
            }
            next += pairs[next..].iter().take_while(|p| p.0 < id).count();
            let mine = pairs[next..].iter().take_while(|p| p.0 == id).count();
            let mine = next..next + mine;
            let calm = mine.is_empty() && a.hp > 0. && a.heat == 0. && a.chill == 0.;
            if calm && self.damage[id].heat == 0. {
                continue;
            }
            let damage = &mut self.damage[id];
            if a.chill > 0. {
                damage.heat = 0.;
            }
            if a.kind == Body::Post && a.hp > 0. && damage.heat >= IGNITION {
                damage.heat = (damage.heat + DT * 0.36).min(1.);
                let burn = DT * 100. / n.wear.burning * (0.45 + 0.55 * damage.heat);
                damage.charred = (damage.charred + burn * 0.01).min(1.);
                actors[id].hp = (a.hp - burn).max(0.);
                if actors[id].hp == 0. {
                    damage.fall = 1;
                    damage.logs = n.wear.logs;
                }
            } else {
                damage.heat = (damage.heat - DT * 0.4).max(0.);
            }
            actors[id].heat = damage.heat;
            if a.hp <= 0. {
                if damage.fall > 0 && damage.fall <= BREAKUP + 36 {
                    damage.fall += 1;
                    if damage.fall == BREAKUP {
                        for i in 0..damage.logs {
                            let side = if i % 2 == 0 { 1. } else { -1. };
                            let at = a.at + a.dir * (0.45 + i as f32 * 0.79);
                            let v = a.dir * 0.58 + a.dir.perp() * side * 0.49;
                            self.drops.push(Drop {
                                heat: damage.heat,
                                angle: a.dir.to_angle(),
                                velocity: vec3(v.x, 0.72 + i as f32 * 0.14, v.y),
                                spin: side * (0.57 + i as f32 * 0.3),
                                ..Drop::resting(true, vec3(at.x, 0.2, at.y))
                            });
                        }
                    }
                }
                continue;
            }
            for &(_, k) in &pairs[mine] {
                let fx = acting[k];
                let delta = a.at - fx.a;
                if matches!(fx.kind, Wave(_) | Hit(_)) && delta.length_squared() > 400. {
                    continue;
                }
                let dir = delta.normalize_or(fx.b);
                let stone = usize::from(a.kind == Body::Rock);
                let (spell, amount) = match fx.kind {
                    Ray(Beam) | Tail(Beam)
                        if fx.direct == Some(id)
                            && fx.power >= 1.
                            && fx.arrived()
                            && fx.b.distance(a.at)
                                <= a.radius() + super::girth(fx.stack, 0.) + 0.001 =>
                    {
                        (Beam, n.wear.beam[stone])
                    }
                    Ray(s @ (Fire | Breath)) | Tail(s @ (Fire | Breath))
                        if fx.direct == Some(id) =>
                    {
                        (s, 1.65 * fx.power)
                    }
                    Ray(Ice) | Tail(Ice) if fx.direct == Some(id) && fx.arrived() => {
                        self.damage[id].heat = 0.;
                        actors[id].heat = 0.;
                        continue;
                    }
                    Hit(s @ (Spark | Inferno | Orb))
                        if fx.age == 0.
                            && (fx.direct == Some(id)
                                || delta.length() <= fx.radius() + a.radius()) =>
                    {
                        (
                            s,
                            match s {
                                Inferno => 45. + 60. * fx.charge,
                                Orb => n.wear.orb[stone],
                                _ => 36.,
                            },
                        )
                    }
                    Wave(Nova)
                        if tick >= fx.born && crossed(fx, delta.length(), delta.length()) =>
                    {
                        (Nova, n.wear.nova[stone])
                    }
                    _ => continue,
                };
                let mut amount = amount
                    * match spell {
                        Beam | Orb | Nova => fx.wear(n),
                        _ => fx.might(n),
                    };
                if matches!(fx.kind, Wave(_) | Hit(_))
                    && wards.along(fx.a, a.at, 0.).any(|w| {
                        w.owner != fx.owner
                            && ward_hit(fx.a, dir, fx.lift, *w)
                                .is_some_and(|(d, _)| d <= delta.length())
                    })
                {
                    continue;
                }
                if fx.direct != Some(id) && !reaches(solid, fx.a, fx.lift, a.at, a.lift) {
                    continue;
                }
                if spell == Nova {
                    // Tapped or held, waves wear it at the pace of held ones.
                    let rung = &mut self.damage[id].rung;
                    if *rung > 0 {
                        let since = (tick + 1).saturating_sub(*rung) as f32;
                        let share = since / rules::ECHO_TICKS as f32 * rules::ECHO_MIGHT;
                        amount *= (share * n.strength(fx.stack) / fx.might(n)).min(1.);
                    }
                    *rung = tick + 1;
                }
                self.hit(actors, id, Action::Cast(spell), dir, amount, n);
            }
        }
        self.roll(actors, effects);
    }

    /// One tick for the logs and stones on the ground. Nearly all of them sleep, and only what is
    /// close to one can wake it.
    fn roll(&mut self, actors: &[Actor], effects: &[Effect]) {
        let mut drops = std::mem::take(&mut self.drops);
        let (frames, shoves): (Vec<_>, Vec<_>) = (effects.iter())
            .filter_map(|fx| Some((blast(fx)?, *fx)))
            .unzip();
        let mut blasts = Near::default();
        blasts.fill((frames.iter().enumerate()).map(|(k, &(low, high))| (k, low, high)));
        let mut heap = Near::default();
        heap.fill((drops.iter().enumerate()).map(|(i, d)| (i, d.at.xz(), d.at.xz())));
        // Each later one with those before it that are awake.
        let mut beside = BTreeSet::new();
        for i in 0..drops.len() {
            let (earlier, rest) = drops.split_at_mut(i);
            let drop = &mut rest[0];
            let p = drop.at.xz();
            let mut near: Vec<usize> = vec![];
            blasts.find(p, p, 0., &mut near);
            near.retain(|k| p.cmpge(frames[*k].0).all() && p.cmple(frames[*k].1).all());
            if drop.sleeps() && near.is_empty() && !self.trodden(actors, p) {
                // Two that sleep need no look at each other.
                for &(_, j) in beside.range((i, 0)..(i + 1, 0)) {
                    drop.collide(&mut earlier[j]);
                }
                continue;
            }
            let near: Vec<Effect> = near.into_iter().map(|k| shoves[k]).collect();
            drop.step(actors, &near, Some(self));
            let now = drop.at.xz();
            if now.distance(p) > BESIDE / 3. {
                heap.stray(i);
            }
            let mut close = vec![];
            heap.find(now, now, BESIDE, &mut close);
            for j in close {
                match j.cmp(&i) {
                    Ordering::Less => drop.collide(&mut earlier[j]),
                    Ordering::Equal => {}
                    Ordering::Greater => {
                        beside.insert((j, i));
                    }
                }
            }
        }
        drops.iter_mut().for_each(Drop::settle);
        self.drops = drops;
    }
    /// Somebody stands so close that a log or a stone here may have to give way.
    fn trodden(&self, actors: &[Actor], p: Vec2) -> bool {
        (around(Some(self), actors.len(), p, p, 0.5).into_iter())
            .map(|j| &actors[j])
            .filter(|a| !a.kind.rooted() && a.hp > 0.)
            .any(|a| a.at.distance(p) <= a.radius() + 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::Numbers, *};
    use std::f32::consts::TAU;

    #[test]
    fn pond_matches_contours() {
        assert_eq!(depth(Vec2::ZERO), 0.);
        assert_eq!(depth(POND), 2.);
        for i in 0..64 {
            let theta = i as f32 * TAU / 64.;
            assert!(depth(contour(theta, 1.)) < 0.001);
            assert!((depth(contour(theta, 0.8)) - 0.68).abs() < 0.001);
        }
    }

    #[test]
    fn seeded_clearings() {
        let generate = |seed| {
            let mut a = vec![Actor::new(Vec2::ZERO, Vec2::X, Body::Person)];
            Land::default().populate(&mut a, seed);
            assert_eq!(a[1].kind, Body::Post);
            assert_eq!(a[2].kind, Body::Rock);
            assert!((40..=63).contains(&a.len()));
            for (i, b) in a.iter().enumerate() {
                assert_eq!(depth(b.at), 0.);
                assert!(a[..i].iter().all(|c| b.at.distance(c.at) > 2.));
            }
            a.into_iter().map(|b| b.at).collect::<Vec<_>>()
        };
        assert_eq!(generate(35), generate(35));
        assert_ne!(generate(35), generate(36));
    }

    #[test]
    fn harvest_and_settle() {
        let n = Numbers::default();
        for (kind, right, wrong) in [
            (Body::Post, Action::Axe, Action::Pick),
            (Body::Rock, Action::Pick, Action::Axe),
        ] {
            let mut land = Land::default();
            let mut actors = [Actor::new(Vec2::ZERO, Vec2::X, kind)];
            land.hit(&mut actors, 0, wrong, Vec2::X, 100., &n);
            assert_eq!(actors[0].hp, 100.);
            let mut pieces = 0;
            for _ in 0..6 {
                pieces += land.hit(&mut actors, 0, right, Vec2::X, 18., &n);
            }
            assert_eq!((actors[0].hp, pieces), (0., 4));
            // Who works gets them. What had no room in the pack falls out of the trunk.
            assert!(land.drops.is_empty());
            if kind == Body::Rock {
                continue;
            }
            land.damage[0].logs = pieces;
            for tick in 1..240 {
                land.step(&mut actors, &[], tick, &n);
                if tick < LANDING as u32 {
                    assert!(land.drops.is_empty());
                }
            }
            assert_eq!(land.drops.len(), 4);
            assert!(
                land.drops
                    .iter()
                    .all(|d| d.at.y > 0. && d.velocity.length() < 0.001)
            );
        }
    }

    #[test]
    fn vortex_draws_in_loose_material_without_throwing_it() {
        for wood in [true, false] {
            let floor = if wood { 0.145 } else { 0.18 };
            let mut drop = Drop {
                angle: 0.,
                ..Drop::resting(wood, vec3(1.4, floor, 0.))
            };
            let mut vortex = Effect::new(Wave(Vortex), 0, Vec2::ZERO, Vec2::X, 1.6);
            let mut outside = drop.clone();
            outside.at.x = 2.7;
            for _ in 0..41 {
                drop.step(&[], &[vortex], None);
                outside.step(&[], &[vortex], None);
                vortex.age += DT;
            }
            assert!(drop.at.x < 1. && drop.at.z > 0.3 && drop.angle > 0.);
            assert_eq!(drop.at.y, floor);
            assert_eq!(outside.at, vec3(2.7, floor, 0.));
        }
    }

    #[test]
    fn what_lies_still_sleeps_until_something_can_move_it() {
        let n = Numbers::default();
        let asleep = |push: &dyn Fn(&mut Vec<Actor>, &mut Vec<Effect>)| {
            let mut land = Land::default();
            land.lay(true, vec2(3., 0.), 0.);
            land.lay(false, vec2(-9., 0.), 0.);
            let mut actors = vec![Actor::new(Vec2::ZERO, Vec2::X, Body::Person)];
            let mut effects = vec![];
            for tick in 0..400 {
                land.step(&mut actors, &effects, tick, &n);
            }
            assert!(land.drops.iter().all(|d| d.sleeps()));
            let before = land.drops[0].at;
            push(&mut actors, &mut effects);
            for tick in 400..430 {
                land.step(&mut actors, &effects, tick, &n);
                effects.iter_mut().for_each(|fx| fx.age += DT);
            }
            // The stone is too far away for both.
            assert!(land.drops[1].sleeps());
            land.drops[0].at.distance(before)
        };
        assert_eq!(asleep(&|_, _| ()), 0.);
        // Somebody walks into it: only the place changes, there is no push.
        assert!(asleep(&|actors, _| actors[0].at = vec2(2.7, 0.)) > 0.1);
        let burst = |_: &mut Vec<Actor>, effects: &mut Vec<Effect>| {
            let mut fx = Effect::new(Hit(Orb), 0, vec2(2.5, 0.), Vec2::X, 1.);
            fx.power = 1.;
            effects.push(fx);
        };
        assert!(asleep(&burst) > 0.1);
    }

    /// Looking only at what is near gives the same as looking at everything.
    #[test]
    fn a_heap_of_logs_moves_as_if_each_looked_at_all() {
        fn all(drops: &mut [Drop], actors: &[Actor], effects: &[Effect]) {
            let mut awake: Vec<usize> = vec![];
            for i in 0..drops.len() {
                let (earlier, rest) = drops.split_at_mut(i);
                let drop = &mut rest[0];
                let p = drop.at.xz();
                let thrown = (effects.iter().filter_map(blast))
                    .any(|(low, high)| p.cmpge(low).all() && p.cmple(high).all());
                let trodden = |a: &Actor| a.at.distance(p) <= a.radius() + 0.5;
                if drop.sleeps() && !thrown && !actors.iter().any(trodden) {
                    awake.iter().for_each(|&j| drop.collide(&mut earlier[j]));
                    continue;
                }
                drop.step(actors, effects, None);
                earlier.iter_mut().for_each(|j| drop.collide(j));
                awake.push(i);
            }
            drops.iter_mut().for_each(Drop::settle);
        }
        let place = |k: usize| {
            let share = vec2(crate::draw::rand(k), crate::draw::rand(k + 1));
            vec2(12., 0.) + share * 14. - 7.
        };
        let mut land = Land::default();
        for i in 0..160 {
            land.lay(i % 3 > 0, place(i * 2), 0.);
        }
        let mut plain = land.drops.clone();
        let (mut thrown, mut slept) = (0, 0);
        for tick in 0..900_usize {
            // Quiet for most of the time, so that they fall asleep again and again.
            let busy = tick % 300 < 60;
            let way = Vec2::from_angle(tick as f32 * 0.05);
            let at = if busy {
                way * 5. + vec2(12., 0.)
            } else {
                Vec2::splat(-90.)
            };
            let actors = [Actor::new(at, Vec2::X, Body::Person)];
            let effects: Vec<_> = (0..if busy { 6 } else { 0 })
                .map(|i| {
                    let kind = [Hit(Orb), Hit(Inferno), Wave(Nova), Wave(Vortex), Ray(Push)][i % 5];
                    let a = place(tick * 16 + i * 3);
                    let far = if kind == Ray(Push) { a } else { Vec2::ZERO };
                    let mut fx = Effect::new(kind, 0, a, far + vec2(4., 1.), 1.6);
                    fx.age = if matches!(kind, Wave(_)) { 0.2 } else { 0. };
                    (fx.power, fx.flight) = (1., 0.);
                    fx
                })
                .collect();
            land.roll(&actors, &effects);
            all(&mut plain, &actors, &effects);
            for (i, (a, b)) in land.drops.iter().zip(&plain).enumerate() {
                assert_eq!((a.at, a.velocity), (b.at, b.velocity), "{i} in {tick}");
            }
            thrown += (land.drops.iter())
                .filter(|d| d.velocity.length() > 1.)
                .count();
            slept += land.drops.iter().filter(|d| d.sleeps()).count();
        }
        assert!(thrown > 1000 && slept > 1000, "{thrown}, {slept}");
        assert!(land.drops.iter().all(Drop::sleeps));
    }

    #[test]
    fn drops_float_or_sink_by_material() {
        for wood in [true, false] {
            let mut drop = Drop::resting(wood, vec3(POND.x, 0.8, POND.y));
            for _ in 0..360 {
                drop.step(&[], &[], None);
            }
            if wood {
                assert!(drop.at.y.abs() < 0.03);
            } else {
                assert!(drop.at.y < -1.7);
            }
        }
    }

    #[test]
    fn arcane_contacts_only_cut_live_trees_once() {
        let n = Numbers::default();
        let mut land = Land::default();
        let mut actors = [Actor::new(Vec2::X * 3., Vec2::X, Body::Post)];
        let mut beam = Effect::new(Ray(Beam), 0, Vec2::ZERO, actors[0].at, DT);
        beam.direct = Some(0);
        beam.b = Vec2::X;
        land.step(&mut actors, &[beam], 0, &n);
        assert_eq!(actors[0].hp, 100.);
        beam.b = actors[0].at;
        for tick in 1..=241 {
            land.step(&mut actors, &[beam], tick, &n);
        }
        assert_eq!(actors[0].hp, 0.);
        assert!(land.drops.is_empty());
        for tick in 242..350 {
            land.step(&mut actors, &[beam], tick, &n);
        }
        assert_eq!(land.drops.len(), 3);
        assert!(land.drops.iter().all(|d| d.at.x > 0.));
    }

    #[test]
    fn shields_spare_trees_and_fire_only_heats_rock() {
        let n = Numbers::default();
        let mut land = Land::default();
        let mut actors = [
            Actor::new(Vec2::X * 1.2, Vec2::X, Body::Post),
            Actor::new(-Vec2::X * 1.2, Vec2::X, Body::Post),
            Actor::new(Vec2::Y * 3., Vec2::X, Body::Rock),
        ];
        let ward = Effect::new(Ward(Shield), 0, Vec2::ZERO, Vec2::X, 1.);
        let mut fire = Effect::new(Ray(Fire), 0, Vec2::ZERO, actors[2].at, DT);
        fire.direct = Some(2);
        for t in 1..1200 {
            land.step(&mut actors, &[ward, fire], t, &n);
        }
        for spell in [Spark, Inferno] {
            land.hit(&mut actors, 2, Action::Cast(spell), Vec2::X, 500., &n);
        }
        assert_eq!(actors.map(|a| a.hp), [100.; 3]);
        assert!(land.drops.is_empty() && actors[2].heat > 0.9);
        for t in 1200..1400 {
            land.step(&mut actors, &[], t, &n);
        }
        assert_eq!(actors[2].heat, 0.);
    }

    #[test]
    fn wood_smoulders_then_burns_until_iced_or_felled() {
        let n = Numbers::default();
        let mut land = Land::default();
        let mut actors = [Actor::new(Vec2::X, Vec2::X, Body::Post)];
        let mut fire = Effect::new(Ray(Fire), 1, Vec2::ZERO, Vec2::X, DT);
        fire.direct = Some(0);
        for t in 1..8 {
            land.step(&mut actors, &[fire], t, &n);
        }
        assert!(actors[0].heat > 0. && actors[0].heat < IGNITION);
        for t in 8..50 {
            land.step(&mut actors, &[], t, &n);
        }
        assert_eq!(actors[0].heat, 0.);
        assert_eq!(actors[0].hp, 100.);
        for t in 50..80 {
            land.step(&mut actors, &[fire], t, &n);
        }
        let hp = actors[0].hp;
        land.step(&mut actors, &[], 80, &n);
        assert!(actors[0].hp < hp);
        let mut ice = Effect::new(Ray(Ice), 1, Vec2::ZERO, Vec2::X, DT);
        ice.direct = Some(0);
        land.step(&mut actors, &[ice], 81, &n);
        let cooled = actors[0].hp;
        land.step(&mut actors, &[], 82, &n);
        assert_eq!(actors[0].hp, cooled);
        land.hit(&mut actors, 0, Action::Cast(Spark), Vec2::Y, 36., &n);
        for t in 83..1000 {
            land.step(&mut actors, &[], t, &n);
        }
        assert_eq!(actors[0].hp, 0.);
        assert_eq!(land.drops.len(), 3);
        assert!(land.drops.iter().all(|d| d.at.z > 0.));
    }
}
