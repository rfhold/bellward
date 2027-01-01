use crate::{
    draw::*,
    sim::{
        DT, Snapshot, Spell,
        play::{Action, Cue, CueKind, Fighter},
    },
    spells::beam::{GOLD, smooth},
};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

const WATER: Vec3 = vec3(0.34, 0.84, 1.02);

impl Frame {
    pub(crate) fn flourish(&mut self, state: &Snapshot) {
        let Some(play) = &state.play else { return };
        for (id, (p, body)) in state.actors.iter().zip(&play.fighters).enumerate() {
            if !self.posed(id) {
                continue;
            }
            if !self.show_cast(p.at, p.lift) {
                continue;
            }
            let foot = pos(p.at, 0.05);
            if body.doll.is_none() && p.hp > 0. {
                self.gathering(id, body, state);
                self.growing(id, state);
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
        for &(cast, age) in &play.memory.broken {
            if !self.show_cast(flat(cast.at), cast.lift) {
                continue;
            }
            self.broken_cast(cast, age);
        }
        self.blows_land(state, |cue| by_ice(state, cue));
        for &cue in &play.cues {
            // What follows a body stays at its feet.
            let follows = matches!(cue.kind, CueKind::Own(..) | CueKind::Rise(_));
            if (follows || matches!(cue.kind, CueKind::Slash(_) | CueKind::Hit))
                && !self.posed(cue.owner)
            {
                continue;
            }
            let body = state.actors.get(cue.owner).filter(|_| follows);
            if !self.show_cast(
                body.map_or(cue.at, |a| a.at),
                body.map_or(cue.lift, |a| a.lift),
            ) {
                continue;
            }
            let age = self.ticks(cue.age);
            let seed = cue.owner * 107 + cue.hand * 13;
            let at = pos(cue.at, 0.09);
            match cue.kind {
                CueKind::Blink => self.steps_through(state, cue),
                CueKind::Slash(tool) => self.swipe(cue, tool, state),
                CueKind::Block if age < 40. => self.parries(cue, seed, state),
                CueKind::Break if age < 54. => {
                    // A carried shield holds; only a Guard of light flies to pieces.
                    // The blow that broke it was blocked in the same tick. The arm is down soon after.
                    let carried = play.cues.iter().any(|c| {
                        matches!(c.kind, CueKind::Block) && (c.owner, c.age) == (cue.owner, cue.age)
                    });
                    if carried {
                        self.breaks_up(cue, seed, state);
                    } else if age < 30. {
                        self.guard_breaks(cue);
                    }
                }
                CueKind::Own(element, level) if age < 46. => {
                    self.own(cue, state, usize::from(element), level);
                }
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
                        if age < 0.16 && self.depth(flat(p)) > 0. {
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
                    let wet = self.depth(cue.at) > 0.;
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
                CueKind::Splash if age < 23. => self.splash(&cue, state, age / 23.),
                CueKind::Shock if age < 10. => self.conducted(cue),
                CueKind::Dry | CueKind::Freeze if age < 22. => {
                    let t = age / 22.;
                    for i in 0..9 {
                        let d = pos(circle(rand(seed + i) * TAU), 0.);
                        let p = at + d * (0.28 + t * 0.58) + UP * (rand(i + 17) * 0.86 + t * 0.72);
                        if matches!(cue.kind, CueKind::Dry) {
                            self.fog(p, 0.19 + t * 0.33, rgb(0xffefd4), 0.48 * (1. - t), i);
                        } else {
                            let size = 0.03 + 0.06 * rand(seed + i + 40).powi(2);
                            self.ice_chip(
                                p,
                                (d + UP * rand(i)).normalize(),
                                size,
                                t * 6.,
                                i,
                                1. - t,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The charge of a Strike in the hands. All other spells gather in `casting` and `lulls`.
    fn gathering(&mut self, id: usize, body: &Fighter, state: &Snapshot) {
        let h = body.gesture;
        if h.action != Some(Action::Cast(Spell::Strike)) || body.progress().is_none() {
            return;
        }
        let age = self.ticks(h.age);
        let head = super::healing::Body::of(state, id).map_or(Vec3::splat(99.), |b| b.head());
        self.charges(
            id,
            (age / h.due.max(1) as f32).min(1.),
            h.power,
            age * DT,
            head,
        );
    }
    fn swipe(&mut self, cue: Cue, tool: Action, state: &Snapshot) {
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
        if tool == Action::Knife && cue.height == 0. {
            self.stabbed(cue);
        } else {
            self.smeared(cue, tool, state);
        }
    }
}

/// Whether ice began this blow. Ice bursts where it hits and draws no sparks.
fn by_ice(state: &Snapshot, cue: &Cue) -> bool {
    use crate::sim::{Kind::*, Spell::*};
    let Some(who) = state.actors.get(cue.owner) else {
        return false;
    };
    let since = cue.impact_age as f32 * DT;
    state
        .effects
        .iter()
        .chain(&state.stream_history)
        .any(|v| match v.kind {
            Hit(Lance) => v.direct == Some(cue.owner) && (v.age - since).abs() < 2.5 * DT,
            // A stream does little at a time. A stronger blow in between starts a count of its own.
            Ray(Ice) | Tail(Ice) => v.direct == Some(cue.owner) && cue.impact_age >= cue.elapsed,
            // The front of Frost came by at that moment.
            Wave(Flash) => {
                let front = |t: f32| {
                    let mut then = *v;
                    then.age = t.max(0.);
                    then.radius()
                };
                let gap = who.gap(v.a);
                front(v.age - since + 3. * DT) >= gap && front(v.age - since - 3. * DT) <= gap
            }
            _ => false,
        })
}
