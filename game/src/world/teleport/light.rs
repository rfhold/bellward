//! The light of the teleport circles: what rises from them at all times, the ring round whoever
//! casts, an arrival, and a cast that breaks.
use super::{CIRCLES, CORE, PLATES, SIGILS, Seat, TABLETS, rings};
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
    /// Whoever stands within this comes along. 0 leaves the edge out.
    reach: f32,
    /// How much of the cast is done.
    done: f32,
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
        for (i, c) in rings().iter().enumerate() {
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
                reach: full,
                done,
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
    /// Light and clear mist that rise out of the sigil round whoever casts. It fills the ground as far as
    /// the cast takes people along, and gets denser and higher until it is done.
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
        let (heart, here) = (pale(tone), 1. - lost);
        let gray = Vec3::splat(heart.dot(Vec3::new(0.21, 0.72, 0.07)) * 0.80);
        let heart = heart.lerp(gray, smoothly(lost * 2.5));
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
        self.sigil(to, seat, 1.05 * shown);
        self.rising(to, seat, 0.25 + 0.6 * high, 0.20 * shown);
        self.motes(to, seat, 0.5 + high, light * (1. - 2. * lost).max(0.));
        self.glow(
            at,
            at,
            tone * 0.62 * light * (1. - 1.6 * lost).max(0.),
            r * 1.15,
        );
        self.edge(&ring, heart);
        // Inside it only a breath of mist lies on the stones. It stays off the body and the legs.
        let body = pos(at, 0.75);
        let n = (7. * r).clamp(8., 30.) as usize;
        for i in 0..n {
            let k = to * 71 + i * 61;
            let pace = time * (0.16 + 0.12 * rand(k)) + rand(k + 1);
            let (k, u) = (k + pace as usize % 64 * 1301, pace.fract());
            let d = circle(TAU * rand(k + 2) + 0.3 * u);
            let far = r * (0.35 + 0.55 * rand(k + 3).sqrt());
            let half = (0.20 + 0.14 * rand(k + 6)) * r.powf(0.30);
            let p = pos(at + d * far, 0.05 + 0.06 * here);
            let cover =
                0.20 * light * (1. - lost * lost) * smoothly(u * 3.) * smoothly((1. - u) * 3.);
            self.wafts(
                k,
                p,
                [d.perp() * half * 1.5, d * half],
                0.05,
                heart,
                cover,
                body,
            );
        }
        // A little of it climbs from the strokes of the sigil, past the traveller and not before them.
        let rims = &SIGILS[to].rims;
        let n = (3. + 13. * light * light) as usize;
        for i in 0..n {
            let k = to * 97 + 5000 + i * 73;
            let pace = time * (0.45 + 0.35 * rand(k) + 0.25 * light) + rand(k + 1);
            let (k, u) = (k + pace as usize % 64 * 1733, pace.fract());
            let rim = &rims[k % rims.len()];
            let from = rim[(rand(k + 2) * rim.len() as f32) as usize % rim.len()];
            let from = flat(seat.at(from, 0.)) - at;
            let d = from * (0.62 / from.length().max(0.2)).max(1.);
            let tall = (0.25 + 1.15 * high.min(1.4)) * (0.6 + 0.5 * rand(k + 4));
            let p = pos(at + d, 0.06 + tall * u * (1. - smoothly(lost * 1.4)));
            let way = UP * 0.9 + pos(from.perp().normalize_or_zero(), 0.) * 0.45;
            let half = (0.13 + 0.10 * rand(k + 5)) * (0.8 + 0.5 * u);
            let c = heart * (1.05 - 0.35 * u);
            let cover = 0.34 * light.sqrt() * (1. - lost * lost);
            self.vapor(k, p, way, [half, 2.1], u, c, cover, Some(body));
        }
    }
    /// How far a cast takes people along: light on the stones and a low drift of torn mist that stand still
    /// right at the edge and thin out inward, in uneven pieces with gaps. They come up one after the other, and
    /// the light over them gets taller until it is done.
    fn edge(&mut self, ring: &Ring, heart: Vec3) {
        let (at, r, lost) = (ring.at, ring.reach, ring.lost);
        if r <= 0. {
            return;
        }
        let (tone, time) = (rgb(CIRCLES[ring.to].color), self.time);
        let step = 0.36 * r.powf(0.35);
        let n = (TAU * r / step).round() as usize;
        let sinks = 1. - smoothly(lost * 1.3);
        for i in 0..n {
            let k = ring.to * 389 + 9000 + i * 97;
            if rand(k) < 0.13 {
                continue;
            }
            let there = smoothly((ring.done - 0.16 * rand(k + 1)) * 9. + 0.15);
            let calm = 0.88 + 0.12 * (time * (0.8 + 0.6 * rand(k + 2)) + TAU * rand(k + 3)).sin();
            let strong = there * calm * ring.light.sqrt() * (0.55 + 0.45 * rand(k + 4));
            let a = TAU * (i as f32 + 0.9 * (rand(k + 5) - 0.5)) / n as f32;
            let half = step * (0.42 + 0.55 * rand(k + 6));
            let deep = (0.26 + 0.34 * rand(k + 7)) * r.powf(0.25);
            // The light on the stones: brightest right inside the edge, and nothing a little further in.
            const PARTS: usize = 6;
            let shine = strong * (1. - 2. * lost).max(0.);
            let row = |v: usize| {
                let u = v as f32 / PARTS as f32;
                let d = circle(a + half * (2. * u - 1.) / r);
                let some = 0.35 + 1.1 * noise((at + d * r) * 5.3);
                let ends = (4. * u * (1. - u)).max(0.).sqrt();
                let c = heart.extend(0.62 * shine * some.min(1.15) * ends);
                let inner = deep * (0.5 + 0.7 * rand(k + 20 + v)) * (0.35 + 0.65 * ends);
                [
                    (r + 0.05, c.truncate().extend(0.)),
                    (r - 0.05 - 0.05 * rand(k + 30 + v), c),
                    (r - 0.05 - 0.5 * inner, c * glam::vec4(1., 1., 1., 0.42)),
                    (r - 0.05 - inner, c.truncate().extend(0.)),
                ]
                .map(|(far, c)| Vertex::new(pos(at + d * far, 0.022), c, 2., 0., 0., 0.))
            };
            for v in 0..PARTS {
                let (p, q) = (row(v), row(v + 1));
                for j in 0..3 {
                    self.fx
                        .extend([p[j], q[j], p[j + 1], q[j], q[j + 1], p[j + 1]]);
                }
            }
            let d = circle(a);
            let tall = (0.16 + 0.85 * ring.high) * (0.45 + 0.85 * rand(k + 8)) * sinks;
            for s in [-0.5, 0.5] {
                let p = pos(at + circle(a + s * half / r) * (r - 0.05), 0.02);
                self.beam_up(p, 0.95 * half, tall, tone.extend(0.21 * shine));
            }
            // The mist leans against the edge from inside. On the far side it stands up away from the viewer.
            let high = (0.13 + 0.10 * rand(k + 9))
                * (0.9 + 0.5 * ring.high.min(1.2))
                * (0.35 + 0.65 * sinks);
            let back = if d.dot(flat(self.cam.eye)) < 0. {
                1.
            } else {
                -1.
            };
            let long = d.perp() * (half * (1.3 + 0.5 * rand(k + 10)));
            let cover = 0.50 * strong * (1. - lost * lost);
            let p = pos(at + d * (r - 0.55 * high), 0.05 + 0.55 * high);
            let away = pos(at, 0.75);
            self.wafts(
                k + 40,
                p,
                [long, d * (back * high)],
                0.75 * high,
                heart,
                cover,
                away,
            );
        }
    }
    /// A low torn piece of the mist of a Heal in the color of a circle. `lies` are its halves on the ground.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn wafts(
        &mut self,
        k: usize,
        at: Vec3,
        lies: [Vec2; 2],
        high: f32,
        c: Vec3,
        cover: f32,
        body: Vec3,
    ) {
        if cover < 0.012 {
            return;
        }
        let mut p = self.balm(k, at, lies[1].length(), 1.05, 0.);
        p.show += 0.25;
        (p.x, p.y) = (pos(lies[0], 0.), pos(lies[1], high));
        (p.tint, p.cover, p.worn, p.deep) = (c, cover.min(1.), 0.26, 0.03);
        (p.hollow, p.open) = (body, 0.52);
        self.gas(p);
    }
    /// One torn piece of clear mist with the light of a sigil in it.
    #[allow(clippy::too_many_arguments)]
    fn vapor(
        &mut self,
        k: usize,
        at: Vec3,
        way: Vec3,
        size: [f32; 2],
        u: f32,
        c: Vec3,
        cover: f32,
        body: Option<Vec3>,
    ) {
        let cover = cover * smoothly(u * 4.) * (1. - u * u);
        if cover < 0.015 {
            return;
        }
        // The mist of a Heal in the color of the circle. What climbs is tall, what creeps is flat.
        let half = 1.45 * size[0];
        let rises = way.normalize_or(UP).y.abs();
        let mut p = self.balm(k, at, half, 1.25 - 0.55 * u, 0.);
        p.show += 0.25;
        p.x = self.cam.right * (half * (1.45 - 0.60 * rises));
        p.y = self.cam.up * (half * (0.75 + 0.70 * rises));
        (p.tint, p.cover, p.worn) = (c, cover.min(1.), 0.26 + 0.45 * u);
        if let Some(body) = body {
            (p.hollow, p.open) = (body, 0.52);
        }
        self.gas(p);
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
    /// Somebody who has gone from one place to another. Where they were the mist shoots up and is gone,
    /// where they are now it comes down over them and runs out over the ground.
    fn travelled(&mut self, cue: &Cue, to: usize) {
        let (age, tone) = (self.ticks(cue.age), rgb(CIRCLES[to].color));
        let heart = pale(tone);
        let left = 1. - ease(0., CAME, age);
        self.character_light[cue.owner] = tone.lerp(Vec3::ONE, 0.25).extend(0.5 * left).to_array();
        for (at, lift, span, gone) in [
            (cue.at, cue.lift, CAME, false),
            (cue.end, cue.height, LEFT, true),
        ] {
            self.level(lift);
            if age > span || self.covered(at, lift) || !self.shows(at, 5., 3.) {
                continue;
            }
            let (t, seed) = (age / span, cue.owner * 131 + usize::from(gone) * 7001);

            for i in 0..26 {
                let k = seed + i * 79;
                let u = (age - 9. * rand(k).powi(2)) / (span * (0.35 + 0.4 * rand(k + 1)));
                if !(0. ..1.).contains(&u) {
                    continue;
                }
                let (d, run) = (circle(TAU * rand(k + 2)), 1. - (1. - u).powi(3));
                let (p, way, half) = if gone {
                    // A narrow torn column that pulls itself up and out of the picture.
                    let d = d * (0.34 * rand(k + 3) * (1. - 0.6 * run));
                    let high = 0.1 + 1.5 * rand(k + 4) + 2.3 * run;
                    (
                        pos(at + d, high),
                        UP + pos(d * 0.3, 0.),
                        0.13 + 0.10 * rand(k + 5),
                    )
                } else if i < 11 {
                    // Down along the body.
                    let d = d * (0.30 + 0.22 * rand(k + 3));
                    let high = (1.9 * (1. - run) + 0.25) * (0.5 + 0.6 * rand(k + 4));
                    (
                        pos(at + d, high),
                        pos(d * 0.5, 0.) - UP,
                        0.13 + 0.09 * rand(k + 5),
                    )
                } else {
                    // And out over the ground.
                    let far = 0.25 + (0.7 + 1.1 * rand(k + 3)) * run;
                    let way = pos(d + d.perp() * (0.6 * (rand(k + 4) - 0.5)), 0.08);
                    (
                        pos(at + d * far, 0.10 + 0.10 * u),
                        way,
                        0.15 + 0.13 * rand(k + 5),
                    )
                };
                let long = if gone { 3.0 } else { 2.0 };
                let c = heart.lerp(tone, 0.5 * rand(k + 6)) * (1.25 - 0.45 * u);
                let cover = if gone { 0.36 } else { 0.42 };
                self.vapor(
                    k,
                    p,
                    way,
                    [half * (0.75 + 0.5 * u), long],
                    u,
                    c,
                    cover,
                    None,
                );
            }
            // One light for all that go together.
            if cue.amount > 0. {
                let r = if gone { cue.amount } else { 1.5 };
                self.ring_of_light(Ring {
                    at,
                    reach: if gone { r } else { 0. },
                    done: 1.,
                    to,
                    radius: r,
                    light: (1. - t).powf(1.6),
                    sigil: if gone { 1. - ease(0., 0.7, t) } else { 0. },
                    high: if gone { 1.2 + 1.2 * t } else { 0.25 },
                    lost: if gone { 0. } else { 0.3 * t },
                });
            }
        }
    }
    /// A cast that breaks: the sigil goes out at once, and what had gathered loses its light and sinks.
    fn broken_ring(&mut self, cue: &Cue, to: usize) {
        let age = self.ticks(cue.age);
        let t = age / BROKE;
        self.level(cue.lift);
        if t >= 1. || self.covered(cue.at, cue.lift) || !self.shows(cue.at, 5., 2.) {
            return;
        }
        let done = cue.shown;
        // It gutters twice and is out. What stood there goes gray and sinks.
        let gutter = (1. - age / 13.).max(0.) * if (4. ..7.).contains(&age) { 0.25 } else { 1. };
        self.ring_of_light(Ring {
            at: cue.at,
            reach: cue.amount,
            done,
            to,
            radius: cue.amount * (0.3 + 0.7 * ease(0., 0.28, done)),
            light: 0.35 + 0.65 * done,
            sigil: ease(0., 0.75, done) * gutter,
            high: 0.12 + done * done,
            lost: t,
        });
    }
}
fn smoothly(t: f32) -> f32 {
    ease(0., 1., t)
}
