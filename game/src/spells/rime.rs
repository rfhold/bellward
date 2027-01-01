//! Ice on a frozen body: plates that grow from the feet up, and that lie about once it breaks.
use crate::{
    draw::*,
    sim::{DT, Snapshot, play::CueKind},
    spells::{
        beam::smooth,
        crystal::{Crystal, Cut, MELTS, PULL, Shard},
    },
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// Bones with half the width of the body at both ends, the blocks round them, and how long, wide and steep
/// these are. Heavy at the feet, thinner upward.
pub(crate) struct Limb {
    bone: (usize, usize),
    girth: [f32; 2],
    blocks: usize,
    long: f32,
    wide: f32,
}
const fn limb(a: usize, b: usize, girth: [f32; 2], blocks: usize, long: f32, wide: f32) -> Limb {
    Limb {
        bone: (a, b),
        girth,
        blocks,
        long,
        wide,
    }
}
const LIMBS: [Limb; 10] = [
    limb(7, 6, [0.10, 0.09], 3, 0.46, 0.125),
    limb(13, 12, [0.10, 0.09], 3, 0.46, 0.125),
    limb(6, 5, [0.16, 0.19], 2, 0.44, 0.155),
    limb(12, 11, [0.16, 0.19], 2, 0.44, 0.155),
    limb(0, 2, [0.19, 0.17], 5, 0.38, 0.150),
    limb(8, 9, [0.085, 0.075], 2, 0.28, 0.095),
    limb(14, 15, [0.085, 0.075], 2, 0.28, 0.095),
    limb(9, 10, [0.065, 0.055], 2, 0.22, 0.072),
    limb(15, 16, [0.065, 0.055], 2, 0.22, 0.072),
    limb(2, 3, [0.13, 0.11], 1, 0.20, 0.110),
];
/// Clear ice, see `Crystal::hoar`.
pub(crate) const CLEAR: f32 = 6.;

impl Frame {
    /// Blocks of ice round a bone. They touch each other and reach into the body. `grown` gets the place and
    /// the way out of the body, and says how large the block is by now.
    pub(crate) fn encase(
        &self,
        ice: &mut Vec<Crystal>,
        j: &[Vec3; 17],
        limb: &Limb,
        (bulk, stout): (f32, f32),
        seed: usize,
        grown: impl Fn(Vec3, Vec3) -> f32,
    ) {
        let (a, b) = (j[limb.bone.0], j[limb.bone.1]);
        let bone = b - a;
        let way = bone.normalize_or(UP);
        let v = way
            .cross(Vec3::X)
            .normalize_or(way.cross(Vec3::Z).normalize_or(UP));
        let w = way.cross(v);
        for i in 0..limb.blocks {
            let k = seed + i * 47;
            let share = (i as f32 + 0.3 * rand(k + 1)) / limb.blocks as f32;
            let turn = circle(TAU * share + seed as f32);
            let out = v * turn.x + w * turn.y;
            // One sits lower, the next higher, so no seam runs round.
            let t = 0.5 + 0.22 * if i % 2 == 0 { -1. } else { 1. } + 0.16 * (rand(k) - 0.5);
            let r = (limb.girth[0] + (limb.girth[1] - limb.girth[0]) * t) * bulk;
            let r = r * stout;
            let p = a + bone * t + out * (r * 0.86);
            let q = grown(p, out);
            if q <= 0.02 {
                continue;
            }
            let skew = way.cross(out) * (0.34 * (rand(k + 3) - 0.5));
            // The thick end is the lower one.
            let down = if way.y < 0. { -1. } else { 1. };
            let axis = (way * down + skew + out * 0.05).normalize_or(way);
            let long =
                limb.long * stout.sqrt() * (0.85 + 0.35 * rand(k + 5)) * bulk * (0.4 + 0.6 * q);
            ice.push(Crystal {
                at: p - axis * (0.5 * long),
                axis,
                long,
                wide: limb.wide * stout * (0.90 + 0.30 * rand(k + 6)) * bulk * (0.3 + 0.7 * q),
                roll: 0.,
                cut: Cut::Lump,
                thin: out,
                seed: k,
                crack: 0.,
                hoar: CLEAR,
                cover: 1.,
            });
        }
    }
    /// The lower legs alone.
    pub(crate) fn encase_legs(
        &self,
        ice: &mut Vec<Crystal>,
        j: &[Vec3; 17],
        bulk: f32,
        seed: usize,
        grown: f32,
    ) {
        for (i, limb) in LIMBS[..2].iter().enumerate() {
            self.encase(ice, j, limb, (bulk, 1.), seed + i * 41, |_, _| grown);
        }
        let mid = (j[7] + j[13]) * 0.5;
        base(ice, mid, 0.72 * bulk, seed + 9, grown);
    }
    fn crust(
        &self,
        j: &[Vec3; 17],
        (bulk, stout, four): (f32, f32, bool),
        facing: Vec2,
        seed: usize,
        grown: impl Fn(Vec3) -> f32,
    ) -> Vec<Crystal> {
        let mut ice = vec![];
        for (i, limb) in LIMBS.iter().enumerate() {
            let face = limb.bone.1 == 3;
            self.encase(
                &mut ice,
                j,
                limb,
                (bulk, stout),
                seed + i * 401,
                |p, out| {
                    // The face stays clear.
                    if face && flat(out).dot(facing) > -0.1 {
                        0.
                    } else {
                        grown(p)
                    }
                },
            );
        }
        let mut block = |at: Vec3, axis: Vec3, out: Vec3, long: f32, wide: f32, k: usize| {
            let q = grown(at);
            if q > 0.02 {
                let axis = axis.normalize_or(UP);
                let long = long * bulk * (0.5 + 0.5 * q);
                ice.push(Crystal {
                    at: at - axis * (0.5 * long),
                    axis,
                    long,
                    wide: wide * bulk * q,
                    roll: 0.,
                    cut: Cut::Lump,
                    thin: out,
                    seed: k,
                    crack: 0.,
                    hoar: CLEAR,
                    cover: 1.,
                });
            }
        };
        let front = pos(facing, 0.);
        let across = front.cross(UP);
        // One heavy block on each shoulder.
        for (i, (a, other)) in [(8, 14), (14, 8)].into_iter().enumerate() {
            let k = seed + 5003 + i * 97;
            let side = (j[a] - j[other]).normalize_or(across);
            let out = (UP + side * 0.55 + front * (0.3 * (rand(k) - 0.5))).normalize();
            let along = side - UP * 0.35 + front * (0.5 * (rand(k + 1) - 0.5));
            let (long, wide) = (0.27 + 0.07 * rand(k + 2), 0.135 + 0.025 * rand(k + 3));
            block(
                j[a] + out * (0.055 * bulk * stout),
                along,
                out,
                long,
                wide,
                k,
            );
        }
        // Three lie over the head from behind. The face stays free.
        let head = j[4] + UP * (0.085 * bulk);
        for (n, x) in [0., -0.8, 0.8].into_iter().enumerate() {
            let k = seed + 6007 + n * 31;
            let up = if n == 0 { 0.75 } else { 0.15 };
            let out = (UP * up + across * x - front * 0.70).normalize();
            let down = -UP - front * 0.35 + across * (0.3 * (rand(k) - 0.5));
            let along = down - out * down.dot(out);
            let wide = 0.095 + 0.02 * rand(k + 4);
            block(
                head + out * (0.088 * bulk),
                along,
                out,
                0.21 + 0.05 * rand(k + 3),
                wide,
                k,
            );
        }
        // Icicles hang from the arms and from the hem.
        let (hip, knees) = (j[0], (j[6] + j[12]) * 0.5);
        for n in 0..9 {
            let k = seed + 6521 + n * 37;
            let (from, out) = if n < 4 {
                let (a, b) = [(9, 10), (15, 16)][n % 2];
                (j[a].lerp(j[b], 0.25 + 0.3 * n as f32 * 0.8), Vec3::ZERO)
            } else {
                let d = pos(circle(TAU * (n as f32 + 0.5 * rand(k)) / 5.), 0.);
                (hip.lerp(knees, 0.72), d * (0.21 * bulk))
            };
            let at = from + out - UP * (0.02 * bulk);
            let q = grown(at);
            let long = (0.11 + 0.15 * rand(k + 1)) * bulk * q;
            if q > 0.5 && at.y - long > 0.05 {
                ice.push(Crystal {
                    at,
                    axis: -UP,
                    long,
                    wide: (0.022 + 0.014 * rand(k + 2)) * bulk,
                    roll: 0.,
                    cut: Cut::Spike,
                    thin: Vec3::ZERO,
                    seed: k,
                    crack: 0.,
                    hoar: CLEAR,
                    cover: 1.,
                });
            }
        }
        let mid = (j[7] + j[13]) * 0.5;
        if self.depth(flat(mid)) <= 0. {
            if four {
                // One that stands on four feet is held at each of them.
                for (n, foot) in [7, 13, 10, 16].into_iter().enumerate() {
                    base(
                        &mut ice,
                        j[foot],
                        0.62 * bulk,
                        seed + 7001 + n * 97,
                        grown(j[foot]),
                    );
                }
            } else {
                base(&mut ice, mid, bulk * stout.sqrt(), seed + 7001, grown(mid));
            }
        }
        ice
    }
    /// Ice dust that the burst throws off the body, low and gone at once.
    fn burst_free(&mut self, j: &[Vec3; 17], bulk: f32, age: f32, seed: usize) {
        for i in 0..14 {
            let k = seed + 8009 + i * 43;
            let u = age / (0.13 + 0.14 * rand(k));
            if u >= 1. {
                continue;
            }
            let way = circle(TAU * (i as f32 * 0.618 + 0.2 * rand(k + 1)));
            let gone = 1. - (1. - u).powi(3);
            let half = (0.10 + 0.14 * gone) * (0.6 + 0.8 * rand(k + 2)) * bulk;
            let from = j[0].lerp(if i % 2 == 0 { j[3] } else { j[7] }, rand(k + 3));
            let at = from
                + pos(
                    way * (0.20 + (0.35 + 0.5 * rand(k + 4)) * gone),
                    -0.35 * u * u,
                );
            let x = pos(way, -0.15) * (1.2 * half);
            let mut p = self.blast_of_cold(at.with_y(at.y.max(0.06)), x, half, 0.15 + 0.6 * u, k);
            p.cover = 0.70 * smooth(1.5 * (1. - u));
            p.worn = 0.42 + 0.5 * u;
            p.tint *= 2.;
            self.gas(p);
        }
    }
    pub(crate) fn rime(&mut self, state: &Snapshot, id: usize, joints: &[Vec3; 17]) {
        let Some(play) = &state.play else { return };
        let fighter = &play.fighters[id];
        let actor = &state.actors[id];
        let seed = id * 1103 + fighter.human * 173;
        // `bulk` stops at the size of an ogre. The ice on a dragon or a troll is as large as they are.
        let giant =
            (actor.kind.beast().map(|b| b.model())).filter(|m| m.radius > 0.7 && m.shoulder > 2.);
        let bulk = giant.map_or(actor.bulk(), |m| 0.62 * m.shoulder);
        let four = fighter.clips().is_some() && joints[10].y.min(joints[16].y) < 0.35;
        // A giant is wider than his bones say.
        let stout = if giant.is_some() {
            (actor.radius() / (0.38 * bulk)).clamp(1., 2.)
        } else if four {
            1.
        } else {
            (actor.radius() / 0.38).clamp(1., 2.4)
        };
        let body = (bulk, stout, four);
        // On the white ground of a Frost the ice on him is thicker and bluer.
        let white = if fighter.frozen > 0. {
            (super::frost::cold_places(state, actor.at).iter())
                .filter(|f| f[2] > 1.5 && vec2(f[0], f[1]).distance(actor.at) < f[2] + 0.3)
                .fold(0., |a: f32, f| a.max(f[3]))
        } else {
            0.
        };
        for cue in play.cues.iter().filter(|c| c.owner == id && c.age < 43) {
            if matches!(cue.kind, CueKind::Thaw) {
                let born = state.tick - cue.age;
                let pose = fighter.start_pose.as_ref().unwrap_or(joints);
                let ice = self.crust(pose, body, actor.dir, seed, |_| 1.);
                let middle = flat(pose[0]);
                if self.depth(cue.at) <= 0. && fighter.frozen <= 0. {
                    let left = 0.5 * (1. - smooth(self.ticks(cue.age) * DT / 0.70));
                    self.hoar_patch(flat(pose[0]), 0.74 * bulk, 1., left, seed);
                }
                // Fire dries whom it frees, for 30 ticks. His ice melts and does not burst.
                let melts = cue.age < 30 && fighter.dry + cue.age >= 28;
                self.strew(seed * 64 + born as usize, born, cue.at, cue.lift, || {
                    if melts {
                        melt(ice)
                    } else {
                        shed(ice, middle, actor.dir)
                    }
                });
                if !melts {
                    self.burst_free(pose, bulk, self.ticks(cue.age) * DT, seed);
                }
            }
        }
        if fighter.frozen <= 0. {
            return;
        }
        let frozen = self.left(fighter.frozen);
        let age = play
            .cues
            .iter()
            .rev()
            .find(|c| c.owner == id && matches!(c.kind, CueKind::Freeze))
            .map_or(1.25 - frozen, |c| self.ticks(c.age) * DT);
        let crack = smooth(1. - frozen / 0.27);
        let foot = joints[7].y.min(joints[13].y);
        // It creeps up from the ground, in leaps.
        let body = (bulk, stout * (1. + 0.16 * white), four);
        let mut ice = self.crust(joints, body, actor.dir, seed, |p| {
            let high = ((p.y - foot) / (1.7 * bulk)).clamp(0., 1.);
            let late = 0.16 * high + 0.06 * rand((p.x * 911. + p.z * 577.).abs() as usize);
            1. - (1. - ((age - late) / 0.12).clamp(0., 1.)).powi(3)
        });
        for c in &mut ice {
            c.crack = crack;
            c.hoar += 2. * (4. * white).round();
        }
        let low = (joints[7] + joints[13]) * 0.5;
        if white > 0.1 && !four && self.depth(flat(low)) <= 0. {
            // A second, wider row of blocks round his feet.
            let from = ice.len();
            let size = bulk * stout.sqrt() * (1. + 0.50 * white);
            base(&mut ice, low, size, seed + 7919, smooth(age / 0.2) * white);
            // The five that would stand against the legs are hidden by the first row.
            ice.drain(from..(from + 5).min(ice.len()));
            for c in &mut ice[from..] {
                c.crack = crack;
                c.hoar += 2. * (4. * white).round();
            }
        }
        self.crystals(ice);
        let at = if fighter.clips().is_some() {
            actor.at
        } else {
            flat(joints[7]).lerp(flat(joints[13]), 0.5)
        };
        if self.depth(at) <= 0. {
            let r = (0.74 + 0.50 * white) * bulk;
            self.hoar_patch(at, r, smooth(age / 0.25), 1. - 0.5 * crack + white, seed);
        }
    }
}

/// The raised foot of ice on the ground that holds somebody: a low heap of thick broken blocks, white at the foot.
pub(crate) fn base(ice: &mut Vec<Crystal>, at: Vec3, size: f32, seed: usize, grown: f32) {
    if grown <= 0.02 {
        return;
    }
    for n in 0..13 {
        let k = seed + n * 59;
        let inner = n < 5;
        let turn = TAU * (n as f32 * 0.618 + 0.10 * rand(k)) + seed as f32;
        let d = pos(circle(turn), 0.);
        let far = if inner {
            0.13
        } else {
            0.20 + 0.09 * rand(k + 1)
        } * size;
        // Inside they stand up against the legs, outside they lie.
        let rise = if inner {
            1.3
        } else {
            0.22 + 0.30 * rand(k + 2)
        };
        let axis = (d + UP * rise).normalize();
        let long = if inner { 0.27 } else { 0.24 } * (0.8 + 0.5 * rand(k + 3)) * size;
        let low = if inner { -0.05 } else { 0.01 } * size;
        ice.push(Crystal {
            at: at.with_y(at.y.min(0.10)) * vec3(1., 0., 1.) + d * (far - 0.3 * long) + UP * low,
            axis,
            long: long * (0.3 + 0.7 * grown),
            wide: (0.135 + 0.06 * rand(k + 4)) * size * (0.4 + 0.6 * grown),
            roll: 0.,
            cut: Cut::Lump,
            thin: (UP - d * (0.6 * rise)).normalize(),
            seed: k,
            crack: 0.,
            hoar: CLEAR + 0.62,
            cover: 1.,
        });
    }
}

/// He bursts out. All plates fly off at once to all sides, most of them low, and fall fast.
fn shed(ice: Vec<Crystal>, middle: Vec2, facing: Vec2) -> Vec<Shard> {
    let fall = |(i, ice): (usize, Crystal)| {
        let k = ice.seed + i * 3;
        let mid = ice.at + ice.axis * (0.5 * ice.long);
        // Away from the body, but in a turn of its own, or all of it lands on one side.
        let own = circle(TAU * (i as f32 * 0.618 + 0.3 * rand(k + 7)));
        let out = (flat(mid) - middle).normalize_or(own);
        let way = (out * 0.8 + own * 0.9 + facing * 0.25).normalize_or(own);
        let far = 1.1 + 4.2 * rand(k + 1).powi(2);
        // What holds the feet only breaks up.
        let far = if mid.y < 0.3 { 0.5 * far } else { far };
        // What sits high drops, or it seems to hang while it flies.
        let high = smooth((mid.y - 0.8) / 0.7);
        let far = far * (1. - 0.55 * high);
        Shard {
            kick: pos(
                way * far,
                (1.3 * rand(k + 2).powi(3)) * (1. - high) - 1.8 * rand(k + 8) - 2.4 * high,
            ),
            spin: 22. * (rand(k + 3) - 0.5),
            wait: 0.012 * rand(k + 4),
            life: 1.1 + 1. * rand(k + 5),
            run: Vec3::ZERO,
            pull: PULL,
            melt: MELTS,
            ice: Crystal {
                crack: 0.25 * rand(k + 6),
                ..ice
            },
        }
    };
    let mut parts = vec![];
    for c in ice {
        let side = c.axis.cross(c.thin);
        let side = side.normalize_or(c.axis.cross(UP).normalize_or(Vec3::X));
        // What held the feet stays in one piece, and so do short ones. The rest breaks once, unevenly.
        let whole = c.long < 0.24 || c.hoar % 2. > 0.5;
        let cut = if whole {
            1.
        } else {
            0.34 + 0.30 * rand(c.seed + 7901)
        };
        for (p, (from, share)) in [(0., cut), (cut, 1. - cut), (0.5, 0.20)]
            .into_iter()
            .enumerate()
        {
            let k = c.seed + 7919 + p * 53;
            let chip = p == 2;
            if share < 0.05 || chip && rand(k + 6) < 0.45 {
                continue;
            }
            parts.push(Crystal {
                at: c.at + c.axis * (from * c.long) + side * (c.wide * (rand(k + 1) - 0.5) * 0.6),
                axis: (c.axis + side * (0.9 * (rand(k + 2) - 0.5))).normalize(),
                long: (share * c.long * 1.05).max(0.05),
                wide: c.wide
                    * if chip {
                        0.28
                    } else {
                        0.66 + 0.30 * rand(k + 3)
                    },
                seed: k,
                cut: if chip { Cut::Spike } else { Cut::Lump },
                hoar: CLEAR + 0.25 * rand(k + 5),
                ..c
            });
        }
    }
    parts.into_iter().enumerate().map(fall).collect()
}

/// Fire frees him. The plates slip down, and water runs out of them.
fn melt(ice: Vec<Crystal>) -> Vec<Shard> {
    let mut all = vec![];
    for (i, ice) in ice.into_iter().enumerate() {
        let k = ice.seed + i * 3;
        let mid = ice.at + ice.axis * (0.5 * ice.long);
        for n in 0..3 {
            let k = k + 601 + n * 17;
            let long = 0.05 + 0.06 * rand(k);
            all.push(Shard {
                kick: pos(circle(TAU * rand(k + 1)) * (0.5 * rand(k + 2)), -0.2),
                spin: 0.,
                wait: 0.32 * rand(k + 3),
                life: 0.50 + 0.25 * rand(k + 4),
                run: Vec3::ZERO,
                pull: PULL,
                melt: MELTS,
                ice: Crystal {
                    at: mid + ice.thin * (0.5 * ice.wide) - UP * (0.05 * n as f32),
                    axis: UP,
                    long,
                    wide: 0.016 + 0.012 * rand(k + 5),
                    cut: Cut::Lump,
                    thin: Vec3::ZERO,
                    hoar: 0.,
                    seed: k,
                    ..ice
                },
            });
        }
        // Every second plate is only water by now.
        if i % 2 == 0 {
            all.push(Shard {
                kick: pos(flat(ice.thin) * (0.5 * rand(k + 1)), 0.),
                spin: 5. * (rand(k + 3) - 0.5),
                wait: 0.22 * rand(k + 4),
                life: 0.80 + 0.25 * rand(k + 5),
                run: -UP * (0.5 + 0.6 * rand(k + 6)),
                pull: PULL,
                melt: MELTS,
                ice: Crystal {
                    long: 0.7 * ice.long,
                    wide: 0.7 * ice.wide,
                    hoar: 0.08,
                    ..ice
                },
            });
        }
    }
    all
}
