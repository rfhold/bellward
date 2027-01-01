//! Beam plasma and freezing breath in the training grounds, drawn along the paths they were thrown.
use crate::{
    draw::*,
    sim::{BEAM_COOLING, BEAM_REACH, DT, Effect, End, Flow, Grain, Snapshot, Spell, flow, size},
    spells::beam::smooth,
    spells::crystal::{COLD, Crystal, Cut},
    spells::magic::FROST,
    spells::plasma::Jet,
};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// A line through the air, measured from its start.
pub(crate) struct Path {
    points: Vec<Vec3>,
    along: Vec<f32>,
}
impl Path {
    pub fn new(points: Vec<Vec3>) -> Self {
        let mut run = 0.;
        let mut along = vec![0.];
        for w in points.windows(2) {
            run += w[0].distance(w[1]);
            along.push(run);
        }
        Self { points, along }
    }
    pub fn length(&self) -> f32 {
        self.along[self.along.len() - 1]
    }
    pub fn at(&self, d: f32) -> Vec3 {
        let i = self
            .along
            .partition_point(|&a| a < d)
            .clamp(1, self.points.len() - 1);
        let (a, b) = (self.along[i - 1], self.along[i]);
        let t = ((d - a) / (b - a).max(0.0001)).clamp(0., 1.);
        self.points[i - 1].lerp(self.points[i], t)
    }
    /// Direction, smoothed over the joints.
    pub fn dir(&self, d: f32) -> Vec3 {
        let len = self.length();
        let h = (len * 0.03).max(0.02);
        (self.at((d + h).min(len)) - self.at((d - h).max(0.))).normalize_or(Vec3::X)
    }
}
/// The path of a flow through the air, from the hand to the height where it lands.
pub(crate) fn airway(frame: &Frame, f: &Flow, end: Vec3) -> Path {
    let last = f.points.len() - 1;
    let total = f.points[last].run.max(0.01);
    let from = if f.spell == Spell::Beam { 1.32 } else { 1.31 };
    let shift = if f.held && frame.posed(f.source) {
        frame.hands[f.source][f.hand] - pos(f.points[0].at, from)
    } else {
        Vec3::ZERO
    };
    let tip = end - pos(f.points[last].at, end.y);
    let first = f.points[0].run;
    Path::new(
        f.points
            .iter()
            .map(|p| {
                let u = p.run / total;
                let v = (p.run - first) / (total - first).max(0.01);
                pos(p.at, from + (end.y - from) * u) + shift * (1. - v) + tip * v
            })
            .collect(),
    )
}

impl Frame {
    /// Light along a path: one bar while it is straight, three once it bends.
    pub(crate) fn path_glow(&mut self, path: &Path, bend: f32, c: Vec3, r: f32) {
        let len = path.length();
        let curl = smooth((bend - 0.1) / 0.7);
        if curl < 1. {
            self.glow(flat(path.at(0.)), flat(path.at(len)), c * (1. - curl), r);
        }
        if curl > 0. {
            for i in 0..3 {
                let trim = (r * 0.42).min(len * 0.1);
                let a = len * i as f32 / 3. + if i > 0 { trim } else { 0. };
                let b = len * (i + 1) as f32 / 3. - if i < 2 { trim } else { 0. };
                self.glow(flat(path.at(a)), flat(path.at(b)), c * curl, r);
            }
        }
    }

    pub(crate) fn plasma(&mut self, state: &Snapshot) {
        for f in state
            .flows
            .iter()
            .filter(|f| f.spell == Spell::Beam && !f.turned)
        {
            if !self.show_cast(f.ray.a, f.ray.lift) {
                continue;
            }
            self.by = f.source;
            self.plasma_flow(state, f);
        }
        self.plasma_scraps(state);
        self.plasma_fade(state);
    }
    fn plasma_flow(&mut self, state: &Snapshot, f: &Flow) {
        let v = f.ray;
        let hit = v.power >= 1.;
        let character = v.direct.is_some_and(|i| state.actors[i].kind.living());
        let end = if character {
            crate::spells::impact::entry(v)
        } else {
            pos(v.b, if v.height > 0. { v.height } else { 1.29 })
        };
        let path = airway(self, f, end);
        let len = path.length();
        if len < 0.05 {
            return;
        }
        let since = if f.held { 0. } else { f.loose };
        let left = 1. - smooth((since - 3.) / 15.);
        if left <= 0. {
            return;
        }
        let first = smooth(self.ticks(v.beam_ticks) / 3.);
        self.beam_light(&path, f.bend(), v.size() * left);
        self.jet_body(&Jet {
            core: 1.,
            path: &path,
            size: v.size() * (0.55 + 0.45 * first),
            whole: left,
            loose: smooth(since / 14.),
            root: f.held,
            stopped: hit,
            seed: f.source * 37,
        });
        let dir = path.dir(len);
        if f.held {
            self.knot(
                path.at(0.),
                path.dir(0.),
                v.size().sqrt(),
                1.,
                f.source * 37 + 5,
            );
        }
        if f.open && f.points[f.points.len() - 1].run < BEAM_REACH - 0.01 && !v.quenched {
            self.front(end, dir, v.size(), f.source * 37 + 9);
        }
        if hit {
            let impact = self.ticks(v.contact_ticks) / 60.;
            self.beam_contact(state, v, end, dir, impact, 0.);
        }
    }
    /// The glow at the hand that dies down, and the sparks that a loose beam sheds.
    fn plasma_scraps(&mut self, state: &Snapshot) {
        for g in state.grains.iter().filter(|g| g.spell == Spell::Beam) {
            let Some(loose) = g.loose else { continue };
            if !self.show_cast(g.from, g.lift) {
                continue;
            }
            let since = self.ticks(state.tick - loose);
            let key = g.born as usize % 8192 * 13 + g.owner * 7;
            for j in 0..2 {
                let k = key + j * 5;
                let late = rand(k) * 10.;
                if since < late {
                    continue;
                }
                let run = g.reach((g.age - 0.6 * (since - late)).max(0.));
                let run = g.end.map_or(run, |(_, stop, _)| run.min(stop));
                let off = pos(circle(rand(k + 18) * TAU), rand(k + 36) - 0.5);
                let p = pos(g.from + g.dir * run, 1.3) + off * (0.12 * size(g.stack));
                let push = off * 3. + pos(g.dir, 0.) * 4.;
                let r = 0.016 + 0.022 * rand(k + 3).powi(2);
                self.droplet(p, push, (since - late) * DT, 0.36, r);
            }
        }
        let mut owners: Vec<_> = state.grains.iter().map(|g| g.owner).collect();
        owners.sort_unstable();
        owners.dedup();
        for owner in owners {
            if !self.posed(owner) {
                continue;
            }
            let held = state
                .flows
                .iter()
                .any(|f| f.source == owner && f.held && f.spell == Spell::Beam);
            let last = state
                .grains
                .iter()
                .filter(|g| g.owner == owner && g.spell == Spell::Beam)
                .max_by_key(|g| g.born);
            if let Some(g) = last.filter(|g| !held && self.show_cast(g.from, g.lift)) {
                let left = 1. - smooth(self.ticks(state.tick - g.born) / 9.);
                let hand = self.hands[owner][g.hand];
                self.knot(
                    hand,
                    pos(g.dir, 0.),
                    size(g.stack).sqrt(),
                    left,
                    owner * 37 + 5,
                );
            }
        }
    }

    /// Contacts that ended moments ago cool down where they were.
    fn plasma_fade(&mut self, state: &Snapshot) {
        let same = |a: &Effect, b: &Effect| {
            a.source == b.source && a.direct == b.direct && a.struck == b.struck
        };
        let mut seen: Vec<Effect> = vec![];
        for (tick, v) in state.beam_history.iter().rev() {
            if v.power < 1. || v.owner != v.source || seen.iter().any(|s| same(s, v)) {
                continue;
            }
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            self.by = v.source;
            seen.push(*v);
            if state
                .flows
                .iter()
                .any(|f| f.ray.power >= 1. && f.spell == Spell::Beam && same(&f.ray, v))
            {
                continue;
            }
            let release = self.ticks(state.tick - tick) * DT * BEAM_COOLING;
            let character = v.direct.is_some_and(|i| state.actors[i].kind.living());
            let end = if character {
                crate::spells::impact::entry(*v)
            } else {
                pos(v.b, if v.height > 0. { v.height } else { 1.29 })
            };
            let impact = self.ticks(v.contact_ticks) / 60.;
            self.beam_contact(state, *v, end, pos(v.heading(), 0.), impact, release);
        }
    }

    pub(crate) fn breath(&mut self, state: &Snapshot) {
        let mut floes = vec![];
        self.lee
            .retain(|l| state.frost.iter().any(|f| (f.born, f.at) == (l.0, l.1[0])));
        for f in state.flows.iter().filter(|f| f.spell == Spell::Ice) {
            let Some(n) = f.ray.ward_normal else { continue };
            for s in state.frost.iter().filter(|s| s.at.distance(f.ray.b) < 1.1) {
                if self.lee.iter().all(|l| (l.0, l.1[0]) != (s.born, s.at)) {
                    self.lee.push((s.born, [s.at, f.ray.b, n]));
                }
            }
        }
        for f in &state.frost {
            if !self.show_cast(f.at, f.lift) {
                continue;
            }
            let old = self.ticks(state.tick - f.last) / flow::FROST_TICKS as f32;
            let grow = smooth(self.ticks(state.tick - f.born + 1) / 16.);
            let a = f.amount * grow * (1. - smooth((old - 0.35) / 0.65));
            let r = (0.85 + 0.45 * f.amount) * (0.6 + 0.4 * grow) * size(f.stack).sqrt();
            let k = (f.born as usize % 4096) * 7;
            // A few broad patches and many small ones, each a little off its place.
            let r = r * (0.7 + 0.85 * rand(k + 2).powi(2));
            let off = circle(rand(k + 3) * TAU) * (0.3 * rand(k + 4));
            let lee = (self.lee.iter())
                .find(|l| (l.0, l.1[0]) == (f.born, f.at))
                .map(|l| (l.1[1], l.1[2]));
            // Before a shield all of it stays on the side it came from.
            let before = |p: Vec2, room: f32| {
                lee.map_or(p, |(edge, n)| p + n * (room - (p - edge).dot(n)).max(0.))
            };
            self.hoar_patch(before(f.at + off, 0.66 * r), 0.72 * r, grow, a.min(1.), k);
            if self.depth(f.at) > 0. {
                continue;
            }
            for n in 0..7 {
                let k = k + 101 + n * 43;
                let d = pos(circle(TAU * (rand(k) + n as f32 * 0.382)), 0.);
                let big = (0.5 + 0.8 * rand(k + 1).powi(2)) * smooth(a * 1.6) * size(f.stack);
                let axis = (d + UP * (0.08 + 0.22 * rand(k + 2))).normalize();
                let long = 0.34 * big;
                floes.push(Crystal {
                    at: pos(
                        before(
                            f.at + off + flat(d) * (0.52 * r * rand(k + 3).sqrt()),
                            0.26 * big,
                        ),
                        0.,
                    ) - axis * (0.5 * long)
                        + UP * (0.02 * big),
                    axis,
                    long,
                    wide: (0.13 + 0.06 * rand(k + 4)) * big,
                    roll: 0.,
                    cut: Cut::Lump,
                    thin: UP,
                    seed: k,
                    crack: 0.,
                    hoar: 6.50,
                    cover: 1.,
                });
            }
        }
        self.crystals(floes);
        for f in state.flows.iter().filter(|f| f.spell == Spell::Ice) {
            if !self.show_cast(f.ray.a, f.ray.lift) {
                continue;
            }
            let v = f.ray;
            self.by = f.source;
            let path = airway(self, f, crate::spells::magic::stream_end(v));
            let left = if f.held {
                1.
            } else {
                smooth(1. - f.loose / 26.)
            };
            self.path_glow(&path, f.bend(), FROST * 0.1 * left, 1.26 * v.size());
            if v.power >= 1. && !v.quenched {
                self.breath_contact_ice(&path, v, state.tick);
            }
            // Where it meets another stream.
            let met = (state.grains.iter())
                .filter(|g| (g.spell, g.owner, g.hand) == (Spell::Ice, v.owner, v.hand))
                .filter_map(|g| match g.end {
                    Some((tick, run, End::Clash)) => Some((tick, run, g)),
                    _ => None,
                })
                .max_by_key(|e| e.0);
            if let Some((tick, run, g)) = met {
                let left = 1. - smooth(self.ticks(state.tick - tick) / 12.);
                let q = (run / 8.85).min(1.);
                let at = pos(g.from + g.dir * run, 1.31 - 0.45 * q * q);
                self.ice_met(v, at, pos(g.dir, 0.), left);
            }
        }
        // How far each stream gets, and how high what it hits is: a swimmer lies low.
        let aims: Vec<_> = (state.flows.iter())
            .filter(|f| f.spell == Spell::Ice && f.ray.direct.is_some())
            .map(|f| {
                let path = airway(self, f, crate::spells::magic::stream_end(f.ray));
                let low = self.chest(f.ray.b, 1.12).min(path.at(path.length()).y);
                (f.ray.owner, f.ray.hand, path.length().max(0.3), low)
            })
            .collect();
        for (i, g) in state.grains.iter().enumerate() {
            if g.spell == Spell::Ice && self.show_cast(g.from, g.lift) {
                // The breath between two grains fills the turn between them.
                let older = state.grains[..i]
                    .iter()
                    .rev()
                    .find(|o| o.spell == g.spell && o.owner == g.owner && o.born + 1 == g.born);
                let turn = older.map_or(0., |o| g.dir.angle_to(o.dir)).clamp(-0.6, 0.6);
                let aim = aims.iter().find(|a| (a.0, a.1) == (g.owner, g.hand));
                self.puff(state, g, turn, aim.map(|a| (a.2, a.3)));
            }
        }
        self.let_go(state.tick);
    }
    /// Shards that break where the breath meets a stream. They are thrown back, fall, and melt as they lie.
    fn ice_met(&mut self, v: Effect, at: Vec3, dir: Vec3, left: f32) {
        const LIFE: f32 = 0.62;
        let side = dir.cross(UP).normalize_or(Vec3::X);
        let parts = 34 + 12 * usize::from(v.stack.max(1));
        let age = self.ticks(v.beam_ticks) * DT - 0.05;
        let mut ice = vec![];
        for j in 0..parts {
            let t = self.time / LIFE + j as f32 / parts as f32;
            let (u, k) = (
                t.fract(),
                v.owner * 83 + 2900 + j * 31 + (t as usize % 512) * 67,
            );
            if u * LIFE > age || left < 0.02 {
                continue;
            }
            let a = circle(TAU * rand(k));
            let way = side * (1.7 * a.x) - dir * (0.5 + 2.3 * rand(k + 1))
                + UP * (0.9 * a.y + 2.1 * rand(k + 2));
            let long = (0.15 + 0.30 * rand(k + 3).powi(2)) * v.size();
            let long = long * left * (1. - smooth((u - 0.55) / 0.45));
            // Seconds until it lies. From there on it only slides a little.
            let sec = LIFE * u;
            let land = (way.y + (way.y * way.y + 44. * at.y).sqrt()) / 22.;
            let fly = sec.min(land) + 0.25 * (sec - land).max(0.).min(0.2);
            let high = at.y + way.y * sec - 11. * sec * sec;
            let p = (at + way.with_y(0.) * (1.5 * fly)).with_y(high.max(0.05));
            let turn = 8. * (rand(k + 4) - 0.5) * sec.min(land);
            let axis = way.with_y(0.).normalize_or(dir) + UP * if sec < land { turn } else { 0.1 };
            ice.push(Crystal {
                at: p - axis.normalize_or(UP) * (0.5 * long),
                axis: axis.normalize_or(UP),
                long,
                wide: long * (0.26 + 0.16 * rand(k + 5)),
                roll: TAU * rand(k + 6) + turn,
                cut: if j % 3 == 0 { Cut::Spike } else { Cut::Lump },
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 6.10,
                cover: 1.,
            });
        }
        self.crystals(ice);
    }
    /// Ice that grows out of the target toward the caster for as long as the breath feeds it.
    fn breath_contact_ice(&mut self, path: &Path, v: Effect, tick: u32) {
        let len = path.length();
        let dir = path.dir(len);
        let side = dir.cross(UP).normalize_or(Vec3::X);
        // Power 1 has 1 in both. Larger ice, and it covers more of him.
        let (s, big) = (v.size().sqrt(), v.size());
        let more = usize::from(v.stack.max(1)) - 1;
        let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
        let p = path.at(len) + dir * if v.direct.is_some() { 0.24 } else { 0. };
        let age = self.ticks(v.contact_ticks) * DT;
        let seed = v.owner * 83 + v.hand * 7 + v.direct.unwrap_or(99) * 13;
        let mut ice = vec![];
        let most = [18, 24, 20][more.min(2)];
        let big = if more > 1 { 1.30 } else { big };
        for i in 0..most {
            let k = seed + i * 37;
            // It starts where the breath bites and spreads from there.
            let far = (i as f32 / most as f32).sqrt();
            let a = circle(i as f32 * 2.4 + rand(k));
            let grown = smooth((age - 0.04 - 0.75 * far * (0.6 + 0.6 * rand(k + 1))) / 0.16);
            if grown <= 0. {
                continue;
            }
            let off = side * (0.25 * far * a.x) + UP * (0.58 * far * a.y - 0.08);
            let axis = normal
                + side * (1.5 * far * a.x)
                + UP * (0.25 + 0.7 * far * a.y)
                + side.cross(normal) * (0.5 * (rand(k + 2) - 0.5));
            ice.push(Crystal {
                at: p + off * s
                    - normal
                        * if v.ward_normal.is_some() {
                            -0.05
                        } else {
                            0.04 + 0.16 * (far * a.x).abs()
                        },
                axis: axis.normalize_or(normal),
                long: (0.24 + 0.30 * rand(k + 3).powi(2) * (1.25 - far))
                    * (0.4 + 0.6 * grown)
                    * big,
                wide: (0.095 + 0.065 * rand(k + 4)) * grown * big,
                roll: TAU * rand(k + 5),
                cut: Cut::Spike,
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 6.30,
                cover: 1.,
            });
        }
        self.bite(seed, tick, v.b, v.lift, ice.clone());
        self.crystals(ice);
        // Every moment some shards burst there. Their splinters spray back and drop.
        let hit = p + normal * (0.20 * s);
        let mut spray = vec![];
        let parts = [26, 36, 34][more.min(2)];
        for j in 0..parts {
            let t = self.time / 0.30 + j as f32 / parts as f32;
            let (u, k) = (t.fract(), seed + 900 + j * 31 + (t as usize % 512) * 67);
            if u * 0.30 > age {
                continue;
            }
            let a = circle(TAU * rand(k));
            let way =
                normal * (0.5 + 1.1 * rand(k + 1)) + side * (1.3 * a.x) + UP * (0.55 * a.y + 0.15);
            let sec = 0.30 * u;
            let at = hit + way * ((2.4 + 3.4 * rand(k + 2)) * sec * s) - UP * (11. * sec * sec);
            let long = (0.11 + 0.25 * rand(k + 3).powi(2)) * big * (1. - 0.6 * u * u);
            let axis = (way + UP * (2. * u * (rand(k + 4) - 0.7))).normalize_or(UP);
            spray.push(Crystal {
                at: at.with_y(at.y.max(0.04)) - axis * (0.5 * long),
                axis,
                long,
                wide: long * (0.18 + 0.14 * rand(k + 5)),
                roll: TAU * rand(k + 6) + 9. * u,
                cut: if j % 3 == 0 { Cut::Lump } else { Cut::Spike },
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 6.10,
                cover: 1.,
            });
        }
        self.crystals(spray);
        // Torn ice dust with them.
        for j in 0..9 {
            let t = self.time / 0.24 + j as f32 / 9.;
            let (u, k) = (t.fract(), seed + j * 7 + (t as usize % 512) * 41);
            if u * 0.24 > age {
                continue;
            }
            let a = circle(TAU * rand(k));
            let way = normal * (0.35 + 0.5 * rand(k + 1)) + side * (0.65 * a.x) + UP * (0.55 * a.y);
            let at = hit + (way * (1. - (1. - u).powi(2)) - UP * (0.25 * u * u)) * (1.0 * s);
            let half = (0.12 + 0.24 * u) * (0.6 + 0.8 * rand(k + 2)) * big;
            let x = if j % 2 == 0 {
                way.normalize_or(UP) * (1.7 * half)
            } else {
                self.cam.right * half
            };
            let mut m = self.chill(at, x, half, 0.35 + 0.6 * u, k);
            m.cover = 0.62 * smooth(u * 8.) * (1. - smooth((u - 0.2) / 0.8));
            m.worn = 0.42 + 0.5 * u;
            m.tint = COLD.lerp(Vec3::splat(0.9), 0.35) * (2.6 - 1.3 * u);
            self.gas(m);
        }
    }
    /// One portion of the breath: a fast streak, dense at the hand and torn at its end, and splinters in it.
    fn puff(&mut self, state: &Snapshot, g: &Grain, turn: f32, aim: Option<(f32, f32)>) {
        let dip = |run: f32| dip(aim, run);
        let key = g.born as usize % 8192 * 41 + g.owner * 17;
        let grow = size(g.stack);
        let (rest, stop) = match g.end {
            Some((tick, run, _)) => (self.ticks(state.tick - tick) * DT, Some(run)),
            None => (0., None),
        };
        let blocked = matches!(g.end, Some((_, _, End::Struck | End::Clash)));
        // How far it is to a shield.
        let edge = (state.flows.iter())
            .find(|f| (f.spell, f.ray.owner, f.ray.hand) == (Spell::Ice, g.owner, g.hand))
            .filter(|f| f.ray.ward_normal.is_some())
            .map(|f| f.ray.a.distance(f.ray.b));
        // The youngest reaches back to the hand.
        if g.end.is_none() && g.loose.is_none() && g.age < 2. {
            for j in 0..2 {
                let k = key + 300 + j * 7;
                let long = (0.13 + 0.11 * rand(k)) * grow.sqrt();
                let way = pos(g.dir, 0.10 * (rand(k + 1) - 0.5));
                let at = pos(g.from, 1.31 + 0.04 * (rand(k + 2) - 0.5))
                    + way * (long * (0.9 + 0.5 * j as f32));
                let mut p = self.blast_of_cold(
                    at,
                    way * long,
                    (0.11 + 0.06 * rand(k + 3)) * grow.sqrt(),
                    0.10,
                    k,
                );
                p.cover = 0.45;
                p.worn = 0.50;
                p.tint = COLD * 1.7;
                self.gas(p);
            }
        }
        for j in 0..4 + usize::from(g.stack) {
            let k = key + j * 13;
            let part = (j as f32 + rand(k)) / (4 + g.stack) as f32;
            let dir = circle(turn * part).rotate(g.dir);
            let u = rest / if blocked { 0.16 } else { 0.34 };
            if u >= 1. {
                continue;
            }
            // Some of it tires early, so the end is torn.
            let run = g.reach((g.age + part).max(0.)) * (1. - 0.38 * rand(k + 1).powi(2));
            let run = stop.map_or(run, |s| run.min(s));
            let q = (run / 8.85).min(1.);
            let half = (0.10 + 0.062 * run) * (0.50 + 1.0 * rand(k + 2).powi(2)) * grow;
            let off = dir.perp() * ((rand(k + 3) - 0.5) * (0.10 + 0.26 * run) * grow);
            let h = 1.31 - 0.45 * q * q - dip(run) - 0.35 * u
                + (rand(k + 4) - 0.5) * (0.08 + 0.20 * run) * grow;
            let soft = smooth((run - 0.4) / 2.6);
            // Short and torn. Each goes its own way a little.
            // Those at the side fly outward.
            let skew = dir.perp() * (0.45 * (rand(k + 5) - 0.5) + 0.5 * (rand(k + 3) - 0.5));
            let half = (0.72 * half).max(0.10 * (1. - soft));
            let long = (half * (2.4 + 2.4 * rand(k + 7))).max(0.24 * (1. - soft));
            let x = pos(
                dir + skew * soft,
                (0.5 * (rand(k + 6) - 0.5)) * soft - 0.10 * q,
            ) * long;
            let mut p = self.blast_of_cold(
                pos(g.from + dir * run + off, h),
                x,
                half,
                0.16 + 0.50 * q + 0.2 * u,
                k,
            );
            let near = stop.map_or(0., |s| smooth((run - s + 1.0) / 0.8));
            p.cover = (0.55 - 0.05 * soft - 0.14 * q) * (1. - smooth(u)) * (1. - 0.92 * near);
            p.worn = 0.36 + 0.14 * soft + 0.28 * q + 0.30 * u;
            p.tint = COLD * (1.75 - 0.45 * smooth(run / 4.5));
            self.gas(p);
        }
        let whole = aim.map_or(8.85, |a| a.0);
        for j in 0..4 {
            let k = key + 1700 + j * 37;
            let u = rest / 0.30;
            if u >= 1. {
                break;
            }
            let free = g.reach(g.age + rand(k)) * (1. - 0.24 * rand(k + 1).powi(2));
            let run = stop.map_or(free, |s| free.min(s - 0.15));
            let run = edge.map_or(run, |e| run.min(e - 0.45));
            let last = smooth((run / whole - 0.45) / 0.35) * smooth((whole - 2.5) / 2.);
            if run < 0.5 || j > 1 && last < 0.25 + 0.5 * rand(k + 6) {
                continue;
            }
            let (mut s, mut v) = (rand(k + 2) - 0.5, rand(k + 3) - 0.5);
            if j > 1 {
                // The further ones tear off at the rim and leave the shards free.
                let out =
                    glam::vec2(s, v).normalize_or(glam::Vec2::Y) * (0.44 + 0.22 * rand(k + 7));
                (s, v) = (out.x, out.y);
            }
            let q = (run / 8.85).min(1.);
            let h = 1.31 - 0.45 * q * q - dip(run) + v * (0.10 + 0.22 * run) * grow - 0.5 * u * u;
            let at = pos(
                g.from + g.dir * run + g.dir.perp() * (s * (0.10 + 0.28 * run) * grow),
                h,
            );
            let half = (0.09 + 0.085 * run.min(5.)) * (0.6 + 0.8 * rand(k + 4)) * grow;
            let x =
                pos(g.dir + g.dir.perp() * (0.8 * s), 0.5 * v) * (half * (1.3 + 0.8 * rand(k + 5)));
            // Behind the shards of a strong one there is more of it.
            let at = if g.stack > 2 {
                at - self.cam.eye * 0.35
            } else {
                at
            };
            let mut p = self.chill(at, x, half, 0.25 + 0.45 * q + 0.3 * u, k);
            p.cover = (if g.stack > 2 { 0.66 } else { 0.50 } + if j > 1 { 0.14 } else { 0. })
                * (1. - smooth(u))
                * (1. - 0.35 * q);
            p.worn = 0.36 + 0.30 * q + 0.35 * u;
            p.tint = COLD * 1.55;
            self.gas(p);
        }
        // What the splinters run into: where the breath of this hand was stopped last.
        let near = state
            .grains
            .iter()
            .filter(|o| (o.spell, o.owner, o.hand) == (g.spell, g.owner, g.hand));
        let front = (near.clone())
            .map(|o| o.end.map_or_else(|| o.reach(o.age), |e| e.1))
            .fold(0.3, f32::max);
        let wall = near.filter_map(|o| o.end.filter(|e| matches!(e.2, End::Struck | End::Clash)));
        let wall = wall
            .max_by_key(|e| e.0)
            .filter(|e| state.tick - e.0 < 12)
            .map(|e| e.1);
        self.needles(g, key, grow, turn, (aim, edge));
        self.flakes(g, key, grow, (wall, front), aim);
    }
    /// The body of the breath: many thin slivers, close together at the hand, apart at the end.
    #[allow(clippy::type_complexity)]
    fn needles(
        &mut self,
        g: &Grain,
        key: usize,
        grow: f32,
        turn: f32,
        (aim, edge): (Option<(f32, f32)>, Option<f32>),
    ) {
        let behind = |run: f32| edge.is_some_and(|e| run > e - 0.12);
        if g.end.is_some() {
            return;
        }
        // Small splinters and ice dust fly in it from the hand on and break up its outline.
        for j in 0..7 {
            let k = key + 800 + j * 29;
            let part = rand(k);
            let run = 0.10 + g.reach(g.age + part) * (0.85 + 0.15 * rand(k + 1));
            if run > 3.4 || rand(k + 2) < 0.28 * run || behind(run + 0.12) {
                continue;
            }
            let (s, v) = (2. * rand(k + 3) - 1., 2. * rand(k + 4) - 1.);
            let dir = circle(turn * part).rotate(g.dir);
            let p = pos(
                g.from + dir * run + dir.perp() * (s * (0.055 + 0.085 * run) * grow),
                1.31 - dip(aim, run) + v * (0.05 + 0.075 * run) * grow,
            );
            if j > 3 {
                let half = 0.024 + 0.036 * rand(k + 5);
                let mut m = self.blast_of_cold(p, pos(dir, 0.3 * v) * (1.5 * half), half, 0.3, k);
                m.cover = 0.60;
                m.worn = 0.50;
                m.tint = COLD * 2.;
                self.gas(m);
                continue;
            }
            let axis = pos(dir + dir.perp() * (0.9 * s), 0.7 * v).normalize_or(UP);
            let long = (0.09 + 0.17 * rand(k + 5).powi(2)) * grow;
            self.crystal(Crystal {
                at: p - axis * (0.5 * long),
                axis,
                long,
                wide: long * (0.16 + 0.14 * rand(k + 6)),
                roll: TAU * rand(k + 7) + 0.3 * g.age,
                cut: if j % 2 == 0 { Cut::Lump } else { Cut::Spike },
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 6.15,
                cover: 1.,
            });
        }
        // The youngest starts in the hand.
        if g.age < 2. && g.loose.is_none() {
            for j in 0..9 {
                let k = key + 1400 + j * 31;
                let run = 0.04 + 0.80 * (j as f32 + rand(k)) / 9.;
                let (s, v) = (rand(k + 3) - 0.5, rand(k + 4) - 0.5);
                let p = pos(
                    g.from + g.dir * run + g.dir.perp() * (s * (0.07 + 0.16 * run) * grow),
                    1.31 + v * (0.07 + 0.14 * run) * grow,
                );
                let axis = pos(g.dir + g.dir.perp() * (0.5 * s), 0.5 * v).normalize_or(UP);
                let long = (0.10 + 0.16 * rand(k + 5)) * (0.7 + 0.5 * run) * grow;
                self.crystal(Crystal {
                    at: p - axis * (0.5 * long),
                    axis,
                    long,
                    wide: long * (0.16 + 0.11 * rand(k + 6)),
                    roll: TAU * rand(k + 7),
                    cut: if j % 3 == 0 { Cut::Sliver } else { Cut::Spike },
                    thin: Vec3::ZERO,
                    seed: k,
                    crack: 0.,
                    hoar: if j % 3 == 0 { 0. } else { 6.10 },
                    cover: 1.,
                });
            }
        }
        let n = [10, 14, 13][usize::from(g.stack.clamp(1, 3)) - 1];
        let loose = if g.stack > 2 { 0.78 } else { 1. };
        for j in 0..n {
            let k = key + 500 + j * 23;
            let part = (j as f32 + rand(k)) / n as f32;
            let dir = circle(turn * part).rotate(g.dir);
            let run = g.reach(g.age + part) * (1. - 0.20 * rand(k + 1).powi(2));
            let far = (run / 8.85).min(1.);
            if run < 0.15 || rand(k + 2) < 0.30 * far {
                continue;
            }
            let (s, v) = (rand(k + 3) - 0.5, rand(k + 4) - 0.5);
            let off = dir.perp() * (s * (0.11 + 0.27 * run) * grow);
            let h = 1.31 - 0.45 * far * far - dip(aim, run) + v * (0.09 + 0.22 * run) * grow;
            let axis = pos(dir + dir.perp() * (0.35 * s), 0.25 * v - 0.10 * far).normalize_or(UP);
            // Small at the hand, large where they have room.
            let room = 0.55 + 0.45 * smooth(run / 1.2);
            let long = (0.21 + 0.46 * rand(k + 5).powi(2)) * grow * loose * room;
            if behind(run + 0.5 * long) {
                continue;
            }
            self.crystal(Crystal {
                at: pos(g.from + dir * run + off, h) - axis * (0.5 * long),
                axis,
                long,
                wide: long * (0.13 + 0.09 * rand(k + 6)),
                roll: TAU * rand(k + 7) + 0.2 * g.age,
                // Every third one is deep dark ice, the others are pale.
                cut: if j % 3 == 2 { Cut::Sliver } else { Cut::Spike },
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: if j % 3 == 2 { 0. } else { 6.10 },
                cover: 1.,
            });
        }
    }
    /// Splinters of ice. They fly with the breath, drop and lie on the ground for a moment.
    fn flakes(
        &mut self,
        g: &Grain,
        key: usize,
        grow: f32,
        (wall, front): (Option<f32>, f32),
        aim: Option<(f32, f32)>,
    ) {
        for j in 0..2 + usize::from(g.stack.max(1)) {
            let k = key + 100 + j * 19;
            let life = 46. + 26. * rand(k);
            if rand(k + 11) > 0.72 || g.age >= life {
                continue;
            }
            // It is much faster than the torn air round it.
            let quick = 1.7 + 0.8 * rand(k + 2);
            let lead = (g.age * quick + rand(k + 1) * 3.).min(flow::BREATH_FLIGHT * 1.15);
            let free = g.reach(lead) * (0.90 + 0.16 * rand(k + 15));
            let run = free.min(front);
            let stop = wall.filter(|s| free > *s - 0.1);
            // Ticks since it was stopped.
            let pace = (g.reach(lead) - g.reach(lead - quick)).max(0.12);
            let stop_age = stop.map_or(0., |s| ((free - s + 0.1) / pace).min(g.age));
            let over = stop.map_or(0., |s| (run - s).clamp(0., 0.7));
            let run = stop.map_or(run, |s| run.min(s - 0.30)).min(8.85)
                - (0.1 + 1.2 * rand(k + 10)) * over;
            let s = (rand(k + 3) - 0.5) * 1.7;
            let t = g.age * DT;
            let h = 1.3 + 0.2 * (rand(k + 4) - 0.5) + 0.4 * rand(k + 5) * t
                - (1.5 + 1.7 * rand(k + 6)) * t * t;
            // What was stopped drops at once.
            let h = h - dip(aim, run) - 24. * (stop_age * DT).powi(2);
            let wide = (0.06 + 0.065 * run) * grow;
            let p = pos(
                g.from + g.dir * run + g.dir.perp() * (s * (wide + 1.9 * over * rand(k + 12))),
                h.max(0.025),
            );
            let down = h <= 0.025;
            let tilt = if down { 0. } else { 0.5 * s - 1.1 * t };
            let axis = pos(g.dir.rotate(circle(s * (0.25 + 3. * over))), tilt).normalize_or(UP);
            // One is large for many small ones.
            let long = (0.16 + 0.42 * rand(k + 9).powi(2)) * grow;
            if stop_age > 1. {
                continue;
            }
            let long = if stop.is_some() && rand(k + 13) < 0.7 {
                0.45 * long
            } else {
                long
            };
            let left = smooth((1. - g.age / life) * 4.) * smooth(run * 2.);
            self.crystal(Crystal {
                at: p - axis * (0.5 * long),
                axis,
                long: long * (0.5 + 0.5 * left),
                wide: long * (0.15 + 0.11 * rand(k + 8)) * left,
                roll: TAU * rand(k + 7) + if down { 0. } else { 9. * t },
                cut: Cut::Spike,
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 6.10,
                cover: 1.,
            });
        }
    }
}

/// How much lower than its free flight the jet runs, so that it meets what it hits: how far that is, and how high.
fn dip(aim: Option<(f32, f32)>, run: f32) -> f32 {
    aim.map_or(0., |(far, low)| {
        let q = (far / 8.85).min(1.);
        (1.31 - 0.45 * q * q - low).max(0.) * (run / far).min(1.).powf(1.4)
    })
}
