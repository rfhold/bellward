//! Held area spells after their first burst: one calm field, and a swell in it for every wave.
//! Shader kinds 172 and 173; the rest comes from frost, healing and lightning.
use crate::{
    draw::*,
    sim::{
        BURST_RADIUS, DT, Effect, Kind::Wave, NOVA_RADIUS, Snapshot, Spell::*, memory::Field, rules,
    },
    spells::{
        beam::{PINK, smooth},
        frost,
        healing::{self, AMBER, BRIGHT, GILT, GLOW, LEAF, SPRING, STRAW, hump},
        lance::marks,
    },
};
use glam::{Vec2, Vec3, vec4};
use std::f32::consts::{PI, TAU};

const BLUE: Vec3 = Vec3::new(0.003, 0.38, 1.45);
/// Ticks after the first burst at which the field of Frost takes over the ice on the ground.
const TAKES_OVER: f32 = 45.;

/// A field as one picture shows it.
struct Hold<'a> {
    f: &'a Field,
    at: Vec2,
    reach: f32,
    level: usize,
    /// How much of it is there, 0 to 1, and how far it has ended.
    amount: f32,
    gone: f32,
    /// Ticks it has been held.
    on: f32,
    seed: usize,
    /// Place and radius of the running swell. Past the reach it dies away.
    swell: Option<(Vec2, f32)>,
}

/// Ticks of the first burst after which the field shows, and how long it takes to come in.
fn opening(f: &Field) -> (f32, f32) {
    match f.spell {
        Nova => (13., 26.),
        Burst => (9., 22.),
        Revive => (44., 34.),
        _ => (60., 38.),
    }
}
/// Seconds until the last of it is gone.
fn ending(f: &Field) -> f32 {
    match f.spell {
        Nova => 0.42,
        Burst => 0.34,
        _ => 0.58,
    }
}
/// Full reach of the first burst.
fn full(f: &Field) -> f32 {
    let base = match f.spell {
        Nova => NOVA_RADIUS,
        Burst => BURST_RADIUS,
        Flash => frost::REACH,
        _ => healing::REACH,
    };
    base * crate::sim::size(f.stack)
}
/// Whether a held field has taken over the ground of this Frost.
pub(crate) fn settled(state: &Snapshot, v: Effect) -> bool {
    let fields = state.play.iter().flat_map(|p| &p.memory.fields);
    fields
        .filter(|f| f.spell == Flash && (f.owner, f.born) == (v.owner, v.born))
        .any(|f| (f.since - f.end) as f32 - state.lag > TAKES_OVER)
}
/// 1 at a fresh hit, unsteady while it dies.
fn flicker(age: f32, seed: usize) -> f32 {
    let beat = rand(seed + (age / 2.) as usize * 31);
    (1. - age / 17.).max(0.) * (0.35 + 0.65 * beat)
}

impl Frame {
    pub(crate) fn fields(&mut self, state: &Snapshot) {
        let Some(play) = &state.play else { return };
        for f in &play.memory.fields {
            if !self.show_cast(f.at, f.lift) {
                continue;
            }
            let end = self.ticks(f.end);
            let on = self.ticks(f.since) - end;
            let (from, over) = opening(f);
            let gone = (end * DT / ending(f)).min(1.);
            let amount = smooth((on - from) / over);
            if gone >= 1. || amount <= 0. && f.spell != Flash {
                continue;
            }
            let wave = state
                .effects
                .iter()
                .filter(|e| e.kind == Wave(f.spell) && e.owner == f.owner && e.wane > 0.)
                .max_by_key(|e| e.born);
            let reach = full(f) * rules::ECHO_SIZE;
            let echo = rules::ECHO_TICKS as f32;
            let swell = if f.spell == Burst {
                // Lightning strikes at once, so its swell sets out before and arrives with it.
                let t = (on + 20.).rem_euclid(echo);
                (on > 30. && end == 0.).then(|| {
                    (
                        state.actors[f.owner].at,
                        reach * smooth(t / 25.) + ((t - 25.) * 0.045).max(0.),
                    )
                })
            } else {
                wave.map(|v| {
                    let late = v.age - if f.spell == Nova { 0.24 } else { 0.62 };
                    (v.a, v.radius() + late.max(0.) * 2.4)
                })
            };
            let hold = Hold {
                f,
                at: f.at.lerp(
                    state.actors[f.owner].at,
                    smooth((on - from.min(TAKES_OVER)) / 40.),
                ),
                reach,
                level: usize::from(f.stack.clamp(1, 3)),
                amount,
                gone,
                on,
                seed: f.born as usize + f.owner * 193,
                swell,
            };
            match f.spell {
                Nova => self.arcane_field(&hold),
                Burst => self.storm_field(&hold),
                Flash => self.frost_field(&hold),
                _ => self.life_field(&hold),
            }
        }
    }

    /// The ground of an arcane or lightning field.
    fn charge(&mut self, h: &Hold, mode: f32, a: f32) {
        let run = h.swell.map_or(0., |s| s.1);
        let (p, r) = (pos(h.at, 0.035), h.reach);
        let c = vec4(r, a, mode, run);
        let phase = (h.seed % 47) as f32;
        self.ice_card(172., p, Vec3::X, Vec3::Z, [-r, r], r, 1., c, phase);
    }

    fn arcane_field(&mut self, h: &Hold) {
        let (t, r) = (self.time, h.reach);
        let a = h.amount * (1. - smooth(h.gone));
        self.glow(h.at, h.at, PINK * (0.13 * a), r * 0.95);
        self.charge(h, 0., a);
        let run = h.swell.map_or(-9., |s| s.1);
        // Slow arcs rise from the ground near the border, lean over and sink back.
        for i in 0..5 + 2 * h.level {
            let long = 1.7 + 0.9 * rand(i + 5);
            let clock = t / long + rand(i * 7 + h.seed);
            let k = h.seed + i * 131 + clock as usize * 977;
            let s = clock.fract();
            let turn = TAU * (i as f32 * 0.618 + 0.3 * rand(k)) + 0.35 * s;
            let far = r * (0.55 + 0.40 * rand(k + 1).sqrt());
            let span = (1.5 + 1.3 * rand(k + 2)) / far * if rand(k + 3) < 0.5 { 1. } else { -1. };
            let high = (0.07 + 0.17 * rand(k + 4)) * (0.6 + 0.4 * hump(s)) * (1. - 0.8 * h.gone);
            let inward = (rand(k + 5) - 0.3) * 0.7;
            let near = (-((run - far) / 0.8).powi(2)).exp();
            let alpha = a * smooth(hump(s) * 1.7) * (0.62 + 0.38 * near);
            // It lets go of the ground at its tail first.
            let (tail, head) = (smooth((s - 0.55) / 0.45), smooth(s / 0.35));
            let path = |u: f32| {
                let u = tail + (head - tail).max(0.02) * u;
                let q = far - inward * hump(u);
                pos(h.at + circle(turn + span * u) * q, 0.05 + high * hump(u))
            };
            let wide = 0.13 + 0.08 * rand(k + 6);
            let c = vec4(1.5, 0., 0., alpha);
            let eye = self.cam.eye;
            self.strip(18, c, 173., rand(k + 8) * 40., |u| {
                let along = path((u + 0.02).min(1.)) - path((u - 0.02).max(0.));
                let w = eye.cross(along).normalize_or_zero();
                (path(u), w * wide * (0.35 + 0.65 * hump(u)))
            });
        }
        // Sparks climb out of the field, most of them near the border and behind a swell.
        for i in 0..18 + 9 * h.level {
            let clock = t / 0.9 + rand(i + 3);
            let k = h.seed + i * 89 + clock as usize * 613;
            let q = r * rand(k).powf(0.33) * 0.97;
            let lit = 0.45 + 0.55 * (-((run - q - 0.3) / 0.9).powi(2)).exp();
            let p = pos(h.at + circle(TAU * rand(k + 1)) * q, 0.05);
            self.ember(p, PINK * (a * lit), i + 279, clock.fract() * 0.9, 0.85);
        }
        for &(side, age) in &h.f.hits {
            let s = flicker(self.ticks(age), h.seed) * a;
            self.hit_glow(h, side, PINK * 1.3, s);
            for i in 0..9 {
                let k = h.seed + i * 37;
                let d = side.rotate(circle((rand(k) - 0.5) * 1.1));
                let p = pos(h.at + d * r * (0.72 + 0.26 * rand(k + 1)), 0.1);
                self.ember(p, PINK * 1.4, k, self.ticks(age) * DT, 0.42);
            }
        }
    }

    /// Light along the border at the side a hit came from.
    fn hit_glow(&mut self, h: &Hold, side: Vec2, c: Vec3, s: f32) {
        if s <= 0.01 {
            return;
        }
        let wide = 0.42;
        self.weave(14, 137., 3., |u| {
            let d = side.rotate(circle((u - 0.5) * 1.3));
            let p = pos(h.at + d * (h.reach - wide), 0.09);
            (p, pos(d, 0.) * wide, c.extend(0.62 * s), u)
        });
        let p = h.at + side * (h.reach - 0.5);
        self.glow(p, p, c * (0.35 * s), 1.3);
    }

    fn storm_field(&mut self, h: &Hold) {
        let (t, r) = (self.time, h.reach);
        // It goes out in jumps, not in a smooth fade.
        let dying = if h.gone > 0. {
            let beat = rand(h.seed + (h.gone * 7.) as usize * 13);
            (1. - h.gone).powf(0.7) * (0.45 + 0.55 * beat)
        } else {
            1.
        };
        let a = h.amount * dying;
        self.glow(h.at, h.at, BLUE * (0.085 * a), r);
        self.charge(h, 1., a);
        let run = h.swell.map_or(-9., |s| s.1);
        let limit = |p: Vec2| h.at + (p - h.at).clamp_length_max(r - 0.04);
        // Small discharges, some along the border and some between two spots on the ground.
        for i in 0..15 + 6 * h.level {
            let period = 0.34 + 0.4 * rand(i * 3 + h.seed);
            let clock = t / period + rand(i + h.seed);
            let k = h.seed + i * 173 + clock as usize * 1361;
            let age = clock.fract() * period;
            // Now and then the whole field holds its breath.
            let calm = rand(h.seed + (t * 1.9) as usize * 71) < 0.24;
            let life = 0.10 + 0.09 * rand(k);
            if age > life || calm && i % 5 != 0 {
                continue;
            }
            let turn = TAU * rand(k + 1);
            let border = i % 4 != 3;
            let (from, to) = if border {
                let span = (0.5 + 0.9 * rand(k + 2)) / r;
                let q = r - 0.05 - 0.32 * rand(k + 3).powi(2);
                (circle(turn) * q, circle(turn + span) * (r - 0.05))
            } else {
                let q = circle(turn) * r * (0.35 + 0.55 * rand(k + 2).sqrt());
                (q, q + circle(TAU * rand(k + 3)) * (0.5 + 0.7 * rand(k + 4)))
            };
            let (from, to) = (limit(h.at + from), limit(h.at + to));
            let middle =
                limit((from + to) * 0.5 + (from + to - 2. * h.at).normalize_or_zero() * 0.05);
            let step = (age / DT / 3.) as usize;
            let alpha = a * (1. - smooth(age / life - 0.35)) * if border { 0.9 } else { 0.7 };
            let lift = 0.05 + if border { 0.05 } else { 0.18 * rand(k + 5) };
            let knee = pos(middle, lift);
            let wide = 0.032 + 0.02 * rand(k + 6);
            self.filament(pos(from, 0.045), knee, wide, k + step * 7, alpha);
            self.filament(pos(to, 0.045), knee, wide, k + step * 7 + 3, alpha);
        }
        // A few low discharges always creep along the border, each at its own pace and length.
        for i in 0..4 + 2 * h.level {
            let period = 0.55 + 0.5 * rand(i * 5 + h.seed + 2);
            let clock = t / period + rand(i * 3 + h.seed);
            let k = h.seed + 7000 + i * 211 + clock as usize * 1097;
            let s = clock.fract();
            let way = if rand(k + 1) < 0.5 { 1. } else { -1. };
            let long = (0.9 + 1.5 * rand(k + 2).powf(1.5)) / r;
            let start = TAU * (i as f32 * 0.618 + 0.45 * rand(k)) + way * long * 0.7 * s;
            let step = (t / DT / 4.) as usize;
            let beat = 0.55 + 0.45 * rand(k + step * 17);
            let alpha = a * smooth(s * 6.) * smooth((1. - s) * 4.) * beat;
            let at = |j: usize| {
                let q = r - 0.05 - 0.30 * rand(k + j * 7 + 11);
                pos(
                    h.at + circle(start + way * long * j as f32 / 3.) * q,
                    0.045 + 0.06 * rand(k + j),
                )
            };
            for j in 0..3 {
                let wide = 0.034 * (1. - 0.2 * j as f32);
                self.filament(at(j), at(j + 1), wide, k + step * 5 + j, alpha);
            }
            // Its light lies on the ground beside it.
            let c = BLUE.extend(0.30 * alpha);
            self.weave(8, 137., 3., |u| {
                let d = pos(circle(start + way * long * u), 0.);
                (pos(h.at, 0.04) + d * (r - 0.34), d * 0.33, c, u)
            });
        }
        // The swell: short strokes that leap outward together.
        if run > 0.3 && run < r + 0.35 {
            let n = 7 + 3 * h.level;
            let step = (t / DT / 3.) as usize;
            let force = a * smooth((r + 0.35 - run) / 0.35);
            for i in 0..n {
                let k = h.seed + i * 59 + (h.on / 60.) as usize * 401;
                let d = circle(TAU * (i as f32 + 0.8 * rand(k)) / n as f32);
                let head = run.min(r - 0.05) * (0.86 + 0.14 * rand(k + 1));
                let tail = (head - 0.55 - 0.5 * rand(k + 2)).max(0.35);
                let bent = d.rotate(circle((rand(k + 3) - 0.5) * 0.5));
                self.filament(
                    pos(h.at + bent * tail, 0.07),
                    pos(h.at + d * head, 0.05),
                    0.05,
                    k + step * 11,
                    0.85 * force,
                );
            }
        }
        for &(side, age) in &h.f.hits {
            let age = self.ticks(age);
            let s = flicker(age, h.seed) * a;
            self.hit_glow(h, side, BLUE * 1.7, s);
            for i in 0..5 {
                let k = h.seed + i * 41 + (age / 3.) as usize * 211;
                let turned = |x: f32| side.rotate(circle((rand(k + x as usize) - 0.5) * 1.2));
                let from = pos(h.at + turned(1.) * r * 0.7, 0.25);
                self.filament(from, pos(h.at + turned(7.) * (r - 0.06), 0.05), 0.055, k, s);
            }
        }
    }

    fn frost_field(&mut self, h: &Hold) {
        if h.on <= TAKES_OVER {
            return;
        }
        let whole = full(h.f);
        // The outer ice melts back to the smaller reach. Then the rest stays as it is.
        let back = smooth((h.on - 60.) / 45.);
        let r = whole + (h.reach - whole) * back;
        let left = 1. - h.gone;
        self.frost_sheet(h.at, r, whole, left, h.seed);
        if back < 1. {
            self.frost_rim(h.at, whole, 1., left * (1. - back), h.seed);
        }
        self.frost_rim(h.at, h.reach, back, left, h.seed + 5);
        let a = h.amount * (1. - smooth(h.gone));
        let bold = crate::sim::size(h.f.stack).sqrt();
        if let Some((at, run)) = h.swell {
            let late = (run - h.reach).max(0.);
            let force = a * smooth(run / 0.7) * smooth(1. - late / 0.9);
            let q = run.min(h.reach);
            // Cold air rolls out low over the ice.
            for (layer, wide, tall) in [(0., 0.95, 0.07), (1., 0.6, 0.24)] {
                let wide = (wide * bold).min(0.5 * q);
                let seed = (h.seed % 61) as f32 + (h.on / 60.).floor() * 3.7;
                self.strip(72, vec4(run * 0.4, q, layer, force), 167., seed, |u| {
                    let turn = TAU * u;
                    let swell =
                        1. + 0.3 * (turn * 3. + seed).sin() + 0.2 * (turn * 7. - seed).sin();
                    let d = pos(circle(turn), 0.);
                    let high = 0.05 + tall * bold * swell * smooth(q);
                    (pos(at, high) + d * (q - wide), d * wide)
                });
            }
            for i in 0..7 + 3 * h.level {
                let k = h.seed + i * 59 + (h.on / 60.) as usize * 331;
                let from = h.reach * (0.25 + 0.6 * rand(k));
                let s = (run - from) / 1.5;
                if !(0. ..1.).contains(&s) {
                    continue;
                }
                let d = circle(TAU * (i as f32 * 0.618 + 0.2 * rand(k + 1)));
                let size = (0.34 + 0.34 * rand(k + 2)) * bold;
                let q = (from + 0.6 * s).min(h.reach - size * 0.6);
                let c = vec4(0.10 + 0.34 * s, 0., marks(k, 0.), 0.34 * a);
                let p = pos(at + d * q, 0.28 * size) + self.cam.eye * 0.2;
                let (right, up) = (self.cam.right, self.cam.up);
                self.ice_card(163., p, right, up, [-1., 1.], 0.8, size, c, 0.);
            }
        }
        // Breath of cold between two swells.
        for i in 0..3 + 2 * h.level {
            let clock = self.time / 2.6 + rand(i + h.seed);
            let k = h.seed + i * 97 + clock as usize * 443;
            let s = clock.fract();
            let q = h.reach * (0.3 + 0.6 * rand(k).sqrt());
            let d = circle(TAU * rand(k + 1) + 0.2 * s);
            let size = 0.3 + 0.3 * rand(k + 2);
            let c = vec4(0.10 + 0.32 * s, 0., marks(k, 0.), 0.26 * a * hump(s));
            let p = pos(h.at + d * q, 0.28 * size) + self.cam.eye * 0.2;
            let (right, up) = (self.cam.right, self.cam.up);
            self.ice_card(163., p, right, up, [-1., 1.], 0.8, size, c, 0.);
        }
        for &(side, age) in &h.f.hits {
            let age = self.ticks(age);
            let s = flicker(age, h.seed) * a;
            self.hit_glow(h, side, Vec3::new(0.42, 0.66, 0.92), 0.8 * s);
            let t = age * DT;
            for i in 0..9 {
                let k = h.seed + i * 43;
                let d = side.rotate(circle((rand(k) - 0.5) * 1.1));
                let high = 0.06 + (1.2 + 1.3 * rand(k + 1)) * t - 5. * t * t;
                let p = pos(
                    h.at + d * (h.reach * (0.7 + 0.25 * rand(k + 2)) + 0.5 * t),
                    high,
                );
                let along = pos(circle(TAU * rand(k + 3) + 5. * t), 0.7).normalize();
                let fade = a * smooth(high * 14.) * smooth((0.33 - t) * 12.);
                self.ice_chip(
                    p,
                    along,
                    0.05 + 0.06 * rand(k + 4),
                    t * 8. + k as f32,
                    k,
                    fade,
                );
            }
        }
    }

    fn life_field(&mut self, h: &Hold) {
        let gold = h.f.spell == Revive;
        // Held Revive raises nobody and only glimmers.
        let dim = if gold { 0.52 } else { 0.8 };
        let a = h.amount * dim;
        let left = 1. - smooth(h.gone);
        let bold = crate::sim::size(h.f.stack).powf(0.6);
        let (light, tones) = if gold {
            (GILT, [STRAW, AMBER, STRAW, AMBER, LEAF.lerp(STRAW, 0.25)])
        } else {
            (GLOW, [SPRING, LEAF, SPRING.lerp(BRIGHT, 0.4), LEAF, SPRING])
        };
        let t = self.time;
        self.glow(h.at, h.at, light * (0.13 * a * left), 1.5 * bold);
        let clock = h.on * DT + h.gone;
        self.charge(h, if gold { 3. } else { 2. }, a * left);
        let run = h.swell.map_or(-9., |s| s.1);
        if let Some((at, run)) = h.swell {
            let force = a * left * smooth(run / 0.8) * smooth(1. - (run - h.reach) / 0.8);
            let wide = 0.55 * bold;
            let q = run.min(h.reach);
            self.weave(72, 137., 2., |u| {
                let d = pos(circle(TAU * u), 0.);
                // The swell rises and falls round its length, so it stays a breath and no ring.
                let part =
                    0.55 + 0.45 * (TAU * u * 3. + clock).sin() * (TAU * u * 5. - clock).cos();
                let wide = wide.min(0.5 * q);
                let p = pos(at, 0.10) + d * (q - wide);
                (p, d * wide, light.extend(0.24 * force * part), 0.5)
            });
        }
        let n = 5 + 2 * h.level;
        for i in 0..n {
            let k = h.seed % 991 + i * 47;
            let turn =
                TAU * (i as f32 + 0.85 * rand(k)) / n as f32 + t * (0.20 + 0.10 * rand(k + 8));
            let span = (0.95 + 0.5 * rand(k + 1)) / bold;
            let breath = 0.5 + 0.5 * (t * (0.9 + 0.4 * rand(k + 6)) + TAU * rand(k + 7)).sin();
            let lift = (0.22 + 0.22 * rand(k + 3)) * (0.7 + 0.5 * breath) * bold;
            let sweep = (0.6 + 0.9 * rand(k + 2)) * bold;
            let outer = h.reach - 0.24 * bold - 0.22 * rand(k + 5);
            let near = (-((run - outer) / 0.7).powi(2)).exp();
            let wide = (0.17 + 0.07 * rand(k + 4)) * bold * (1. + 0.25 * near);
            let gone = |u: f32| smooth(h.gone * 1.7 - 0.7 * (1. - u));
            self.breath_ribbon(
                i as f32 * 1.7,
                tones[i % 5],
                |u| {
                    let q = outer - sweep * (1. - u).powf(1.6);
                    let high = 0.12 + (0.25 + 0.75 * hump(u)) * lift;
                    pos(
                        h.at + circle(turn + u * span) * q,
                        high - (0.3 + lift) * gone(u),
                    )
                },
                |u| {
                    let s = gone(u);
                    let light = 0.40 + 0.22 * breath + 0.30 * near;
                    (a * light * (1. - s * s), wide * (1. - 0.55 * s))
                },
            );
        }
        for i in 0..6 + 4 * h.level {
            let long = 1.5 + 0.9 * rand(i + 2);
            let clock = t / long + rand(i * 5 + h.seed);
            let k = h.seed + i * 71 + clock as usize * 337;
            let s = clock.fract();
            let q = h.reach * (0.25 + 0.68 * rand(k).sqrt());
            let turn = TAU * rand(k + 1) + 0.5 * s;
            let near = (-((run - q - 0.4) / 0.9).powi(2)).exp();
            let p = pos(h.at + circle(turn) * q, 0.10 + 0.6 * s * bold);
            let r = 0.045 + 0.03 * rand(k + 3);
            let light = a * left * hump(s) * (0.55 + 0.45 * near);
            self.breath_leaf(p, r, turn + 2. * s, tones[i % 5], light);
        }
        for &(side, age) in &h.f.hits {
            let age = self.ticks(age);
            self.hit_glow(h, side, light * 1.2, flicker(age, h.seed) * a * left);
            for i in 0..7 {
                let k = h.seed + i * 53;
                let s = age / 18.;
                let d = side.rotate(circle((rand(k) - 0.5) * 1.1));
                let q = h.reach * (0.7 + 0.24 * rand(k + 1)) - 0.5 * s;
                let p = pos(h.at + d * q, 0.15 + 0.7 * s * rand(k + 2));
                self.breath_leaf(p, 0.07, PI * s + k as f32, tones[i % 3], a * left * hump(s));
            }
        }
    }
}
