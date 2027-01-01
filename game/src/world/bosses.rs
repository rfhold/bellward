//! What the great moves of the bosses are made of: ice, venom, blood, a dark gaze, mist and stone.
//! Each one ends where its rule ends and shows how wide it is there. None is a closed ring.
use super::breath::{DUSK, LUMP};
use crate::{
    draw::*,
    sim::{
        Actor, Beast, Snapshot,
        ails::Ail,
        beasts::{Animal, Boss, Clip},
    },
    spells::{air::STREAK, beam::smooth, lance::marks},
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec3, vec4};
use std::f32::consts::TAU;

/// Metres that each move reaches, and how far to its sides in radians, as in `Boss::strike`.
const ICE: [f32; 2] = [14., 0.1734];
const SPRAY: [f32; 2] = [7., 0.863];
const GAZE: [f32; 2] = [11., 0.348];
const DRINK: f32 = 2.4;
/// Seconds by which venom leaves the mouth before it hits, so that it is there then.
const EARLY: f32 = 0.12;
const CHARGE: f32 = 2.4;
/// Rime on the ground in the shader.
const RIME: f32 = 105.;
const VENOM: Vec3 = vec3(0.80, 1.20, 0.13);
const BLOOD: Vec3 = vec3(1.25, 0.03, 0.05);
const DREAD: Vec3 = vec3(0.26, 0.014, 0.06);
pub(super) const CLOAK: Vec3 = vec3(0.34, 0.31, 0.46);
const COLD: Vec3 = vec3(0.90, 1.16, 1.38);
const BASALT: Vec3 = vec3(0.140, 0.104, 0.078);

/// A place in a wedge: `far` metres ahead, `side` from -1 to 1 between its edges.
fn within(p: &Actor, far: f32, side: f32, wide: f32) -> Vec2 {
    p.at + Vec2::from_angle(side * wide).rotate(p.dir) * far
}

/// A corner of the shell: its place at rest, how far it stands out, and what moves it.
#[cfg(feature = "native")]
struct Knob {
    at: Vec3,
    out: Vec3,
    slots: [u16; 4],
    weights: [f32; 4],
}
#[cfg(feature = "native")]
struct Shell {
    points: Vec<Knob>,
    faces: Vec<[usize; 3]>,
}
/// The skin of an animal in few broad, uneven planes. All corners within a hand's breadth or two
/// become one, so the shell is closed, follows every limb and is rougher than the skin.
#[cfg(feature = "native")]
fn shell(kind: Beast) -> &'static Shell {
    use std::{collections::BTreeMap, sync::LazyLock};
    static SHELL: LazyLock<Shell> = LazyLock::new(|| {
        const CELL: f32 = 0.2;
        let mesh = &Beast::Troll.look().mesh;
        let mut seen = BTreeMap::new();
        let mut points: Vec<Knob> = vec![];
        let mut many: Vec<f32> = vec![];
        let mut all = vec![];
        for c in mesh.indices.iter().map(|&i| &mesh.corners[i as usize]) {
            let at = Vec3::from(c.position);
            let joint = (0..4).max_by(|&a, &b| c.weights[a].total_cmp(&c.weights[b]));
            let cell = (at / CELL).floor().as_ivec3().to_array();
            let n = *seen
                .entry((cell, c.slots[joint.unwrap()]))
                .or_insert_with(|| {
                    points.push(Knob {
                        at: Vec3::ZERO,
                        out: Vec3::ZERO,
                        slots: c.slots,
                        weights: c.weights,
                    });
                    many.push(0.);
                    points.len() - 1
                });
            points[n].at += at;
            points[n].out += Vec3::from(c.normal);
            many[n] += 1.;
            all.push(n);
        }
        for (n, p) in points.iter_mut().enumerate() {
            p.at /= many[n];
            p.out = p.out.normalize_or(UP) * (0.09 + 0.1 * rand(n * 5 + 1));
        }
        let faces = (all.chunks_exact(3).map(|f| [f[0], f[1], f[2]]))
            .filter(|[a, b, c]| a != b && b != c && a != c)
            .collect();
        Shell { points, faces }
    });
    debug_assert_eq!(kind, Beast::Troll);
    &SHELL
}

impl Frame {
    pub(crate) fn boss_effect(
        &mut self,
        state: &Snapshot,
        i: usize,
        p: &Actor,
        b: &Animal,
        skill: Boss,
    ) {
        let Some(act) = b.act else { return };
        let m = b.model();
        let hold = m.hold(act.clip);
        if skill == Boss::Slam {
            self.quake(p, b, 5., i);
            return;
        }
        if skill == Boss::Roar {
            self.roar(p, b, act.time - hold.map_or(0., |h| h[0]), i);
            return;
        }
        let hit = m.hits(act.clip).first().copied();
        let starts = hit.or(hold.map(|h| h[0])).unwrap_or(0.);
        let ends = hold.map_or(m.length(act.clip), |h| h[1]);
        let age = act.time - starts;
        // How far it is with its warning, from 0 to 1.
        let ready = (act.time / starts.max(0.01)).min(1.);
        self.sloped(p.at, p.lift);
        match skill {
            Boss::Ice if age < 0. => self.ice_gathers(p, b, ready, i),
            Boss::Ice => self.ice_breaks_out(p, age, m.length(act.clip) - act.time, i),
            Boss::Spray if age < -EARLY => self.venom_gathers(b, p, ready, i),
            Boss::Spray => self.venom(p, b, age + EARLY, m.length(act.clip) - act.time, i),
            Boss::Drink => self.blood(state, i, p, b, age),
            Boss::Gaze => {
                let out = 1. - smooth((act.time - ends) / 0.35);
                self.gaze(p, b, age, ready, out, i);
            }
            Boss::Mist => {
                let out = 1. - smooth((act.time - ends) / 0.35);
                self.cloak(p, smooth(1. + age / 0.2) * out, act.time, i);
            }
            Boss::Stone => {
                // Closed at the very moment that it protects him, and open again right after.
                let on = if age < 0. {
                    ready
                } else {
                    1. - (act.time - ends).max(0.) / 0.4
                };
                self.basalt_shell(p, b, on);
            }
            // It strikes at the end of the run, so nothing thins out before that.
            Boss::Charge => {
                let runs = act.clip == Clip::Charge;
                let on = if runs {
                    1.
                } else {
                    0.55 * smooth(act.time / m.length(act.clip))
                };
                self.bow_wave(p, act.time, on, runs, i);
            }
            _ => {}
        }
        self.level(p.lift);
    }

    /// Ice grows round his fist, and rime creeps over the ground where it is going to break out.
    fn ice_gathers(&mut self, p: &Actor, b: &Animal, ready: f32, seed: usize) {
        let (joint, local) = b.model().by(b.act.unwrap().clip);
        let fist = b.limbs(p, 0.)[joint].point(local);
        for k in 0..9 {
            let s = seed * 31 + k * 17;
            let grown = smooth(ready * 1.7 - 0.7 * rand(s));
            let turn = circle(k as f32 * 2.4 + rand(s + 1));
            let way = pos(p.dir * 1.3 + turn * 0.7, 0.9 * rand(s + 2) - 0.1).normalize();
            let size = (0.18 + 0.34 * rand(s + 3)) * grown;
            let at = fist + way * (0.28 * grown) + self.cam.eye * 0.3;
            self.ice_chip(at, way, size, TAU * rand(s + 4), s, 1.);
        }
        for k in 0..4 {
            let s = seed * 37 + k * 13;
            let u = (ready * 2. + rand(s)).fract();
            let at = fist - UP * (0.2 + 1.1 * u) + pos(circle(k as f32 * 1.9), 0.) * 0.25;
            let alpha = 0.4 * smooth(ready * 3.) * (1. - u) * smooth(u * 5.);
            self.dust(at, -UP, 0.25 + 0.3 * u, COLD, alpha, s);
        }
        self.rime_way(
            p,
            ICE[0] * smooth(ready * 1.15),
            0.7 * smooth(ready * 3.),
            seed,
        );
    }
    /// Rime over the whole wedge, as far as `front`.
    fn rime_way(&mut self, p: &Actor, front: f32, cover: f32, seed: usize) {
        for k in 0..26 {
            let s = seed * 41 + k * 11;
            let far = 0.9 + (ICE[0] - 1.) * k as f32 / 25.;
            let there = smooth((front - far) / 1.2 + 0.5) * cover;
            let half = far * ICE[1];
            let r = 0.75 + half * 0.62;
            let side = if k % 2 == 0 { 0.42 } else { -0.42 } * (0.6 + 0.8 * rand(s));
            let at = within(p, far.min(ICE[0] - r * 0.45), side, ICE[1]);
            if there < 0.02 || self.depth(at) > 0. {
                continue;
            }
            let turn = pos(circle(TAU * rand(s + 1)), 0.);
            let c = vec4(1., 1., 1., there);
            let (x, y) = (turn * (r * 1.2), turn.cross(UP) * r);
            self.card(pos(at, 0.02), x, y, c, RIME, rand(s + 2) * 9.);
        }
    }
    /// Splinters break out of the ground, from his feet to the end of the reach, and sink again.
    fn ice_breaks_out(&mut self, p: &Actor, age: f32, left: f32, seed: usize) {
        let front = ICE[0] * (0.35 + 0.65 * smooth(age / 0.1));
        let melts = smooth((left / 0.4).min((1.05 - age) / 0.45));
        self.rime_way(p, front, 0.95 * melts, seed);
        for k in 0..30 {
            let s = seed * 43 + k * 23;
            // Two of five stand along the edges, so that the width can be read.
            let far = 1.2 + (ICE[0] - 1.3) * ((k as f32 + 0.8 * rand(s)) / 30.).powf(0.8);
            let side = match k % 5 {
                0 => 0.86 + 0.14 * rand(s + 1),
                1 => -0.86 - 0.14 * rand(s + 1),
                _ => 1.5 * rand(s + 1) - 0.75,
            };
            let at = within(p, far, side, ICE[1]);
            let up = smooth((front - far) / 0.5 + 0.2) * smooth(melts * 1.5 - 0.5 * rand(s + 2));
            if up < 0.03 || self.depth(at) > 0. {
                continue;
            }
            let out = (at - p.at).normalize_or(p.dir);
            let lean = out * (0.35 + 0.5 * rand(s + 3))
                + out.perp() * (0.35 * side + 0.5 * (rand(s + 4) - 0.5));
            let axis = pos(lean, 1.).normalize();
            let long = (0.6 + 1. * rand(s + 5).powi(2)) * up;
            let mark = marks(s, 0.);
            let thick = 1.1 + 0.7 * rand(s + 6);
            self.spear(
                pos(at, -0.06) + axis * long,
                axis,
                long,
                thick,
                TAU * rand(s + 7),
                mark,
            );
            let low = pos(out.perp() * (rand(s + 8) - 0.5) * 0.5 + at, 0.05);
            let lies = pos(circle(TAU * rand(s + 9)), 0.4).normalize();
            self.ice_chip(low, lies, (0.1 + 0.14 * rand(s + 10)) * up, 0., s + 3, 0.95);
        }
        // A cold breath over it, soon gone.
        for k in 0..12 {
            let s = seed * 47 + k * 13;
            let far = front * (k as f32 + 0.6) / 12.;
            let at = within(p, far, 1.4 * rand(s) - 0.7, ICE[1]);
            let alpha = 0.3 * smooth(age / 0.06) * (1. - smooth((age - 0.1) / 0.4));
            let r = 0.4 + 0.05 * far + 0.6 * age;
            self.dust(
                pos(at, 0.35 + 0.5 * age),
                pos(p.dir, 0.3),
                r,
                COLD,
                alpha,
                s,
            );
        }
    }

    /// Venom gathers at her fangs and drips.
    fn venom_gathers(&mut self, b: &Animal, p: &Actor, ready: f32, seed: usize) {
        let (joint, local) = b.model().mouth;
        let mouth = b.limbs(p, 0.)[joint].point(local);
        for k in 0..7 {
            let s = seed * 31 + k * 17;
            let grown = smooth(ready * 1.8 - 0.8 * rand(s));
            let off = pos(circle(k as f32 * 2.4) * 0.16, 0.1 * (rand(s + 1) - 0.5));
            let r = (0.1 + 0.12 * rand(s + 2)) * grown;
            self.dust(mouth + off, -UP, r, VENOM, 0.9 * grown, s);
        }
        for k in 0..4 {
            let s = seed * 37 + k * 13;
            let u = (ready * 1.6 + rand(s)).fract();
            let top = mouth + pos(p.dir.perp(), 0.) * (0.3 * (rand(s + 1) - 0.5));
            let from = top.lerp(vec3(top.x, 0.03, top.z), u * u);
            let c = VENOM.extend(0.8 * smooth(ready * 2.));
            let wide = self.cam.right * 0.035;
            self.strip(4, c, STREAK, rand(s) * 9., |v| {
                (from + UP * (0.35 * v), wide)
            });
        }
    }
    /// Torn jets of venom out of her mouth, and the wet ground where they come down.
    fn venom(&mut self, p: &Actor, b: &Animal, age: f32, left: f32, seed: usize) {
        let (joint, local) = b.model().mouth;
        let mouth = b.limbs(p, 0.)[joint].point(local);
        let fades = smooth((left / 0.35).min((1.1 - age) / 0.5));
        let front = smooth(age / 0.2);
        // Puddles that run into each other. The outermost ones show how far and how wide it goes.
        for k in 0..38 {
            let s = seed * 43 + k * 19;
            let side = 2. * ((k as f32 * 0.618 + 0.1 * rand(s)).fract()) - 1.;
            let far = if k % 2 == 0 {
                SPRAY[0] * (0.84 + 0.06 * rand(s + 1))
            } else {
                SPRAY[0] * (0.2 + 0.6 * rand(s + 1).sqrt())
            };
            let r = (0.75 + 0.45 * rand(s + 2)) * (0.45 + 0.09 * far);
            let at = within(
                p,
                far,
                side * (SPRAY[1] - 0.6 * r / far) / SPRAY[1],
                SPRAY[1],
            );
            let wet = smooth((front - far / SPRAY[0]) / 0.15 + 0.8) * fades;
            if wet < 0.02 {
                continue;
            }
            let x = pos(circle(TAU * rand(s + 3)), 0.);
            let (x, y) = (x * (r * 1.3), x.cross(UP) * r);
            let c = (VENOM * (0.38 + 0.2 * rand(s + 4))).extend(0.5 * wet);
            self.card(pos(at, 0.1), x, y, c, LUMP, rand(s + 5) * 60.);
        }
        // Jets that swing and tear, each with a ragged head.
        let (eye, up) = (self.cam.eye, self.cam.up);
        for k in 0..18 {
            let s = seed * 53 + k * 29;
            // Two strands share a jet, so that it has no even edge.
            let jet = seed * 59 + k / 2 * 31;
            let t = (age - 0.07 * rand(jet) - 0.03 * (k % 2) as f32) / (0.3 + 0.16 * rand(jet + 1));
            if !(0. ..1.).contains(&t) {
                continue;
            }
            let side = ((k / 2) as f32 + 0.9 * (rand(jet + 2) - 0.5)) / 4. - 1.;
            let far = SPRAY[0] * (0.7 + 0.27 * rand(jet + 3));
            let end = pos(within(p, far, side * 0.93, SPRAY[1]), 0.08);
            let high = 0.9 + 1.1 * rand(jet + 4);
            let bend = pos(within(p, far * 0.5, side * 0.7, SPRAY[1]), high);
            let across = pos((end - mouth).xz().perp().normalize_or_zero(), 0.);
            let (head, tail) = (smooth(t * 1.7), smooth(t * 1.7 - 0.7));
            let wide = 0.16 + 0.2 * rand(s + 5);
            let tint = VENOM * (0.75 + 0.6 * rand(s + 7));
            let c = tint.extend(0.85 * smooth(t * 14.) * smooth((1. - t) * 3.));
            let swing = 0.22 * (rand(s + 8) - 0.5) + 0.12;
            let path = |v: f32| {
                let at = mouth.lerp(bend, v).lerp(bend.lerp(end, v), v);
                at + across * (swing * v * (v * 9. + s as f32 + age * 6.).sin())
            };
            self.strip(18, c, STREAK, rand(s + 6) * 50., |u| {
                let v = tail + (head - tail) * u;
                let along = (bend - mouth).lerp(end - bend, v);
                let r = wide * (0.25 + 1.5 * v);
                (path(v), eye.cross(along).normalize_or(up) * r)
            });
            let r = (0.12 + 0.3 * head) * (0.7 + 0.6 * rand(s));
            self.dust(path(head * 0.96), pos(p.dir, -0.5), r, tint, c.w * 0.9, s);
        }
    }

    /// Blood that is drawn out of whoever is bitten and into his mouth, in torn threads.
    fn blood(&mut self, state: &Snapshot, i: usize, p: &Actor, b: &Animal, age: f32) {
        let age = age + 0.08;
        if !(0. ..1.1).contains(&age) {
            return;
        }
        let (joint, local) = b.model().mouth;
        let mouth = b.limbs(p, 0.)[joint].point(local);
        let bitten = (state.actors.iter().enumerate())
            .filter(|(j, q)| {
                let to = q.at - p.at;
                let near = to.length() < DRINK + q.radius();
                *j != i && q.kind.living() && near && to.dot(p.dir) > 0.6 * to.length()
            })
            .min_by(|a, b| {
                let far = |q: &Actor| q.at.distance_squared(p.at);
                far(a.1).total_cmp(&far(b.1))
            })
            .map(|(_, q)| pos(q.at, 1.15));
        let (eye, up) = (self.cam.eye, self.cam.up);
        let Some(bitten) = bitten else {
            self.gasp(p, mouth, age, i);
            return;
        };
        // Strands of one stream: they reach him at once, sway, thicken in turn and run dry.
        for k in 0..6 {
            let s = i * 53 + k * 29;
            let side = (2 * k + 1) as f32 / 6. - 1.;
            let off = vec3(rand(s + 1) - 0.5, rand(s + 2) - 0.6, rand(s + 3) - 0.5);
            let from = bitten + off * vec3(0.4, 0.9, 0.4);
            let sway = 0.12 * (age * 7. + k as f32 * 1.7).sin();
            let swing = pos(p.dir.perp(), 0.) * (side * 0.35 + sway);
            let bend = from.lerp(mouth, 0.5) + swing + UP * (0.45 * rand(s + 4) - 0.05);
            let head = smooth(age / 0.09);
            let tail = smooth((age - 0.55 - 0.25 * rand(s + 7)) / 0.25);
            if tail >= 0.98 {
                continue;
            }
            let wide = 0.13 + 0.1 * rand(s + 5);
            let c = (BLOOD * (0.55 + 0.6 * rand(s + 8))).extend(0.95);
            self.strip(14, c, STREAK, rand(s + 6) * 50. - age * 3., |u| {
                let v = tail + (head - tail) * u;
                let at = from.lerp(bend, v).lerp(bend.lerp(mouth, v), v);
                let along = (bend - from).lerp(mouth - bend, v);
                let beat = 1. + 0.4 * (v * 9. - age * 22. + k as f32 * 2.1).sin();
                let r = wide * beat * (1.25 - 0.75 * v);
                (at, eye.cross(along).normalize_or(up) * r)
            });
        }
    }

    /// Nobody was there to bite: he sucks in dark air, from as far and as wide as he reaches.
    fn gasp(&mut self, p: &Actor, mouth: Vec3, age: f32, seed: usize) {
        let shown = smooth(age / 0.07) * (1. - smooth((age - 0.45) / 0.5));
        // One low drift. Its lumps overlap so far that none can be told from the next.
        for k in 0..34 {
            let s = seed * 59 + k * 31;
            let side = 2. * (k as f32 * 0.618).fract() - 1.;
            let u = ((k as f32 + 0.6 * rand(s)) / 34. - 0.35 * age).rem_euclid(1.);
            let share = 0.2 + 0.62 * u.sqrt();
            let far = DRINK * share;
            let r = 0.3 + 0.34 * share + 0.12 * rand(s + 1);
            let at = within(p, far, side * 0.72, 0.927);
            let way = (mouth.xz() - at).normalize_or(-p.dir);
            let ends = smooth(u * 6.) * smooth((1. - u) * 7.);
            let c = (DREAD * (0.5 + 0.2 * rand(s + 4))).extend(0.34 * shown * ends);
            let y = 0.1 + 0.25 * (1. - share) + 0.08 * rand(s + 2);
            let (x, z) = (pos(way, 0.) * (r * 1.4), pos(way.perp(), 0.) * r);
            self.card(pos(at, y), x, z, c, LUMP, rand(s + 5) * 60.);
        }
        // Torn wisps rise out of it into his mouth.
        let (eye, up) = (self.cam.eye, self.cam.up);
        for k in 0..5 {
            let s = seed * 61 + 900 + k * 23;
            let side = 2. * (k as f32 * 0.618 + 0.2 * rand(s)).fract() - 1.;
            let from = pos(
                within(p, DRINK * (0.5 + 0.35 * rand(s + 1)), side * 0.7, 0.927),
                0.15,
            );
            let bend = from.lerp(mouth, 0.6) - UP * (0.35 + 0.2 * rand(s + 2));
            let c = (DREAD * 0.8).extend(0.6 * shown);
            let wide = 0.16 + 0.12 * rand(s + 3);
            self.strip(12, c, STREAK, rand(s + 4) * 50. - age * 2., |v| {
                let at = from.lerp(bend, v).lerp(bend.lerp(mouth, v), v);
                let along = (bend - from).lerp(mouth - bend, v);
                (
                    at,
                    eye.cross(along).normalize_or(up) * (wide * (1.4 - 1.1 * v)),
                )
            });
        }
    }

    /// The air before his eyes goes dark and is drawn toward them, over all that he looks at.
    fn gaze(&mut self, p: &Actor, b: &Animal, age: f32, ready: f32, out: f32, seed: usize) {
        if out <= 0. {
            return;
        }
        let (joint, local) = b.model().mouth;
        let eyes = b.limbs(p, 0.)[joint].point(local) + UP * 0.14;
        // Before it holds, the dark comes out of him and grows over the ground.
        let spread = if age < 0. {
            0.95 * smooth(ready)
        } else {
            0.95 + 0.1 * smooth(age / 0.1)
        };
        let dark = if age < 0. {
            0.7 * smooth(ready * 2.)
        } else {
            1.
        } * out;
        for k in 0..60 {
            let s = seed * 43 + k * 19;
            let side = 2. * (k as f32 * 0.618).fract() - 1.;
            // It creeps toward him.
            let u = (rand(s) - 0.12 * (age + ready)).rem_euclid(1.);
            let share = if k % 3 == 0 {
                0.88 + 0.07 * rand(s)
            } else {
                0.07 + 0.83 * u.powf(1.25)
            };
            let far = GAZE[0] * share;
            let half = far * GAZE[1];
            let r = 0.4 + 0.42 * half;
            let at = within(p, far, side * (1. - 0.35 * r / half.max(0.5)), GAZE[1]);
            let ends = if k % 3 == 0 {
                1.
            } else {
                smooth(u * 8.) * smooth((1. - u) * 8.)
            };
            let alpha = 0.5 * dark * ends * smooth((spread - share) / 0.12 + 0.5);
            if alpha < 0.012 {
                continue;
            }
            let x = pos(p.dir, 0.) * (r * 1.35);
            let y = pos(p.dir.perp(), 0.) * (r * 0.85);
            let c = (DREAD * (0.7 + 0.5 * rand(s + 4))).extend(alpha);
            self.card(
                pos(at, 0.09 + 0.1 * rand(s + 5)),
                x,
                y,
                c,
                LUMP,
                rand(s + 6) * 60.,
            );
        }
        if age < 0. {
            return;
        }
        // The air itself: broad torn swathes that are drawn in, never two alike.
        let (eye, up) = (self.cam.eye, self.cam.up);
        for k in 0..10 {
            let s = seed * 53 + k * 29;
            let t = (age * (0.8 + 0.4 * rand(s + 7)) + rand(s)).fract();
            let side = 2. * (k as f32 * 0.618 + 0.2).fract() - 1.;
            let far = GAZE[0] * (0.5 + 0.45 * rand(s + 2));
            let from = pos(
                within(p, far, side * 0.8, GAZE[1]),
                0.35 + 0.8 * rand(s + 3),
            );
            let across = pos(p.dir.perp(), 0.);
            let bend = from.lerp(eyes, 0.45) + across * (1.8 * (rand(s + 4) - 0.5));
            let (head, tail) = (smooth(t * 1.3), smooth(t * 1.3 - 0.3));
            let wide = 0.2 + 0.26 * rand(s + 5);
            let c = (DREAD * 1.7).extend(0.5 * out * smooth(t * 5.) * smooth((1. - t) * 4.));
            self.strip(16, c, STREAK, rand(s + 6) * 50., |u| {
                let v = tail + (head - tail) * u;
                let at = from.lerp(bend, v).lerp(bend.lerp(eyes, v), v);
                let sway = across * (0.2 * (1. - v) * (v * 8. + age * 3. + s as f32).sin());
                let along = (bend - from).lerp(eyes - bend, v);
                let r = wide * (1.3 - 1.1 * v);
                (at + sway, eye.cross(along).normalize_or(up) * r)
            });
        }
    }
    /// Whoever stands under the gaze: the dark winds round them for as long as it holds them.
    pub(crate) fn spellbound(&mut self, state: &Snapshot, i: usize, a: &Actor) {
        let play = state.play.as_ref().unwrap();
        let Some(held) = play.fighters[i].ails.get(Ail::Hold) else {
            return;
        };
        let by = state.actors.get(held.by).and_then(|q| q.kind.beast());
        if by != Some(Beast::Dracula) || a.hp <= 0. {
            return;
        }
        let left = smooth(held.left as f32 / 18.);
        let r = a.radius().max(0.3);
        for k in 0..9 {
            let s = i * 37 + k * 13;
            let at = a.at + circle(k as f32 * 2.4) * (r * 1.5 * rand(s));
            self.dust(
                pos(at, 0.12),
                pos(circle(rand(s) * TAU), 0.2),
                r * 1.5,
                DREAD,
                0.55 * left,
                s,
            );
        }
        for k in 0..12 {
            let s = i * 41 + k * 17;
            let u = (self.time * (0.5 + 0.2 * rand(s)) + rand(s + 1)).fract();
            let way = circle(k as f32 * 2.4 + 1.2 * u);
            let at = pos(a.at + way * (r * (1.25 - 0.5 * u)), 0.15 + 1.3 * u);
            let thin = smooth(u * 5.) * smooth((1. - u) * 2.5);
            let r = 0.16 + 0.14 * rand(s + 2);
            self.dust(at, UP, r, DREAD * 1.3, 0.6 * left * thin, s);
        }
    }

    /// The mist that he is while nothing can touch him. It trails after him.
    pub(super) fn cloak(&mut self, p: &Actor, thick: f32, time: f32, seed: usize) {
        if thick <= 0. {
            return;
        }
        for k in 0..44 {
            let s = seed * 13 + k * 7;
            let u = (rand(s) + time * 1.5).fract();
            // A third of it hangs behind.
            let back = if k % 3 == 0 { 0.4 + 1.7 * u } else { 0.25 * u };
            let way = circle(k as f32 * 2.4 + 0.8 * time);
            let at = p.at + p.dir * (0.45 - back) + way * (0.6 * rand(s + 1).sqrt());
            let y = 0.15 + 1.5 * rand(s + 2) * (1. - 0.4 * back);
            let r = 0.36 + 0.22 * rand(s + 3) + 0.15 * u;
            let alpha = 0.62 * thick * smooth(u * 5.) * smooth((1. - u) * 3.);
            let tint = CLOAK * (0.7 + 0.6 * rand(s + 4));
            let at = pos(at, y.max(0.12)) + self.cam.eye * 0.5;
            self.dust(at, pos(way, 0.4), r, tint, alpha, s);
        }
    }

    /// A rough shell of basalt over all of him. It climbs from his feet to his head as it closes,
    /// and sinks back into the skin as `on` falls from 1 to 0.
    #[cfg(feature = "native")]
    fn basalt_shell(&mut self, p: &Actor, b: &Animal, on: f32) {
        if on <= 0. {
            return;
        }
        let shell = shell(b.kind);
        let limbs = b.limbs(p, 0.);
        let joints = &b.model().joints;
        let points: Vec<[Vec3; 2]> = (shell.points.iter())
            .map(|c| {
                let mut out = [Vec3::ZERO; 2];
                for (&slot, &weight) in c.slots.iter().zip(&c.weights) {
                    let (limb, joint) = (&limbs[usize::from(slot)], &joints[usize::from(slot)]);
                    out[0] += (limb.at + limb.turn * (c.at - joint.rest)) * weight;
                    out[1] += limb.turn * c.out * weight;
                }
                out
            })
            .collect();
        for (k, face) in shell.faces.iter().enumerate() {
            let high = face.iter().map(|&n| shell.points[n].at.y).sum::<f32>() / 3.;
            let late = 0.72 * (high / b.model().height).clamp(0., 1.) + 0.12 * rand(k);
            let up = smooth((on * 1.001 - late) / 0.16);
            if up <= 0. {
                continue;
            }
            let skin = face.map(|n| points[n][0]);
            let middle = (skin[0] + skin[1] + skin[2]) / 3.;
            let tri: [Vec3; 3] = std::array::from_fn(|n| {
                let [at, out] = points[face[n]];
                middle.lerp(at, up) + out * (up * 1.3 - 0.3)
            });
            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or(UP);
            let tone = 0.7 + 0.6 * rand(k * 7 + 3);
            self.face(tri, BASALT * (self.sun(n) * tone), 1.);
        }
    }
    #[cfg(not(feature = "native"))]
    fn basalt_shell(&mut self, _: &Actor, _: &Animal, _: f32) {}

    /// Air that he pushes before him as far as he strikes, and low dust that he leaves behind.
    fn bow_wave(&mut self, p: &Actor, time: f32, on: f32, runs: bool, seed: usize) {
        let [dust, _] = super::blows::ground(self.base, p.at);
        let bright = smooth((dust.x - 1.) / 0.4);
        let dust = (DUSK * dust.y).lerp(dust, bright);
        // Dust and air pile up before him, out to where he strikes, and are torn off to both sides.
        let heap = (dust * (0.8 + 0.3 * bright)).lerp(Vec3::splat(1.), 0.25);
        for k in 0..26 {
            let s = seed * 37 + k * 23;
            let u = (rand(s) + time * (1.2 + 0.5 * rand(s + 1))).fract();
            let side = 2. * (k as f32 * 0.618).fract() - 1.;
            let turn = side * (0.35 + 1.05 * u);
            let r = (0.42 + 0.34 * rand(s + 2)) * (0.7 + 0.5 * u);
            let far = (CHARGE - 0.7 * r) * (1. - 0.16 * rand(s + 3) - 0.12 * u);
            let way = Vec2::from_angle(turn).rotate(p.dir);
            let x = pos(way.perp(), 0.) * (r * 1.5);
            let y = pos(way, 0.) * r + UP * 0.12;
            let alpha = (0.5 + 0.2 * bright) * on * smooth(u * 5.) * smooth((1. - u) * 1.8);
            let c = heap * (0.82 + 0.3 * rand(s + 4));
            let at = pos(p.at + way * far, 0.14 + 0.2 * rand(s + 5));
            self.card(at, x, y, c.extend(alpha), LUMP, rand(s + 6) * 60.);
        }
        // Air that tears past his shoulders.
        let (eye, up) = (self.cam.eye, self.cam.up);
        for k in 0..10 {
            let s = seed * 31 + k * 17;
            let t = (rand(s) + time * (1.5 + 0.7 * rand(s + 1))).fract();
            let sign = if k % 2 == 0 { 1. } else { -1. };
            let wide = 0.7 + 0.8 * rand(s + 2);
            let high = 0.4 + 1.5 * rand(s + 3);
            let path = |v: f32| {
                let out = sign * wide * (0.25 + 1.1 * (v * 1.6).min(1.).sqrt());
                pos(
                    p.at + p.dir * (CHARGE * (0.95 - 1.7 * v)) + p.dir.perp() * out,
                    high * (0.5 + 0.5 * v),
                )
            };
            let (head, tail) = (smooth(t * 1.3), smooth(t * 1.3 - 0.35));
            let alpha = 0.42 * on * smooth(t * 5.) * smooth((1. - t) * 3.);
            let r = 0.12 + 0.16 * rand(s + 4);
            self.strip(
                12,
                heap.lerp(Vec3::ONE, 0.4).extend(alpha),
                STREAK,
                rand(s + 5) * 50.,
                |u| {
                    let v = tail + (head - tail) * u;
                    let along = path(v + 0.02) - path(v - 0.02);
                    (path(v), eye.cross(along).normalize_or(up) * r)
                },
            );
        }
        for k in 0..22 {
            let s = seed * 43 + k * 19;
            let u = (rand(s) + time * 1.9).fract();
            let side = p.dir.perp() * ((rand(s + 1) - 0.5) * (1.1 + 0.9 * u));
            let back = if runs { 3.6 } else { 1.4 };
            let at = p.at - p.dir * (back * u - 0.5) + side;
            let r = 0.45 + 0.6 * u;
            let c = dust * (0.75 + 0.25 * bright) * (0.85 + 0.2 * rand(s + 2));
            let alpha = 0.42 * on * smooth(u * 6.) * (1. - u);
            let (x, y) = (
                pos(p.dir, 0.) * (r * 1.3),
                pos(p.dir.perp(), 0.) * (r * 0.8),
            );
            self.card(
                pos(at, 0.12),
                x,
                y + UP * 0.06,
                c.extend(alpha),
                LUMP,
                rand(s + 3) * 60.,
            );
        }
    }
}
