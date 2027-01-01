//! The ice lance. Every piece is a card that the shader fills with traced ice, kinds 160 to 165.
use crate::{
    draw::*,
    sim::{DT, Effect, Kind, Snapshot, Spell},
    spells::beam::smooth,
    spells::crystal::{COLD, Crystal, Cut, MELTS, PULL, Shard},
    spells::magic::FROST,
    spells::spar::{spar_pieces, strong},
};
use glam::{Vec2, Vec3, Vec4};
use std::f32::consts::TAU;

/// Length of a power 1 spear. The shader holds its width.
pub(crate) const LENGTH: f32 = 1.95;
/// Speed of the lance in the simulation, for the age of its wake.
const SPEED: f32 = 24.;

/// Seed and crack share a channel. Cracks run from 0 to 1.
pub(crate) fn marks(seed: usize, crack: f32) -> f32 {
    (seed % 61) as f32 + 0.01 + 0.98 * crack.clamp(0., 1.)
}

/// Half the width grows with the power, but the strongest is long and not broad.
fn girth(s: f32) -> f32 {
    s.min(1.35 - 1.0 * (s - 1.35).max(0.))
}
impl Frame {
    /// How far off its line a lance is held: above the shoulder and on the side that leaves the body in view.
    pub(crate) fn aloft(&self, dir: Vec3, hand: usize, s: f32, stack: u8) -> Vec3 {
        if strong(stack) {
            return self.beside(dir, hand);
        }
        let side = dir.cross(UP);
        let arm = if hand == 0 { -0.9 } else { 0.9 };
        let far = (arm - 3.5 * side.dot(self.cam.eye)).clamp(-1., 1.);
        // Away from the viewer a little is enough, the slope of the view does the rest.
        let out = 0.62 - 0.30 * side.dot(self.cam.eye).abs();
        UP * (0.72 + 0.14 * s) + side * (out * far)
    }
    /// A card whose shader coordinates are metres at power 1: `along` from the origin, `half` across.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ice_card(
        &mut self,
        kind: f32,
        origin: Vec3,
        axis: Vec3,
        side: Vec3,
        along: [f32; 2],
        half: f32,
        scale: f32,
        c: Vec4,
        phase: f32,
    ) {
        let point = |x: f32, y: f32| {
            let p = origin + (axis * x + side * y) * scale;
            Vertex::new(p, c, kind, x, y, phase)
        };
        let [from, to] = along;
        let (a, b, c, d) = (
            point(from, -half),
            point(from, half),
            point(to, half),
            point(to, -half),
        );
        self.fx.extend([a, b, c, a, c, d]);
    }
    /// A splinter of ice. `turn` rolls it round its own length.
    pub(crate) fn ice_chip(
        &mut self,
        p: Vec3,
        axis: Vec3,
        size: f32,
        turn: f32,
        seed: usize,
        a: f32,
    ) {
        let long = 2.2 * size * (0.4 + 0.6 * a);
        self.crystal(Crystal {
            at: p - axis.normalize_or(UP) * (0.5 * long),
            axis,
            long,
            wide: 0.46 * size * a.min(1.),
            roll: turn,
            cut: if seed.is_multiple_of(3) {
                Cut::Lump
            } else {
                Cut::Spike
            },
            thin: Vec3::ZERO,
            seed,
            crack: 0.,
            hoar: 0.,
            cover: if a > 0.01 { 1. } else { 0. },
        });
    }

    pub(crate) fn lance(&mut self, v: Effect, tick: u32, share: f32, thrower: Option<Vec2>) {
        let hit = matches!(v.kind, Kind::Hit(Spell::Lance));
        let age = if hit { v.age } else { 0. };
        let height = if hit && v.height > 0. { v.height } else { 1.12 };
        let tip = pos(v.a, height);
        let dir = pos(v.b, 0.).normalize_or(Vec3::Z);
        let side = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let seed = v.born as usize + v.owner * 193 + v.hand * 47;
        // In the training grounds the spear has grown in the hand and leaves whole.
        let s = if self.grounds {
            v.size()
        } else {
            1. + (v.size() - 1.) * (v.flight / 0.9).min(1.)
        };
        let struck = v.direct.is_some() || v.struck.is_some();

        // The shaft. At the contact it stops dead, full of cracks. In the next moment it is in pieces.
        let contact = v.direct.is_some();
        let whole = !hit || age < 0.5 * DT;
        let full = LENGTH * s;
        let length = if self.grounds {
            full
        } else {
            (v.flight + 0.62 + 0.3 * (s - 1.)).min(full)
        };
        // A shield has thrown it back: it is older than its way. It comes out of the shield and not through it.
        let flown = tick.saturating_sub(v.born) as f32 * DT * SPEED;
        let thrown = self.grounds && flown > v.flight + 1.2;
        let length = if thrown {
            length.min(v.flight + 0.10)
        } else {
            length
        };
        // From over the shoulder it glides onto its line, the point first. What has hit lies on it.
        // Its end follows once it is past the thrower, also when the point has hit by then.
        let (fore, aft) = if self.grounds && !thrown {
            let over = self.aloft(dir, v.hand, s, v.stack);
            let point = if hit { 0. } else { 1. - smooth(v.flight / 1.5) };
            let behind = 1. - smooth((v.flight / full - 0.80) / 0.50);
            // A strong one is thick. It tilts, so that it keeps its distance from the head until it is past.
            let passes = (thrower.filter(|_| strong(v.stack)))
                .map(|at| (v.a - at).dot(flat(dir)) / full)
                .filter(|u| *u < 1.3);
            let tilt = passes.map_or(0., |u| {
                (1. - point) * (1. / u.clamp(0.55, 1.) - 1.) + 0.16 * (1. - smooth((u - 0.9) / 0.4))
            });
            (over * point, over * (behind + tilt))
        } else {
            (Vec3::ZERO, Vec3::ZERO)
        };
        // A short wake of cold air. It keeps its place in the world, thins and sinks.
        let step = 0.34;
        let last = (v.flight / step) as usize;
        for i in last.saturating_sub(20)..last {
            let k = seed + i * 37;
            let run = (i as f32 + rand(k)) * step;
            let t = age + (v.flight - run) / SPEED - 0.6 * s / SPEED;
            let u = t / (0.17 + 0.12 * rand(k + 1));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let off = side * (rand(k + 2) - 0.5) * 0.16 * s;
            let on = fore.lerp(aft, ((v.flight - run) / length.max(0.1)).min(1.));
            let at = tip + on - dir * (v.flight - run) + off - UP * (0.25 * u * u);
            let mut p = self.chill(
                at,
                dir * ((0.26 + 0.16 * u) * s),
                (0.11 + 0.14 * u) * s,
                u,
                k,
            );
            p.cover = 0.60 * smooth(u / 0.1) * (1. - smooth(u));
            p.worn = 0.25 + 0.5 * u;
            self.gas(p);
        }

        if whole {
            let tip = if hit && contact {
                tip + dir * 0.08
            } else {
                tip
            };
            self.glow(flat(tip - dir * length), flat(tip), FROST * 0.10, 0.8 * s);
            let roll = v.flight * 0.35 + seed as f32;
            let (point, end) = (tip + fore, tip - dir * length + aft);
            let (axis, long) = ((point - end).normalize_or(dir), point.distance(end));
            let mark = marks(seed, if hit { 1. } else { 0. });
            if strong(v.stack) {
                self.spar(point, axis, long, s, seed as f32, mark);
            } else {
                self.spear(point, axis, long, s, roll, mark);
            }
        } else {
            let normal = v.ward_normal.map_or(-dir, |n| pos(n, 0.));
            let away = if struck { normal } else { dir };
            let key = seed * 31 + 7;
            self.strew(key, tick.saturating_sub(1), v.a, v.lift, || {
                let axis = (dir * length - aft).normalize_or(dir);
                let mut all = if strong(v.stack) {
                    spar_pieces(tip, axis, away, length, s, (seed, seed as f32))
                } else {
                    lance_pieces(tip, axis, away, length, s, seed)
                };
                if let Some(at) = thrower {
                    all.iter_mut().for_each(|p| clear_of(p, at, dir));
                }
                all
            });
        }
        if hit && struck {
            self.lance_dust(v, tip, dir, seed, share);
        }
    }

    /// The spear itself, `length` of it behind the tip. Short of its length it is thin in proportion.
    pub(crate) fn spear(
        &mut self,
        tip: Vec3,
        dir: Vec3,
        length: f32,
        s: f32,
        roll: f32,
        mark: f32,
    ) {
        let near = smooth(length / (0.8 * s));
        let shaft = Crystal {
            at: tip - dir * length,
            axis: dir,
            long: length,
            wide: 0.285
                * girth(s)
                * (0.45 + 0.55 * near)
                * (0.75 + 0.25 * (length / (LENGTH * s)).min(1.)),
            roll,
            cut: Cut::Spear,
            thin: Vec3::ZERO,
            seed: mark as usize,
            crack: mark.fract(),
            hoar: 0.16,
            cover: 1.,
        };
        self.shade_of(&shaft);
        self.crystal(shaft);
        // Smaller ones have grown together with it at its thick end.
        let (right, up) = (dir.cross(UP).normalize_or(Vec3::X), UP);
        for i in 0..2 {
            let k = mark as usize * 17 + i * 29;
            let a = circle(roll + TAU * (i as f32 + 0.5 * rand(k)) / 2.);
            let out = right * a.x + up * a.y;
            let long = length * (0.30 + 0.26 * rand(k + 1));
            self.crystal(Crystal {
                at: tip - dir * (length * (0.84 - 0.20 * rand(k + 2)))
                    + out * (0.135 * girth(s) * near),
                axis: (dir - out * 0.02).normalize(),
                long,
                wide: 0.125 * girth(s) * near,
                roll: a.x,
                cut: Cut::Sliver,
                thin: Vec3::ZERO,
                seed: k,
                crack: mark.fract(),
                hoar: 0.20,
                cover: 1.,
            });
        }
    }

    /// It bursts: ice dust sprays back from the contact, and a cold light falls on what is near.
    fn lance_dust(&mut self, v: Effect, tip: Vec3, dir: Vec3, seed: usize, share: f32) {
        let (t, s) = (v.age + DT, v.size());
        let light = (1. - t / 0.15).max(0.);
        self.glow(
            flat(tip),
            flat(tip),
            FROST * (0.60 * light * share),
            2.3 * s,
        );
        let (right, up, eye) = (self.cam.right, self.cam.up, self.cam.eye);
        let from = tip + eye * (0.22 * s);
        // A stronger one makes more dust, not larger scraps.
        let (grains, fine) = if strong(v.stack) {
            (34, 0.52)
        } else {
            (18, 1.)
        };
        for i in 0..grains {
            let k = seed + 500 + i * 41;
            let u = t / (0.12 + 0.13 * rand(k));
            if u >= 1. {
                continue;
            }
            let a = circle(TAU * (i as f32 * 0.618 + 0.3 * rand(k + 1)));
            let way =
                (right * a.x + up * (0.8 * a.y) - dir * (0.3 + 1.1 * rand(k + 4))).normalize_or(up);
            // Most stays near the contact, a few pieces fly far.
            let run = (1. - (1. - u).powi(3)) * (0.20 + 1.15 * rand(k + 2).powi(2)) * s;
            let at = from + way * run - UP * (6. * t * t);
            let half = (0.20 + 0.36 * u) * (0.45 + 1.0 * rand(k + 3)) * s * fine;
            let turn = circle(TAU * rand(k + 5));
            // Some are drawn out along their way, so the cloud has no even edge.
            let x = if i % 3 == 0 {
                way * (1.9 * half)
            } else {
                (right * turn.x + up * turn.y) * half
            };
            let mut p = self.chill(at, x, half, 0.35 + 0.6 * u, k);
            p.cover = 0.80 * (1. - smooth((u - 0.25) / 0.75));
            p.worn = 0.42 + 0.5 * u;
            p.tint = COLD.lerp(Vec3::splat(0.9), 0.55) * (3.2 - 1.8 * u);
            self.gas(p);
        }
    }

    /// Ice on the lower legs of a human hit by a lance, for as long as they are slowed.
    pub(crate) fn lance_grip(&mut self, state: &Snapshot, id: usize, j: &[Vec3; 17]) {
        let a = &state.actors[id];
        let frozen = state
            .play
            .as_ref()
            .is_some_and(|p| p.fighters[id].frozen > 0.);
        if a.grip == 0 || a.chill <= 0. || !a.kind.living() || frozen {
            return;
        }
        let t = self.ticks(state.tick.saturating_sub(a.grip_start)) * DT;
        let melt = smooth(self.left(a.chill) / 0.45);
        let grown = (1. - (1. - (t / 0.22).min(1.)).powi(3)) * (0.35 + 0.65 * melt);
        let bulk = 1. + 0.14 * f32::from(a.grip.clamp(1, 3) - 1);
        if self.depth(a.at) <= 0. {
            let mid = flat(j[7]).lerp(flat(j[13]), 0.5);
            self.hoar_patch(mid, 0.66 * bulk, grown, melt, id * 17 + 5);
        }
        let crack = 0.6 * smooth(1. - self.left(a.chill) / 0.5);
        let mut ice = vec![];
        let size = 0.9 * bulk;
        self.encase_legs(&mut ice, j, size, id * 29 + 7, smooth(t * 9.) * grown);
        for c in &mut ice {
            (c.crack, c.cover) = (crack, smooth(melt * 3.));
        }
        self.crystals(ice);
    }
}

/// The shaft breaks where it stopped, into a few large pieces. They bounce off, turn, fall and slide.
/// `away` points from what was hit, or on where nothing was hit.
fn lance_pieces(tip: Vec3, dir: Vec3, away: Vec3, length: f32, s: f32, seed: usize) -> Vec<Shard> {
    let side = dir.cross(UP).normalize_or(Vec3::X);
    let mut all = vec![];
    // Where a piece ends and begins behind the tip, as shares of the shaft, how thick it is, and how
    // far above the middle it lies.
    const PARTS: [(f32, f32, f32, f32); 5] = [
        (0.05, 0.27, 0.52, 0.),
        (0.24, 0.55, 0.74, 0.34),
        (0.27, 0.50, 0.56, -0.42),
        (0.53, 0.83, 0.90, 0.),
        (0.81, 1.00, 0.62, 0.),
    ];
    let hand = if seed.is_multiple_of(2) { 1. } else { -1. };
    for (i, (front, back, thick, over)) in PARTS.into_iter().enumerate() {
        let k = seed + 1009 + i * 89;
        let wide = 0.285 * girth(s);
        // What was near the contact is thrown aside, the rest bounces back.
        let near = 1. - front;
        let out = side * (hand * [1., -1., 1., 1., -0.6][i]);
        let kick = away * (2.0 + 2.8 * rand(k + 1))
            + out * ((1.0 + 1.9 * rand(k + 2)) * (0.5 + 1.0 * near))
            + UP * (0.9 * rand(k + 3) * near + 1.3 * over - 0.2);
        all.push(Shard {
            ice: Crystal {
                at: tip - dir * (back * length) + UP * (over * wide),
                axis: dir,
                long: (back - front) * length,
                wide: wide * thick,
                roll: seed as f32 + i as f32 * 0.7,
                cut: Cut::Block,
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.45 + 0.4 * rand(k + 4),
                hoar: 0.,
                cover: 1.,
            },
            kick,
            run: Vec3::ZERO,
            pull: 27.,
            melt: MELTS,
            spin: (5. + 8. * rand(k + 5)) * if rand(k + 6) < 0.5 { 1. } else { -1. },
            wait: 0.,
            life: 1.5 + 0.9 * rand(k + 7),
        });
    }
    // Splinters spray from the contact.
    for i in 0..30 {
        let k = seed + i * 83;
        let a = circle(TAU * (i as f32 * 0.618 + 0.3 * rand(k + 1)));
        let way =
            (away * (0.25 + 1.1 * rand(k)) + side * a.x + UP * (0.8 * a.y + 0.25)).normalize();
        let long = (0.08 + 0.24 * rand(k + 5).powi(2)) * s;
        all.push(Shard {
            ice: Crystal {
                at: tip + away * (0.05 + 0.25 * rand(k + 4)) + way * 0.05,
                axis: way,
                long,
                wide: long * (0.16 + 0.12 * rand(k + 6)),
                roll: a.x * 3.,
                cut: Cut::Spike,
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 0.25,
                cover: 1.,
            },
            kick: way * (2.2 + 5.2 * rand(k + 2)),
            run: Vec3::ZERO,
            pull: 0.75 * PULL,
            melt: MELTS,
            spin: (rand(k + 10) - 0.5) * 30.,
            wait: 0.,
            life: 0.8 + 0.8 * rand(k + 11),
        });
    }
    all
}

/// A piece never comes to lie in somebody: it stops short of him or slides past.
fn clear_of(p: &mut Shard, who: Vec2, dir: Vec3) {
    let mid = p.ice.at + p.ice.axis * (0.5 * p.ice.long);
    let high = (mid.y - 0.42 * p.ice.wide).max(0.);
    let lands = (p.kick.y + (p.kick.y.powi(2) + 2. * p.pull * high).sqrt()) / p.pull;
    let time = lands + 0.13;
    let room = 0.55 + 0.5 * p.ice.long.max(p.ice.wide);
    let (from, way) = (flat(mid), flat(p.kick) * time);
    // The nearest it comes to him on its way.
    let t = ((who - from).dot(way) / way.length_squared().max(0.0001)).clamp(0., 1.);
    if (from + way * t).distance(who) >= room {
        return;
    }
    let across = flat(dir).perp();
    let side = if (from + way - who).dot(across) < 0. {
        -1.
    } else {
        1.
    };
    // What starts before him stays before him, or it seems to stick in him.
    let ahead = (from - who).dot(flat(dir));
    let rest = if ahead > 0.3 {
        who + flat(dir) * (1.10 * room) + across * (side * 0.45 * room)
    } else {
        who + across * (side * 1.10 * room)
    };
    let kick = (rest - from) / time;
    (p.kick.x, p.kick.z) = (kick.x, kick.y);
}
