//! Heavy glowing mist and grains of light, for the place where a Beam runs into a Heal.
use crate::{
    draw::*,
    plume::{Plume, Show},
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// Seconds of one calm beat.
const BEAT: f32 = 1.15;
/// Its light on the ground.
pub(super) const LIGHT: Vec3 = vec3(0.330, 0.640, 0.210);

/// One slow beat, 0 to 1, that `late` puts off.
pub(super) fn breath(time: f32, late: f32) -> f32 {
    0.5 - 0.5 * (TAU * (time / (2. * BEAT) - late)).cos()
}
/// A place in each square of the ground within reach, with a number of its own. They stay where they are
/// when a caster walks.
pub(super) fn plots(at: Vec2, reach: f32, side: f32) -> impl Iterator<Item = (Vec2, usize)> {
    let low = ((at - reach) / side).floor();
    let n = (2. * reach / side).ceil() as i32 + 1;
    (0..n * n).filter_map(move |i| {
        let cell = low + Vec2::new((i % n) as f32, (i / n) as f32);
        let k = ((cell.x as i32).wrapping_mul(7919) ^ (cell.y as i32).wrapping_mul(104_729)) as u32;
        let k = (k % 1_000_003) as usize * 13;
        let p = (cell + Vec2::new(rand(k + 1), rand(k + 2))) * side;
        (p.distance(at) < reach).then_some((p, k))
    })
}

impl Frame {
    /// A mass of mist that turns over in place. It never ends by itself.
    pub(crate) fn balm(&self, key: usize, at: Vec3, half: f32, heat: f32, gold: f32) -> Plume {
        let age = (self.time * 0.34 + rand(key + 71)).fract();
        let mut p = self.mass(Show::Balm, key, at, half, age);
        (p.heat, p.lit, p.worn, p.deep) = (heat, gold, 0.15, 0.5 * half);
        p
    }
    /// A grain of light, soft and gold.
    pub(crate) fn grain(&mut self, at: Vec3, r: f32, gold: f32, a: f32) {
        if a > 0.02 {
            let c = vec3(0.62, 1.0, 0.34).lerp(vec3(1.25, 0.92, 0.36), gold);
            self.blush(at, 3.2 * r, c, 0.22 * a);
            self.blush(at, r, c * 1.5, 1.5 * a);
        }
    }
}
