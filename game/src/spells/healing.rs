//! Healing: a held strand, and broad ribbons of light for Mend and Revive.
//! Shader kinds 121, 129, 132, 134, 137, 170 and 171.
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
pub(crate) const LEAF: Vec3 = vec3(0.085, 0.620, 0.265);
pub(crate) const SPRING: Vec3 = vec3(0.200, 0.860, 0.390);
pub(crate) const BRIGHT: Vec3 = vec3(0.420, 1.050, 0.560);
pub(crate) const GLOW: Vec3 = vec3(0.040, 0.640, 0.260);
pub(crate) const AMBER: Vec3 = vec3(0.820, 0.400, 0.070);
pub(crate) const STRAW: Vec3 = vec3(1.000, 0.700, 0.260);
pub(crate) const GILT: Vec3 = vec3(0.860, 0.440, 0.070);

const REVIVE_TIME: f32 = REVIVE_TICKS as f32 * DT;
/// Reach of a power 1 Mend or Revive, and the time its front takes to get there.
pub(crate) const REACH: f32 = 4.1;
const SPREAD: f32 = 0.67;
/// How long the ribbons of a Mend or Revive take to sink away.
const SINK: f32 = 0.5;
/// How long the strands of a Heal take to let go, in ticks. The history keeps 20.
const RELEASE: f32 = 20.;

/// Green rim a healed character keeps, against the full wash of the old look.
pub const HEAL_WASH: f32 = 0.85;
const CONTACT: Vec3 = vec3(0.040, 0.420, 0.170);

#[cfg(all(test, feature = "native"))]
#[test]
fn crowd_boundary_hides_the_cast_but_keeps_the_beam() {
    use crate::sim::{Action, Command, Server};
    let mut s = Server::grounds(35);
    let (actors, play) = s.stage();
    actors[0].at = Vec2::ZERO;
    actors.truncate(1);
    actors.resize(102, actors[0]);
    play.fighters.resize(102, play.fighters[0].clone());
    for a in &mut actors[1..] {
        a.at = Vec2::X * 2.;
    }
    actors[1].at = Vec2::X;
    let h = &mut play.fighters[1].gesture;
    h.action = Some(Action::Cast(Orb));
    h.age = 8;
    h.due = 30;
    let mut frame = Frame::default();
    let draw = |frame: &mut Frame, state: &Snapshot| {
        frame.cam.update(crate::LIVE, state);
        frame.figures.select(state, 0, 0);
        frame.paint(state);
        frame.fx.clear();
        frame.flourish(state);
    };
    draw(&mut frame, s.snapshot());
    assert!(frame.figures.selected(1));
    assert!(!frame.fx.is_empty());
    s.stage().0[1].at = Vec2::X * 4.;
    draw(&mut frame, s.snapshot());
    assert!(!frame.figures.selected(1));
    assert!(frame.fx.is_empty());

    let mut demo = Server::new(13);
    demo.step(
        Command::idle(Link, Vec2::ZERO),
        Some(Command {
            pressed: true,
            ..Command::idle(Link, Vec2::ZERO)
        }),
    );
    let mut ray = *demo
        .snapshot()
        .effects
        .iter()
        .find(|v| v.kind == Ray(Link) && v.owner == 1)
        .unwrap();
    ray.age = 0.35;
    ray.a = s.snapshot().actors[1].hand();
    assert_eq!(frame.thread(ray).start, pos(ray.a, 1.33));
    frame.heal_beam(ray, s.snapshot());
    assert!(frame.fx.iter().any(|v| v.color[3] > 0.));
    s.stage().0[1].at = -Vec2::X;
    draw(&mut frame, s.snapshot());
    assert_eq!(frame.thread(ray).start, frame.hands[1][ray.hand]);
    assert!(!frame.fx.is_empty());
}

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

/// 0 while a Mend or Revive lasts, then up to 1 as it sinks away.
fn wave_end(v: Effect) -> f32 {
    let start = if v.kind == Wave(Revive) {
        REVIVE_TIME
    } else {
        v.life - SINK
    };
    ((v.age - start) / SINK).clamp(0., 1.)
}
fn wave_fade(v: Effect) -> f32 {
    smooth(v.radius() * 1.6) * smooth(1. - wave_end(v))
}

fn fallen(frame: &Frame, v: Effect, state: &Snapshot) -> Vec<(usize, Vec3, f32)> {
    let Some(play) = &state.play else {
        return vec![];
    };
    let reach = REACH * v.size();
    state
        .actors
        .iter()
        .enumerate()
        .zip(&play.fighters)
        .filter(|((i, a), _)| {
            frame.posed(*i) && a.kind.living() && a.hp <= 0. && a.at.distance(v.a) <= reach
        })
        .map(|((i, a), f)| {
            let j = f.joints(a, state.tick);
            let middle = (j[0] + j[3]) * 0.5 + UP * (a.lift - v.lift);
            let since = v.age - front_delay(a.at.distance(v.a), reach);
            (i, middle, since)
        })
        .collect()
}

/// Whether a beam reaches a person.
fn locked(v: &Effect, state: &Snapshot) -> bool {
    let person = |i: usize| state.actors[i].kind.living();
    stream_contact(*v) && v.direct.is_some_and(person)
}
/// Tick a held beam began.
fn began(e: &Effect) -> u32 {
    e.born.saturating_sub((e.age / DT).round() as u32)
}

pub(crate) fn hump(u: f32) -> f32 {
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

/// How a held strand is drawn: whole, let go at the hand and running on into the patient, or
/// falling apart in the middle. The number runs from 0 to 1.
#[derive(Clone, Copy)]
enum Hold {
    Whole,
    Release(f32),
    Break(f32),
}
impl Hold {
    /// What is left of strand `k` at `u`.
    fn left(self, u: f32, k: usize) -> f32 {
        match self {
            Self::Whole => 1.,
            Self::Release(s) => {
                let tail = 1.25 * (s * 1.1 - 0.1 * (k % 2) as f32) - 0.2;
                smooth((u - tail) / 0.2)
            }
            Self::Break(s) => smooth(((u - 0.5).abs() - 0.62 * s + 0.12) / 0.12),
        }
    }
    /// What is left at the hand.
    fn palm(self) -> f32 {
        match self {
            Self::Whole => 1.,
            Self::Release(s) => smooth(1. - 3.5 * s),
            Self::Break(s) => smooth(1. - s),
        }
    }
    fn light(self) -> f32 {
        match self {
            Self::Whole => 1.,
            Self::Release(s) | Self::Break(s) => smooth(1. - s),
        }
    }
    /// Broken strands sag and drift apart.
    fn slip(self, u: f32, k: usize, t: Thread) -> Vec3 {
        match self {
            Self::Break(s) => {
                let side = if k.is_multiple_of(2) { 1. } else { -1. };
                (t.side * (0.22 * side) - UP * 0.45) * (s * s * hump(u))
            }
            _ => Vec3::ZERO,
        }
    }
}

/// Smooth paths wound over a character's real pose, standing or lying.
#[derive(Clone, Copy)]
pub(crate) struct Body([Vec3; 17]);

impl Body {
    pub(crate) fn of(state: &Snapshot, id: usize) -> Option<Self> {
        let f = state.play.as_ref()?.fighters.get(id)?;
        Some(Self(f.joints(&state.actors[id], state.tick)))
    }
    pub(crate) fn chest(self) -> Vec3 {
        self.0[2].lerp(self.0[3], 0.3)
    }
    /// Foot to crown for `u` in 0..1, at `angle` round the body and `swell` times its girth.
    pub(crate) fn wrap(self, side: usize, u: f32, angle: f32, swell: f32) -> Vec3 {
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
    pub(crate) fn weave(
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
        let start = if self.posed(v.owner) {
            self.hands[v.owner][v.hand]
        } else {
            pos(v.a, 1.33)
        };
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
    /// A broad ribbon of light that swells and tapers. `f` gives opacity and width along it.
    pub(crate) fn breath_ribbon(
        &mut self,
        seed: f32,
        c: Vec3,
        path: impl Fn(f32) -> Vec3,
        f: impl Fn(f32) -> (f32, f32),
    ) {
        self.breath_stroke(170., 30, seed, path, |u| {
            let (a, wide) = f(u);
            (c, a, wide * (0.30 + 0.70 * hump(u.powf(0.8))))
        });
    }
    /// A drifting mote shaped like a small leaf.
    pub(crate) fn breath_leaf(&mut self, p: Vec3, r: f32, turn: f32, c: Vec3, a: f32) {
        if a > 0.02 {
            let (sin, cos) = turn.sin_cos();
            let (right, up) = (self.cam.right, self.cam.up);
            let x = (right * cos + up * sin) * r;
            let y = (up * cos - right * sin) * (r * 0.52);
            self.halo(p, r * 2.4, c.extend(0.20 * a));
            self.card(p, x, y, c.lerp(Vec3::ONE, 0.12).extend(a), 171., turn);
        }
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
        // After a lost lock the old strand falls apart first, then a loose one comes in.
        // Age stops counting on a long hold, so ask only whether this beam was up by then.
        let lost = state
            .stream_history
            .iter()
            .filter(|e| e.kind == v.kind && e.owner == v.owner && began(&v) <= e.born)
            .filter(|e| locked(e, state) && e.direct != v.direct)
            .map(|e| e.born)
            .max();
        let back = lost.map_or(1., |born| {
            smooth((self.ticks(state.tick.saturating_sub(born)) - 7.) / 12.)
        });
        self.breath_strand(t, back, Rank::of(v.stack), Hold::Whole);
        if let Some(id) = v.direct.filter(|_| t.contact) {
            // Glow that began before this beam arrived must not skip its opening.
            let since = self.ticks(state.tick.saturating_sub(state.actors[id].heal_start)) * DT;
            self.breath_contact(t, smooth(t.settled.min(since) / 0.3), Rank::of(v.stack));
        }
    }

    /// What a beam leaves behind: a strand after release, a touch after changing target.
    pub(crate) fn heal_drift(&mut self, v: Effect, state: &Snapshot) {
        let later = |e: &&Effect| e.kind == v.kind && e.owner == v.owner && e.born > v.born;
        let newer = || {
            let past = state.stream_history.iter();
            state.effects.iter().chain(past).filter(later)
        };
        let ticks = self.ticks(state.tick.saturating_sub(v.born));
        let (t, rank) = (self.thread(v), Rank::of(v.stack));
        let s = (ticks / RELEASE).min(1.);
        let same = |e: &&Effect| began(e).abs_diff(began(&v)) < 2;
        if s < 1. {
            if !newer().any(|e| same(&e)) {
                self.breath_strand(t, 1., rank, Hold::Release(s));
            } else if locked(&v, state)
                && let Some(next) = newer().filter(same).min_by_key(|e| e.born)
                && next.direct != v.direct
            {
                self.breath_strand(t, 1., rank, Hold::Break(s));
            }
        }
        // The light on the patient waits for the end of the strands.
        let fade = smooth(1. - (ticks - 5.).max(0.) / 15.);
        if t.contact && fade > 0. && !newer().any(|e| stream_contact(*e) && e.direct == v.direct) {
            self.breath_contact(t, smooth(t.settled / 0.3) * fade, rank);
        }
    }

    fn breath_strand(&mut self, t: Thread, fade: f32, rank: Rank, hold: Hold) {
        let tight = crowd(t, rank);
        // Short and strong, the beam keeps slim strands and sheds what would fill the gap.
        let (twine, mild) = (twine(t, rank), rank.bold() * (1. - 0.52 * tight));
        let path = |u: f32, k: usize| twine(u, k) + hold.slip(u, k, t);
        let loose = 1. - 0.75 * tight;
        let reach = (t.age * 25. / t.run).min(1.);
        let eye = self.cam.eye;
        // Light swells with the cast instead of switching on.
        let lit = fade * smooth(t.age / 0.25);
        self.glow(
            flat(t.start),
            flat(t.end),
            GLOW * (0.34 * lit * hold.light() * mild),
            0.95 * mild,
        );
        // A wide, faint sheath gives the whole beam its glow; it brightens as energy passes.
        self.weave(strand_steps(t), 137., 1., |u| {
            let d = u * t.run;
            let p = t.start + t.dir * d + UP * 0.08 * hump(u);
            let a = (0.26 + 0.20 * pulse(t, d))
                * lit
                * hold.left(u, 0)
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
                let left = hold.left(u, k);
                let w = w * (0.4 + 0.6 * left);
                let a = fade * left * t.tip(u) * smooth(d / 0.12) * (0.82 + 0.18 * beat);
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
                0.8 * fade * hold.left(s, i) * loose * hump(s),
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
                    0.85 * fade * hold.left(s, i) * loose * hump(s),
                );
            }
        }
        let palm = fade * hold.palm();
        for i in 0..rank.more(5, 3) {
            // Threads of breath draw in to the palm.
            let s = (t.time * 0.9 + i as f32 * 0.2).fract();
            let turn = i as f32 * 1.26 + t.time;
            self.breath_hair(0.011, SPRING, 0.85 * palm * loose * hump(s), |u| {
                let q = (0.20 * (1. - s) * (1. - 0.6 * u) + 0.02) * mild;
                let a = circle(turn + 2.2 * u);
                t.start + (t.side * a.x + t.over * a.y) * q + t.dir * (0.10 * u)
            });
        }
        let lit = lit * hold.palm();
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

    /// Contact light on the character a Heal has reached.
    pub(crate) fn heal_touch(&mut self, id: usize, state: &Snapshot, intensity: f32) {
        let since = self.ticks(state.tick.saturating_sub(state.actors[id].heal_start)) * DT;
        self.character_light[id] = CONTACT.extend(intensity * smooth(since / 0.2)).to_array();
    }

    /// Light behind the body, shaped by its pose. The character always stands in front of it.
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

    /// A few broad ribbons and motes climbing over a body healed by Mend or Revive.
    fn soft_body(&mut self, body: Body, time: f32, amount: f32, gold: bool, up: f32, rank: Rank) {
        let mild = rank.mild();
        let breathe = 0.92 + 0.08 * (time * 2.2).sin();
        let (light, tones) = if gold {
            (GILT, [STRAW, AMBER, STRAW.lerp(LEAF, 0.6)])
        } else {
            (GLOW, [SPRING, LEAF, SPRING.lerp(BRIGHT, 0.4)])
        };
        let c = light.extend(0.62 * amount * breathe);
        let chest = body.chest() - self.cam.eye * 0.3;
        let (x, y) = (self.cam.right * 1.0 * mild, self.cam.up * 1.15 * mild);
        self.card(chest, x, y, c, 12., 0.);
        let n = rank.more(3, 1);
        for i in 0..n {
            let s = (time * 0.42 + i as f32 / n as f32 + 0.1 * rand(i)).fract();
            let (span, turn) = (0.62, i as f32 * 2.4 + time * 0.35);
            let swell = 1.20 + 0.25 * rand(i + 4) + 0.2 * (rank.size - 1.);
            let a = 0.62 * amount * smooth(hump(s) * 1.8);
            self.breath_ribbon(
                i as f32 * 3.1,
                tones[i % 3],
                |u| {
                    let v = s * (1. + span + up) - span * (1. - u);
                    body.wrap(i, v, turn + 3.6 * v, swell) + UP * (v - 1.).max(0.)
                },
                |_| (a, 0.12 * mild),
            );
        }
        for i in 0..rank.more(5, 3) {
            let s = (time * (0.30 + 0.16 * rand(i + 70)) + rand(i * 13)).fract();
            let swell = 1.35 + 0.45 * rank.size * rand(i);
            let p =
                body.wrap(i, s, i as f32 * 2.4 + 2. * s, swell) + UP * (0.40 * rank.size * s * s);
            let r = 0.050 + 0.030 * rand(i * 17);
            let turn = i as f32 + 2.5 * s;
            self.breath_leaf(p, r, turn, tones[i % 3], 0.85 * amount * hump(s));
        }
    }

    /// Wisps, hairs and motes climbing over a body on a held Heal.
    fn breath_body(&mut self, body: Body, time: f32, amount: f32, rank: Rank) {
        let up = 0.35 * (rank.n - 1) as f32;
        let hot = BRIGHT;
        let tone = |i: usize| [SPRING, LEAF, SPRING.lerp(BRIGHT, 0.4)][i % 3];
        let mild = rank.mild();
        let breathe = 0.92 + 0.08 * (time * 2.2).sin();
        self.breath_aura(
            body,
            GLOW,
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

    /// The character being healed, by any source.
    pub(crate) fn heal_glow(&mut self, id: usize, state: &Snapshot) {
        let Some(body) = Body::of(state, id) else {
            return;
        };
        let a = &state.actors[id];
        let at = pos(a.at, 0.03);
        let rank = Rank::of(a.heal_power);
        let since = self.ticks(state.tick.saturating_sub(a.heal_start)) * DT;
        let mut amount = smooth(self.left(a.heal) / 0.6) * smooth(since / 0.4);
        for c in state.play.iter().flat_map(|p| &p.cues) {
            // A revived character keeps their gold until it thins out.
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
        // A strong beam from close by needs the space between the two characters.
        let beam = |v: &&Effect| v.kind == Ray(Link) && v.direct == Some(id) && stream_contact(**v);
        let tight = state.effects.iter().filter(beam);
        let tight = tight
            .map(|v| crowd(self.thread(*v), Rank::of(v.stack)))
            .fold(0., f32::max);
        let amount = amount * (1. - 0.55 * tight);
        if a.heal_soft {
            self.soft_body(body, time, amount, false, 0.35 * (rank.n - 1) as f32, rank);
            return;
        }
        self.breath_body(body, time, amount, rank);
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

    /// `edge` marks the true reach. Without it the sheet dissolves outward.
    pub(crate) fn breath_sheet(
        &mut self,
        at: Vec3,
        r: f32,
        gold: bool,
        edge: bool,
        a: f32,
        age: f32,
    ) {
        let flag = |b: bool| f32::from(u8::from(b));
        self.card(
            at,
            Vec3::X * r,
            Vec3::Z * r,
            vec4(r, flag(gold), flag(!edge), a),
            132.,
            age,
        );
    }

    pub(crate) fn heal_wave(&mut self, v: Effect, state: &Snapshot) {
        let (fade, end) = (wave_fade(v), wave_end(v));
        if fade <= 0. {
            return;
        }
        let rank = Rank::of(v.stack);
        let (r, reach) = (v.radius(), REACH * rank.size);
        let revive = v.kind == Wave(Revive);
        let (mild, bold) = (rank.mild(), rank.bold());
        let full = (r / reach).min(1.);
        let (light, tones) = if revive {
            (GILT, [STRAW, AMBER, STRAW, AMBER, LEAF.lerp(STRAW, 0.25)])
        } else {
            let pale = SPRING.lerp(BRIGHT, 0.4);
            (GLOW, [SPRING, LEAF, pale, LEAF, SPRING])
        };
        self.wave_light(v.a, r, light * (0.30 * fade));
        self.glow(v.a, v.a, light * (0.16 * fade), 1.6 * mild);
        self.breath_sheet(pos(v.a, 0.05), r, revive, true, fade, v.age);
        // The front itself glows, just inside the true reach.
        self.weave(72, 137., 2., |u| {
            let d = pos(circle(TAU * u), 0.);
            let part = 0.5 + 0.5 * (TAU * u * 3. + v.age).sin() * (TAU * u * 5. - v.age).cos();
            let a = 0.17 * fade * smooth(r) * part;
            (
                pos(v.a, 0.10) + d * (r - 0.34 * bold),
                d * (0.46 * bold),
                light.extend(a),
                0.5,
            )
        });
        // At the end each ribbon runs into the nearest person it has healed, or into the ground.
        let healed: Vec<Vec3> = if end > 0. {
            let near = |i: &usize| {
                let a = &state.actors[*i];
                self.posed(*i) && a.heal > 0. && a.heal_soft && a.at.distance(v.a) <= reach
            };
            let ids = (0..state.actors.len()).filter(near);
            ids.filter_map(|i| Some((i, Body::of(state, i)?)))
                .map(|(i, body)| body.chest() + UP * (state.actors[i].lift - v.lift))
                .collect()
        } else {
            vec![]
        };
        let risen = smooth(full / 0.45);
        let n = rank.more(6, 2);
        for i in 0..n {
            let k = i * 47;
            let turn = lap(i, n, 3) + v.age * (0.30 + 0.16 * rand(k + 8));
            let span = (1.05 + 0.55 * rand(k + 1)) / mild;
            let lift =
                (if revive { 0.55 } else { 0.32 }) * (0.6 + 0.6 * rand(k + 3)) * mild * risen;
            let sweep = (0.7 + 1.0 * rand(k + 2)) * bold;
            let path = |u: f32| {
                let q = r - 0.32 * bold - 0.20 * rand(k + 5) - sweep * (1. - u).powf(1.6) * full;
                pos(
                    v.a + circle(turn + u * span) * q.max(0.),
                    0.14 + (0.25 + 0.75 * hump(u)) * lift,
                )
            };
            let middle = path(0.5);
            let goal = healed
                .iter()
                .copied()
                .min_by(|a, b| {
                    a.distance_squared(middle)
                        .total_cmp(&b.distance_squared(middle))
                })
                .filter(|g| g.distance(middle) < 2.9 * mild);
            // The leading end goes first and draws the rest after it.
            let gone = |u: f32| smooth(end * 1.7 - 0.7 * (1. - u));
            let wide = (0.23 + 0.09 * rand(k + 4)) * (0.4 + 0.6 * full) * bold;
            self.breath_ribbon(
                i as f32 * 1.7,
                tones[i % 5],
                |u| {
                    let (p, s) = (path(u), gone(u));
                    match goal {
                        Some(g) => p.lerp(g, s) + UP * (1.1 * s * (1. - s)),
                        None => p - UP * ((0.35 + lift) * s),
                    }
                },
                |u| {
                    let s = gone(u);
                    let a = 0.74 * smooth(full / 0.2) * (1. - s * s);
                    (a, wide * (1. - 0.55 * s))
                },
            );
        }
        // Three more unfold from the caster while the front runs out.
        let s = (v.age / 0.62).min(1.);
        for i in 0..3 {
            let turn = i as f32 * TAU / 3. + 0.7 * s;
            let far = (0.3 + 2.0 * smooth(s)) * mild;
            let a = 0.60 * hump(s);
            if a > 0.01 {
                self.breath_ribbon(
                    i as f32 * 2.3 + 0.7,
                    tones[i],
                    |u| {
                        let q = far * (0.35 + 0.65 * u);
                        pos(v.a + circle(turn + 1.3 * u) * q, 0.14 + 0.30 * hump(u) * s)
                    },
                    |_| (a, 0.19 * mild),
                );
            }
        }
        for i in 0..rank.more(9, 5) {
            let k = i * 71;
            let q = reach * (0.25 + 0.70 * rand(k + 5).sqrt());
            let since = (v.age - front_delay(q, reach)) / (0.8 + 0.5 * rand(k + 1));
            if since > 0. && since < 1. {
                let turn = i as f32 * 2.4 + 0.5 * since;
                let h = (0.12 + since * mild * if revive { 1.2 } else { 0.7 }) * (1. - 0.8 * end);
                let p = pos(v.a + circle(turn) * q, h);
                let size = 0.055 + 0.035 * rand(k + 3);
                let a = 0.85 * fade * hump(since);
                self.breath_leaf(p, size, turn + 2. * since, tones[i % 5], a);
            }
        }
        if !revive || v.age > REVIVE_TIME + DT {
            return;
        }
        for (id, at, since) in fallen(self, v, state) {
            let grown = smooth(since / 0.35);
            if let Some(body) = Body::of(state, id).filter(|_| grown > 0.) {
                let t = v.age / REVIVE_TIME;
                self.breath_fallen(body, pos(flat(at), 0.), id, grown, t, rank);
            }
        }
    }

    /// A fallen character under Revive. `t` reaches 1 on the tick they stand up.
    fn breath_fallen(&mut self, body: Body, at: Vec3, id: usize, grown: f32, t: f32, rank: Rank) {
        let near = smooth(t);
        self.glow(
            flat(at),
            flat(at),
            GILT * ((0.25 + 0.30 * near) * grown),
            1.2 * rank.mild(),
        );
        let n = rank.more(4, 1);
        for i in 0..n {
            // Light is drawn in along the ground, then runs over the body.
            let s = (t * 1.5 + i as f32 / n as f32).fract();
            let turn = i as f32 * 2.4 + id as f32;
            let a = 0.66 * grown * smooth(hump(s) * 1.6);
            self.breath_ribbon(
                i as f32 * 2.9,
                [STRAW, AMBER, STRAW, LEAF.lerp(STRAW, 0.25)][i % 4],
                |u| {
                    let q = (1.65 - 1.15 * s) * (1. - 0.35 * u) * rank.mild();
                    at + pos(circle(turn + 1.7 * u + s) * q, 0.12 + 0.25 * s * u)
                },
                |_| (a, 0.13 * rank.mild()),
            );
        }
        self.soft_body(
            body,
            t * 1.6 + 3.,
            grown * (0.40 + 0.60 * near),
            true,
            0.3 * near,
            rank,
        );
    }

    /// The moment a revived character stands.
    pub(crate) fn heal_rise(&mut self, cue: Cue, state: &Snapshot, power: u8) {
        let t = self.ticks(cue.age) * DT;
        let fade = smooth((0.95 - t) / 0.5);
        let Some(body) = Body::of(state, cue.owner).filter(|_| fade > 0.) else {
            return;
        };
        let rank = Rank::of(power);
        let (mild, bold) = (rank.mild(), rank.bold());
        // The light follows the character up and lingers where they stand.
        let at = flat(body.chest()).lerp(cue.at, 0.5);
        self.glow(
            at,
            at,
            GILT * (0.55 * fade + 0.55 * smooth(1. - t / 0.3)),
            1.5 * mild,
        );
        let root = pos(at, 0.);
        let r = (0.35 + 1.75 * smooth(t * 1.7)) * rank.size;
        let gone = smooth((0.62 - t) / 0.45);
        if gone > 0. {
            self.breath_sheet(root + UP * 0.055, r, true, false, 0.85 * gone, t + 2.);
        }
        // A soft shaft of light climbs behind them and thins away.
        let back = pos(flat(self.cam.eye).normalize_or_zero(), 0.) * -0.40;
        let tall = (1.5 + 0.8 * smooth(t * 1.6)) * mild;
        self.breath_glow(10, 0.95 * bold, GILT, 0.34 * fade * smooth(t * 12.), |u| {
            root + back + UP * (0.05 + tall * u)
        });
        // More power grows the column outward. The body itself keeps a light wrap.
        self.soft_body(body, 0.9 * t + 4.6, fade, true, 0.9, Rank::of(1));
        let n = rank.more(5, 2);
        for i in 0..n {
            // A loose column lifts with the character and opens above them.
            let k = i * 37;
            let s = (t * (1.0 + 0.4 * rand(k))).min(1.);
            let turn = lap(i, n, 11) + 1.4 * s;
            let wide = (0.12 + 0.05 * rand(k + 2)) * bold;
            let a = 0.66 * fade * smooth(t * 12.);
            self.breath_ribbon(
                i as f32 * 2.1,
                [STRAW, AMBER, STRAW, LEAF.lerp(STRAW, 0.25)][i % 4],
                |u| {
                    let q = (0.48 + 0.30 * s * u + 0.2 * rand(k + 3)) * rank.size;
                    let h = (1.9 * s) * (0.15 + 0.65 * rand(k + 1)) + 0.85 * u * (0.3 + s);
                    root + pos(circle(turn + 1.7 * u) * q, 0.12 + h * mild)
                },
                |_| (a, wide),
            );
        }
        for i in 0..rank.more(9, 5) {
            let k = i * 67;
            let s = (t * (0.8 + 0.8 * rand(k))).min(1.);
            let q = (0.45 + 0.6 * rand(k + 7) * s) * rank.size;
            let turn = i as f32 * 2.4 + s;
            let p = root + pos(circle(turn) * q, 0.2 + 2.3 * mild * s * rand(k + 8));
            let r = 0.055 + 0.035 * rand(k + 9);
            self.breath_leaf(p, r, turn + 2. * s, STRAW, 0.9 * fade * hump(s));
        }
    }
}
fn strand_steps(t: Thread) -> usize {
    (t.run * 9.).clamp(14., 72.) as usize
}
