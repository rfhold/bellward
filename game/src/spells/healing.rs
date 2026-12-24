//! Healing: brushed green breath with a soft glow. Shader kinds 121, 129, 132, 134 and 137.
use crate::{
    draw::*,
    sim::{
        self, DT, Effect,
        Kind::*,
        REVIVE_TICKS, Snapshot,
        Spell::*,
        play::{Cue, CueKind},
    },
    spells::beam::smooth,
    spells::magic::{stream_contact, stream_end},
};
use glam::{Vec2, Vec3, Vec4, vec3, vec4};
use std::f32::consts::{PI, TAU};

const DEEP: Vec3 = vec3(0.045, 0.390, 0.175);
const LEAF: Vec3 = vec3(0.085, 0.620, 0.265);
const SPRING: Vec3 = vec3(0.200, 0.860, 0.390);
const BRIGHT: Vec3 = vec3(0.420, 1.050, 0.560);
const GLOW: Vec3 = vec3(0.040, 0.640, 0.260);
const AMBER: Vec3 = vec3(0.820, 0.400, 0.070);
const STRAW: Vec3 = vec3(1.000, 0.700, 0.260);
const GILT: Vec3 = vec3(0.860, 0.440, 0.070);

const REVIVE_TIME: f32 = REVIVE_TICKS as f32 * DT;
/// Reach of a power 1 Mend or Revive, and the time its front takes to get there.
const REACH: f32 = 4.1;
const SPREAD: f32 = 0.67;

/// Green rim a healed Keeper keeps, against the full wash of the old look.
pub const HEAL_WASH: f32 = 0.85;
const CONTACT: Vec3 = vec3(0.040, 0.420, 0.170);

/// Geometry shared by every version of the held beam.
#[derive(Clone, Copy)]
struct Thread {
    start: Vec3,
    end: Vec3,
    dir: Vec3,
    run: f32,
    side: Vec3,
    over: Vec3,
    contact: bool,
    age: f32,
    /// How long the front has been touching its target, up to about 0.4 seconds.
    settled: f32,
    time: f32,
}

impl Thread {
    /// Fade a loose end; a landed beam keeps its full width.
    fn tip(self, u: f32) -> f32 {
        if self.contact {
            1.
        } else {
            smooth((1. - u) * self.run / 0.9)
        }
    }
}

/// Seconds until a Mend or Revive front crosses this distance.
fn front_delay(distance: f32, reach: f32) -> f32 {
    SPREAD * (1. - (1. - (distance / reach).min(1.)).max(0.).sqrt())
}

fn wave_fade(v: Effect) -> f32 {
    smooth(v.radius() * 1.6)
        * if v.kind == Wave(Revive) {
            smooth((REVIVE_TIME + 0.38 - v.age) / 0.38)
        } else {
            smooth((v.life - v.age) / 0.38)
        }
}

fn fallen(v: Effect, state: &Snapshot) -> Vec<(usize, Vec3, f32)> {
    let Some(play) = &state.play else {
        return vec![];
    };
    let reach = REACH * v.size();
    state
        .actors
        .iter()
        .enumerate()
        .zip(&play.fighters)
        .filter(|((_, a), _)| {
            a.kind == sim::Body::Person && a.hp <= 0. && a.at.distance(v.a) <= reach
        })
        .map(|((i, a), f)| {
            let j = f.joints(a, state.tick);
            let middle = (j[0] + j[3]) * 0.5;
            let since = v.age - front_delay(a.at.distance(v.a), reach);
            (i, middle, since)
        })
        .collect()
}

fn hump(u: f32) -> f32 {
    (PI * u.clamp(0., 1.)).sin().max(0.)
}

/// Rune power 1 to 3: a count for added pieces and the size of the real hit area.
#[derive(Clone, Copy)]
struct Rank {
    n: usize,
    size: f32,
}
impl Rank {
    fn of(power: u8) -> Self {
        let n = power.clamp(1, 3) as usize;
        Self {
            n,
            size: sim::size(power),
        }
    }
    /// `base` pieces at power 1, more with each level.
    fn more(self, base: usize, step: usize) -> usize {
        base + step * (self.n - 1)
    }
    /// Gentler growth, for things that should not swell with the full reach.
    fn mild(self) -> f32 {
        self.size.sqrt()
    }
    /// Weight of the main shapes, so that more power reads as bigger and not only as busier.
    fn bold(self) -> f32 {
        self.size.powf(0.8)
    }
}

#[derive(Clone, Copy)]
struct Ring {
    at: Vec2,
    r: f32,
    age: f32,
    fade: f32,
    revive: bool,
    rank: Rank,
}
impl Ring {
    fn reach(self) -> f32 {
        REACH * self.rank.size
    }
    fn crossed(self, distance: f32) -> f32 {
        self.age - front_delay(distance, self.reach())
    }
}

/// Smooth paths wound over a Keeper's real pose, standing or lying.
#[derive(Clone, Copy)]
struct Body([Vec3; 17]);

impl Body {
    fn of(state: &Snapshot, id: usize) -> Option<Self> {
        let f = state.play.as_ref()?.fighters.get(id)?;
        Some(Self(f.joints(&state.actors[id], state.tick)))
    }
    fn chest(self) -> Vec3 {
        self.0[2].lerp(self.0[3], 0.3)
    }
    /// Foot to crown for `u` in 0..1, at `angle` round the body and `swell` times its girth.
    fn wrap(self, side: usize, u: f32, angle: f32, swell: f32) -> Vec3 {
        let j = &self.0;
        let (a, b) = if side.is_multiple_of(2) {
            (7, 13)
        } else {
            (13, 7)
        };
        let axis = (j[4] - j[3]).normalize_or(UP);
        let points = [
            j[a].lerp(j[b], 0.30),
            j[a - 1].lerp(j[b - 1], 0.35),
            j[0],
            j[2],
            j[3],
            j[4] + axis * 0.20,
        ];
        let girth = [0.30, 0.37, 0.36, 0.35, 0.29, 0.22];
        let x = u.clamp(0., 1.) * 4.999;
        let i = x as usize;
        let f = x - i as f32;
        let p = |k: isize| points[(i as isize + k).clamp(0, 5) as usize];
        let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
        let centre = 0.5
            * (2. * p1
                + (p2 - p0) * f
                + (2. * p0 - 5. * p1 + 4. * p2 - p3) * f * f
                + (3. * p1 - p0 - 3. * p2 + p3) * f * f * f);
        // One frame for the whole body keeps the windings from kinking at a joint.
        let along = (j[3] - points[0]).normalize_or(UP);
        let across = (j[14] - j[8]).reject_from(along).normalize_or(Vec3::X);
        let out = across * angle.cos() + along.cross(across) * angle.sin();
        let q = centre + out * ((girth[i] + (girth[i + 1] - girth[i]) * f) * swell);
        vec3(q.x, q.y.max(0.05), q.z)
    }
}

/// 0 to 1 as a strong beam gets too short for its own width.
fn crowd(t: Thread, rank: Rank) -> f32 {
    0.5 * (rank.n - 1) as f32 * (1. - smooth((t.run - 0.6) / 1.9))
}
/// Energy travelling down the strands towards the patient, 0..1.
fn pulse(t: Thread, d: f32) -> f32 {
    let x = (d / 1.7 - t.time * 1.35).rem_euclid(1.) - 0.5;
    (-(x * 1.7 / 0.24).powi(2)).exp()
}
/// Centre line of strand `k` of `n`. Two strands twine at power 1; each level adds one.
fn twine(t: Thread, rank: Rank) -> impl Fn(f32, usize) -> Vec3 + Copy {
    let tight = crowd(t, rank);
    let reach = smooth(t.run / 1.5).max(0.95 * tight) * rank.size;
    move |u, k| {
        let d = u * t.run;
        let lead = k as f32 * TAU / (rank.n + 1) as f32;
        let turn =
            d * (1.9 + 4.6 * tight) - t.time * 1.5 + 0.9 * (d * 0.83 + t.time * 0.4).sin() + lead;
        let open = (0.090 + 0.035 * (d * 1.3 - t.time * 0.9).sin()) * hump(u).sqrt() * reach;
        t.start
            + t.dir * d
            + UP * 0.08 * hump(u)
            + (t.side * turn.sin() + t.over * turn.cos()) * open
    }
}
/// A fine fibre loosely wound round the strands.
fn fibre(t: Thread, rank: Rank, k: usize) -> impl Fn(f32) -> Vec3 + Copy {
    let (a, b) = (rand(k * 31 + 5), rand(k * 47 + 9));
    let reach = smooth(t.run / 1.5) * rank.size;
    move |u| {
        let d = u * t.run;
        let turn = d * (1.5 + 1.7 * a) - t.time * (1.1 + b) + k as f32 * 2.4;
        let open = (0.07 + 0.10 * b + 0.04 * (d * 2.3 + t.time + a * 6.).sin()) * hump(u).sqrt();
        t.start
            + t.dir * d
            + UP * 0.08 * hump(u)
            + (t.side * turn.sin() + t.over * turn.cos()) * (open * reach)
    }
}
/// Evenly spread but irregular lap angle for piece `i` of `n`.
fn lap(i: usize, n: usize, seed: usize) -> f32 {
    TAU * (i as f32 + 0.85 * rand(i * 47 + seed)) / n as f32
}

/// Grass leans away as a healing front passes, and stirs round a patient.
pub(crate) fn breeze(state: &Snapshot, at: Vec2) -> Vec2 {
    let mut sum = Vec2::ZERO;
    if state.play.is_none() {
        return sum;
    }
    for v in &state.effects {
        let rank = Rank::of(v.stack);
        match v.kind {
            Wave(Mend | Revive) => {
                let d = at - v.a;
                let e = (v.radius() - d.length()).max(-0.4);
                let push = (-(e / 0.55).powi(2)).exp() * smooth((0.80 - v.age) * 3.);
                sum += d.normalize_or_zero() * (0.75 * push * wave_fade(*v));
            }
            Ray(Link) if stream_contact(*v) => {
                let d = at - v.b;
                let near = (-(d.length() / (0.85 * rank.mild())).powi(2)).exp();
                let gust = 0.6 + 0.4 * (v.age * 5. + d.length() * 4.).sin();
                sum += d.perp().normalize_or_zero() * (0.34 * near * gust);
            }
            _ => {}
        }
    }
    sum
}
impl Frame {
    /// A strip with per-point colour and along-strip coordinate.
    fn weave(
        &mut self,
        n: usize,
        k: f32,
        phase: f32,
        mut f: impl FnMut(f32) -> (Vec3, Vec3, Vec4, f32),
    ) {
        let mut prev = None;
        for j in 0..=n {
            let (p, w, c, x) = f(j as f32 / n as f32);
            let l = Vertex::new(p - w, c, k, x, -1., phase);
            let r = Vertex::new(p + w, c, k, x, 1., phase);
            if let Some((a, b)) = prev {
                self.fx.extend([a, b, l, b, r, l]);
            }
            prev = Some((l, r));
        }
    }

    fn face_on(&self, along: Vec3) -> Vec3 {
        self.cam.eye.cross(along).normalize_or(self.cam.right)
    }

    fn thread(&self, v: Effect) -> Thread {
        let start = self.hands[v.owner][v.hand];
        let end = stream_end(v);
        let axis = end - start;
        let run = axis.length().max(0.001);
        let dir = axis / run;
        let side = self.face_on(dir);
        Thread {
            start,
            end,
            dir,
            run,
            side,
            over: side.cross(dir),
            contact: stream_contact(v),
            age: v.age,
            settled: (v.age - run / 25.).max(0.),
            time: self.time + v.owner as f32 * 0.36,
        }
    }

    /// A camera-facing brush stroke. `f` gives colour, opacity and width along it.
    fn breath_stroke(
        &mut self,
        kind: f32,
        n: usize,
        seed: f32,
        path: impl Fn(f32) -> Vec3,
        f: impl Fn(f32) -> (Vec3, f32, f32),
    ) {
        let (eye, right) = (self.cam.eye, self.cam.right);
        self.weave(n, kind, seed, |u| {
            let along = path((u + 0.015).min(1.)) - path((u - 0.015).max(0.));
            // Turned end-on a stroke thins out instead of pinching into a spike.
            let open = eye.cross(along).length() / along.length().max(0.0001);
            let (c, a, wide) = f(u);
            let w = eye.cross(along).normalize_or(right) * wide;
            (path(u), w, c.extend(a * smooth((open - 0.18) / 0.4)), u)
        });
    }
    fn breath_hair(&mut self, wide: f32, c: Vec3, a: f32, path: impl Fn(f32) -> Vec3) {
        if a > 0.02 {
            self.breath_stroke(121., 18, 0., path, |u| (c, a * smooth(hump(u) * 2.2), wide));
        }
    }
    fn breath_wisp(&mut self, seed: f32, c: Vec3, a: f32, wide: f32, path: impl Fn(f32) -> Vec3) {
        if a > 0.01 {
            self.breath_stroke(129., 30, seed, path, |u| {
                (c, a, wide * (0.55 + 0.45 * smooth(u * 1.6)))
            });
        }
    }
    /// A soft band of light with no texture and no hard edge.
    fn breath_glow(&mut self, n: usize, wide: f32, c: Vec3, a: f32, path: impl Fn(f32) -> Vec3) {
        if a > 0.01 {
            self.breath_stroke(137., n, 0., path, |_| (c, a, wide));
        }
    }
    /// A small bright mote inside its own glow.
    fn breath_mote(&mut self, p: Vec3, r: f32, c: Vec3, a: f32) {
        if a > 0.02 {
            self.halo(p, r * 4.2, c.extend(0.38 * a));
            self.card(
                p,
                self.cam.right * r,
                self.cam.up * r,
                c.lerp(Vec3::ONE, 0.25).extend(a),
                121.,
                -1.,
            );
        }
    }

    pub(crate) fn heal_beam(&mut self, v: Effect, state: &Snapshot) {
        let t = self.thread(v);
        self.breath_strand(t, 1., Rank::of(v.stack));
        if let Some(id) = v.direct.filter(|_| t.contact) {
            // Glow that began before this beam arrived must not skip its opening.
            let since = state.tick.saturating_sub(state.actors[id].heal_start) as f32 * DT;
            self.breath_contact(t, smooth(t.settled.min(since) / 0.3), Rank::of(v.stack));
        }
    }

    /// What a beam leaves behind: a strand after release, a touch after changing target.
    pub(crate) fn heal_drift(&mut self, v: Effect, state: &Snapshot) {
        let began = |e: &Effect| e.born.saturating_sub((e.age / DT).round() as u32);
        let later = |e: &&Effect| e.kind == v.kind && e.owner == v.owner && e.born > v.born;
        let newer = || {
            let past = state.stream_history.iter();
            state.effects.iter().chain(past).filter(later)
        };
        let ticks = state.tick.saturating_sub(v.born) as f32;
        let (t, rank) = (self.thread(v), Rank::of(v.stack));
        let fade = smooth(1. - ticks / 17.);
        if fade > 0. && !newer().any(|e| began(e).abs_diff(began(&v)) < 2) {
            self.breath_strand(t, fade, rank);
        }
        let fade = smooth(1. - ticks / 14.);
        if t.contact && fade > 0. && !newer().any(|e| stream_contact(*e) && e.direct == v.direct) {
            self.breath_contact(t, smooth(t.settled / 0.3) * fade, rank);
        }
    }

    fn breath_strand(&mut self, t: Thread, fade: f32, rank: Rank) {
        let tight = crowd(t, rank);
        // Short and strong, the beam keeps slim strands and sheds what would fill the gap.
        let (path, mild) = (twine(t, rank), rank.bold() * (1. - 0.52 * tight));
        let loose = 1. - 0.75 * tight;
        let reach = (t.age * 25. / t.run).min(1.);
        let eye = self.cam.eye;
        // Light swells with the cast instead of switching on.
        let lit = fade * smooth(t.age / 0.25);
        self.glow(
            flat(t.start),
            flat(t.end),
            GLOW * (0.34 * lit * mild),
            0.95 * mild,
        );
        // A wide, faint sheath gives the whole beam its glow; it brightens as energy passes.
        self.weave(strand_steps(t), 137., 1., |u| {
            let d = u * t.run;
            let p = t.start + t.dir * d + UP * 0.08 * hump(u);
            let a = (0.26 + 0.20 * pulse(t, d))
                * lit
                * loose
                * t.tip(u)
                * smooth(d / 0.25)
                * smooth((t.run - d) / 0.45);
            (p, t.side * (0.36 * rank.size), GLOW.extend(a), 0.5)
        });
        for k in (0..=rank.n).rev() {
            // The first two carry the beam. Power adds thinner ones round them.
            let c = [SPRING, LEAF, SPRING.lerp(LEAF, 0.5), LEAF][k];
            let thin = if k > 1 { 0.68 } else { 1. };
            self.weave(strand_steps(t) * 3 / 2, 134., k as f32 * 5. + 1., |u| {
                let d = u * t.run;
                let along = path((u + 0.01).min(1.), k) - path((u - 0.01).max(0.), k);
                let beat = pulse(t, d + 0.4 - 0.55 * k as f32);
                let w = eye.cross(along).normalize_or(t.side)
                    * ((0.100 + 0.050 * beat * loose) * thin * mild);
                let a = fade * t.tip(u) * smooth(d / 0.12) * (0.82 + 0.18 * beat);
                let a = if k > 1 { a * loose } else { a };
                (
                    path(u, k),
                    w,
                    c.lerp(BRIGHT, (0.7 * beat).max(0.6 * tight)).extend(a),
                    d,
                )
            });
        }
        for i in 0..rank.more(6, 5) {
            let line = fibre(t, rank, i);
            let (s, span) = (
                (t.time * (0.22 + 0.12 * rand(i)) + i as f32 * 0.37).fract(),
                0.42,
            );
            self.breath_hair(
                0.0100,
                [SPRING, BRIGHT][i % 2],
                0.8 * fade * loose * hump(s),
                |u| line((s * (1. + span) - span * (1. - u)).clamp(0., reach)),
            );
        }
        for i in 0..rank.more(10, 8) {
            let s = (t.time * (0.24 + 0.14 * rand(i + 3)) + rand(i * 5)).fract();
            if s < reach {
                let p = fibre(t, rank, i + 20)(s) + UP * (0.05 * s);
                self.breath_mote(
                    p,
                    0.018 + 0.022 * rand(i * 11),
                    BRIGHT,
                    0.85 * fade * loose * hump(s),
                );
            }
        }
        for i in 0..rank.more(5, 3) {
            // Threads of breath draw in to the palm.
            let s = (t.time * 0.9 + i as f32 * 0.2).fract();
            let turn = i as f32 * 1.26 + t.time;
            self.breath_hair(0.011, SPRING, 0.85 * fade * loose * hump(s), |u| {
                let q = (0.20 * (1. - s) * (1. - 0.6 * u) + 0.02) * mild;
                let a = circle(turn + 2.2 * u);
                t.start + (t.side * a.x + t.over * a.y) * q + t.dir * (0.10 * u)
            });
        }
        self.halo(t.start, 0.34 * mild, GLOW.extend(0.55 * lit));
        self.breath_mote(t.start, 0.050 * mild, BRIGHT, 0.8 * lit);
    }

    /// Where the beam meets the patient.
    fn breath_contact(&mut self, t: Thread, open: f32, rank: Rank) {
        let loose = 1. - 0.8 * crowd(t, rank);
        let mild = rank.bold() * loose.sqrt();
        for i in 0..rank.more(6, 3) {
            let s = (t.time * 0.75 + i as f32 * 0.17).fract();
            let turn = i as f32 * 2.4;
            self.breath_wisp(
                i as f32,
                SPRING,
                0.8 * open * loose * hump(s),
                0.045 * mild,
                |u| {
                    let q = (0.05 + 0.24 * s * (0.3 + 0.7 * u)) * rank.size;
                    let a = circle(turn + 1.3 * u + s);
                    t.end + (t.side * a.x + UP * a.y) * q - t.dir * (0.08 - 0.16 * u * s)
                },
            );
        }
        self.halo(
            t.end - t.dir * 0.1,
            0.46 * mild,
            GLOW.extend(0.55 * open * loose),
        );
        self.breath_mote(t.end - t.dir * 0.05, 0.060 * mild, BRIGHT, 0.85 * open);
    }

    /// Contact light on the Keeper a Heal has reached.
    pub(crate) fn heal_touch(&mut self, id: usize, state: &Snapshot, intensity: f32) {
        let since = state.tick.saturating_sub(state.actors[id].heal_start) as f32 * DT;
        self.keeper_light[id] = CONTACT.extend(intensity * smooth(since / 0.2)).to_array();
    }

    /// Light behind the body, shaped by its pose. The Keeper always stands in front of it.
    fn breath_aura(&mut self, body: Body, c: Vec3, a: f32, wide: f32) {
        let back = pos(flat(self.cam.eye).normalize_or_zero(), 0.) * -0.36;
        let foot = body.wrap(0, 0., 0., 0.).lerp(body.wrap(1, 0., 0., 0.), 0.5);
        let head = body.wrap(0, 1., 0., 0.);
        let axis = head - foot;
        // One facing for the whole strip, so it never creases where the body bends.
        let side = self.cam.eye.cross(axis).normalize_or(self.cam.right) * wide;
        // Seen from the head or feet, a lying body still gets a round glow.
        let axis = axis.normalize_or(UP) * axis.length().max(0.9);
        self.weave(18, 137., 0., |u| {
            let v = u * 1.22 - 0.02;
            let bend = body.wrap(0, v, 0., 0.) - foot.lerp(head, v.clamp(0., 1.));
            let p = foot + axis * v + bend * 0.6 + back;
            (vec3(p.x, p.y.max(0.04), p.z), side, c.extend(a), u)
        });
    }

    /// Wisps, hairs and motes climbing over the body.
    fn breath_body(&mut self, body: Body, time: f32, amount: f32, gold: bool, up: f32, rank: Rank) {
        let hot = if gold { STRAW } else { BRIGHT };
        let tone = |i: usize| match (gold, i % 3) {
            (true, 0) => STRAW,
            (true, 1) => AMBER,
            (true, _) => LEAF,
            (_, 0) => SPRING,
            (_, 1) => LEAF,
            _ => SPRING.lerp(BRIGHT, 0.4),
        };
        let mild = rank.mild();
        let breathe = 0.92 + 0.08 * (time * 2.2).sin();
        self.breath_aura(
            body,
            if gold { GILT } else { GLOW },
            0.50 * amount * breathe * mild.min(1.2),
            1.18 * mild,
        );
        let n = rank.more(8, 4);
        for i in 0..n {
            let s = (time * 0.36 + i as f32 / n as f32 + 0.1 * rand(i)).fract();
            let span = 0.38 + 0.16 * rand(i + 9);
            let turn = i as f32 * 2.4 + time * 0.35;
            let wide = (0.105 + 0.065 * rand(i * 3)) * mild;
            let swell = (1.08 + 0.35 * rand(i + 4)) * (1. + 0.25 * (rank.size - 1.));
            self.breath_wisp(
                i as f32 * 3.1,
                tone(i),
                0.90 * amount * smooth(hump(s) * 1.8),
                wide,
                |u| {
                    let v = s * (1. + span + up) - span * (1. - u);
                    body.wrap(i, v, turn + 3.4 * v, swell) + UP * (v - 1.).max(0.)
                },
            );
        }
        for i in 0..rank.more(8, 5) {
            let s = (time * (0.40 + 0.2 * rand(i + 40)) + rand(i * 9)).fract();
            let turn = i as f32 * 1.7 - time * 0.3;
            self.breath_hair(0.0110, hot, 0.8 * amount * hump(s), |u| {
                let v = s * 1.4 - 0.4 * (1. - u);
                body.wrap(i + 1, v, turn + 4.6 * v, 1.0 + 0.4 * mild * rand(i + 60))
            });
        }
        for i in 0..rank.more(12, 8) {
            let s = (time * (0.30 + 0.16 * rand(i + 70)) + rand(i * 13)).fract();
            let swell = 1.25 + 0.45 * rank.size * rand(i);
            let p =
                body.wrap(i, s, i as f32 * 2.4 + 2. * s, swell) + UP * (0.40 * rank.size * s * s);
            self.breath_mote(
                p,
                0.020 + 0.034 * rand(i * 17).powi(2),
                hot,
                0.95 * amount * hump(s),
            );
        }
    }

    /// The Keeper being healed, by any source.
    pub(crate) fn heal_glow(&mut self, id: usize, state: &Snapshot) {
        let Some(body) = Body::of(state, id) else {
            return;
        };
        let a = &state.actors[id];
        let at = pos(a.at, 0.03);
        let rank = Rank::of(a.heal_power);
        let since = state.tick.saturating_sub(a.heal_start) as f32 * DT;
        let mut amount = smooth(a.heal / 0.6) * smooth(since / 0.4);
        for c in state.play.iter().flat_map(|p| &p.cues) {
            // A revived Keeper keeps their gold until it thins out.
            if matches!(c.kind, CueKind::Rise(_)) && c.owner == id {
                amount *= smooth((self.ticks(c.age) * DT - 0.55) / 0.36);
            }
        }
        if amount <= 0.01 {
            return;
        }
        let time = self.time + id as f32 * 1.7;
        self.glow(
            flat(at),
            flat(at),
            GLOW * (0.42 * amount * rank.mild()),
            1.15 * rank.mild(),
        );
        // A strong beam from close by needs the space between the two Keepers.
        let beam = |v: &&Effect| v.kind == Ray(Link) && v.direct == Some(id) && stream_contact(**v);
        let tight = state.effects.iter().filter(beam);
        let tight = tight
            .map(|v| crowd(self.thread(*v), Rank::of(v.stack)))
            .fold(0., f32::max);
        let amount = amount * (1. - 0.55 * tight);
        self.breath_body(body, time, amount, false, 0.35 * (rank.n - 1) as f32, rank);
        for i in 0..rank.more(5, 3) {
            // Low breath curls round the feet and dies away unevenly.
            let s = (time * 0.28 + i as f32 * 0.23).fract();
            let turn = i as f32 * 1.9 + time * 0.5;
            let c = [LEAF, DEEP][i % 2];
            self.breath_wisp(
                i as f32 + 0.5,
                c,
                0.75 * amount * hump(s),
                0.12 * rank.mild(),
                |u| {
                    let q = (0.42 + 0.34 * rand(i) + 0.22 * s - 0.12 * u) * rank.mild();
                    at + pos(
                        circle(turn + (1.0 + 0.6 * rand(i + 5)) * u) * q,
                        0.09 + 0.06 * u,
                    )
                },
            );
        }
    }

    fn breath_ring(&self, v: Effect, rank: Rank) -> Ring {
        Ring {
            at: v.a,
            r: v.radius(),
            age: v.age,
            fade: wave_fade(v),
            revive: v.kind == Wave(Revive),
            rank,
        }
    }
    /// `edge` marks the true reach. Without it the sheet dissolves outward.
    /// The shader sizes its fringe for a power 1 ring, so it gets the radius in units of `bold`.
    fn breath_sheet(&mut self, at: Vec3, r: f32, w: Ring, edge: bool, a: f32, age: f32) {
        let flag = |b: bool| f32::from(u8::from(b));
        self.card(
            at,
            Vec3::X * r,
            Vec3::Z * r,
            vec4(
                r / w.rank.bold(),
                flag(w.revive) + 2. * (w.rank.n - 1) as f32,
                flag(!edge),
                a,
            ),
            132.,
            age,
        );
    }

    pub(crate) fn heal_wave(&mut self, v: Effect, state: &Snapshot) {
        let w = self.breath_ring(v, Rank::of(v.stack));
        if w.fade <= 0. {
            return;
        }
        let (rank, mild) = (w.rank, w.rank.mild());
        let full = (w.r / w.reach()).min(1.);
        let (hot, light) = if w.revive {
            (STRAW, GILT)
        } else {
            (BRIGHT, GLOW)
        };
        self.wave_light(w.at, w.r, light * (0.30 * w.fade));
        self.glow(w.at, w.at, light * (0.16 * w.fade), 1.6 * mild);
        self.breath_sheet(pos(w.at, 0.05), w.r, w, true, w.fade, w.age);
        for level in 1..rank.n {
            // Each level sends another breath out behind the first. It thins on the way, so
            // the middle is clear again soon after the front has settled.
            let since = w.age - 0.13 * level as f32;
            let s = (since / (SPREAD + 0.2)).clamp(0., 1.);
            let r = w.reach() * (1. - (1. - s).powi(2)) * (1. - 0.16 * level as f32);
            let left = smooth((0.72 - since) / 0.5);
            if r > 0.1 && left > 0. {
                self.breath_sheet(
                    pos(w.at, 0.055 + 0.004 * level as f32),
                    r,
                    w,
                    false,
                    0.50 * w.fade * left,
                    w.age + 3.7 * level as f32,
                );
            }
        }
        let bold = rank.bold();
        // The front itself glows, just inside the true reach.
        self.weave(72, 137., 2., |u| {
            let d = pos(circle(TAU * u), 0.);
            let a = 0.34 * w.fade * smooth(w.r);
            (
                pos(w.at, 0.10) + d * (w.r - 0.30 * bold),
                d * (0.42 * bold),
                light.extend(a),
                0.5,
            )
        });
        for i in 0..rank.more(12, 6) {
            let s = (w.age / (0.34 + 0.16 * rand(i * 7))).min(1.);
            let (d, q) = (
                circle(i as f32 * 2.4 + 0.5 * rand(i)),
                (0.25 + 1.3 * smooth(s)) * rank.size,
            );
            let a = hump(s) * w.fade;
            let c = if w.revive { AMBER } else { SPRING };
            self.breath_wisp(i as f32 * 1.3, c, 0.9 * a, 0.10 * mild, |u| {
                pos(
                    w.at + circle(0.5 * u).rotate(d) * (q * (0.45 + 0.55 * u)),
                    0.15 + 0.5 * mild * a * u,
                )
            });
        }
        // The front rises from the ground as it opens, instead of starting as a tall crown.
        let risen = smooth(full / 0.45);
        let n = rank.more(20, 12);
        for i in 0..n {
            let k = i * 47;
            let turn = lap(i, n, 3) + w.age * (0.16 + 0.22 * rand(k + 8));
            let c = match (w.revive, i % 4) {
                (true, 0) => STRAW,
                (true, 3) => LEAF,
                (true, _) => AMBER,
                (_, 0) => SPRING.lerp(BRIGHT, 0.4),
                (_, 1) => LEAF,
                _ => SPRING,
            };
            let span = (0.26 + 0.42 * rand(k + 1)) / mild;
            let lift =
                (if w.revive { 0.42 } else { 0.24 }) * (0.35 + rand(k + 3)) * rank.size * risen;
            let gone = smooth(w.fade * 1.8 - 0.8 * rand(k + 6)) * smooth(full / 0.2);
            let wide = (0.10 + 0.13 * rand(k + 4)) * (0.4 + 0.6 * full) * bold;
            self.breath_wisp(i as f32 * 1.7, c, 0.82 * gone, wide, |u| {
                let q = w.r
                    - 0.10
                    - 0.22 * rand(k + 5)
                    - (0.25 + 0.7 * rand(k + 2)) * (1. - u).powi(2) * full;
                pos(
                    w.at + circle(turn + u * span) * q,
                    0.12 + (hump(u) + 0.8 * (1. - w.fade)) * lift,
                )
            });
        }
        let n = rank.more(14, 8);
        for i in 0..n {
            let turn = lap(i, n, 71) + w.age * 0.4;
            let span = (0.3 + 0.35 * rand(i * 5)) / mild;
            self.breath_hair(0.011, hot, 0.8 * w.fade * risen, |u| {
                let q = w.r - 0.04 - 0.35 * rand(i * 7) * (1. - u);
                pos(
                    w.at + circle(turn + span * u) * q,
                    0.08 + 0.35 * rank.size * risen * rand(i + 9) * hump(u),
                )
            });
        }
        for i in 0..rank.more(30, 26) {
            let k = i * 71;
            let q = w.reach() * (0.10 + 0.87 * rand(k + 5).sqrt());
            let since = w.crossed(q) / (0.7 + 0.6 * rand(k + 1));
            if since > 0. && since < 1. {
                let d = circle(rand(k + 2) * TAU + 0.3 * since);
                let h = 0.08 + since * mild * if w.revive { 1.2 } else { 0.7 };
                let r = 0.02 + 0.035 * rand(k + 3).powi(2);
                self.breath_mote(pos(w.at + d * q, h), r, hot, 0.9 * w.fade * hump(since));
            }
        }
        if !w.revive || v.age > REVIVE_TIME + DT {
            return;
        }
        for (id, at, since) in fallen(v, state) {
            let grown = smooth(since / 0.35);
            if let Some(body) = Body::of(state, id).filter(|_| grown > 0.) {
                self.breath_fallen(
                    body,
                    pos(flat(at), 0.),
                    id,
                    grown,
                    v.age / REVIVE_TIME,
                    rank,
                );
            }
        }
    }

    /// A fallen Keeper under Revive. `t` reaches 1 on the tick they stand up.
    fn breath_fallen(&mut self, body: Body, at: Vec3, id: usize, grown: f32, t: f32, rank: Rank) {
        let near = smooth(t);
        self.glow(
            flat(at),
            flat(at),
            GILT * ((0.25 + 0.30 * near) * grown),
            1.2 * rank.mild(),
        );
        let n = rank.more(9, 4);
        for i in 0..n {
            // Breath is drawn in along the ground, then runs over the body.
            let s = (t * 1.5 + i as f32 / n as f32).fract();
            let turn = i as f32 * 2.4 + id as f32;
            let c = [STRAW, AMBER, LEAF][i % 3];
            self.breath_wisp(
                i as f32 * 2.9,
                c,
                0.85 * grown * smooth(hump(s) * 1.6),
                0.13 * rank.mild(),
                |u| {
                    let q = (1.65 - 1.15 * s) * (1. - 0.35 * u) * rank.mild();
                    at + pos(circle(turn + 1.5 * u + s) * q, 0.10 + 0.25 * s * u)
                },
            );
        }
        self.breath_body(
            body,
            t * 1.6 + 3.,
            grown * (0.40 + 0.60 * near),
            true,
            0.3 * near,
            rank,
        );
    }

    /// The moment a revived Keeper stands.
    pub(crate) fn heal_rise(&mut self, cue: Cue, state: &Snapshot, power: u8) {
        let t = self.ticks(cue.age) * DT;
        let fade = smooth((0.95 - t) / 0.5);
        let Some(body) = Body::of(state, cue.owner).filter(|_| fade > 0.) else {
            return;
        };
        let rank = Rank::of(power);
        let (mild, bold) = (rank.mild(), rank.bold());
        // The light follows the Keeper up and lingers where they stand.
        let at = flat(body.chest()).lerp(cue.at, 0.5);
        self.glow(
            at,
            at,
            GILT * (0.55 * fade + 0.55 * smooth(1. - t / 0.3)),
            1.5 * mild,
        );
        let root = pos(at, 0.);
        let w = Ring {
            at,
            r: 0.,
            age: t,
            fade,
            revive: true,
            rank,
        };
        for level in 0..rank.n {
            let t = t - 0.13 * level as f32;
            let r = (0.35 + 1.75 * smooth(t * 1.7)) * rank.size;
            let gone =
                smooth((0.58 - t) / 0.4) * smooth(t * 10. + if level == 0 { 1. } else { 0. });
            if gone > 0. {
                self.breath_sheet(
                    root + UP * (0.055 + 0.004 * level as f32),
                    r,
                    w,
                    false,
                    if level == 0 { 0.85 } else { 0.55 } * gone,
                    t + 2. + 3. * level as f32,
                );
            }
        }
        // A soft shaft of light climbs behind them and thins away.
        let back = pos(flat(self.cam.eye).normalize_or_zero(), 0.) * -0.40;
        let tall = (1.5 + 0.8 * smooth(t * 1.6)) * mild;
        self.breath_glow(10, 0.95 * bold, GILT, 0.34 * fade * smooth(t * 12.), |u| {
            root + back + UP * (0.05 + tall * u)
        });
        // More power grows the column outward. The body itself keeps a light wrap.
        self.breath_body(body, 0.9 * t + 4.6, fade, true, 0.9, Rank::of(1));
        for i in 0..rank.more(16, 9) {
            // A loose column lifts with the Keeper and opens above them.
            let k = i * 37;
            let s = (t * (1.0 + 0.5 * rand(k))).min(1.);
            let turn = i as f32 * 2.4 + 1.4 * s;
            let c = [STRAW, AMBER, STRAW, LEAF][i % 4];
            let wide = (0.11 + 0.09 * rand(k + 2)) * bold;
            self.breath_wisp(
                i as f32 * 2.1,
                c,
                0.85 * fade * smooth(t * 12.),
                wide,
                |u| {
                    let q = (0.48 + 0.30 * s * u + 0.2 * rand(k + 3)) * rank.size;
                    let h = (1.9 * s) * (0.15 + 0.75 * rand(k + 1)) + 0.75 * u * (0.3 + s);
                    root + pos(circle(turn + 1.3 * u) * q, 0.12 + h * mild)
                },
            );
        }
        for i in 0..rank.more(26, 18) {
            let k = i * 67;
            let s = (t * (0.8 + 0.8 * rand(k))).min(1.);
            let q = (0.35 + 0.6 * rand(k + 7) * s) * rank.size;
            let p = root
                + pos(
                    circle(rand(k + 6) * TAU + s) * q,
                    0.2 + 2.3 * mild * s * rand(k + 8),
                );
            self.breath_mote(p, 0.02 + 0.042 * rand(k + 9).powi(2), STRAW, fade * hump(s));
        }
    }
}
fn strand_steps(t: Thread) -> usize {
    (t.run * 9.).clamp(14., 72.) as usize
}
