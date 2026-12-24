use crate::{
    draw::*,
    sim::{
        DT, Snapshot, Spell,
        play::{Action, Cue, CueKind, Fighter},
    },
    spells::beam::{GOLD, PINK, smooth},
    spells::magic::FROST,
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// One tone per element, in the order of `items::RUNES`.
const TONES: [Vec3; 7] = [
    vec3(1.3, 0.55, 1.35),
    vec3(1.6, 0.62, 0.2),
    vec3(0.65, 0.75, 1.6),
    vec3(1.5, 1.05, 0.36),
    vec3(0.5, 1.35, 0.5),
    vec3(0.95, 1.15, 1.),
    vec3(0.5, 1.05, 1.5),
];
const WATER: Vec3 = vec3(0.34, 0.84, 1.02);

impl Frame {
    pub(crate) fn flourish(&mut self, state: &Snapshot) {
        let Some(play) = &state.play else { return };
        for (p, body) in state.actors.iter().zip(&play.fighters) {
            let foot = pos(p.at, 0.05);
            if body.doll.is_none() && p.hp > 0. {
                self.gathering(body, foot, state.tick);
            }
            if body.roll > 0 {
                let t = (self.ticks(body.roll) / 25.).min(1.);
                let d = pos(body.roll_dir, 0.);
                let tint = if body.depth > 0. {
                    WATER
                } else {
                    rgb(0xe8c38d)
                };
                for i in 0..6 {
                    let u = (t * 1.52 + rand(i)).fract();
                    let at = foot - d * u * 1.31 + d.cross(UP) * (rand(i + 5) - 0.5) * 0.82;
                    let a = (t * PI).sin() * (u * PI).sin();
                    self.fog(at + UP * u * 0.18, 0.22 + u * 0.21, tint, a * 0.39, i);
                    self.flare(at, -d * 0.25, 0.022, tint.extend(a * 0.76));
                }
            }
        }
        for &cue in &play.cues {
            let age = self.ticks(cue.age);
            let seed = cue.owner * 107 + cue.hand * 13;
            let at = pos(cue.at, 0.09);
            match cue.kind {
                CueKind::Blink if age < 18. => {
                    let t = age / 18.;
                    let a = 1. - smooth(t);
                    let d = pos(cue.end - cue.at, 0.);
                    let side = self.cam.eye.cross(d).normalize_or(self.cam.right);
                    for phase in [0., PI] {
                        self.strip(22, (PINK * 1.6).extend(a * 0.82), 40., phase, |u| {
                            let v = t + u * (1. - t);
                            let bias = (v * TAU + phase).sin();
                            (
                                at + d * v + UP * (0.81 + 0.35 * bias),
                                side * (u * PI).sin() * 0.24,
                            )
                        });
                    }
                    for i in 0..13 {
                        let u = rand(seed + i);
                        let p = at + d * u + UP * (rand(i + 9) * 1.38 + t * 0.45);
                        self.mote(p, 0.06, if i % 3 == 0 { GOLD } else { PINK }, a);
                    }
                    for p in [at, at + d] {
                        self.halo(p + UP * 0.76, 0.89, PINK.extend(a * 0.39));
                        self.mote(p + UP * 0.76, 0.21 * a, GOLD, a);
                    }
                }
                CueKind::Slash(tool) => self.swipe(cue, tool),
                CueKind::Block if age < 14. => self.clang(cue, seed),
                CueKind::Break if age < 30. => self.shatter(cue, seed),
                CueKind::Own(element, level) if age < 34. => {
                    self.own(cue, state, usize::from(element), level);
                }
                CueKind::Hit if cue.impact_age < 11 => self.strike_sparks(cue, seed),
                CueKind::Rise(power) => self.heal_rise(cue, state, power),
                CueKind::Drip => {
                    let t = age * DT;
                    let landing = (cue.height / 5.8).sqrt();
                    let p = pos(cue.at + cue.end * t.min(landing), 0.016);
                    if t < landing {
                        let bead = p + UP * (cue.height - 5.8 * t * t);
                        let tail = pos(-cue.end, 11.6 * t + 1.65) * 0.008;
                        self.card(
                            bead,
                            self.cam.right * 0.021,
                            self.cam.up * 0.015 + tail,
                            color(0x93dcf7, 0.9),
                            44.,
                            0.,
                        );
                    } else {
                        let age = t - landing;
                        let r = 0.03 + 0.059 * smooth(age * 12.);
                        self.card(
                            p,
                            Vec3::X * r,
                            Vec3::Z * r * 0.84,
                            color(0x071a24, 0.53 * smooth((0.88 - t) * 3.)),
                            12.,
                            0.,
                        );
                        if age < 0.16 && crate::sim::land::depth(flat(p)) > 0. {
                            self.strip(12, WATER.extend(0.32 * (1. - age / 0.16)), 11., age, |u| {
                                let d = pos(circle(u * TAU), 0.);
                                (p + d * (age * 0.97 + 0.022) + UP * 0.01, d * 0.015)
                            });
                        }
                    }
                }
                CueKind::Dash if age < 26. => {
                    // Dust stays where the foot pushed off and thins out along the way.
                    let d = pos(cue.end, 0.);
                    let wet = crate::sim::land::depth(cue.at) > 0.;
                    let tint = if wet { WATER } else { rgb(0xe8c38d) };
                    for i in 0..9 {
                        let u = i as f32 / 8.;
                        let t = (age - u * 8.) / 17.;
                        if !(0. ..1.).contains(&t) {
                            continue;
                        }
                        let side = d.cross(UP) * (rand(seed + i) - 0.5) * 0.34;
                        let p = at + d * (u * 1.35) + side * (1. + t) + UP * 0.2 * t;
                        let a = smooth(t * 8.) * (1. - smooth(t)) * (1. - 0.45 * u);
                        self.fog(p, 0.15 + 0.2 * t, tint, a * 0.5, i);
                    }
                }
                CueKind::Splash if age < 23. => {
                    let t = age / 23.;
                    let push = pos(cue.end - cue.at, 0.).clamp_length_max(0.9);
                    for i in 0..6 {
                        let d = pos(circle(rand(i + seed) * TAU), 0.);
                        let h = (0.31 + rand(i + 7) * 0.36) * 4. * t * (1. - t);
                        let p = at + (d * 0.73 + push) * t + UP * h;
                        self.flare(
                            p,
                            (d * 0.55 + UP * (1. - 2. * t)) * 0.18,
                            0.03,
                            WATER.extend(1. - t),
                        );
                        self.mote(p, 0.021, WATER, 0.47 * (1. - t));
                    }
                    self.strip(40, WATER.extend(0.26 * (1. - t)), 11., age * 0.1, |u| {
                        let d = pos(circle(TAU * u), 0.);
                        (at + push * t * 0.36 + d * (0.11 + 0.82 * t), d * 0.065)
                    });
                }
                CueKind::Shock if age < 10. => {
                    self.filament(
                        at,
                        pos(cue.end, 0.19),
                        0.046,
                        seed + cue.age as usize / 3,
                        1. - age / 10.,
                    );
                }
                CueKind::Dry | CueKind::Freeze if age < 22. => {
                    let t = age / 22.;
                    for i in 0..9 {
                        let d = pos(circle(rand(seed + i) * TAU), 0.);
                        let p = at + d * (0.28 + t * 0.58) + UP * (rand(i + 17) * 0.86 + t * 0.72);
                        if matches!(cue.kind, CueKind::Dry) {
                            self.fog(p, 0.19 + t * 0.33, rgb(0xffefd4), 0.48 * (1. - t), i);
                        } else {
                            self.flare(p, (d + UP) * 0.18, 0.039, FROST.extend(1. - t));
                            self.mote(p, 0.058, FROST, 1. - t);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Motes drawn in while a cast builds, and a slow ring under a held area spell.
    fn gathering(&mut self, body: &Fighter, foot: Vec3, tick: u32) {
        let Some(Action::Cast(spell)) = body.gesture.action else {
            return;
        };
        let tint = TONES[spell.element()];
        let time = self.ticks(tick) * DT;
        let level = f32::from(body.gesture.power.clamp(1, 3));
        if let Some(q) = body.progress().filter(|_| spell != Spell::Inferno) {
            let wind = spell.element() == 5;
            let reach = if wind { 1.15 } else { 0.62 } * (0.8 + 0.2 * level);
            let high = if wind { 0.55 } else { 1.12 };
            for i in 0..if wind { 14 } else { 8 } {
                let u = (time * (1.1 + 0.5 * q) + rand(i + 3)).fract();
                let turn = rand(i) * TAU + time * 2.6 + u * 2.2;
                let d = pos(circle(turn), 0.);
                let r = reach * (1. - 0.82 * u);
                let at = foot + d * r + UP * (high * (0.35 + rand(i + 9)) + 0.25 * u);
                let a = (u * PI).sin() * (0.3 + 0.7 * q);
                if wind {
                    self.flare(at, d.cross(UP) * 0.3, 0.018 + 0.006 * level, tint.extend(a));
                } else {
                    self.mote(at, 0.014 + 0.006 * level, tint, 0.8 * a);
                }
            }
            if wind {
                self.fog(foot + UP * 0.3, 0.3 + 0.35 * q, tint * 0.8, 0.22 * q, 7);
            }
        }
        if body.sustains().is_some() && spell.area() && spell != Spell::Vortex {
            let r = 0.95 + 0.12 * level;
            let beat = 0.5 + 0.2 * (time * 4.).sin();
            for k in 0..2 {
                let phase = time * 1.7 + k as f32 * PI;
                self.strip(24, tint.extend(beat), 11., phase, |u| {
                    let d = pos(circle(phase + u * 2.2), 0.);
                    let lift = UP * (0.06 + 0.1 * u);
                    (foot + d * r + lift, d * 0.07 * (u * PI).sin())
                });
            }
        }
    }
    /// A guard bursts into shards.
    fn shatter(&mut self, cue: Cue, seed: usize) {
        let t = self.ticks(cue.age) / 30.;
        let a = 1. - smooth(t);
        let out = pos((cue.end - cue.at).normalize_or_zero(), 0.);
        let p = pos(cue.at, 1.) + out * 0.7;
        let tint = TONES[3];
        self.halo(p, 0.9 * (1. - t), tint.extend(0.8 * a));
        for i in 0..26 {
            let k = seed + i * 17;
            let angle = rand(k) * TAU;
            let side = self.cam.right * angle.cos() + self.cam.up * angle.sin();
            let d = side * (0.4 + rand(k + 2)) + out * 0.7;
            let q = p + side * 0.35 + d * (1.1 * smooth(t * 1.3)) - UP * (1.3 * t * t);
            self.flare(q, d * 0.12, 0.05 * (0.5 + rand(k + 5)), tint.extend(a));
        }
    }
    /// An element rises around its caster.
    fn own(&mut self, cue: Cue, state: &Snapshot, element: usize, level: u8) {
        let t = self.ticks(cue.age) / 34.;
        let a = (t * PI).sin();
        let foot = pos(state.actors[cue.owner].at, 0.05);
        let tint = TONES[element];
        self.halo(foot + UP * 0.9, 0.8, tint.extend(0.3 * a));
        for i in 0..8 + 6 * usize::from(level) {
            let u = (t * 1.3 - 0.3 * rand(i)).clamp(0., 1.);
            let d = pos(circle(rand(i + 4) * TAU + u * 3.6), 0.);
            let at = foot + d * (0.55 - 0.15 * u) + UP * (1.9 * u);
            let fade = (u * PI).sin();
            self.flare(at, d.cross(UP) * 0.13 + UP * 0.1, 0.028, tint.extend(fade));
        }
    }

    fn swipe(&mut self, cue: Cue, tool: Action) {
        if tool.tool() {
            let t = self.ticks(cue.age) / 21.;
            if t >= 1. {
                return;
            }
            let axis = (cue.at - cue.end).normalize_or_zero();
            let rock = tool == Action::Pick;
            let at = pos(cue.end, if rock { 1.05 } else { 0.87 });
            for j in 0..13 {
                let k = cue.owner * 177 + j;
                let d = pos(
                    axis * (0.2 + rand(k) * 0.76) + axis.perp() * (rand(k + 30) - 0.5) * 1.9,
                    0.45 + rand(k + 14) * 1.25,
                );
                let p = at + d * t - UP * t * t * 1.75;
                let chip = if rock { 0xb8c7cf } else { 0xe5aa63 };
                self.flare(
                    p,
                    (d - UP * t * 3.5) * 0.059,
                    0.021,
                    color(chip, 1. - t * t),
                );
                if rock && j % 2 == 0 {
                    self.ember(at, GOLD, k, t * 0.26, 0.26);
                }
            }
            self.fog(
                at,
                0.26 + 0.31 * t,
                rgb(if rock { 0x9db3cc } else { 0xb78557 }),
                0.46 * (1. - t),
                95,
            );
            return;
        }
        let (life, span, width) = match tool {
            Action::Knife if cue.height == 0. => {
                self.thrust(cue);
                return;
            }
            Action::Knife => (7., 1.5, 0.062),
            Action::Staff => (11., 2.2, 0.11),
            Action::Wand => (7., 0.8, 0.045),
            Action::Punch | Action::Bow | Action::Block => return,
            Action::Sword => (10., 1.97, 0.094),
            Action::Axe | Action::Pick => (12., 1.29, 0.14),
            Action::Cast(_) => return,
        };
        let t = self.ticks(cue.age) / life;
        if t >= 1. {
            return;
        }
        let forward = cue.end - cue.at;
        let backhand = tool == Action::Knife || tool == Action::Sword && cue.height > 0.;
        let sign = if (cue.hand == 0) != backhand { 1. } else { -1. };
        let tint = 0xcdedff;
        let a = 1. - smooth(t);
        for edge in [false, true] {
            let ink = if edge {
                color(0xfff9df, a)
            } else {
                color(tint, a * 0.73)
            };
            self.strip(21, ink, if edge { 2. } else { 40. }, 0., |u| {
                let v = t + u * (1. - t) + 0.29 * smooth(t) - 0.75;
                let d = circle(v * span * sign).rotate(forward);
                let p = pos(cue.at + d, 1.03 - v * 0.36);
                let w = pos(d.normalize_or_zero(), 0.32) * width * (u * PI).sin();
                if edge {
                    (p + w * 0.61, w * 0.14)
                } else {
                    (p, w)
                }
            });
        }
    }

    fn thrust(&mut self, cue: Cue) {
        let t = self.ticks(cue.age) / 6.;
        if t >= 1. {
            return;
        }
        let d = pos(cue.end - cue.at, 0.);
        // Two thin lines trail back along the blade from its point.
        let tip = self.hands[cue.owner][cue.hand] + d * 0.3;
        for (rise, reach) in [(0.045, 0.5), (-0.045, 0.34)] {
            self.flare(
                tip + UP * rise,
                -d * reach * (1. - t),
                0.016,
                color(0xe8f6ff, 0.8 * (1. - t)),
            );
        }
    }

    fn clang(&mut self, cue: Cue, seed: usize) {
        let t = self.ticks(cue.age) / 14.;
        let a = 1. - smooth(t);
        let out = pos((cue.end - cue.at).normalize_or_zero(), 0.);
        let p = pos(cue.at, 1.1) + out * 0.12;
        let tint = vec3(1.6, 1.1, 0.42);
        self.halo(p, 0.5 * a, tint.extend(0.7 * a));
        for i in 0..11 {
            let k = seed + i * 31;
            let angle = rand(k) * TAU;
            let d = out * 0.6 + self.cam.right * angle.cos() + self.cam.up * angle.sin();
            let q = p + d * (0.1 + 0.75 * t * (0.5 + rand(k + 1))) - UP * (0.7 * t * t);
            self.flare(q, d * (0.2 * a), 0.021, tint.extend(a));
        }
    }

    fn strike_sparks(&mut self, cue: Cue, seed: usize) {
        let t = self.ticks(cue.impact_age) / 11.;
        let tint = vec3(1.33, 0.62, 0.19);
        let strength = (cue.amount / 25.).clamp(0.24, 1.);
        let a = strength * (1. - smooth(t));
        let dir = pos((cue.at - cue.end).normalize_or_zero(), 0.);
        let center = pos(cue.at, self.chest(cue.at, 1.07)) - dir * 0.26;
        self.mote(center, 0.17 * a, tint, a);
        for i in 0..6 {
            let angle = rand(i + seed) * TAU;
            let d = dir * 0.71 + self.cam.right * angle.cos() + self.cam.up * angle.sin();
            let p = center + d * (0.06 + t * 0.58) * strength;
            self.flare(p, d * (0.27 * a), 0.032, tint.extend(a));
        }
    }
}
