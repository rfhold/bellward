//! The light of the teleport circles: what rises from them at all times, the ring round whoever
//! casts, an arrival, and a cast that breaks.
use super::{CIRCLES, CORE, PLATES, SIGILS, Seat, TABLETS};
use crate::{
    character::strokes::ease,
    draw::*,
    sim::{
        CueKind, Snapshot,
        play::{Cue, Play},
        teleport::Travel,
    },
    spells::healing::hump,
    world::ground::noise,
};
use glam::{Mat4, Vec2, Vec3, Vec4, vec2};
use std::f32::consts::TAU;

/// Ticks in which the light of an arrival, a departure and a broken cast goes out.
const CAME: f32 = 52.;
const LEFT: f32 = 40.;
const BROKE: f32 = 34.;

/// The light round somebody who casts.
struct Ring {
    at: Vec2,
    /// Which sigil.
    to: usize,
    radius: f32,
    /// From 0 to 1, of the ring and of the sigil in it.
    light: f32,
    sigil: f32,
    /// How high the light rises.
    high: f32,
    /// How far it has fallen apart.
    lost: f32,
}

/// The heart of a light of this color. Dark colors shine more and white shines less, so that every
/// sigil stands out from its stone by its outline alone.
fn pale(tone: Vec3) -> Vec3 {
    let heart = tone.lerp(Vec3::splat(tone.max_element()), 0.14);
    let gray = heart.dot(Vec3::new(0.21, 0.72, 0.07));
    heart * (1.3 * gray).clamp(0.48, 0.80) / gray
}

impl Frame {
    /// Everything that shines at the circles and round those who travel.
    pub(crate) fn teleports(&mut self, state: &Snapshot, play: &Play) {
        let casts = play.fighters.iter().zip(&state.actors);
        let casts = casts.filter_map(|(f, p)| Some((p.at, p.lift, f.travel?)));
        let casts: Vec<_> = casts.collect();
        let part = |t: &Travel| self.ticks(t.age) / t.span as f32;
        let done: Vec<f32> = casts.iter().map(|c| part(&c.2).min(1.)).collect();
        self.level(0.);
        for (i, c) in CIRCLES.iter().enumerate() {
            if self.underground || !self.shows(c.at, 4., 2.) {
                continue;
            }
            let coming = casts.iter().zip(&done).filter(|(t, _)| t.2.to == i);
            let mut more = coming.map(|(_, done)| 0.8 * done).fold(0., f32::max);
            for cue in &play.cues {
                if matches!(cue.kind, CueKind::Teleport(to) if usize::from(to) == i) {
                    more = more.max(1.5 * (1. - ease(0., CAME, self.ticks(cue.age))));
                }
            }
            // The sigil in the floor gives way to that of somebody who casts on it.
            let above = casts.iter().zip(&done);
            let above = above.filter(|(t, _)| t.2.to != i && t.0.distance(c.at) < 2.2);
            let less = above
                .map(|(_, done)| ease(0., 0.2, *done))
                .fold(0., f32::max);
            self.circle_light(i, more, 1. - 0.85 * less);
        }
        for ((at, lift, t), done) in casts.into_iter().zip(done) {
            let full = play.light(&t);
            self.level(lift);
            if self.covered(at, lift) || !self.shows(at, full + 1., 2.) {
                continue;
            }
            self.ring_of_light(Ring {
                at,
                to: t.to,
                radius: full * (0.3 + 0.7 * ease(0., 0.28, done)),
                light: 0.35 + 0.65 * done,
                sigil: ease(0., 0.75, done),
                high: 0.12 + 1.0 * done * done,
                lost: 0.,
            });
        }
        for cue in &play.cues {
            match cue.kind {
                CueKind::Teleport(to) => self.travelled(cue, usize::from(to)),
                CueKind::TeleportBroke(to) => self.broken_ring(cue, usize::from(to)),
                _ => {}
            }
        }
        self.level(0.);
    }
    /// The light in the stones of one circle, `more` than on a quiet day.
    fn circle_light(&mut self, i: usize, more: f32, middle: f32) {
        let (at, tone, time) = (CIRCLES[i].at, rgb(CIRCLES[i].color), self.time);
        let calm = 0.72 + 0.06 * (time * 0.8 + i as f32).sin();
        for p in &PLATES[i] {
            let seat = p.seat();
            if seat.out().dot(self.cam.eye) < 0.05 {
                continue;
            }
            let floor = seat.out().y > 0.9;
            // Small sigils need more light to be seen from afar.
            let level = if floor { calm * middle } else { calm + 0.12 };
            let level = level + 0.55 * more * if floor { middle } else { 1. };
            self.sigil(i, seat, level);
            if floor {
                self.rising(i, seat, 0.55 + 0.8 * more, 0.15 * level);
                self.motes(i, seat, 0.8 + 0.7 * more, level * 0.6);
            }
        }
        self.glow(at, at, tone * (0.20 + 0.45 * more), 2.6 + more);
    }
    /// A sigil that shines out of its grooves, or from the ground if it is not cut into anything.
    fn sigil(&mut self, i: usize, seat: Seat, level: f32) {
        if level < 0.01 {
            return;
        }
        let (sigil, time) = (&SIGILS[i], self.time);
        let tone = rgb(CIRCLES[i].color);
        let (deep, pale) = (tone * 0.55, pale(tone));
        let waver = |p: Vec3| {
            let q = vec2(p.x + 0.7 * p.y, p.z - 0.4 * p.y) * 2.6;
            0.74 + 0.5 * noise(q + vec2(time * 0.13, -time * 0.21))
        };
        // An edge narrower than a pixel would break into dots. There the light is even instead.
        let pixel = self.cam.width / 1600.;
        let edge = CORE * seat.size * seat.out().dot(self.cam.eye).abs() / pixel;
        let fine = ease(0.4, 0.85, edge);
        let cut = seat.deep > 0.;
        let spill = if cut { &sigil.spill_cut } else { &sigil.spill };
        for s in spill.iter().flatten().filter(|_| fine > 0.) {
            let p = seat.at(s.at, -0.003);
            let c = tone.extend(0.34 * fine * s.light * level.min(1.4) * waver(p));
            self.fx.push(Vertex::new(p, c, 2., 0., 0., 0.));
        }
        // A groove has a dark edge. On the ground the light only thins out, and the ground shows.
        // Light at the bottom of a groove would be cut off hard by the near edge.
        for s in sigil.light.iter().flatten() {
            let p = seat.at(s.at, -0.003);
            let (some, light) = (level * waver(p), 0.8 + (s.light - 0.8) * fine);
            let c = deep.lerp(pale, light * some.min(1.)) * (0.45 + 0.55 * some);
            let a = if cut {
                (1.7 * light).min(1.) * (0.35 + 0.65 * some).min(0.96)
            } else {
                (0.34 + 0.40 * light) * (0.2 + 0.8 * some).min(1.05)
            };
            self.fx
                .push(Vertex::new(p, c.extend(a * level.min(1.)), 2., 0., 0., 0.));
        }
    }
    /// Light that stands over the strokes of a sigil and fades upward.
    fn rising(&mut self, i: usize, seat: Seat, high: f32, strong: f32) {
        let (tone, time) = (rgb(CIRCLES[i].color), self.time);
        let wide = 0.085 * seat.size;
        for p in SIGILS[i].rims.iter().flatten() {
            let p = seat.at(*p, 0.);
            let q = vec2(p.x, p.z) * 3.1;
            let some = noise(q + vec2(time * 0.35, time * 0.22));
            let tall = high * (0.45 + 0.9 * noise(q * 0.7 - vec2(0., time * 0.3)));
            self.beam_up(p, wide, tall, tone.extend(strong * (0.35 + some)));
        }
    }
    /// Soft light that stands on the ground, without an edge anywhere.
    fn beam_up(&mut self, p: Vec3, wide: f32, tall: f32, c: Vec4) {
        if c.w > 0.004 {
            let (right, up) = (self.cam.right * wide, UP * tall);
            self.panel(
                [p - right, p + right, p + up + right, p + up - right],
                c,
                137.,
                0.,
            );
        }
    }
    /// A sheet of light between two lines, each with the light at its points.
    fn veil(&mut self, a: &[(Vec3, f32)], b: &[(Vec3, f32)], tone: Vec3) {
        let corner = |(p, a): (Vec3, f32)| Vertex::new(p, tone.extend(a), 2., 0., 0., 0.);
        for (a, b) in a.windows(2).zip(b.windows(2)) {
            let [p, q, r, s] = [a[0], b[0], b[1], a[1]].map(corner);
            self.fx.extend([p, q, r, p, r, s]);
        }
    }
    /// Slow specks of light over a sigil.
    fn motes(&mut self, i: usize, seat: Seat, high: f32, strong: f32) {
        let tone = pale(rgb(CIRCLES[i].color));
        let rims = &SIGILS[i].rims;
        for k in 0..7 {
            let turn = self.time / (3.4 + 1.8 * rand(k + 40 * i)) + rand(k + 7);
            let (u, seed) = (turn.fract(), turn as usize % 97 * 31 + k * 5 + i);
            let rim = &rims[seed % rims.len()];
            let from = rim[(rand(seed) * rim.len() as f32) as usize % rim.len()];
            let sway = 0.05 * (turn * 9. + k as f32).sin();
            let p = seat.at(from, 0.) + seat.right * sway + seat.out() * high * u;
            let (r, a) = (0.012 + 0.012 * rand(seed + 3), strong * hump(u));
            self.halo(p, r * 5., tone.extend(0.16 * a));
            self.speck(p, r, tone.extend(0.85 * a));
        }
    }
    fn speck(&mut self, p: Vec3, r: f32, c: Vec4) {
        self.card(p, self.cam.right * r, self.cam.up * r, c, 121., -1.);
    }

    fn ring_of_light(&mut self, ring: Ring) {
        let Ring {
            at,
            to,
            radius: r,
            light,
            high,
            lost,
            ..
        } = ring;
        let (tone, time) = (rgb(CIRCLES[to].color), self.time);
        let (heart, wide) = (pale(tone), r > 2.);
        let some = |a: f32, k: f32| noise(circle(a) * 1.6 * r.sqrt() + vec2(time * 0.4, k));
        // The ground within shines toward the ring, and light stands on the line.
        let turns = 56;
        let rows: Vec<_> = (0..=turns)
            .map(|k| {
                let a = k as f32 / turns as f32 * TAU;
                let p = |far: f32| pos(at + circle(a) * r * far, 0.014);
                let glow = light * (0.55 + 0.75 * some(a, 3.)) * (1. - lost);
                [(p(0.45), 0.), (p(0.96), 0.17 * glow), (p(1.13), 0.)]
            })
            .collect();
        for w in rows.windows(2) {
            self.veil(&w[0], &w[1], tone);
        }
        // So close that they are one light also where they stand behind each other.
        let n = (r * 28.) as usize;
        for k in 0..n {
            let a = (k as f32 + 0.6 * rand(k)) / n as f32 * TAU;
            let tall = high * (0.5 + 0.9 * some(a, 11.));
            let glow = 0.17 * light * (0.3 + some(a, 5.)) * (1. - lost);
            let p = pos(at + circle(a) * r, 0.);
            self.beam_up(p, 0.14 + 0.04 * r, tall, tone.extend(glow));
        }
        // Broad strokes that follow each other round it, a wide faint one under each bright one.
        let n = if wide { 6 } else { 4 };
        for k in 0..2 * n {
            let (seed, faint) = (k * 17 + to * 5, k % 2 == 0);
            let pace = if faint { 0.24 } else { 0.42 };
            let from = ((k / 2) as f32 + 0.5 * rand(seed)) / n as f32 * TAU + time * pace;
            let run = TAU / n as f32 * (1.2 + 0.4 * rand(seed + 1)) * (1. - 0.5 * lost);
            let drift = 1. + lost * (0.08 + 0.2 * rand(seed + 2));
            let (broad, a) = if faint {
                (0.17 + 0.08 * rand(seed + 3), 0.34)
            } else {
                (0.075 + 0.05 * rand(seed + 3), 0.78)
            };
            let broad = broad * if wide { 1.6 } else { 1. };
            let c = if faint { tone } else { heart };
            let a = a * light * (0.75 + 0.25 * rand(seed + 4)) * (1. - lost);
            let off = 0.04 * (rand(seed + 6) - 0.5);
            self.weave(28, 170., rand(seed + 5) * 9., |u| {
                let d = pos(circle(from + run * u), 0.);
                let far = r * drift * (1. + off + 0.018 * (u * 4. + k as f32).sin());
                let w = d * broad * (0.15 + 0.85 * hump(u.powf(0.8)));
                (pos(at, 0.02 + 0.12 * lost) + d * far, w, c.extend(a), u)
            });
        }
        // Later others climb over it.
        let climb = ease(0.45, 1., light) * (1. - lost);
        for k in 0..if climb > 0.02 { n + 2 } else { 0 } {
            let seed = k * 23 + to * 3 + 60;
            let turn = time * (0.5 + 0.2 * rand(seed)) + rand(seed + 1);
            let u0 = turn.fract();
            let from = rand(seed + turn as usize % 89 * 7) * TAU + time * 0.5;
            let run = 1.5 / r.sqrt();
            let path = |u: f32| {
                let h = 0.06 + high * (0.8 * u0 + 0.3 * u);
                pos(at, h) + pos(circle(from + u * run), 0.) * r * (1. + 0.05 * u0)
            };
            let a = 0.75 * climb * hump(u0);
            self.breath_ribbon(rand(seed + 2) * 9., heart, path, |u| {
                (a * hump(u), 0.06 + 0.022 * r)
            });
        }
        // A little toward the viewer, so that the caster hides less of it.
        let near = pos(flat(self.cam.eye).normalize(), 0.);
        let seat = Seat {
            middle: pos(at, 0.016) + near * r * 0.13,
            right: near.cross(-UP),
            up: -near,
            size: r * 1.30,
            deep: 0.,
        };
        let shown = ring.sigil * (1. - ease(0., 0.6, lost));
        self.sigil(to, seat, 0.95 * shown);
        self.rising(to, seat, 0.2 + 0.5 * high, 0.13 * shown);
        self.motes(to, seat, 0.5 + high, light * (1. - lost));
        let glow = light * (1. - lost);
        self.glow(at, at, tone * 0.75 * glow, r * 1.15);
    }
    /// The sigil on a tablet in the hands of somebody who casts.
    pub(crate) fn tablet_light(&mut self, t: &Travel, held: Mat4) {
        let done = (self.ticks(t.age) / t.span as f32).min(1.);
        let own = &TABLETS[t.to];
        let seat = Seat {
            middle: held.transform_point3(own.middle),
            right: held.transform_vector3(own.right),
            up: held.transform_vector3(own.up),
            ..*own
        };
        self.sigil(t.to, seat, ease(0., 0.5, done) * (0.8 + 0.5 * done));
        let tone = rgb(CIRCLES[t.to].color);
        self.halo(seat.middle, 0.14 + 0.16 * done, tone.extend(0.5 * done));
    }
    /// Somebody who has gone from one place to another.
    fn travelled(&mut self, cue: &Cue, to: usize) {
        let (age, tone) = (self.ticks(cue.age), rgb(CIRCLES[to].color));
        let left = 1. - ease(0., CAME, age);
        self.character_light[cue.owner] = tone.lerp(Vec3::ONE, 0.25).extend(0.5 * left).to_array();
        for (at, lift, span) in [(cue.at, cue.lift, CAME), (cue.end, cue.height, LEFT)] {
            self.level(lift);
            if age > span || self.covered(at, lift) || !self.shows(at, 5., 3.) {
                continue;
            }
            let t = age / span;
            self.pillar(at, tone, t, cue.owner);
            // One light for all that go together.
            if cue.amount > 0. {
                let gone = at == cue.end;
                let from = if gone { cue.amount } else { 1.1 };
                let end = if gone { cue.amount * 0.72 } else { 2.75 };
                self.ring_of_light(Ring {
                    at,
                    to,
                    radius: from + (end - from) * ease(0., 0.8, t),
                    light: (1. - t).powf(1.4),
                    sigil: if gone { 1. - ease(0., 0.7, t) } else { 0. },
                    high: 1.1 + 0.9 * t,
                    lost: ease(0.35, 1., t) * 0.8,
                });
            }
        }
    }
    /// What is left for a moment where somebody stood, or stands now.
    fn pillar(&mut self, at: Vec2, tone: Vec3, t: f32, id: usize) {
        let a = (1. - t).powi(2);
        let (right, up) = (self.cam.right, UP);
        for k in 0..5 {
            let seed = id * 13 + k;
            let off =
                right * (rand(seed) - 0.5) * 0.55 + self.cam.eye * (rand(seed + 5) - 0.5) * 0.3;
            let high = 0.75 + 0.5 * rand(seed + 9) + 0.5 * t;
            let p = pos(at, high * 0.86) + off;
            let c = tone.lerp(pale(tone), rand(seed + 2)).extend(0.42 * a);
            self.card(
                p,
                right * (0.13 + 0.12 * rand(seed + 3)),
                up * high,
                c,
                137.,
                0.,
            );
        }
        for k in 0..9 {
            let seed = id * 29 + k * 3;
            let d = circle(rand(seed) * TAU) * (0.15 + 0.45 * rand(seed + 1) + 0.3 * t);
            let p = pos(
                at + d,
                0.2 + 1.5 * rand(seed + 2) + t * (0.4 + rand(seed + 4)),
            );
            self.speck(p, 0.016 + 0.014 * rand(seed + 5), pale(tone).extend(a));
        }
    }
    fn broken_ring(&mut self, cue: &Cue, to: usize) {
        let t = self.ticks(cue.age) / BROKE;
        self.level(cue.lift);
        if t >= 1. || self.covered(cue.at, cue.lift) || !self.shows(cue.at, 5., 2.) {
            return;
        }
        let done = cue.shown;
        self.ring_of_light(Ring {
            at: cue.at,
            to,
            radius: cue.amount * (0.3 + 0.7 * ease(0., 0.28, done)),
            light: (0.35 + 0.65 * done) * (1. - 0.3 * t),
            sigil: ease(0., 0.75, done),
            high: (0.12 + done * done) * (1. - t),
            lost: ease(0., 1., t),
        });
    }
}
