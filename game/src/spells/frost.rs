//! Frost, the area spell. A front of cold air that depends on the age of the burst, and a settled
//! sheet of frost that only needs an amount. Shader kinds 166 and 167; chips and puffs from the lance.
use crate::{
    draw::*,
    sim::{Effect, Snapshot, land::depth},
    spells::beam::smooth,
    spells::lance::marks,
    spells::magic::FROST,
};
use glam::{Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

/// Reach of a level 1 burst and the time its front takes to get there, as in the simulation.
pub(crate) const REACH: f32 = 4.25;
const SPREAD: f32 = 0.78;
/// When the settled frost of a single burst begins to melt.
const MELT: f32 = 1.05;

/// Frosted grass, lit and shaded.
const STALK: [Vec3; 2] = [vec3(0.30, 0.41, 0.50), vec3(0.13, 0.22, 0.32)];

fn front(age: f32) -> f32 {
    1. - (1. - age / SPREAD).max(0.).powi(2)
}

impl Frame {
    /// `kept` once the held field has taken over the settled layer.
    pub(crate) fn frost(&mut self, v: Effect, kept: bool) {
        let seed = v.born as usize + v.owner * 193;
        let amount = 1. - ((v.age - MELT) / (v.life - MELT)).clamp(0., 1.);
        if !kept {
            self.frost_ground(v.a, v.radius(), REACH * v.size(), amount, seed);
        }
        self.frost_front(v.a, v.age, v.size(), usize::from(v.stack.clamp(1, 3)), seed);
    }

    /// The settled layer. `r` is how far it has grown, `amount` runs from 1 down to 0 as it melts.
    pub(crate) fn frost_ground(&mut self, at: Vec2, r: f32, reach: f32, amount: f32, seed: usize) {
        if amount <= 0. || r < 0.05 {
            return;
        }
        self.frost_sheet(at, r, reach, amount, seed);
        self.frost_rim(
            at,
            reach,
            smooth((r - reach * 0.86) / (reach * 0.12)),
            amount,
            seed,
        );
    }
    pub(crate) fn frost_sheet(&mut self, at: Vec2, r: f32, reach: f32, amount: f32, seed: usize) {
        self.glow(at, at, FROST * (0.07 * amount), r);
        let half = r + 0.15;
        self.ice_card(
            166.,
            pos(at, 0.03),
            Vec3::X,
            Vec3::Z,
            [-half, half],
            half,
            1.,
            vec4(r, amount, marks(seed, 0.), reach),
            0.,
        );
    }

    /// A low, sparse line of ice lumps and frosted tufts at the reach. `grown` runs from 0 to 1.
    pub(crate) fn frost_rim(&mut self, at: Vec2, reach: f32, grown: f32, amount: f32, seed: usize) {
        let n = (reach * 8.5) as usize;
        for i in 0..n {
            let k = seed + i * 67;
            let turn = TAU * (i as f32 + 0.75 * rand(k)) / n as f32;
            let g = at + circle(turn) * (reach - 0.04 - 0.20 * rand(k + 1));
            let left = smooth((amount * 1.5 - 0.5 * rand(k + 2)) * 1.4) * grown;
            if left <= 0. || rand(k + 3) < 0.16 {
                continue;
            }
            let land = depth(g) <= 0.;
            if land && rand(k + 4) < 0.36 {
                for j in 0..5 {
                    let k = k + 7 * j;
                    let d = pos(circle(TAU * rand(k + 5)), 0.);
                    let root = pos(g, 0.02) + d * 0.07;
                    let tip = d * 0.17 + UP * (0.27 + 0.20 * rand(k + 6));
                    let side = self.cam.eye.cross(tip).normalize_or(self.cam.right) * 0.034;
                    let c = STALK[j % 2].extend(0.92);
                    self.tri([root - side, root + side, root + tip * left], c);
                }
                continue;
            }
            let size = 0.13 + 0.17 * rand(k + 8).powi(2);
            let along = pos(circle(TAU * rand(k + 9)), 0.35 * rand(k + 10)).normalize();
            let p = pos(g, 0.35 * size) + self.cam.eye * 0.1;
            self.ice_chip(p, along, size * left, TAU * rand(k + 11), k, 0.96);
        }
    }

    /// The burst itself: cold air, puffs and chips. Over at about 1.05 seconds.
    pub(crate) fn frost_front(&mut self, at: Vec2, age: f32, size: f32, level: usize, seed: usize) {
        let life = smooth(age / 0.05) * smooth((1.05 - age) / 0.55);
        if life <= 0. {
            return;
        }
        let (reach, bold) = (REACH * size, size.sqrt());
        let r = reach * front(age);
        // Two flat veils at different heights, so the front has some depth from every side.
        for (layer, wide, tall) in [(0., 1.05, 0.08), (1., 0.62, 0.30)] {
            let wide = (wide * bold).min(0.5 * r);
            self.strip(
                72,
                vec4(age, r, layer, life),
                167.,
                (seed % 61) as f32,
                |u| {
                    let turn = TAU * u;
                    let swell = 1.
                        + 0.30 * (turn * 3. + seed as f32).sin()
                        + 0.22 * (turn * 7. - 1.7 * seed as f32).sin();
                    let d = pos(circle(turn), 0.);
                    let h = tall * bold * swell * smooth(r);
                    (pos(at, 0.05 + h) + d * (r - wide), d * wide)
                },
            );
        }
        for i in 0..16 + 7 * level {
            let k = seed + i * 59;
            let born = 0.05 + 0.50 * rand(k);
            let t = age - born;
            if !(0. ..0.46).contains(&t) {
                continue;
            }
            let d = circle(TAU * (i as f32 * 0.618 + 0.2 * rand(k + 1)));
            let q = (reach * front(born) + 1.3 * t * bold).min(reach - 0.25);
            let r = (0.42 + 0.50 * rand(k + 2)) * bold;
            let c = vec4(t, 0., marks(k, 0.), 0.42);
            let (right, up) = (self.cam.right, self.cam.up);
            let p = pos(at + d * q, 0.28 * r) + self.cam.eye * 0.2;
            self.ice_card(163., p, right, up, [-1., 1.], 0.8, r, c, 0.);
        }
        for i in 0..14 + 9 * level {
            let k = seed + i * 71;
            let born = 0.03 + 0.42 * rand(k);
            let t = age - born;
            if t <= 0. {
                continue;
            }
            let d = circle(TAU * (i as f32 * 0.618 + 0.3 * rand(k + 1)));
            let lift = 1.1 + 1.9 * rand(k + 3);
            let h = 0.10 + lift * t - 5.2 * t * t;
            let fade = smooth((h + 0.02) * 14.) * life;
            let q = (reach * front(born) + (1.4 + 2.2 * rand(k + 4)) * bold * t).min(reach);
            let size = (0.035 + 0.10 * rand(k + 5).powi(3)) * bold;
            let along = pos(circle(TAU * rand(k + 6) + 5. * t), 0.8 * rand(k + 7)).normalize();
            let turn = TAU * rand(k + 8) + t * (6. + 8. * rand(k + 9));
            self.ice_chip(pos(at + d * q, h), along, size, turn, k, fade);
        }
    }

    /// Frost round the foot of a rock or post that Frost or a lance has chilled.
    pub(crate) fn frost_foot(&mut self, state: &Snapshot, id: usize) {
        let a = &state.actors[id];
        let melt = smooth(self.left(a.chill) / 0.6);
        let c = vec4(0.6 + 0.4 * melt, 0., marks(id * 23 + 3, 0.), 0.85 * melt);
        let r = a.radius() + 0.62;
        let at = pos(a.at, 0.035);
        self.ice_card(165., at, Vec3::X, Vec3::Z, [-1.05, 1.05], 1.05, r, c, 0.);
    }
}
