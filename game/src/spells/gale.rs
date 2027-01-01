//! Push as air that nobody sees. Only what it does is drawn: the meadow lies down in front of it, the picture
//! bends where it stands, cloth and hair whip away from it, and a few loose leaves run along.
use crate::{
    draw::*,
    plume::{Plume, Show},
    sim::{
        Beast, Body, DT, Effect,
        Kind::*,
        Lull, Snapshot,
        Spell::*,
        play::{Cue, CueKind},
    },
    spells::{
        air::{RING, Soil},
        beam::smooth,
        cloth::wander,
    },
    terrain::{Area, TERRAIN},
};
use glam::{Vec2, Vec3, vec2, vec3, vec4};
use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
};

/// Speed of the front of a Push, as in `Effect::advance_front`.
const FRONT: f32 = 29.;
/// Paint on the ground, see `swept` in ink.wgsl.
pub(super) const SWEPT: f32 = 195.;
/// Seconds until everything that it moved is at rest.
const REST: f32 = 1.9;

/// Grass under a Gust or a Vortex, by its first tick and its owner.
pub(crate) type Turf = Vec<((u32, usize), Grown)>;
/// How much real grass stands on each square metre that was asked for, 0 to 1.
type Grown = HashMap<(i32, i32), f32>;

/// A Push that has been seen, for what still moves after the rules forget it.
pub(crate) struct Past {
    seen: u32,
    push: Effect,
    /// Whom it met, and when.
    met: Vec<(usize, u32)>,
    grown: Grown,
}

#[derive(Clone, Copy)]
struct Blow {
    a: Vec2,
    dir: Vec2,
    side: Vec2,
    len: f32,
    run: f32,
    /// How full it was, 0 to 1.
    g: f32,
    s: f32,
    age: f32,
    seed: usize,
}
impl Blow {
    fn of(v: &Effect, age: f32) -> Self {
        let axis = v.original_end - v.a;
        let (dir, len) = (axis.normalize_or(Vec2::X), axis.length());
        let tap = crate::sim::rules::PUSH_TAP;
        Self {
            a: v.a,
            dir,
            side: dir.perp(),
            len,
            run: (age * FRONT).min(len),
            g: ((v.thrust - tap) / (1. - tap)).clamp(0., 1.),
            s: v.size(),
            age,
            seed: v.born as usize % 4096 * 41 + v.owner * 613,
        }
    }
    fn half(&self, d: f32) -> f32 {
        (0.46 + 0.17 * d) * self.s
    }
    /// Seconds since the front stopped.
    fn over(&self) -> f32 {
        (self.age - self.len / FRONT).max(0.)
    }
    fn at(&self, d: f32, x: f32) -> Vec2 {
        self.a + self.dir * d + self.side * x
    }
}

/// Mist behind a front that runs along any way.
struct Wisp {
    /// Who makes it. It does not part round them.
    from: Vec2,
    /// Seconds since the front left, as if it were as fast as a Push.
    age: f32,
    run: f32,
    /// How far it comes at most.
    far: f32,
    strength: f32,
    seed: usize,
    /// How wide it leaves people clear, and how softly it begins there.
    room: (f32, f32),
}

/// How far beside the lane plants still duck, in half widths of it.
pub(crate) const ASIDE: f32 = 2.6;
/// How hard grass is pressed by a wind, more than the rules' own wind does.
pub(crate) fn pressed(state: &Snapshot, at: Vec2) -> Vec2 {
    let one = |v: &Effect| match v.kind {
        Ray(Push) => {
            let b = Blow::of(v, v.age);
            let to = at - b.a;
            let d = to.dot(b.dir);
            let there = d > 0. && d < b.run + 0.4;
            let x = to.perp_dot(b.dir).abs() / b.half(d);
            let own = (1. - x * x).max(0.) * (1. - v.progress());
            laid(v, v.age, at) - if there { b.dir * own } else { Vec2::ZERO }
        }
        Wave(Gust) if winged(state, v) => beaten(v, v.age, at),
        Wave(Gust) => {
            let to = at - v.a;
            let own = (1. - (v.radius() - to.length()).abs() * 0.59).max(0.);
            laid(v, v.age, at) - to / to.length().max(0.1) * (0.8 * own * (1. - v.progress()))
        }
        Wave(Vortex) => wound(v, at),
        _ => Vec2::ZERO,
    };
    state.effects.iter().map(one).sum()
}
/// Grass that a Push or a Gust of this age has laid down.
fn laid(v: &Effect, age: f32, at: Vec2) -> Vec2 {
    if v.kind != Ray(Push) {
        return parted(v, age, at);
    }
    let b = Blow::of(v, age);
    let to = at - b.a;
    let d = to.dot(b.dir);
    if d <= 0. || d >= b.run + 0.4 {
        return Vec2::ZERO;
    }
    let x = to.perp_dot(b.dir).abs() / b.half(d);
    let lies = lies((b.age - d / FRONT).max(0.), at);
    let ends = smooth((b.len + 0.4 - d) / 0.8);
    let edge = smooth((1.05 - x) / 0.35);
    let near = 0.55 * smooth((ASIDE - x) / (ASIDE - 0.7)) * (1. - edge);
    let away = b.side * (0.55 * to.dot(b.side).signum());
    (b.dir * edge + (b.dir + away) * near) * (lies * smooth((SETTLED - age) / 0.3) * ends)
}
/// How flat grass lies so long after a front has reached it. It goes down with the front, lies for a moment
/// and rises once, heavily. Neighbours move together: what differs, differs over metres.
pub(super) fn lies(since: f32, at: Vec2) -> f32 {
    let late = 0.30 + 0.10 * wander(at.x * 0.35, at.y * 0.35, 3.);
    let t = since - late;
    let down = 1.5 * smooth(since / 0.13);
    if t < 0. {
        down
    } else {
        down * (-2.9 * t).exp() * ((3.2 * t).cos() + 2.9 / 3.2 * (3.2 * t).sin())
    }
}
/// Seconds after its start until all the grass under a wind stands again.
const SETTLED: f32 = 2.8;
/// Winds that have moved grass, with the tick when they were last seen. The grass still rises when the rules
/// have forgotten them.
/// The last one is whether wings made it.
pub(crate) type Settling = Vec<(u32, Effect, bool)>;
/// What is left of winds that are over, at one place.
pub(crate) fn settling(past: &Settling, tick: u32, lag: f32, at: Vec2) -> Vec2 {
    let gone = past.iter().filter(|p| p.0 < tick);
    gone.map(|(seen, v, wings)| {
        let age = v.age + ((tick - seen) as f32 - lag) * DT;
        if *wings {
            beaten(v, age, at)
        } else {
            laid(v, age, at)
        }
    })
    .sum()
}
pub(crate) fn remember_winds(past: &mut Settling, state: &Snapshot) {
    past.retain(|(seen, v, _)| {
        *seen <= state.tick
            && v.age + (state.tick - seen) as f32 * DT < SETTLED
            && state.play.is_some()
    });
    for v in &state.effects {
        if matches!(v.kind, Ray(Push) | Wave(Gust)) {
            let same = |p: &(u32, Effect, bool)| {
                (p.1.kind, p.1.born, p.1.owner) == (v.kind, v.born, v.owner)
            };
            match past.iter_mut().find(|p| same(p)) {
                Some(p) => (p.0, p.1) = (state.tick, *v),
                None => past.push((state.tick, *v, winged(state, v))),
            }
        }
    }
}
/// One of the broad gusts that a Gust breaks into. Between them it is quiet.
struct Lobe {
    turn: f32,
    /// Half its width as an angle.
    wide: f32,
    /// Share of the full reach.
    quick: f32,
    bold: f32,
    key: usize,
}
impl Lobe {
    const N: usize = 4;
    fn of(v: &Effect, i: usize) -> Self {
        let seed = v.born as usize % 4096 * 47 + v.owner * 331;
        let key = seed + i * 71;
        Self {
            turn: TAU * (i as f32 + 0.55 * rand(key) + rand(seed + 5)) / Self::N as f32,
            wide: 0.27 + 0.17 * rand(key + 3),
            quick: 0.88 + 0.12 * rand(key + 2),
            bold: [1., 0.65, 0.9, 0.75][(i + seed) % Self::N],
            key,
        }
    }
    /// It does not run quite straight.
    fn bent(&self, r: f32) -> f32 {
        self.turn + 0.14 * wander(1.1 * r, self.key as f32 % 97., 2.5)
    }
}
/// Grass under a Gust: flat where a gust runs, hardly moved between them.
fn parted(v: &Effect, age: f32, at: Vec2) -> Vec2 {
    let to = at - v.a;
    let r = to.length();
    let far = RING.0 * v.size();
    if r > far + 1.8 {
        return Vec2::ZERO;
    }
    let way = to / r.max(0.1);
    let force = if v.wane > 0. { 0.6 } else { 1. };
    let gone = smooth((SETTLED - age) / 0.3);
    let mut most = 0f32;
    // This runs for every node of the air, so what is cheap to rule out goes first.
    if age <= RING.1 * (1. - (1. - (r / far).min(1.)).sqrt()) {
        return Vec2::ZERO;
    }
    let turn = way.to_angle();
    for i in 0..Lobe::N {
        let l = Lobe::of(v, i);
        let long = far * l.quick;
        if r > long {
            continue;
        }
        let since = age - RING.1 * (1. - (1. - r / long).sqrt());
        let off = (turn - l.turn + PI).rem_euclid(TAU) - PI;
        if since <= 0. || off.abs() > 1.3 * l.wide + 0.17 {
            continue;
        }
        let x = way.angle_to(circle(l.bent(r))).abs() / l.wide;
        if x < 1.3 {
            let here = smooth((1.3 - x) / 0.6) * smooth((long - r) / 0.9);
            let now = l.bold * here * lies(since, at);
            most = if now.abs() > most.abs() { now } else { most };
        }
    }
    way * (most * force * gone)
}
/// Whether the wings of a dragon made this wind.
fn winged(state: &Snapshot, v: &Effect) -> bool {
    (state.actors.get(v.owner)).is_some_and(|a| a.kind == Body::Beast(Beast::Dragon))
}
/// How far its thin ends run on behind the reach of the rules.
const ENDS: f32 = 1.3;
/// One of the tongues of air that the wings of a dragon drive out: beside the neck, from under both wings, and a
/// weak one along the tail. Angles count from where she looks.
struct Flap(Lobe);
impl Flap {
    /// Angle, half its width, how strong.
    const ALL: [(f32, f32, f32); 7] = [
        (0.50, 0.34, 1.),
        (-0.56, 0.25, 0.90),
        (1.30, 0.25, 0.86),
        (-1.38, 0.36, 1.),
        (2.06, 0.31, 0.80),
        (-2.22, 0.22, 0.70),
        (2.90, 0.17, 0.50),
    ];
    fn of(v: &Effect, i: usize) -> Self {
        let (turn, wide, bold) = Self::ALL[i];
        let key = v.born as usize % 4096 * 47 + v.owner * 331 + i * 71;
        Self(Lobe {
            turn: v.b.to_angle() + turn + 0.20 * (rand(key) - 0.5),
            wide: wide * (0.90 + 0.25 * rand(key + 3)),
            quick: 0.90 + 0.10 * rand(key + 2),
            bold,
            key,
        })
    }
}
/// Grass under the wings of a dragon: flat in the same tongues as the mist, and quiet between them.
fn beaten(v: &Effect, age: f32, at: Vec2) -> Vec2 {
    let to = at - v.a;
    let (r, far) = (to.length(), RING.0 * v.size());
    if r > far + 0.4 || age <= RING.1 * (1. - (1. - (r / far).min(1.)).sqrt()) {
        return Vec2::ZERO;
    }
    let way = to / r.max(0.1);
    let turn = way.to_angle();
    let mut most = 0f32;
    for i in 0..Flap::ALL.len() {
        let Flap(l) = Flap::of(v, i);
        let long = far * l.quick;
        let off = (turn - l.bent(r) + PI).rem_euclid(TAU) - PI;
        let x = off.abs() / l.wide;
        if r > long + 0.4 || x > 1.25 {
            continue;
        }
        let since = age - RING.1 * (1. - (1. - (r / long).min(1.)).sqrt());
        if since > 0. {
            let here = smooth((1.25 - x) / 0.55) * smooth((long + 0.4 - r) / 1.2);
            most = most.max(1.2 * l.bold * here * lies(since, at));
        }
    }
    way * (most * smooth((SETTLED - age) / 0.3))
}
/// How far the wind goes that somebody lets run over themselves.
pub(crate) fn own_far(level: u8) -> f32 {
    [1.5, 2.1, 2.8][usize::from(level.clamp(1, 3)) - 1]
}
fn own_seed(state: &Snapshot, cue: &Cue) -> usize {
    state.tick.saturating_sub(cue.age) as usize % 4096 * 47 + cue.owner * 331
}
/// The grass under it: pressed away and round, in a few gusts and not in a ring.
pub(crate) fn own_draft(state: &Snapshot, at: Vec2) -> Vec2 {
    let Some(play) = &state.play else {
        return Vec2::ZERO;
    };
    let mut sum = Vec2::ZERO;
    for c in &play.cues {
        let CueKind::Own(5, level) = c.kind else {
            continue;
        };
        let (to, far) = (at - c.at, own_far(level));
        let d = to.length();
        if d > far + 0.5 {
            continue;
        }
        let age = (c.age as f32 - state.lag) * DT;
        let since = age - 0.45 * (1. - (1. - (d / far).min(1.)).sqrt());
        if since <= 0. {
            continue;
        }
        let way = to / d.max(0.1);
        let seed = own_seed(state, c);
        let n = f32::from(level.clamp(1, 3)) + 2.;
        let gusts = 0.62 + 0.38 * (n * (way.to_angle() - 0.42 * d) + seed as f32).sin();
        let here = smooth((far + 0.4 - d) / 0.8) * smooth(d / 0.2);
        let gone = smooth((0.88 - age) / 0.35);
        sum += (way + way.perp() * 0.7) * (0.85 * lies(since, at) * gusts * here * gone);
    }
    sum
}
/// Grass under a Vortex lies in a spiral that turns, deeper along two uneven arms.
fn wound(v: &Effect, at: Vec2) -> Vec2 {
    let to = at - v.a;
    let (d, r) = (to.length(), v.radius());
    if d > r + 0.5 {
        return Vec2::ZERO;
    }
    let way = to / d.max(0.05);
    let on = smooth(v.age / 0.25) * smooth((v.life - v.age) / 0.33);
    let a = to.y.atan2(to.x) + 1.1 * d - 4.6 * v.age;
    let arms = 0.5 + 0.34 * (2. * a).sin() + 0.16 * (3. * a + 1.7 + 0.9 * v.age).sin();
    let deep = (0.72 + 0.50 * arms) * smooth((r + 0.5 - d) / 0.9) * smooth(d / 0.3);
    let spiral = (way.perp() - way * 0.6).normalize();
    spiral * (1.25 * deep * on) - v.circulation(at) * 0.6
}
/// How the picture jumps when it is let go, 0 to 1.
pub(crate) fn kick(state: &Snapshot, me: Vec2) -> f32 {
    let one = |v: &Effect| {
        let g = Blow::of(v, v.age).g;
        (0.35 + 0.4 * g) * (1. - v.age / 0.2).max(0.) * (1. - smooth((v.a.distance(me) - 4.) / 9.))
    };
    let all = state.effects.iter().filter(|v| v.kind == Ray(Push));
    all.map(one).fold(0., f32::max)
}
/// How cloth answers one blow: up within a few pictures, then it sinks and swings back. 1 is full force.
fn whip(t: f32, hold: f32) -> f32 {
    let late = (t - hold).max(0.);
    smooth(t / 0.07) * (-1.2 * t.min(hold) - 4.6 * late).exp() * (8.5 * late).cos()
}

/// Something light that the air throws, slows and lets sink. Gives its place and how far it has turned.
fn thrown(from: Vec3, v: Vec3, drag: f32, fall: f32, t: f32) -> (Vec3, f32) {
    let slow = |k: f32| (1. - (-k * t).exp()) / k;
    let y = (from.y + v.y * slow(1.5) - 0.5 * fall * t * t).max(0.03);
    (
        (from + pos(flat(v), 0.) * slow(drag)).with_y(y),
        slow(if y > 0.03 { 1.2 } else { 2.4 }),
    )
}

/// What lies loose on the ground, for `swept` in ink.wgsl: 100 snow, 200 sand.
pub(crate) fn loose(at: Vec2) -> f32 {
    match TERRAIN.area(at) {
        Area::Tundra => 100.,
        Area::Desert | Area::Beach => 200.,
        _ => 0.,
    }
}

impl Frame {
    fn remember_pushes(&mut self, state: &Snapshot) {
        let tick = state.tick;
        let mut past = std::mem::take(&mut self.gales);
        past.retain(|p| {
            let age = p.push.age + (tick.saturating_sub(p.seen)) as f32 * DT;
            p.seen <= tick && age < REST && state.play.is_some()
        });
        for v in state.effects.iter().filter(|v| v.kind == Ray(Push)) {
            let same = |p: &Past| p.push.born == v.born && p.push.owner == v.owner;
            let i = past.iter().position(same).unwrap_or_else(|| {
                past.push(Past {
                    seen: tick,
                    push: *v,
                    met: vec![],
                    grown: Grown::new(),
                });
                past.len() - 1
            });
            (past[i].seen, past[i].push) = (tick, *v);
            let b = Blow::of(v, v.age);
            for (id, a) in state.actors.iter().enumerate() {
                let to = a.at - v.a;
                let (d, x) = (to.dot(b.dir), to.perp_dot(b.dir).abs());
                let there = id != v.owner && a.kind.living() && (a.lift - v.lift).abs() < 1.;
                let known = past[i].met.iter().any(|m| m.0 == id);
                if there && !known && d > 0. && d < b.run + 0.3 && x < b.half(d) + 0.2 {
                    past[i].met.push((id, tick));
                }
            }
        }
        self.gales = past;
    }
    pub(crate) fn pushes(&mut self, state: &Snapshot) {
        self.remember_pushes(state);
        let mut past = std::mem::take(&mut self.gales);
        for p in &mut past {
            let v = p.push;
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            self.by = v.owner;
            let age = if p.seen == state.tick {
                v.age
            } else {
                v.age + ((state.tick - p.seen) as f32 - self.lag) * DT
            };
            let b = Blow::of(&v, age);
            self.swept(&b);
            self.torn_mist(&b, &mut p.grown, state);
            self.wrench(&b);
            self.leaves(&b);
            // Whoever cast it feels it too, the other way.
            let force = -(0.55 + 0.45 * b.g) * whip(b.age, 0.08);
            self.tug(state, v.owner, b.dir * force);
            for &(id, tick) in &p.met {
                self.struck(&b, state, id, self.ticks(state.tick - tick) * DT);
            }
        }
        self.gales = past;
    }
    /// A wind takes hold of somebody's cloak, skirt and hair.
    pub(super) fn tug(&mut self, state: &Snapshot, id: usize, force: Vec2) {
        let Some(a) = state.actors.get(id).filter(|a| a.hp > 0.) else {
            return;
        };
        let [x, y, ..] = self.gusts[id];
        self.gusts[id] = [x + force.x, y + force.y, a.at.x, a.at.y];
    }

    /// A wind that goes round somebody and only whips their hem, hair and loose ends, see `whipped` in
    /// figure.wesl. It is not added to what pushes them.
    pub(super) fn whirl_cloth(&mut self, state: &Snapshot, id: usize, force: Vec2) {
        self.tug(state, id, Vec2::ZERO);
        if state.actors.get(id).is_some_and(|a| a.hp > 0.) {
            self.whirls[id] = force.to_array();
        }
    }

    /// The ground under the front: turf that shows its pale side, a breath of haze, ruffled water.
    fn swept(&mut self, b: &Blow) {
        if b.age > 1.2 || b.run < 0.05 {
            return;
        }
        const N: usize = 16;
        let mid = b.at(0.5 * b.run, 0.);
        let loose = loose(mid);
        let row = |f: &Self, i: usize| {
            let d = b.run * i as f32 / N as f32;
            let (mut wet, mut dry) = (0., 0.);
            for x in [-0.6, 0., 0.6] {
                match Soil::at(f.base, b.at(d, x * b.half(d))) {
                    Soil::Water => wet += 1. / 3.,
                    Soil::Path => dry += 1. / 3.,
                    Soil::Grass => {}
                }
            }
            let ends = smooth((b.len + 0.3 - d) / 1.2);
            let c = vec4(b.age, (0.55 + 0.45 * b.g) * ends, wet, dry);
            let point = |y: f32| {
                let p = pos(b.at(d, y * 1.2 * b.half(d)), 0.022);
                Vertex::new(p, c, SWEPT, d, y * 1.2, loose + (b.seed % 47) as f32)
            };
            [point(-1.), point(1.)]
        };
        let rows: Vec<[Vertex; 2]> = (0..=N).map(|i| row(self, i)).collect();
        for w in rows.windows(2) {
            let ([a, c], [d, e]) = (w[0], w[1]);
            self.fx.extend([a, c, d, c, e, d]);
        }
    }
    /// Whether no real grass stands here, 0 to 1. It changes softly from one place to the next.
    fn grassless(&mut self, grown: &mut Grown, p: Vec2) -> f32 {
        let q = p - 0.5;
        let (cell, f) = (q.floor(), q - q.floor());
        let mut sum = 0.;
        for (dx, dy) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
            let c = cell + vec2(dx, dy);
            let share = *grown.entry((c.x as i32, c.y as i32)).or_insert_with(|| {
                let plants = self.plant(c);
                let live = plants.iter().filter(|s| s.wind > 0.);
                smooth(live.map(|s| s.reach * s.reach).sum::<f32>() / 0.30)
            });
            sum += share * (1. - (dx - f.x).abs()) * (1. - (dy - f.y).abs());
        }
        1. - sum
    }
    /// Where no grass shows the wind, a few torn shreds of mist lean forward with the front.
    fn torn_mist(&mut self, b: &Blow, grown: &mut Grown, state: &Snapshot) {
        // Narrow shreds run beside the broad one, or nobody sees which way it goes. A full one has more of them.
        // Each has its own strip, or they gather to a cloud.
        let strips = [
            (0., 0., 1., 1.),
            (0.010, -0.52, 0.36, 0.80),
            (0.022, 0.46, 0.34, 0.35 + 0.45 * b.g),
            (0.036, -0.04, 0.30, 0.75 * b.g),
        ];
        for (i, (late, off, wide, share)) in strips.into_iter().enumerate() {
            let age = b.age - late;
            let (run, over) = ((age * FRONT).min(b.len), (age - b.len / FRONT).max(0.));
            if over > 0.10 || run < 0.05 || share < 0.02 {
                continue;
            }
            let tired = if i == 0 {
                0.
            } else {
                0.75 * smooth((run - 3.0) / 3.0)
            };
            let fresh = smooth(run / 0.8) * (1. - smooth(over / 0.10)) * (1. - tired);
            let wisp = Wisp {
                from: b.a,
                age,
                run,
                far: b.len,
                strength: (0.70 + 0.30 * b.g) * share * fresh,
                seed: b.seed + 13 * i,
                room: (0.55, 1.15),
            };
            self.wisp(wisp, grown, state, |d, y| {
                b.at(d, (off + wide * y) * b.half(d))
            });
        }
    }
    /// Shreds of mist behind a front, `place` metres along its way and from -1 to 1 across it.
    fn wisp(
        &mut self,
        b: Wisp,
        grown: &mut Grown,
        state: &Snapshot,
        place: impl Fn(f32, f32) -> Vec2,
    ) {
        const N: usize = 9;
        const M: usize = 12;
        // It parts round whoever stands in it. Their feet and their shadow stay clear.
        // Only those near it count. The world is full of people, and every corner asks for them.
        let mid = place(b.run, 0.);
        let near = |a: &Vec2| a.distance_squared(mid) < 64. && a.distance_squared(b.from) > 0.25;
        let around: Vec<Vec2> = state.actors.iter().map(|a| a.at).filter(near).collect();
        let clear = |p: Vec2| {
            around.iter().fold(1f32, |c, a| {
                c.min(smooth((p.distance(*a) - b.room.0) / b.room.1))
            })
        };
        // Both layers stand on the same places.
        let mut under = [[(0., 0.); M + 1]; N + 1];
        for (i, row) in under.iter_mut().enumerate() {
            let d = (b.run - 2.4 * (1. - i as f32 / N as f32)).max(0.02);
            for (j, u) in row.iter_mut().enumerate() {
                let p = place(d, 2.3 * j as f32 / M as f32 - 1.15);
                let wet = if Soil::at(self.base, p) == Soil::Water {
                    1.
                } else {
                    0.
                };
                *u = (wet, self.grassless(grown, p).max(wet) * clear(p));
            }
        }
        for layer in 0..2 {
            let f = layer as f32;
            let phase = 400. + loose(place(b.run, 0.)) + ((b.seed + 19 * layer) % 47) as f32;
            let mut rows = vec![];
            for i in 0..=N {
                let u = i as f32 / N as f32;
                let d = (b.run - 2.4 * (1. - u)).max(0.02);
                let mut row = [<Vertex as bytemuck::Zeroable>::zeroed(); M + 1];
                for (j, v) in row.iter_mut().enumerate() {
                    let y = 2.3 * j as f32 / M as f32 - 1.15;
                    let p = place(d, y);
                    let (wet, bare) = under[i][j];
                    let high = 0.7 + 0.6 * wander(2.2 * y + phase, 3. * b.age, f);
                    let high = 0.04 + (0.16 + 0.24 * f) * u * u.sqrt() * high.max(0.1);
                    // It thins out before its reach ends, or the end shows as a line.
                    let ends = smooth((b.far - d) / 1.4);
                    let c = vec4(b.age, b.strength * ends * smooth(u / 0.45), wet, bare);
                    *v = Vertex::new(pos(p, high), c, SWEPT, d, y, phase);
                }
                rows.push(row);
            }
            for w in rows.windows(2) {
                for j in 0..M {
                    let (a, c, d, e) = (w[0][j], w[0][j + 1], w[1][j], w[1][j + 1]);
                    self.fx.extend([a, c, d, c, e, d]);
                }
            }
        }
    }
    /// The picture itself is pushed where the front stands.
    fn wrench(&mut self, b: &Blow) {
        let over = b.over();
        let first = 1. - smooth(b.age / 0.20);
        let power = (0.80 + 0.45 * b.g) * (0.85 + 0.35 * first) * (1. - smooth(over / 0.12));
        if power <= 0.02 {
            return;
        }
        let run = b.run + 1.5 * over;
        // It never reaches back over the caster, or their outline tears.
        let power = power * smooth((run - 0.7) / 1.3);
        let deep = (1.15 + 0.75 * smooth(run / 3.)).min(0.40 * run);
        let (x, y) = (b.side * (1.65 * b.half(run)), b.dir * deep);
        let mid = pos(b.a + b.dir * (run - 0.95 * deep), 0.65);
        let mut p = Plume::new(Show::Gale, 0, mid, pos(x, 0.), pos(y, 0.), 0.);
        (p.cover, p.deep, p.seed) = (power, 0.7, rand(b.seed));
        self.gas(p);
    }

    /// A few loose leaves that lay in the way. They run low with the front, tumble and lie still.
    fn leaves(&mut self, b: &Blow) {
        for j in 0..(3.4 + 2.6 * b.g) as usize {
            let k = b.seed + 900 + j * 43;
            let d = 0.5 + (0.62 * b.len - 0.5) * (j as f32 + rand(k)) / 6.;
            let x = 1.5 * (rand(k + 1) - 0.5);
            let from = b.at(d, x * b.half(d));
            // The lens is past them before they rise, or it curls them.
            let t = b.age - d / FRONT - 0.045;
            let life = 1.05 + 0.5 * rand(k + 2);
            if t <= 0. || t > life || Soil::at(self.base, from) == Soil::Water {
                continue;
            }
            let fast = 11. + 9. * rand(k + 3);
            let v = b.dir * fast + b.side * (2.2 * x + 2. * (rand(k + 4) - 0.5));
            let up = 0.9 + 1.7 * rand(k + 5);
            let (p, turn) = thrown(pos(from, 0.05), pos(v, up), 2.9, 3.2, t);
            let sway = 0.10 * (6. * t + TAU * rand(k + 6)).sin() * (1. - (-4. * t).exp());
            let p = p + pos(b.side * sway, 0.01);
            if Soil::at(self.base, flat(p)) == Soil::Water {
                continue;
            }
            let left = smooth(t / 0.03) * (1. - smooth((t - life + 0.3) / 0.3));
            self.dry_leaf(p, 0.105 * left * (0.85 + 0.4 * rand(k + 7)), 13. * turn, k);
        }
    }
    /// One curled leaf with a rib, lit like everything solid.
    fn dry_leaf(&mut self, p: Vec3, r: f32, turn: f32, key: usize) {
        if r < 0.01 {
            return;
        }
        let axis = vec3(rand(key + 20) - 0.5, 0.4, rand(key + 21) - 0.5).normalize_or(UP);
        let q = glam::Quat::from_axis_angle(axis, turn + TAU * rand(key + 22));
        let at = |x: f32, y: f32, z: f32| {
            let v = p + q * (vec3(x, y, z) * r);
            v.with_y(v.y.max(0.02))
        };
        let c = [0x6b4a26, 0x7a5a2c, 0x5d5a2e, 0x6e3f24][key / 43 % 4];
        let (stem, mid, tip) = (at(-1.1, 0.25, 0.), at(0., 0., 0.), at(1.15, 0.35, 0.));
        for side in [-1., 1.] {
            let c = rgb(c) * if side > 0. { 1.05 } else { 0.72 };
            let (near, far) = (at(-0.45, 0.30, 0.46 * side), at(0.45, 0.34, 0.40 * side));
            self.face([stem, near, mid], c, 2.);
            self.face([mid, near, far], c * 1.08, 2.);
            self.face([mid, far, tip], c, 2.);
        }
        self.shadow([stem, at(0., 0.3, 0.44), tip]);
    }

    /// The blow against somebody, in one moment: their cloth flies, and the picture gives way round them.
    fn struck(&mut self, b: &Blow, state: &Snapshot, id: usize, t: f32) {
        let much = 0.55 + 0.45 * b.g;
        self.tug(state, id, b.dir * (1.25 * much * whip(t, 0.12)));
        let hit = (1. - t / 0.13).max(0.);
        let Some(a) = state.actors.get(id).filter(|_| hit > 0.) else {
            return;
        };
        let (x, y) = (b.side * 1.05, b.dir * 0.95);
        let mid = pos(a.at + b.dir * (0.2 + 6. * t), 0.8);
        let mut p = Plume::new(Show::Gale, 0, mid, pos(x, 0.), pos(y, 0.), 0.);
        (p.cover, p.deep) = (1.10 * hit * much, 0.9);
        p.seed = rand(b.seed + 7003 + id * 211);
        self.gas(p);
    }

    /// The breath before it. The meadow, the picture and the caster's own cloth lean to the hands, more and more
    /// as it fills. Once it is full everything stands still.
    pub(crate) fn inhale(&mut self, l: &Lull, t: f32, gone: f32, state: &Snapshot) {
        let full = l.full.max(1) as f32 * DT;
        let q = (t / full).min(1.);
        let grip = 1. - smooth(gone / 0.10);
        if grip <= 0.01 {
            return;
        }
        // Only hems and loose ends feel it.
        let pull = 0.06 + 0.11 * q;
        self.tug(state, l.owner, l.dir * (pull * smooth(t / 0.5) * grip));
    }

    /// Paint of the wind along any way: `place` gives, along and across it, the place, the seconds
    /// until the front is there, and the strength.
    fn combed(&mut self, age: f32, seed: usize, place: impl Fn(f32, f32) -> (Vec2, f32, f32)) {
        const N: usize = 14;
        const M: usize = 6;
        let point = |f: &Self, i: usize, j: usize| {
            let y = 2.4 * j as f32 / M as f32 - 1.2;
            let (p, due, power) = place(i as f32 / N as f32, y);
            let soil = Soil::at(f.base, p);
            let (wet, dry) = (soil == Soil::Water, soil == Soil::Path);
            let c = vec4(
                age,
                power,
                f32::from(u8::from(wet)),
                f32::from(u8::from(dry)),
            );
            let phase = loose(p) + (seed % 47) as f32;
            Vertex::new(pos(p, 0.022), c, SWEPT, due * FRONT, y, phase)
        };
        let mut last: [Vertex; M + 1] = std::array::from_fn(|j| point(self, 0, j));
        for i in 0..N {
            let next = std::array::from_fn(|j| point(self, i + 1, j));
            for j in 0..M {
                let [a, b, c, d] = [last[j], last[j + 1], next[j], next[j + 1]];
                self.fx.extend([a, b, c, b, d, c]);
            }
            last = next;
        }
    }
    /// What is known of the grass under this cast. Give it back with `keep_turf`.
    fn known(&mut self, state: &Snapshot, born: u32, owner: usize) -> Grown {
        let lives = |k: &(u32, usize)| {
            let same = |v: &Effect| (v.born, v.owner) == *k;
            state.effects.iter().any(same) || state.lulls.iter().any(|l| (l.start, l.owner) == *k)
        };
        let key = (born, owner);
        self.turf.retain(|t| t.0 == key || lives(&t.0));
        match self.turf.iter_mut().find(|t| t.0 == key) {
            Some(t) => std::mem::take(&mut t.1),
            None => {
                self.turf.push((key, Grown::new()));
                Grown::new()
            }
        }
    }
    fn keep_turf(&mut self, born: u32, owner: usize, grown: Grown) {
        if let Some(t) = self.turf.iter_mut().find(|t| t.0 == (born, owner)) {
            t.1 = grown;
        }
    }
    fn lens(&mut self, at: Vec2, way: Vec2, half: Vec2, power: f32, key: usize) {
        if power <= 0.02 {
            return;
        }
        let (x, y) = (pos(way.perp() * half.x, 0.), pos(way * half.y, 0.));
        let mut p = Plume::new(Show::Gale, 0, pos(at, 0.6), x, y, 0.);
        (p.cover, p.deep, p.seed) = (power, 0.7, rand(key));
        self.gas(p);
    }
    /// Air that the wings of a dragon drive down and out: low torn sheets of thin mist in uneven tongues, and a pale
    /// sheen on the grass that they press down. The front stands where the rules throw people back.
    fn wingbeat(&mut self, v: Effect, state: &Snapshot) {
        let far = RING.0 * v.size();
        let late = (v.age - RING.1).max(0.);
        let run = v.radius() / far + ENDS / far * (1. - (-4. * late).exp());
        let gone = 1. - smooth((late - 0.02) / 0.50);
        if gone > 0.01 {
            let mut grown = self.known(state, v.born, v.owner);
            for i in 0..Flap::ALL.len() {
                self.driven(&v, &Flap::of(&v, i).0, far, run, gone, &mut grown, state);
            }
            self.keep_turf(v.born, v.owner, grown);
        }
        for (id, a) in state.actors.iter().enumerate() {
            let to = a.at - v.a;
            let t = v.age - RING.1 * (1. - (1. - (to.length() / far).min(1.)).sqrt());
            if id != v.owner && a.kind.living() && to.length() < far && t > 0. {
                let force = to.normalize_or(Vec2::X) * (1.1 * whip(t, 0.12));
                self.tug(state, id, force);
            }
        }
    }
    /// One tongue of it, see `driven` in ink.wgsl. `run` is the share of the reach that its front has covered.
    #[allow(clippy::too_many_arguments)]
    fn driven(
        &mut self,
        v: &Effect,
        l: &Lobe,
        far: f32,
        run: f32,
        gone: f32,
        grown: &mut Grown,
        state: &Snapshot,
    ) {
        const N: usize = 12;
        const M: usize = 8;
        /// From here on it comes out from under the body.
        const ROOT: f32 = 1.1;
        let (long, front) = (far * l.quick, far * l.quick * run);
        if front < ROOT + 0.2 {
            return;
        }
        let tail = (front - 5.2).max(ROOT);
        let place = |d: f32, y: f32| v.a + circle(l.bent(d) + y * l.wide) * d;
        let near = |(id, a): (usize, &crate::sim::Actor)| {
            (id != v.owner && a.at.distance(v.a) < far + 3.).then_some(a.at)
        };
        let around: Vec<Vec2> = state.actors.iter().enumerate().filter_map(near).collect();
        let ground = match TERRAIN.area(v.a) {
            Area::Waste => 800.,
            Area::Tundra => 900.,
            Area::Desert | Area::Beach => 1000.,
            _ => 700.,
        };
        // A sheen right on the blades, then two sheets of mist, one over the other.
        let mut rows = [[[<Vertex as bytemuck::Zeroable>::zeroed(); M + 1]; N + 1]; 3];
        for i in 0..=N {
            let d = tail + (front - tail) * i as f32 / N as f32;
            let ends = 1. - 0.72 * smooth((d - long + 1.) / 1.) - 0.28 * smooth((d - long) / ENDS);
            let power = l.bold * gone * ends * smooth((d - ROOT) / 1.2);
            for j in 0..=M {
                let y = 2.3 * j as f32 / M as f32 - 1.15;
                let p = place(d, y);
                let bare = self.grassless(grown, p);
                let wet = if Soil::at(self.base, p) == Soil::Water {
                    1.
                } else {
                    0.
                };
                let clear =
                    (around.iter()).fold(1f32, |c, a| c.min(smooth((p.distance(*a) - 0.45) / 0.8)));
                let u = ((d - tail) / (front - tail)).powi(2);
                let roll = 0.7 + 0.6 * wander(1.6 * y + l.key as f32 % 47., 0.8 * d, 2.);
                for (layer, rows) in rows.iter_mut().enumerate() {
                    let high = [0.30, 0.10 + 0.22 * u * roll, 0.22 + 0.55 * u * roll][layer];
                    let c = vec4(front, power * clear, wet, bare.max(wet));
                    let kind = if layer == 0 { 1100. } else { ground };
                    let phase = kind + ((l.key + 19 * layer) % 97) as f32;
                    rows[i][j] = Vertex::new(pos(p, high), c, SWEPT, d, y, phase);
                }
            }
        }
        for (layer, rows) in rows.iter().enumerate() {
            for w in rows.windows(2) {
                for j in 0..M {
                    let quad = [w[0][j], w[0][j + 1], w[1][j], w[1][j + 1]];
                    // No sheen where no grass stands.
                    if layer > 0 || quad.iter().any(|v| v.color[3] < 0.98) {
                        let [a, b, c, d] = quad;
                        self.fx.extend([a, b, c, b, d, c]);
                    }
                }
            }
        }
    }
    /// A Gust runs out on all sides in a few broad gusts, here fast, there slow, and quiet between.
    pub(super) fn gusted(&mut self, v: Effect, state: &Snapshot) {
        if winged(state, &v) {
            return self.wingbeat(v, state);
        }
        let force = if v.wane > 0. { 0.45 } else { 1. };
        let (far, time) = (RING.0 * v.size(), RING.1);
        let seed = v.born as usize % 4096 * 47 + v.owner * 331;
        let due = |r: f32| time * (1. - (1. - (r / far).min(1.)).max(0.).sqrt());
        // Its front is equally deep everywhere, however slow it has become.
        const PACE: f32 = 13.;
        let gone = smooth((time - v.age) / 0.22);
        let mut grown = self.known(state, v.born, v.owner);
        for i in 0..Lobe::N {
            let l = Lobe::of(&v, i);
            let (long, front) = (far * l.quick, v.radius() * l.quick);
            let bold = l.bold * force;
            self.combed(front / PACE, l.key, |u, y| {
                let r = 0.35 + (long - 0.35) * u;
                let p = v.a + circle(l.bent(r) + y * l.wide) * r;
                // It comes in tongues. An even front is a ring.
                let late = 0.8 * wander(3. * y, 0.7 * r, l.key as f32 % 89.).abs() + 0.5 * y * y;
                let side = smooth((1.1 - y.abs()) / 0.7);
                (
                    p,
                    (r + late) / PACE,
                    0.75 * bold * gone * side * smooth((long + 0.2 - r) / 0.9),
                )
            });
            let wisp = Wisp {
                from: v.a,
                age: front / FRONT,
                run: front,
                far: long + 1.5,
                strength: 0.7 * bold * gone * smooth((front - 0.3) / 0.9),
                seed: l.key,
                room: (0.55, 1.15),
            };
            if wisp.strength > 0.01 {
                self.wisp(wisp, &mut grown, state, |d, y| {
                    v.a + circle(l.bent(d) + y * l.wide) * d
                });
            }
            let deep = (0.9 + 0.4 * smooth(front / 3.)).min(0.40 * front);
            let way = circle(l.bent(front));
            self.lens(
                v.a + way * (front - 0.95 * deep),
                way,
                vec2(1.25 * front * l.wide, deep),
                0.85 * bold * gone * smooth((front - 0.7) / 1.3),
                l.key,
            );
        }
        self.keep_turf(v.born, v.owner, grown);
        for (id, a) in state.actors.iter().enumerate() {
            let to = a.at - v.a;
            let t = v.age - due(to.length());
            if id != v.owner && a.kind.living() && to.length() < far && t > 0. {
                self.tug(
                    state,
                    id,
                    to.normalize_or(Vec2::X) * (1.1 * force * whip(t, 0.12)),
                );
            }
        }
        for j in 0..6 {
            let k = seed + 900 + j * 43;
            let r = far * (0.2 + 0.5 * rand(k));
            let (way, t) = (circle(TAU * (j as f32 + rand(k + 1)) / 6.), v.age - due(r));
            if t > 0. && t < 1. {
                let throw = pos(way * (5. + 4. * rand(k + 2)), 0.8 + 1.4 * rand(k + 3));
                let (p, turn) = thrown(pos(v.a + way * r, 0.05), throw, 2.9, 3.2, t);
                self.dry_leaf(p, 0.105 * (1. - smooth((t - 0.7) / 0.3)), 13. * turn, k);
            }
        }
    }
    /// Wind that somebody lets run over themselves: a few short gusts that leave the feet on curved ways.
    /// `t` in seconds. The grass is in `own_draft`.
    pub(super) fn own_gusts(&mut self, state: &Snapshot, cue: &Cue, level: u8, t: f32) {
        let far = own_far(level);
        let n = 2 + usize::from(level);
        let seed = own_seed(state, cue);
        let born = state.tick.saturating_sub(cue.age);
        let front = far * (1. - (1. - (t / 0.45).min(1.)).powi(2));
        let gone = smooth((0.72 - t) / 0.30);
        const PACE: f32 = 9.;
        let mut grown = self.known(state, born, cue.owner);
        for i in 0..n {
            let k = seed + i * 71;
            let from = TAU * (i as f32 + 0.5 * rand(k)) / n as f32;
            let long = far * (0.78 + 0.22 * rand(k + 1));
            let wide = 0.34 + 0.16 * rand(k + 2);
            let bold = [1., 0.7, 0.9, 0.75, 0.85][i % 5];
            let run = front * long / far;
            let place = |d: f32, y: f32| {
                let d = d.max(0.02);
                cue.at + circle(from + 0.42 * d + y * wide) * (0.22 + d)
            };
            self.combed(run / PACE, k, |u, y| {
                let d = long * u;
                let late = 0.5 * wander(3. * y, 0.7 * d, k as f32 % 89.).abs() + 0.4 * y * y;
                let side = smooth((1.1 - y.abs()) / 0.7);
                let ends = smooth((long + 0.2 - d) / 0.7);
                (
                    place(d, y),
                    (d + late) / PACE,
                    0.75 * bold * gone * side * ends,
                )
            });
            let wisp = Wisp {
                from: cue.at,
                age: run / FRONT,
                run,
                far: long + 0.5,
                strength: 0.62 * bold * gone * smooth(run / 0.5),
                seed: k,
                room: (0.45, 0.7),
            };
            if wisp.strength > 0.01 {
                self.wisp(wisp, &mut grown, state, place);
            }
        }
        self.keep_turf(born, cue.owner, grown);
        for j in 0..1 + 2 * usize::from(level) {
            let k = seed + 900 + j * 43;
            let (way, t) = (circle(TAU * rand(k)), t - 0.05 - 0.12 * rand(k + 1));
            if t > 0. && t < 0.8 {
                let throw = (way + way.perp() * 0.8) * (2.5 + 2.5 * rand(k + 2));
                let throw = pos(throw, 0.8 + 1.2 * rand(k + 3));
                let from = pos(cue.at + way * 0.35, 0.05);
                let (p, turn) = thrown(from, throw, 2.9, 3.2, t);
                self.dry_leaf(p, 0.095 * (1. - smooth((t - 0.5) / 0.3)), 13. * turn, k);
            }
        }
    }
    /// Air that turns. The meadow and the picture go round with it. On bare ground shreds of mist run in
    /// spirals to the middle, each for itself, or it is a wheel.
    pub(super) fn turning(&mut self, l: &Lull, t: f32, gone: f32, state: &Snapshot) {
        let on = smooth(t / 0.4) * (1. - smooth(gone / 0.4));
        let seed = l.start as usize % 4096 * 43 + l.owner * 557;
        let mut grown = self.known(state, l.start, l.owner);
        const N: usize = 5;
        const LIFE: f32 = 0.95;
        for i in 0..N {
            let beat = t / LIFE + i as f32 / N as f32 + 0.12 * rand(seed + i);
            let (turn, q) = (beat.floor(), beat.fract());
            let k = seed + i * 67 + turn as usize * 389;
            let first = l.radius * (0.92 + 0.12 * rand(k + 1));
            let last = l.radius * (0.22 + 0.22 * rand(k + 2));
            let long = 3.0 + 1.0 * rand(k + 3);
            // It leaves where the one before it was not.
            let from = TAU * (0.4 * i as f32 + 0.618 * turn + 0.2 * rand(k + 4));
            let steep = (first - last) / long;
            // Mist that has come this far has a soft front.
            const OLD: f32 = 5.;
            let place = |d: f32, y: f32| {
                let r = (first - steep * (d - OLD)).max(0.15);
                let a = from + (first / r).ln() / steep;
                l.at + circle(a) * (r + 0.72 * y * (0.4 + 0.6 * r / l.radius)).max(0.05)
            };
            let run = OLD + long * (0.12 + 0.88 * q);
            let power = on * smooth(q / 0.25) * smooth((1. - q) / 0.35);
            self.combed(0.17, k, |u, y| {
                let d = run - 1.7 * (1. - u);
                (place(d, y), 0.15 * u, 0.7 * power * smooth(u / 0.35))
            });
            let wisp = Wisp {
                from: l.at + Vec2::splat(1e3),
                age: run / FRONT,
                run,
                far: 1e3,
                strength: 0.95 * power,
                seed: k,
                room: (0.30, 0.45),
            };
            if power > 0.01 {
                self.wisp(wisp, &mut grown, state, place);
            }
        }
        self.keep_turf(l.start, l.owner, grown);
        let r = 0.62 * l.radius;
        let (x, y) = (self.cam.right * r, self.cam.up * r);
        let mut lens = Plume::new(Show::Draw, 0, pos(l.at, 0.5), x, y, 0.);
        (lens.cover, lens.deep, lens.seed) = (0.55 * on, 0.7, rand(seed));
        // It turns the picture more than it draws it in.
        lens.worn = 1.6;
        self.gas(lens);
        for (id, a) in state.actors.iter().enumerate() {
            let to = l.at - a.at;
            let near = smooth((l.radius + 0.3 - to.length()) / 0.8);
            if a.kind.living() && near > 0. {
                let way = to.normalize_or(Vec2::X);
                // It comes in gusts, or the cloth stands like a balloon.
                let k = id as f32;
                let pull = 0.62 + 0.26 * (t * 5.1 + k).sin() + 0.16 * (t * 8.7 + 2.3 * k).sin();
                self.tug(
                    state,
                    id,
                    (way * 0.6 - way.perp()) * (0.62 * pull * near * on),
                );
            }
        }
        for j in 0..6 {
            let beat = t / 1.5 + (j as f32 + 0.5 * rand(seed + j)) / 6.;
            let q = beat.fract();
            let k = seed + 900 + j * 43 + beat as usize * 211;
            let r = l.radius * (0.98 - 0.72 * q);
            let a = TAU * rand(k + 1) + 2.2 * q + 3.4 * q * q;
            let high = 0.06 + (0.35 + 0.55 * rand(k + 2)) * q;
            let size = 0.105 * on * smooth(q / 0.12) * smooth((1. - q) / 0.15);
            self.dry_leaf(pos(l.at + circle(a) * r, high), size, 9. * t, k);
        }
    }
}
