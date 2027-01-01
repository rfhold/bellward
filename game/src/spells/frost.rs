//! Frost, the area spell: the ground freezes outward in jerks. The held field is the same frozen ground.
use crate::{
    draw::*,
    sim::{Effect, Snapshot},
    spells::beam::smooth,
    spells::crystal::{Crystal, Cut, MELTS, PULL, Shard, Twig},
};
use glam::{Vec2, Vec3, vec2, vec4};
use std::f32::consts::TAU;

/// Reach of a level 1 burst and the time its front takes to get there, as in the simulation.
pub(crate) const REACH: f32 = 4.25;
const SPREAD: f32 = 0.78;
/// When the settled frost of a single burst begins to melt.
const MELT: f32 = 1.05;

fn front(age: f32) -> f32 {
    1. - (1. - age / SPREAD).max(0.).powi(2)
}
/// How far the ground is frozen, 0 to 1. It cracks outward in jerks and stands still between them. Each jerk
/// ends where the spell is at the next, so nobody is hit where no frost lies.
const JERKS: [f32; 5] = [0., 0.09, 0.20, 0.34, 0.53];
fn frozen(age: f32) -> f32 {
    let Some(i) = JERKS.iter().rposition(|&t| t <= age) else {
        return 0.;
    };
    let from = front(JERKS[i]);
    let to = JERKS.get(i + 1).map_or(1., |&t| front(t));
    let u = ((age - JERKS[i]) / 0.05).min(1.);
    from + (to - from) * (1. - (1. - u).powi(3))
}

/// Where thick ice runs out from the middle, 0 to 1. The same as in ink.wgsl.
fn tongue(way: Vec2, m: f32) -> f32 {
    use crate::world::ground::noise;
    let s = vec2(m, 3.7) + way * 1.55;
    smooth((0.74 * noise(s) + 0.26 * noise(s * 2.3 + 11.) - 0.42) / 0.22)
}
/// A number that gives a crust four to six tongues, not too like each other.
pub(crate) fn tongues(seed: usize) -> f32 {
    const N: usize = 48;
    let good = |m: &f32| {
        let on: Vec<_> = (0..N)
            .map(|i| tongue(circle(TAU * i as f32 / N as f32), *m) > 0.5)
            .collect();
        let starts = (0..N).filter(|&i| on[i] && !on[(i + N - 1) % N]).count();
        let share = on.iter().filter(|o| **o).count() as f32 / N as f32;
        (4..=6).contains(&starts) && (0.34..0.58).contains(&share)
    };
    let all = (0..60).map(|i| ((seed * 7 + i * 13) % 211) as f32 + 0.5 * rand(seed + i));
    all.clone()
        .find(good)
        .unwrap_or_else(|| all.last().unwrap_or(0.))
}

/// Where frost lies on plants: bursts and held fields first, then what the breath has left, the nearest first.
pub(crate) fn cold_places(state: &Snapshot, middle: Vec2) -> [[f32; 4]; 16] {
    use crate::sim::{Kind::Wave, Spell::Flash, flow::FROST_TICKS};
    let mut all = vec![];
    for v in &state.effects {
        if v.kind == Wave(Flash) && state.play.is_some() {
            let amount = 1. - ((v.age - MELT) / (v.life - MELT)).clamp(0., 1.);
            let amount = if v.wane > 0. { amount * 0.8 } else { amount };
            all.push((v.a, v.radius(), smooth(amount)));
        }
    }
    let far = |p: &Vec2| p.distance_squared(middle);
    all.extend(super::held::cold_fields(state));
    let first = all.len();
    for f in &state.frost {
        let old = (state.tick - f.last) as f32 / FROST_TICKS as f32;
        let a = f.amount.min(1.) * (1. - smooth((old - 0.35) / 0.65));
        all.push((
            f.at,
            0.95,
            0.85 * a * smooth((state.tick - f.born) as f32 / 16.),
        ));
    }
    all[first..].sort_by(|a, b| far(&a.0).total_cmp(&far(&b.0)));
    all.retain(|c| c.2 > 0.004 && far(&c.0) < 900.);
    std::array::from_fn(|i| (all.get(i)).map_or([0.; 4], |c| [c.0.x, c.0.y, c.1, c.2]))
}
/// How much frost lies on a plant, 0 to 1. The same as `iced` in kept.wgsl.
pub(crate) fn iced(places: &[[f32; 4]; 16], root: Vec2) -> f32 {
    let odd = ((root.dot(vec2(12.99, 78.23))).sin() * 437.5).rem_euclid(1.);
    let here = |f: &[f32; 4]| {
        let far = root.distance(vec2(f[0], f[1]));
        f[3] * smooth((f[2] * (0.90 + 0.10 * odd) - far) / 0.45) * (0.55 + 0.45 * odd)
    };
    (places.iter().take_while(|f| f[3] > 0.).map(here)).fold(0., f32::max)
}

impl Frame {
    /// `kept` once the held field has taken over the settled layer.
    pub(crate) fn frost(&mut self, v: Effect, kept: bool) {
        let seed = v.born as usize + v.owner * 193;
        let amount = 1. - ((v.age - MELT) / (v.life - MELT)).clamp(0., 1.);
        let reach = REACH * v.size();
        // A held field takes over slowly.
        let amount = if kept {
            amount * (1. - smooth((v.age - 1.2) / 0.4))
        } else {
            amount
        };
        self.frost_crust(v.a, v.age, reach, amount, seed);
        self.frost_mist(v.a, v.age, reach, seed);
    }
    /// The ground freezes over. Only at the edge of the crust do branches run ahead.
    fn frost_crust(&mut self, at: Vec2, age: f32, reach: f32, amount: f32, seed: usize) {
        if amount <= 0.01 {
            return;
        }
        let run = reach * frozen(age);
        let m = tongues(seed);
        self.crust_of_rime(198., at, vec4(run, amount, reach, m));
        // Branches run ahead where the thick ice does, and a few where it does not.
        for i in 0..34 {
            let k = seed + i * 137;
            let a = TAU * (i as f32 * 0.618 + 0.35 * rand(k));
            let bold = tongue(circle(a), m);
            if bold < 0.15 && rand(k + 9) < 0.7 {
                continue;
            }
            let from = reach * (0.48 + 0.34 * rand(k + 1).sqrt());
            let far = reach * (0.99 + 0.10 * bold + 0.05 * rand(k + 3));
            let arm = Twig {
                at: at + circle(a) * from,
                turn: a + 1.1 * (rand(k + 2) - 0.5),
                long: (far - from).max(0.25) * (0.40 + 0.25 * rand(k + 4)),
                wide: 0.026 + 0.022 * rand(k + 5),
                forks: 1,
                seed: k,
            };
            if self.depth(arm.at) <= 0.05 {
                self.hoar_arm(arm, run + 0.06 * reach - from, amount);
            }
        }
        // Every jerk breaks crystals up out of the ground at its front and throws chips and ice dust out.
        let big = reach / REACH;
        let mut ice = vec![];
        for (j, &start) in JERKS.iter().enumerate() {
            let t = age - start;
            if t < 0. {
                break;
            }
            let rim = reach * JERKS.get(j + 1).map_or(1., |&t| front(t));
            for i in 0..[2, 3, 3, 4, 4][j] {
                let k = seed + 7001 + j * 977 + i * 211;
                // It looks for a tongue.
                let way = (0..4).map(|n| circle(TAU * rand(k + 40 + n)));
                let way = way.max_by(|a, b| tongue(*a, m).total_cmp(&tongue(*b, m)));
                let way = way.unwrap_or(Vec2::X);
                let p = at + way * (rim * (0.78 + 0.18 * rand(k)));
                if self.depth(p) > 0.10 {
                    continue;
                }
                let up = (t - 0.022 * rand(k + 1)) / 0.045;
                if up <= 0. {
                    continue;
                }
                // It shoots up a little too far and sinks back.
                let grown =
                    smooth(up) + 0.30 * (-(up - 1.).max(0.) * 0.9).exp() * smooth(up * 2. - 1.);
                // Three groups are knee high, the others lower.
                let size = if i == 0 && j > 1 {
                    1.25 + 0.35 * rand(k + 3)
                } else {
                    0.42 + 0.48 * rand(k + 2).powi(2)
                };
                heave(
                    &mut ice,
                    p,
                    way,
                    grown * smooth(amount * 2.2),
                    size * big,
                    k,
                );
            }
            for i in 0..8 + 2 * j {
                let k = seed + 9001 + j * 1409 + i * 83;
                let way = circle(TAU * rand(k));
                let chip = Shard {
                    ice: Crystal {
                        at: pos(at + way * (rim * (0.84 + 0.14 * rand(k + 1))), 0.05),
                        axis: pos(way, 0.5),
                        long: 0.10 + 0.20 * rand(k + 2).powi(2),
                        wide: 0.035 + 0.035 * rand(k + 3),
                        roll: TAU * rand(k + 4),
                        cut: if i % 2 == 0 { Cut::Lump } else { Cut::Spike },
                        thin: Vec3::ZERO,
                        seed: k,
                        crack: 0.,
                        hoar: 0.3,
                        cover: 1.,
                    },
                    kick: pos(way * (1.6 + 2.8 * rand(k + 5)), 1.5 + 2.6 * rand(k + 6)),
                    spin: 30. * (rand(k + 7) - 0.5),
                    wait: 0.,
                    life: 0.55 + 0.5 * rand(k + 8),
                    run: Vec3::ZERO,
                    pull: PULL,
                    melt: MELTS,
                };
                if t < chip.life {
                    ice.push(self.lying(&chip, t));
                }
            }
            for i in 0..11 + 3 * j {
                let k = seed + 11003 + j * 1201 + i * 59;
                let u = t / (0.15 + 0.11 * rand(k));
                if u >= 1. {
                    continue;
                }
                let way = circle(TAU * (i as f32 + 0.8 * rand(k + 1)) / (11 + 3 * j) as f32);
                let gone = 1. - (1. - u).powi(3);
                let half = (0.15 + 0.27 * gone) * (0.45 + 1.0 * rand(k + 2));
                let out = rim * (0.86 + 0.08 * rand(k + 3)) + (0.35 + 0.55 * rand(k + 4)) * gone;
                let high = 0.12 + 1.1 * rand(k + 5) * u * (1. - u);
                let x = pos(way, 0.25 * (1. - 2. * u)) * (1.25 * half);
                let mut p =
                    self.blast_of_cold(pos(at + way * out, high), x, half, 0.15 + 0.6 * u, k);
                p.cover = 0.72 * smooth(1.4 * (1. - u));
                p.worn = 0.30 + 0.58 * u;
                p.tint *= 2.9;
                self.gas(p);
            }
        }
        self.crystals(ice);
    }
    /// Low cold air that rolls out behind the tips, sinks and is gone.
    fn frost_mist(&mut self, at: Vec2, age: f32, reach: f32, seed: usize) {
        for i in 0..9 {
            let k = seed + i * 59;
            let born = 0.02 + 0.50 * rand(k);
            let u = (age - born) / (0.55 + 0.35 * rand(k + 1));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let d = circle(TAU * (i as f32 * 0.618 + 0.25 * rand(k + 2)));
            let q = (reach * front(born) + 0.9 * (1. - (1. - u).powi(2))).min(reach - 0.35);
            let half = 0.34 + 0.24 * rand(k + 3) + 0.20 * u;
            let at = pos(at + d * q, 0.16 * (1. - 0.6 * u) + 0.05);
            let mut p = self.chill(at, self.cam.right * (1.5 * half), half * 0.55, u, k);
            p.cover = 0.30 * smooth(u / 0.15) * (1. - smooth(u));
            p.worn = 0.40 + 0.45 * u;
            self.gas(p);
        }
    }

    /// Frost of a held field. It belongs to the ground, so a field that moves only uncovers and frees others.
    pub(crate) fn frost_floor(&mut self, at: Vec2, reach: f32, left: f32, m: f32) {
        if left <= 0.01 {
            return;
        }
        self.crust_of_rime(166., at, vec4(reach, left, reach, m));
        const CELL: f32 = 0.95;
        let n = (reach / CELL).ceil() as i32 + 1;
        let (x, z) = ((at.x / CELL).round() as i32, (at.y / CELL).round() as i32);
        let mut ice = vec![];
        for i in x - n..=x + n {
            for j in z - n..=z + n {
                let k = ((i + 4000) * 8191 + j + 4000) as usize;
                let p = vec2(i as f32 + rand(k) - 0.5, j as f32 + rand(k + 1) - 0.5) * CELL;
                let far = p.distance(at);
                if far > reach - 0.15 || self.depth(p) > 0.05 {
                    continue;
                }
                let turn = TAU * rand(k + 3);
                let long = 0.28 + 0.28 * rand(k + 2);
                let arm = Twig {
                    at: p,
                    turn,
                    long,
                    wide: 0.028 + 0.018 * rand(k + 5),
                    forks: 1,
                    seed: k % 99991,
                };
                let end = (p + circle(turn) * long).distance(at);
                let here = smooth((reach * 1.03 - end) / 0.4);
                // Inside the crust they only show faintly.
                let bold = 0.35 + 0.65 * smooth((far / reach - 0.6) / 0.3);
                self.hoar_arm(arm, here * long * 1.05, left * bold);
                if rand(k + 8) < 0.10 {
                    let size = if rand(k + 9) < 0.12 {
                        1.
                    } else {
                        0.40 + 0.40 * rand(k + 10).powi(2)
                    };
                    heave(
                        &mut ice,
                        p,
                        circle(turn),
                        smooth((reach - 0.3 - far) / 0.3) * smooth(left * 2.),
                        size,
                        k % 99991,
                    );
                }
            }
        }
        self.crystals(ice);
    }

    /// Frost round the foot of a rock or post that Frost or a lance has chilled.
    pub(crate) fn frost_foot(&mut self, state: &Snapshot, id: usize) {
        let a = &state.actors[id];
        let melt = smooth(self.left(a.chill) / 0.6);
        self.hoar_patch(a.at, a.radius() + 0.55, 0.6 + 0.4 * melt, melt, id * 23 + 3);
    }
}

/// A group of crystals: a large one and what has come up beside it. `size` 1 stands as high as a knee.
fn heave(ice: &mut Vec<Crystal>, at: Vec2, out: Vec2, grown: f32, size: f32, k: usize) {
    if grown <= 0.02 {
        return;
    }
    // It leans the way the cold ran.
    let way = out.to_angle() + 1.3 * (rand(k + 2) - 0.5);
    for m in 0..4 + k % 3 {
        let k = k + 7 + m * 13;
        let big = size * if m == 0 { 1. } else { 0.36 + 0.42 * rand(k) };
        let d = circle(way + if m == 0 { 0. } else { 1.3 + 3.6 * rand(k + 1) });
        // Plates of the crust lie tilted against the large one.
        let plate = m > 0 && rand(k + 5) < 0.55;
        let lean = if plate {
            1.5
        } else {
            0.35 + 0.45 * rand(k + 6)
        };
        let long = (0.62 + 0.14 * rand(k + 2)) * big;
        ice.push(Crystal {
            at: pos(
                // The group is longer the way the cold ran.
                at + if m == 0 {
                    Vec2::ZERO
                } else {
                    (d * (0.10 + 0.13 * rand(k + 3)) + out * (0.55 * (rand(k + 7) - 0.5)))
                        * size.sqrt()
                },
                -0.06 * size - 0.5 * long * (1. - grown),
            ),
            axis: (UP + pos(d, 0.) * lean).normalize(),
            long: long * (0.5 + 0.5 * grown),
            wide: (0.15 + 0.06 * rand(k + 4)) * big.powf(0.85) * if plate { 1.5 } else { 1. },
            roll: TAU * rand(k + 9),
            cut: if plate { Cut::Lump } else { Cut::Spike },
            thin: if plate {
                pos(d, -1.5).normalize()
            } else {
                Vec3::ZERO
            },
            seed: k,
            crack: 0.,
            hoar: 4.90,
            cover: 1.,
        });
    }
}
