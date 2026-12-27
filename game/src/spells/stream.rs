//! Beam plasma and freezing breath in the training grounds, drawn along the paths they were thrown.
use crate::{
    draw::*,
    sim::{BEAM_COOLING, BEAM_REACH, DT, Effect, End, Flow, Grain, Snapshot, Spell, flow, size},
    spells::beam::{PINK, smooth},
    spells::magic::FROST,
};
use glam::{Vec3, vec3, vec4};
use std::f32::consts::TAU;

/// Ticks loose plasma takes to neck into blobs, and ticks between two blobs.
const NECKING: f32 = 9.;
const BLOBS: f32 = 2.7;
/// Seconds that mist hangs once it has slowed down.
const MIST_HANGS: f32 = 0.72;
/// How much further out the lumps left over lie.
const SIDES: f32 = 0.35;
/// Share of the lumps of breath that drop out toward its far end, by level. Most of the
/// drawing time is there.
const FAR_LUMPS: [f32; 3] = [0.5, 0.82, 0.91];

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
    fn nearest(&self, p: Vec3) -> (Vec3, f32) {
        let mut best = (self.points[0], 0., f32::MAX);
        for i in 1..self.points.len() {
            let (a, b) = (self.points[i - 1], self.points[i]);
            let v = b - a;
            let t = ((p - a).dot(v) / v.length_squared().max(0.000001)).clamp(0., 1.);
            let q = a + v * t;
            let d = q.distance_squared(p);
            if d < best.2 {
                best = (q, self.along[i - 1] + v.length() * t, d);
            }
        }
        (best.0, best.1)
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
    /// `swell` around a bent path.
    pub(crate) fn swell_path(
        &mut self,
        (fx, lights): (usize, usize),
        path: &Path,
        s: f32,
        fan: bool,
    ) {
        if s == 1. {
            return;
        }
        for v in &mut self.fx[fx..] {
            let p = Vec3::from_array(v.position);
            let (q, d) = path.nearest(p);
            let s = if fan {
                1. + (s - 1.) * (0.2 + 0.8 * smooth(d / 1.7))
            } else {
                s
            };
            let mut out = q + (p - q) * s;
            out.y = out.y.max(p.y.min(0.012));
            v.position = out.to_array();
        }
        self.widen_lights(lights, s);
    }
    /// Light along a path: one bar while it is straight, three once it bends.
    fn path_glow(&mut self, path: &Path, bend: f32, c: Vec3, r: f32) {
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
            self.plasma_flow(state, f);
        }
        self.plasma_scraps(state);
        self.plasma_fade(state);
    }
    fn plasma_flow(&mut self, state: &Snapshot, f: &Flow) {
        let v = f.ray;
        let age = self.ticks(v.beam_ticks) / 60.;
        let t = age + 0.048 * (1. - (-age * 18.).exp()) + 0.019 * (age * 8.7).sin();
        let hit = v.power >= 1.;
        let character = v.direct.is_some_and(|i| state.actors[i].kind.living());
        let end = if character {
            crate::spells::impact::entry(v)
        } else {
            pos(v.b, if v.height > 0. { v.height } else { 1.29 })
        };
        let mark = self.mark();
        let path = airway(self, f, end);
        let len = path.length();
        if len < 0.05 {
            return;
        }
        let impact = self.ticks(v.contact_ticks) / 60.;
        let surge = if hit {
            (-impact * 11.).exp()
        } else {
            (-age * 11.).exp()
        };
        let width = if v.ward_normal.is_some() { 0.63 } else { 1. };
        let scale = width * (1. + 0.12 * surge + 0.033 * (17. * t).sin() + 0.018 * (29. * t).sin());
        let throb = (0.5 + 0.5 * (t * 11.2 - 4.2).cos()).powi(5);
        let left = if f.held {
            1.
        } else {
            smooth(1. - f.loose / 24.)
        };
        let bend = f.bend();
        self.path_glow(&path, bend, PINK * scale * 0.81 * left, 1.42);
        if hit {
            self.glow(v.b, v.b, PINK * scale * (0.78 + 0.26 * throb), 1.24);
        }
        if f.held {
            self.glow(v.a, v.a, PINK * scale * 0.33, 0.84);
        }
        // Past 10 the red channel tells the shader how thick the plasma body is.
        let tint = if v.stack > 1 {
            vec4(9. + v.size(), 0., 0., 1.)
        } else {
            PINK.extend(1.)
        };
        let (first, last) = (f.points[0], f.points[f.points.len() - 1]);
        // Loose matter keeps the pattern it had, so nothing slides along it.
        let x0 = if f.held {
            0.
        } else {
            (first.run / last.run.max(0.1)).min(1.)
        };
        let neck = if f.held {
            0.
        } else {
            smooth(f.loose / NECKING)
        };
        let n = if f.held {
            (20. + 12. * bend).min(56.) as usize
        } else {
            96
        };
        let mut prev = None;
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let d = u * len;
            let p = path.at(d);
            let mut w = scale * 0.65;
            let mut tint = tint;
            if !f.held {
                let born = first.born + (last.born - first.born) * u;
                // Thin places fade as well as narrow, so the loose ends stay soft.
                let mut full = 1. - neck * (1. - bead(born, neck));
                // The end that left the hand is round.
                full *= smooth(d / (0.5 + 0.6 * neck));
                if !hit {
                    full *= 1. - neck * (1. - smooth((len - d) / 0.7));
                }
                w *= 0.35 + 0.65 * full;
                tint.w *= smooth(full * 1.6);
            }
            let side = self.cam.eye.cross(path.dir(d)).normalize_or_zero() * w;
            let x = x0 + (1. - x0) * u;
            let l = Vertex::new(p - side, tint, 24., x, -1., t);
            let r = Vertex::new(p + side, tint, 24., x, 1., t);
            if let Some((a, b)) = prev {
                self.fx.extend([a, b, l, b, r, l]);
            }
            prev = Some((l, r));
        }
        if neck > 0. {
            // The matter from the thin places gathers in round blobs.
            let fat = |i: usize| {
                let u = i as f32 / 96.;
                bead(first.born + (last.born - first.born) * u, neck)
            };
            for i in 1..96 {
                if fat(i) > fat(i - 1) && fat(i) >= fat(i + 1) {
                    let d = len * i as f32 / 96.;
                    let round = smooth(neck * 1.6 - 0.4) * smooth(d / 0.4);
                    self.blob(path.at(d), path.dir(d), 0.46 * round, round);
                }
            }
        }
        let start = path.at(0.);
        if f.held {
            self.beam_star(start + self.cam.eye * 0.13, 0.59 * scale, 1.);
            if f.open && last.run < BEAM_REACH - 0.01 && !v.quenched {
                self.beam_star(end, 0.38, 1.);
            }
        }
        let dir = path.dir(len);
        let side = self.cam.eye.cross(dir).normalize_or_zero();
        if hit {
            self.beam_contact(state, v, end, dir, side, scale, surge, throb, impact, 0.);
        }
        self.swell_path(mark, &path, v.size(), false);
    }
    /// The glow at the hand that dies down, and what loose plasma sheds.
    fn plasma_scraps(&mut self, state: &Snapshot) {
        for g in state.grains.iter().filter(|g| g.spell == Spell::Beam) {
            let Some(loose) = g.loose else { continue };
            if !self.show_cast(g.from, g.lift) {
                continue;
            }
            let since = self.ticks(state.tick - loose);
            let key = g.born as usize % 8192 * 13 + g.owner * 7;
            let at = |age: f32| {
                let run = g.reach(age);
                let run = g.end.map_or(run, |(_, stop, _)| run.min(stop));
                pos(g.from + g.dir * run, 1.3)
            };
            for j in 0..3 {
                let k = key + j * 5;
                let late = rand(k) * 9.;
                if since >= late {
                    let p = at((g.age - 0.6 * (since - late)).max(0.));
                    let off = pos(circle(rand(k + 18) * TAU), rand(k + 36) - 0.5)
                        * (0.28 * size(g.stack));
                    self.ember(p + off, PINK, k + 600, (since - late) * DT, 0.31);
                }
            }
            // A blob that has flown its reach hangs, shrinks and drops.
            if let Some((tick, run, End::Spent)) = g.end
                && tick >= loose
            {
                let u = self.ticks(state.tick - tick) / flow::PLASMA_LINGER as f32;
                let fat = bead(g.born as f32, 1.);
                if u < 1. && fat > 0.72 {
                    let drift = g.dir * (0.9 * u * (1.6 - u));
                    let p = pos(g.from + g.dir * run + drift, 1.29 - 0.35 * u * u);
                    self.blob(
                        p,
                        pos(g.dir, 0.),
                        0.46 * (1. - u * u) * size(g.stack),
                        1. - smooth((u - 0.5) * 2.),
                    );
                }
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
                let grow = size(g.stack);
                self.beam_star(
                    self.hands[owner][g.hand] + self.cam.eye * 0.13,
                    0.55 * grow * left,
                    left,
                );
            }
        }
    }
    /// A small round body of plasma.
    fn blob(&mut self, p: Vec3, dir: Vec3, r: f32, alpha: f32) {
        self.halo(p, r * 1.9, (PINK * 1.5).extend(0.34 * alpha));
        let n = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        self.strip(
            8,
            PINK.extend(alpha),
            24.,
            rand((p.x * 50.) as usize),
            |u| {
                let q = 2. * u - 1.;
                (
                    p + dir * (q * r),
                    n * (r * 0.95 * (1. - q * q).max(0.).sqrt()),
                )
            },
        );
        self.halo(p, r * 0.6, vec4(3.4, 1.7, 2.3, 0.8 * alpha));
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
            let dir = pos(v.heading(), 0.);
            let side = self.cam.eye.cross(dir).normalize_or_zero();
            let mark = self.mark();
            let light = (1. - smooth(release * 7.)) * 0.82 + (1. - smooth(release * 2.05)) * 0.18;
            self.glow(v.b, v.b, PINK * light * 0.78, 1.24);
            self.beam_contact(
                state,
                *v,
                end,
                dir,
                side,
                1.,
                0.,
                0.,
                self.ticks(v.contact_ticks) / 60.,
                release,
            );
            self.swell(mark, end, end, v.size());
        }
    }

    pub(crate) fn breath(&mut self, state: &Snapshot) {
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
            let turn = pos(circle(rand(k) * TAU), 0.);
            let off = circle(rand(k + 3) * TAU) * (0.3 * rand(k + 4));
            let p = pos(f.at + off, 0.02);
            self.card(
                p,
                turn * r * 1.25,
                turn.cross(UP) * r,
                vec4(1., 1., 1., a),
                105.,
                rand(k + 1) * 9.,
            );
        }
        for f in state.flows.iter().filter(|f| f.spell == Spell::Ice) {
            if !self.show_cast(f.ray.a, f.ray.lift) {
                continue;
            }
            let v = f.ray;
            let path = airway(self, f, crate::spells::magic::stream_end(v));
            let left = if f.held {
                1.
            } else {
                smooth(1. - f.loose / 26.)
            };
            self.path_glow(&path, f.bend(), FROST * 0.1 * left, 1.26 * v.size());
            if f.held {
                self.breath_root(&path, f);
            }
            if v.power >= 1. && !v.quenched {
                self.breath_contact_ice(&path, v);
            }
        }
        for (i, g) in state.grains.iter().enumerate() {
            if g.spell == Spell::Ice && self.show_cast(g.from, g.lift) {
                self.rime_trail(state, g);
                // The breath between two grains fills the turn between them.
                let older = state.grains[..i]
                    .iter()
                    .rev()
                    .find(|o| o.spell == g.spell && o.owner == g.owner && o.born + 1 == g.born);
                let turn = older.map_or(0., |o| g.dir.angle_to(o.dir)).clamp(-0.6, 0.6);
                self.puff(state, g, turn);
            }
        }
    }
    /// The bright narrow start at the hand.
    fn breath_root(&mut self, path: &Path, f: &Flow) {
        let mark = self.mark();
        let start = path.at(0.);
        let run = path.length();
        self.halo(start, 0.24, FROST.extend(0.6));
        self.halo(start + path.dir(0.) * 0.08, 0.11, vec4(1.1, 1.4, 1.5, 0.7));
        let reach = run.min(1.9);
        let (eye, right) = (self.cam.eye, self.cam.right);
        self.strip(
            12,
            vec4(0.34, 0.48, 0.60, 0.42),
            40.,
            f.source as f32,
            |u| {
                let d = reach * u;
                let side = eye.cross(path.dir(d)).normalize_or(right);
                (
                    path.at(d),
                    side * ((0.11 + 0.13 * d) * smooth((1. - u) * 2.)),
                )
            },
        );
        self.swell_path(mark, path, f.ray.size(), true);
    }
    fn breath_contact_ice(&mut self, path: &Path, v: Effect) {
        let len = path.length();
        let dir = path.dir(len);
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let grow = v.size().sqrt();
        let p = path.at(len) + dir * if v.direct.is_some() { 0.13 } else { 0. };
        let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
        // Soft puffs roll off the contact and sink.
        for j in 0..5 {
            let t = self.time * 1.9 + rand(j + 31);
            let phase = t.fract();
            let k = j * 7 + (t as usize % 512) * 41;
            let kick = normal * (0.1 + 0.35 * rand(k)) + side * (1.1 * (rand(k + 1) - 0.5));
            let at = p + (kick * smooth(phase * 1.4) - UP * (0.35 * phase * phase)) * grow;
            let r = (0.2 + 0.2 * rand(k + 2) + 0.18 * phase) * grow;
            let a = smooth(phase * 5.) * (1. - smooth(phase));
            self.mist(at, side * (r * 1.3), r, 1., 0.55 * a, rand(k + 3) * 47.);
        }
        for j in 0..3 {
            let t = self.time * 2.6 + rand(j + 47);
            let phase = t.fract();
            let k = j * 11 + (t as usize % 512) * 29 + 5;
            let kick = (normal * (0.2 + 0.5 * rand(k)) + side * (rand(k + 1) - 0.5)) * grow;
            let out = kick * (phase * 0.9) + UP * (phase * (0.5 - 1.1 * phase));
            self.ice_bit(
                p + out,
                kick,
                0.035 + 0.04 * rand(k + 2),
                smooth((1. - phase) * 3.),
                k,
            );
        }
    }
    /// One lit body of mist. Its lit side faces up the screen.
    fn mist(&mut self, p: Vec3, x: Vec3, r: f32, tone: f32, alpha: f32, phase: f32) {
        if alpha < 0.022 {
            return;
        }
        let mut y = self.cam.eye.cross(x).normalize_or(self.cam.up) * r;
        if y.dot(self.cam.up + self.cam.right * 0.5) < 0. {
            y = -y;
        }
        // The paint is round, so the corners of a card would only cost time.
        let c = vec4(0., 0., 0., alpha);
        let phase = phase.floor() + 0.99 * tone;
        let corner = |i: usize| {
            let d = circle((i as f32 + 0.5) * TAU / 8.);
            Vertex::new(p + x * d.x + y * d.y, c, 106., 0.5 + 0.5 * d.x, d.y, phase)
        };
        for i in 1..7 {
            self.fx.extend([corner(0), corner(i), corner(i + 1)]);
        }
    }
    /// A small uneven piece of ice with a lit and a shaded side.
    fn ice_bit(&mut self, p: Vec3, way: Vec3, r: f32, alpha: f32, key: usize) {
        let x = way.normalize_or(self.cam.right) * r;
        let y = self.cam.eye.cross(x);
        // A broken lump: uneven corners round a ridge that sits off the middle.
        let n = 5 + key % 2;
        let corner = |i: usize| {
            let i = i % n;
            let a = (i as f32 + 0.55 * rand(key + i + 1)) * TAU / n as f32;
            let far = 0.55 + 0.55 * rand(key + i + 11);
            p + x * (1.15 * far * a.cos()) + y * (0.85 * far * a.sin())
        };
        let ridge = p + x * (0.7 * rand(key + 21) - 0.35) + y * (0.5 * rand(key + 22) - 0.25);
        let light = (self.cam.up + self.cam.right * 0.5).normalize();
        for i in 0..n {
            let (a, b) = (corner(i), corner(i + 1));
            let face = ((a + b) * 0.5 - ridge).normalize_or(light).dot(light);
            let lit = smooth(0.5 + 0.6 * face) * (0.8 + 0.2 * rand(key + i + 31));
            let c = vec3(0.17, 0.33, 0.55).lerp(vec3(0.62, 0.84, 1.02), lit);
            self.panel([ridge, a, b, b], c.extend(alpha), 107., 0.);
        }
    }
    /// The mist, snow and chips of one grain. They fly on, slow down, sink and settle.
    fn puff(&mut self, state: &Snapshot, g: &Grain, turn: f32) {
        let age = g.age;
        let key = g.born as usize % 8192 * 41 + g.owner * 17;
        let grow = size(g.stack);
        self.flakes(g, key, grow, true);
        // Stronger breath is more lumps, not larger ones, with a dense heart.
        let lumps = 2 + usize::from(g.stack);
        for j in 0..lumps {
            let k = key + j * 13;
            let heart = j % 3 == 0;
            // Evenly spread numbers in place of chance, which clumps the lumps and leaves holes.
            let even = |step: f32| ((g.born % 4096) as f32 * lumps as f32 + j as f32) * step % 1.;
            // How far a swing pulls the lumps apart, against the width of the breath there.
            let gap = turn.abs() * g.reach(age) / lumps as f32;
            let swung = smooth(gap / (0.045 + 0.055 * g.reach(age)));
            let part = (j as f32 + 0.5 + (rand(k) - 0.5) * (1. - 0.7 * swung)) / lumps as f32;
            let dir = circle(turn * part).rotate(g.dir);
            let normal = dir.perp();
            let a = (age + part).max(0.);
            let (rest, stop) = match g.end {
                Some((tick, run, _)) => (self.ticks(state.tick - tick) * DT, Some(run)),
                None => (0., None),
            };
            let blocked = matches!(g.end, Some((_, _, End::Struck | End::Clash)));
            // Some of it tires early, so the far end is ragged and not a wall.
            let run = g.reach(a) * (1. - 0.3 * even(0.549_700_5) * (1. - 0.4 * swung));
            let run = stop.map_or(run, |s| run.min(s));
            let hang = if blocked { 0.3 } else { MIST_HANGS } * (0.7 + 0.3 * rand(k + 1));
            let u = rest / hang;
            if u >= 1. {
                continue;
            }
            // Released breath has no pressure behind it, so it thins from the hand on.
            let slack = g.loose.map_or(0., |t| self.ticks(state.tick - t) * DT);
            let near = smooth(run * 1.1 + 0.1);
            let open = 1. + 1.35 * (grow - 1.) * (0.2 + 0.8 * smooth(run / 1.7));
            let w = (0.075 + run * 0.16 / (1. + run * 0.108)) * open;
            let shift = (even(0.671_043_6) - 0.5) * if heart { 0.55 } else { 1.8 };
            let shift = shift * (1. - 0.75 * swung);
            // Far out the lumps are wide and lie many deep. A share of them drops out there and
            // the others take over their cover. A swing spreads them, so then more stay.
            let deep = 1. - smooth(turn.abs() * run / (0.22 * w));
            let far = smooth((run - 1.3) / 2.7) * (0.85 + 0.15 * smooth(u * 2.));
            let share = 1. - FAR_LUMPS[usize::from(g.stack.clamp(1, 3)) - 1] * far * deep;
            // Fewer lumps reach the sides by chance, so those left lie further out.
            let shift = shift * (1. + SIDES * (1. - share));
            // Heavy air sinks and then spreads over the ground.
            let fall = (run / 8.85).powi(2) * 0.42;
            let h = 1.31 - fall - (0.75 * smooth(u * 1.1)) + (rand(k + 3) - 0.5) * w * 0.8;
            let billow = if blocked {
                0.5 * smooth(u) * (rand(k + 7) - 0.5) * 2.
            } else {
                0.
            };
            let at =
                g.from + dir * (run + 0.5 * u) + normal * (w * shift * (1. + 0.5 * u) + billow);
            let r = w
                * if heart { 0.78 } else { 1. }
                * grow.powf(-0.3)
                * (0.8 + 0.5 * rand(k + 5))
                * (1. + 0.75 * smooth(u));
            let thin = near
                * (1. - smooth(u))
                * (1. - 0.45 * smooth(slack / 0.5))
                * smooth(a * 0.5)
                // Slow matter crowds together. Thin it so the plume stays even.
                * (1. - 0.78 * smooth((run - 2.) / 5.5))
                // The tip would fade out before its reach.
                * (1. + 0.5 * smooth((run - 6.) / 1.5));
            let alpha = if heart { 0.92 } else { 0.46 } * thin;
            let kept = smooth((share * 1.1 - even(0.819_172_5)) / 0.1);
            let alpha = kept * (1. - (1. - alpha).powf(1. / share));
            let long = (0.24 + r * 1.25) * (1. - 0.35 * smooth(u));
            // In a swing the lumps lean along the plume and reach each other.
            let r = r.max(1.5 * gap * swung);
            let lean = circle(1.1 * swung * turn.signum()).rotate(dir);
            let x = pos(lean, 0.) * long;
            let tone = (1. - 0.25 * smooth(u * 1.5)) * if heart { 1. } else { 0.74 };
            self.mist(
                pos(at, h.max(0.16)),
                x,
                r * 1.05,
                tone,
                alpha,
                rand(k + 6) * 47.,
            );
        }
        self.flakes(g, key, grow, false);
    }
    /// Rime that settles under the breath as it passes.
    fn rime_trail(&mut self, state: &Snapshot, g: &Grain) {
        if !g.born.is_multiple_of(3) {
            return;
        }
        let k = g.born as usize % 8192 * 23 + g.owner * 7 + 5;
        let run = 1.6 + 6.6 * rand(k);
        let at = g.from + g.dir * run + g.dir.perp() * ((rand(k + 1) - 0.5) * 0.12 * run);
        // Seconds since the breath came by, and until the grain is forgotten.
        let since = (0..40)
            .find(|&i| g.reach(i as f32) >= run)
            .map_or(-1., |i| g.age - i as f32 - 5.);
        let left = g.end.map_or(1., |(t, stop, _)| {
            if stop < run {
                return 0.;
            }
            1. - self.ticks(state.tick - t) / flow::BREATH_LINGER as f32
        });
        let a = 0.62 * smooth(since / 16.) * smooth(left * 2.2);
        if a > 0.02 && self.depth(at) <= 0. {
            let r = (0.46 + 0.07 * run) * (0.7 + 0.8 * rand(k + 2)) * size(g.stack);
            let turn = pos(circle(rand(k + 3) * TAU), 0.);
            let c = vec4(1., 1., 1., a);
            self.card(
                pos(at, 0.018),
                turn * (r * 1.3),
                turn.cross(UP) * r,
                c,
                105.,
                0.,
            );
        }
    }
    fn flakes(&mut self, g: &Grain, key: usize, grow: f32, inside: bool) {
        let age = g.age;
        let across = pos(g.dir.perp(), 0.);
        let along = pos(g.dir, 0.);
        let blocked = matches!(g.end, Some((_, _, End::Struck | End::Clash)));
        // Those inside are drawn first, so the mist covers part of them.
        // Snow and chips fall out of the breath and lie on the ground for a moment.
        for j in 0..3 {
            let k = key + 100 + j * 19;
            if rand(k + 11) > 0.6 || (rand(k + 12) < 0.55) != inside {
                continue;
            }
            let life = 44. + 28. * rand(k);
            let u = age / life;
            if u >= 1. {
                continue;
            }
            let lead = (age + rand(k + 1) * 3.).min(flow::BREATH_FLIGHT * 1.15);
            let run = g.reach(lead) * (0.86 + 0.2 * rand(k + 2));
            let stop = g.end.filter(|_| blocked).map(|e| e.1);
            let over = stop.map_or(0., |s| (run - s).clamp(0., 0.7));
            let run =
                stop.map_or(run, |s| run.min(s)).min(8.85) - (0.1 + 1.5 * rand(k + 10)) * over;
            let w = (0.05 + run * 0.13 / (1. + run * 0.108)) * (1. + (grow - 1.) * 0.7);
            let s = (rand(k + 3) - 0.5) * 1.9;
            let t = age * DT;
            let h = 1.3 + 0.25 * (rand(k + 4) - 0.5) + 0.5 * rand(k + 5) * t
                - (2.1 + 1.6 * rand(k + 6)) * t * t;
            let p = pos(g.from, h.max(0.035)) + along * run + across * (s * w + over * s);
            let fade = smooth((1. - u) * 3.) * smooth(run * 2.);
            let spin = if h > 0.035 {
                t * (6. + 9. * rand(k + 7))
            } else {
                rand(k + 8) * TAU
            };
            let way =
                along + self.cam.up * (0.8 * spin.sin()) + self.cam.right * (0.5 * spin.cos());
            // The largest pieces are four times the smallest, and rare.
            let r = 0.034 * 4f32.powf(rand(k + 9).powf(1.7)) * grow.powf(0.2);
            self.ice_bit(p, way, r, fade, k);
        }
    }
}
/// How fat loose plasma is at a place, 0 to 1. The place is fixed to the matter.
fn bead(born: f32, neck: f32) -> f32 {
    let wave = 0.5 + 0.5 * (born * TAU / BLOBS + 1.3 * (born * 0.37).sin()).cos();
    let floor = 0.34 * neck;
    ((wave - floor) / (1. - floor)).max(0.).sqrt()
}
