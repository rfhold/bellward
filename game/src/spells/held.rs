//! Held area spells after their first burst: one calm field, and a swell in it for every wave.
//! Shader kind 191; the rest comes from frost, healing and `burst.rs`.
use crate::{
    draw::*,
    plume::Show,
    sim::{
        BURST_RADIUS, DT, Effect, Kind::Wave, NOVA_RADIUS, NOVA_TRAVEL, Snapshot, Spell::*,
        memory::Field, rules,
    },
    spells::{
        balm::breath,
        beam::{PINK, smooth},
        frost,
        healing::{self, HONEY, LIGHT, hump},
        nova::Wall,
        plasma::HOT,
        storm::cast_seed,
        veil::Spring,
        weft::CALM,
    },
};
use glam::{Vec2, Vec3, vec4};
use std::f32::consts::TAU;

/// Ticks after the first burst at which the field of Frost takes over the ice on the ground.
const TAKES_OVER: f32 = 45.;

/// A field as one picture shows it.
pub(super) struct Hold<'a> {
    pub f: &'a Field,
    pub at: Vec2,
    pub reach: f32,
    pub level: usize,
    /// How much of it is there, 0 to 1, and how far it has ended.
    pub amount: f32,
    pub gone: f32,
    /// Ticks it has been held.
    pub on: f32,
    pub seed: usize,
    /// Place and radius of the running swell. Past the reach it dies away.
    pub swell: Option<(Vec2, f32)>,
    /// The wave itself: place, radius and seconds since it set out.
    pub wave: Option<(Vec2, f32, f32)>,
    pub wave_seed: usize,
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
/// All held fields: those this window has seen begin, and those of casters who held theirs already when
/// it came or when they came into sight.
fn held(state: &Snapshot) -> Vec<Field> {
    let Some(play) = &state.play else {
        return vec![];
    };
    let mut all = play.memory.fields.clone();
    for (id, (f, a)) in play.fighters.iter().zip(&state.actors).enumerate() {
        let spell = f
            .sustains()
            .filter(|s| matches!(s, Nova | Burst | Flash | Mend | Revive));
        let Some(spell) = spell else { continue };
        let known = |k: &Field| k.owner == id && k.spell == spell && k.end == 0;
        let since = f.gesture.age.saturating_sub(f.gesture.due);
        if all.iter().any(known) || since == 0 {
            continue;
        }
        all.push(Field {
            owner: id,
            spell,
            stack: f.gesture.power,
            since,
            end: 0,
            born: state.tick.saturating_sub(since),
            at: a.at,
            lift: a.lift,
            hits: vec![],
        });
    }
    all
}
/// Held fields of Frost: middle, reach and how much is left.
pub(crate) fn cold_fields(state: &Snapshot) -> Vec<(Vec2, f32, f32)> {
    let cold = |f: &Field| {
        let gone = (f.end as f32 * DT / ending(f)).min(1.);
        let on = f.since.saturating_sub(f.end) as f32;
        let at =
            f.at.lerp(state.actors[f.owner].at, smooth((on - TAKES_OVER) / 40.));
        (at, full(f) * rules::ECHO_SIZE, 1. - smooth(gone))
    };
    let all = held(state);
    let all = all
        .iter()
        .filter(|f| f.spell == Flash && f.since - f.end > TAKES_OVER as u32);
    all.map(cold).collect()
}
/// Whether a held field has taken over the ground of this Frost.
pub(crate) fn settled(state: &Snapshot, v: Effect) -> bool {
    held(state)
        .iter()
        .filter(|f| f.spell == Flash && (f.owner, f.born) == (v.owner, v.born))
        .any(|f| (f.since - f.end) as f32 - state.lag > TAKES_OVER)
}
/// How much healing of others lies over this place, 1 for each that covers it whole.
pub(super) fn shared(state: &Snapshot, owner: usize, at: Vec2, reach: f32, lag: f32) -> f32 {
    let over =
        |p: Vec2, r: f32| smooth((0.8 * (r + reach) - p.distance(at)) / (0.8 * r.min(reach)));
    let mut all: Vec<(usize, f32)> = vec![];
    for v in state
        .effects
        .iter()
        .filter(|v| v.wane <= 0. && v.owner != owner)
    {
        if matches!(v.kind, Wave(Mend | Revive)) {
            all.push((
                v.owner,
                healing::wave_fade(*v) * over(v.a, v.radius().max(0.1)),
            ));
        }
    }
    let life = |f: &&Field| matches!(f.spell, Mend | Revive) && f.owner != owner;
    for f in held(state).iter().filter(life) {
        let end = (f.end as f32 - lag).max(0.);
        let (from, long) = opening(f);
        let on = smooth((f.since as f32 - lag - end - from) / long);
        let left = 1. - smooth((end * DT / ending(f)).min(1.));
        all.push((f.owner, on * left * over(f.at, full(f) * rules::ECHO_SIZE)));
    }
    // The first wave of somebody and what they hold after it are one.
    all.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    all.dedup_by_key(|a| a.0);
    all.iter().map(|a| a.1).sum()
}
pub(super) fn flicker(age: f32, seed: usize) -> f32 {
    let beat = rand(seed + (age / 2.) as usize * 31);
    (1. - age / 17.).max(0.) * (0.35 + 0.65 * beat)
}

impl Frame {
    pub(crate) fn fields(&mut self, state: &Snapshot) {
        for f in &held(state) {
            if !self.show_cast(f.at, f.lift) {
                continue;
            }
            self.by = f.owner;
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
            let swell = wave.map(|v| {
                let late = v.age - if f.spell == Nova { 0.24 } else { 0.62 };
                (v.a, v.radius() + late.max(0.) * 2.4)
            });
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
                wave: wave.map(|v| (v.a, v.radius(), v.age)),
                wave_seed: wave.map_or(0, |v| cast_seed(v.a, v.born)),
            };
            match f.spell {
                Nova => self.arcane_field(&hold, state),
                Burst => self.storm_field(&hold, state),
                Flash => self.frost_field(&hold),
                _ => self.life_field(&hold, state),
            }
        }
    }

    /// Plasma that wells up at the caster's feet. Bulges are thrown straight out, slow down and are
    /// sucked back to the body, few and short after a wave, more and farther until the next.
    fn arcane_field(&mut self, h: &Hold, state: &Snapshot) {
        let (t, r) = (self.time, h.reach);
        let a = h.amount * (1. - smooth(h.gone));
        let echo = rules::ECHO_TICKS as f32;
        let fill = h.on.rem_euclid(echo) / echo;
        let press = smooth(fill);
        // Pressure `ago` seconds before. What has set out keeps the strength it had then.
        let then = |ago: f32| smooth((h.on - ago / DT).rem_euclid(echo) / echo);
        let bold = (r / (NOVA_RADIUS * rules::ECHO_SIZE)).sqrt();
        self.plasma_glow(h.at, h.at, a * (0.12 + 0.22 * press), 0.9);
        let run = h.swell.map_or(-9., |s| s.1);
        let c = vec4(r, a, fill, run.max(0.));
        let phase = (h.seed % 47) as f32;
        let p = pos(h.at, 0.035);
        self.ice_card(CALM, p, Vec3::X, Vec3::Z, [-r, r], r, 1., c, phase);
        // Everybody inside stays in sight.
        self.spare(state, h.at, h.f.lift, r + 0.3, |_| 1.);
        let heart = pos(h.at, 0.95);
        let eye = self.cam.eye;
        // Out fast, slower and slower, then back faster and faster.
        let way = |u: f32| {
            if u < 0.48 {
                1. - (1. - u / 0.48).powi(2)
            } else {
                1. - ((u - 0.48) / 0.52).powf(2.2)
            }
        };
        for i in 0..11 + 2 * h.level {
            let life = 0.62 + 0.42 * rand(i + 61);
            let clock = t / life + rand(i * 13 + h.seed);
            let k = h.seed + 7000 + i * 97 + (clock as usize % 512) * 379;
            let u = clock.fract();
            let press = then(u * life);
            if rand(k + 5) > 0.30 + 0.62 * press {
                continue;
            }
            let size = 0.65 + 1.05 * rand(k + 1).powi(2);
            let axis = circle(TAU * rand(k));
            let strain = (0.34 + 0.30 * rand(k + 2) + 0.38 * press * size.min(1.)).min(0.97);
            // A small curl aside, half of them each way.
            let curl = axis.perp() * (0.16 * (rand(k + 3) - 0.5).signum() * hump(u) * size);
            let head = (r * strain * way(u)).max(0.05);
            let show = a * smooth(6. * u) * smooth(3.5 * (1. - u));
            // What only just leaves the body is still thin, and thin gas does not glow white.
            let heat = (0.96 + 0.26 * press) * (0.50 + 0.50 * smooth(3.2 * u));
            let deep = (0.50 + 0.62 * strain) * size.sqrt() * bold;
            let out = pos(axis, 0.);
            let x = out - eye * out.dot(eye);
            let flip = if rand(k + 4) < 0.5 { 1. } else { -1. };
            let y = eye.cross(x).normalize_or(self.cam.up) * (0.50 * deep * flip);
            if head > 0.6 * deep {
                let at = pos(h.at + axis * (head - 0.62 * deep) + curl, 0.32 * bold);
                let mut p = self.shred(k, at, out, 1., 1., 0.27 + 0.34 * u);
                p.show = Show::Surge as u8 as f32;
                (p.x, p.y, p.deep) = (x * deep, y, 0.3);
                p.heat = (heat + 0.22 - 0.50 * u) * (1. - 0.3 * h.gone);
                // Near the body the gap for the caster would leave only its hot rim.
                let clear = smooth((head - 0.70) / 0.55);
                p.heat *= 0.60 + 0.40 * clear;
                (p.cover, p.worn) = (0.92 * show * clear, 0.12 + 0.50 * u);
                (p.hollow, p.open) = (heart, 0.7);
                self.gas(p);
            }
            // The gas behind the head, all on the same line to the body.
            for j in 0..(2.5 + 2. * size) as usize {
                let q = k + 11 * (j + 1);
                let lag = 0.045 * (j + 1) as f32;
                let d = r * strain * way((u - lag).max(0.)) * (0.82 - 0.19 * j as f32);
                if d < 0.12 {
                    continue;
                }
                let half = (0.27 + 0.22 * rand(q)) * size.sqrt() * bold;
                let long = 1. + 0.8 * (out - eye * out.dot(eye)).length();
                let at = pos(h.at + axis * d + curl * 0.6, 0.20 + 0.22 * rand(q + 1));
                let mut m = self.shred(q, at, out, half, long, 0.16 + 0.60 * u);
                m.show = Show::Burst as u8 as f32 + (q % 2) as f32;
                let clear = smooth((d - 0.55) / 0.55);
                m.heat = (heat - 0.12 * j as f32 - 0.55 * u) * (0.60 + 0.40 * clear);
                (m.cover, m.worn, m.deep) = (0.85 * show * clear, 0.15 + 0.55 * u, 0.25);
                (m.hollow, m.open) = (heart, 0.8);
                self.gas(m);
            }
            if size > 0.8 && show > 0.05 {
                let p = h.at + axis * head * 0.85;
                self.plasma_glow(p, p, 0.30 * show * press, 0.75 * bold);
            }
        }
        // It wells up at the feet.
        for i in 0..5 {
            let life = 0.34 + 0.26 * rand(i + 5);
            let clock = t / life + rand(i * 7 + h.seed);
            let k = h.seed + i * 131 + (clock as usize % 512) * 977;
            let u = clock.fract();
            let press = then(u * life);
            if rand(k + 6) > 0.40 + 0.60 * press {
                continue;
            }
            let d = 0.16 + (0.18 + 0.30 * press) * way(u);
            let half = (0.24 + 0.24 * rand(k + 2)) * (0.8 + 0.35 * press);
            let at = pos(h.at + circle(TAU * rand(k)) * d, 0.16 + 0.24 * hump(u));
            let mut m = self.mass(Show::Burst, k, at, half, 0.12 + 0.55 * u);
            m.heat = 0.92 + 0.32 * press - 0.42 * u;
            m.cover = 0.85 * a * smooth(4. * u) * (1. - smooth(1.9 * u - 0.9));
            (m.worn, m.deep) = (0.12 + 0.55 * u, 0.2);
            (m.hollow, m.open) = (heart, 0.65);
            self.gas(m);
        }
        // Rags from farther out that the body draws in, faster the nearer they are.
        for i in 0..7 + 3 * h.level {
            let life = 0.42 + 0.30 * rand(i + 31);
            let clock = t / life + rand(i * 11 + h.seed);
            let k = h.seed + 4000 + i * 89 + (clock as usize % 512) * 613;
            let u = clock.fract();
            if rand(k + 6) > 0.25 + 0.60 * then(u * life) {
                continue;
            }
            let axis = circle(TAU * rand(k));
            let d = 0.25 + (r * (0.40 + 0.48 * rand(k + 1)) - 0.25) * (1. - u.powf(1.8));
            let at = pos(h.at + axis * d, 0.14 + 0.45 * rand(k + 2) * u);
            let half = (0.16 + 0.16 * rand(k + 3)) * bold;
            let mut p = self.shred(k, at, pos(-axis, 0.15), half, 1.7 + u, 0.30 + 0.50 * u);
            p.heat = 0.62 + 0.45 * u;
            p.cover = 0.65 * a * smooth(4. * u) * smooth(5. * (1. - u));
            p.worn = 0.50 - 0.20 * u;
            self.gas(p);
        }
        // Drops that it spits out, more of them as it fills.
        for i in 0..8 + 4 * h.level {
            let life = 0.40 + 0.25 * rand(i + 9);
            let clock = t / life + rand(i + 3);
            let k = h.seed + 9000 + i * 89 + (clock as usize % 512) * 613;
            if rand(k + 2) > 0.10 + 0.75 * then(clock.fract() * life) {
                continue;
            }
            let axis = circle(TAU * rand(k + 1));
            let from = pos(h.at + axis * 0.25, 0.35);
            let push = pos(axis * (2.0 + 3.6 * rand(k + 3)), 1.6 + 2.0 * rand(k + 4));
            let size = (0.014 + 0.020 * rand(k + 5).powi(2)) * a;
            self.droplet(from, push, clock.fract() * life, life, size);
        }
        if press > 0.35
            && let Some((k, b)) = self.flicker(0, h.seed + 91)
        {
            let axis = circle(TAU * rand(k));
            let to = pos(h.at + axis * (0.55 + 0.45 * rand(k + 2)), 0.10);
            let from = pos(h.at + axis * 0.22, 0.70);
            self.snap(from, to, UP * (0.35 * rand(k + 3)), k, 0.65 * a * b);
        }
        // What had gathered breaks out.
        if let Some((at, radius, age)) = h.wave.filter(|w| w.1 > 0.) {
            self.wall(&Wall {
                at,
                radius: radius.min(r),
                full: r,
                spent: ((age - NOVA_TRAVEL) / 0.34).clamp(0., 1.),
                age,
                power: 0.62 * a,
                seed: h.seed + (h.on / echo) as usize * 577,
                cover: &[],
            });
            let flash = (1. - age / 0.09).max(0.);
            self.blush(heart - UP * 0.4, 0.8 * bold, HOT, 0.40 * flash * a);
        }
        for &(side, age) in &h.f.hits {
            let s = flicker(self.ticks(age), h.seed) * a;
            self.hit_glow(h, side, PINK, s);
            let at = pos(h.at + side * (0.92 * r), 0.35);
            let (since, out) = (self.ticks(age) * DT, pos(side, 0.));
            for i in 0..9 {
                let k = h.seed + i * 37;
                let d = pos(side.rotate(circle(2.4 * (rand(k) - 0.5))), 0.);
                let push = d * (1.5 + 3. * rand(k + 1)) + UP * 2.;
                self.droplet(at, push, since, 0.38, 0.026);
            }
            self.puff_after(at + out * 0.05, 0.42, since / 0.28, h.seed + 311);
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

    fn frost_field(&mut self, h: &Hold) {
        if h.on <= TAKES_OVER {
            return;
        }
        let left = 1. - h.gone;
        // The same tongues as the burst. They change a little where the field is carried.
        let moved = h.at - h.f.at;
        let m = frost::tongues(h.f.born as usize + h.f.owner * 193) + 0.25 * (moved.x + moved.y);
        self.frost_floor(h.at, h.reach, left * smooth((h.on - TAKES_OVER) / 30.), m);
        let a = h.amount * (1. - smooth(h.gone));
        let bold = crate::sim::size(h.f.stack).sqrt();
        if let Some((at, run)) = h.swell {
            let late = (run - h.reach).max(0.);
            let force = a * smooth(run / 0.7) * smooth(1. - late / 0.9);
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
                let p = pos(at + d * q, 0.05 + 0.4 * size);
                let mut p = self.chill(p, self.cam.right * (1.3 * size), 0.75 * size, s, k);
                p.cover = 0.42 * force * hump(s);
                p.worn = 0.3 + 0.45 * s;
                self.gas(p);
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
            let p = pos(h.at + d * q, 0.05 + 0.4 * size);
            let mut p = self.chill(p, self.cam.right * (1.4 * size), 0.75 * size, s, k);
            p.cover = 0.28 * a * hump(s);
            p.worn = 0.3 + 0.45 * s;
            self.gas(p);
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

    /// Silk that goes on flowing over the ground and into whoever is wounded.
    fn life_field(&mut self, h: &Hold, state: &Snapshot) {
        let gold = f32::from(u8::from(h.f.spell == Revive));
        // Held Revive raises nobody and only glimmers.
        let a = h.amount * (1. - smooth(h.gone)) * (0.92 - 0.40 * gold);
        let bold = crate::sim::size(h.f.stack).sqrt();
        let light = LIGHT.lerp(HONEY, gold);
        let shown = a * (0.14 + 0.05 * breath(self.time, 0.)) * self.dim(h.at).sqrt();
        self.glow(h.at, h.at, light * shown, 2.2 * bold);
        let w = Spring {
            at: h.at,
            run: h.reach,
            reach: h.reach,
            power: a,
            gold: h.f.spell == Revive,
            extra: usize::from(h.f.stack.clamp(1, 3)) - 1,
            shared: shared(state, h.f.owner, h.at, h.reach, state.lag),
            seed: h.seed,
        };
        let guests = self.guests(state, &w, h.f.lift);
        self.spread(&w, &guests, &[], (0., 0.));
        for &(side, age) in &h.f.hits {
            let age = self.ticks(age);
            self.hit_glow(h, side, light * 1.2, flicker(age, h.seed) * a);
        }
    }
}

/// Whoever comes while a spell is being held sees the same as everybody else.
#[test]
fn a_newcomer_sees_the_fields_that_are_held_already() {
    use crate::{
        LIVE,
        sim::{Action::Cast, Pad, Server},
    };
    for spell in [Nova, Burst, Flash, Mend, Revive] {
        let mut s = Server::sandbox(35);
        let me = s.snapshot().actors[0].at;
        let mut checked = 0;
        for t in 0..320 {
            let pad = Pad {
                aim: me + Vec2::X,
                ground: me,
                power: 1,
                action: Some(Cast(spell)),
                ..Pad::default()
            };
            s.play_step([pad, Pad::default()]);
            if t % 9 != 0 {
                continue;
            }
            let paint = |s: &Server| {
                let mut f = Frame::default();
                f.cam.update(LIVE, s.snapshot());
                f.paint(s.snapshot());
                let gas: Vec<_> = f.plumes.iter().map(|p| (p.at, p.show, p.cover)).collect();
                let fx: Vec<_> = f.fx.iter().map(|v| (v.position, v.color)).collect();
                (gas, fx, f.uniforms)
            };
            let there = paint(&s);
            let fields = std::mem::take(&mut s.screen().play.as_mut().unwrap().memory.fields);
            let new = paint(&s);
            s.screen().play.as_mut().unwrap().memory.fields = fields;
            let on = s.snapshot().play.as_ref().unwrap().memory.fields.len();
            checked += usize::from(on > 0);
            assert_eq!(there.0.len(), new.0.len(), "{spell:?} at {t}");
            assert!(there == new, "{spell:?} at {t}");
        }
        println!("{spell:?}: {checked} pictures alike");
        assert!(checked > 15, "{spell:?}: {checked}");
    }
}
