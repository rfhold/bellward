//! The body at a plant: bent over a sickle, or on one knee with bare hands.
use super::{
    stance::{FOOT, HIPS, POLE, Plan, TURN, UP, WRIST, shoulder},
    strokes::ease,
};
use crate::sim::Toil;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

/// How far a cut has come across, 0 to 1, and back again before the next one.
fn sweep(t: &Toil) -> f32 {
    let u = (t.age as f32 / t.beat).fract();
    ease(0.3, 0.62, u) * (1. - ease(0.7, 1., u))
}
/// Where the sickle points: out to the side before the cut, across the stalks after it.
pub(crate) fn blade(t: &Toil) -> Vec3 {
    vec3(0.7, 0.05, 0.7).lerp(vec3(-0.75, 0., 0.65), sweep(t))
}
pub(crate) fn bend(p: &mut Plan, t: &Toil) {
    // Hands get into the plant, not through it.
    let far = (t.far - 0.22).clamp(0.4, 0.74);
    let u = t.age as f32 / t.beat;
    let hands = if t.bare {
        let sway = (u * TAU).sin();
        p[HIPS] = vec3(0.02 * sway, 0.5, -0.04);
        p[UP] = vec3(0.05 * sway, 1., 0.5);
        p[TURN] = vec3(0.16 * sway, 0.05, 0.3);
        p[FOOT] = vec3(0.13, 0.1, 0.3);
        p[FOOT + 1] = vec3(-0.12, 0.12, -0.44);
        // One hand pulls while the other one reaches in.
        [0., 0.5].map(|shift| {
            let u = (u + shift).fract();
            let away = ease(0.45, 0.7, u) * (1. - ease(0.75, 1., u));
            vec3(
                0.09 + 0.05 * away,
                0.27 + 0.05 * (u * PI * 4.).sin() + 0.13 * away,
                far - 0.24 * away,
            )
        })
    } else {
        let cut = sweep(t);
        p[HIPS] = vec3(0.02, 0.66, -0.12);
        p[UP] = vec3(0., 1., 0.95);
        p[TURN] = vec3(-0.3 + 0.55 * cut, -0.08 + 0.14 * cut, 0.3);
        p[FOOT] = vec3(0.17, 0.1, 0.24);
        p[FOOT + 1] = vec3(-0.17, 0.1, -0.22);
        // The left hand holds the stalks and gives way with them once they are cut.
        [
            vec3(0.1 + 0.05 * cut, 0.46 + 0.06 * cut, far - 0.05),
            vec3(0.4 - 0.42 * cut, 0.3, far - 0.2 + 0.4 * cut * (1. - cut)),
        ]
    };
    for (slot, mut to) in hands.into_iter().enumerate() {
        let s = if slot == 0 { 1. } else { -1. };
        to.x *= s;
        p[WRIST + slot] = to - shoulder(p, slot);
        p[POLE + slot] = vec3(0.8 * s, -0.35, -0.5);
    }
}
