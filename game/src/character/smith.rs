//! The build of the goblin smith: short, broad and bent, with heavy forearms. He has the skeleton of
//! the ratcatcher, so that everything fits him. Only the picture is bent: the feet stay where the
//! rules put them, the hands up to a hand's breadth off, and skin and clothes follow the bones.
use super::models::{BONES, Human};
use crate::sim::GOBLIN;
use glam::{Mat4, Quat, Vec3, vec3};

/// Lengths against the ratcatcher.
const SHORT: f32 = 0.91;
/// How far the hips sink more than that, so that the knees stay bent.
const SQUAT: f32 = 0.035;
/// How far the back is bent forward, at the hips and once more at the chest.
const BENT: [f32; 2] = [0.20, 0.26];
/// How much of the way of a shoulder its hand goes too. The rest is made up by the elbow.
const WITH: f32 = 0.65;
/// Width of trunk and limbs.
const BROAD: f32 = 1.13;

/// Where the middle joint of a limb goes, `a` and `b` away from its ends, towards `pole`.
fn middle(from: Vec3, to: Vec3, a: f32, b: f32, pole: Vec3) -> Vec3 {
    let way = to - from;
    let far = way.length().max(0.01);
    let d = way / far;
    if far >= a + b {
        // A limb that is too short for its way stretches a little.
        return from + way * (a / (a + b));
    }
    let along = ((a * a - b * b + far * far) / (2. * far)).clamp(-a, a);
    let side = (pole - from).reject_from(d).normalize_or_zero();
    from + d * along + side * (a * a - along * along).max(0.).sqrt()
}

/// The joints of somebody with this body who is on his feet by the share `up`.
pub(super) fn stoop(human: usize, p: &[Vec3; 17], up: f32) -> [Vec3; 17] {
    if human != GOBLIN || up <= 0. {
        return *p;
    }
    let right = (p[14] - p[8] + p[11] - p[5]).normalize_or(Vec3::X);
    let turn = |angle: f32| Quat::from_axis_angle(right, angle * up);
    let ahead = right.cross(Vec3::Y);
    let short = 1. + (SHORT - 1.) * up;
    let wide = 1. + (BROAD - 1.) * up;
    let mut q = *p;
    let feet = (p[7] + p[13]) / 2.;
    let tall = p[0].y - feet.y;
    q[0].y -= (tall * (1. - SHORT) + SQUAT) * up;
    // The weight stays over the feet.
    q[0] -= ahead * 0.045 * up;
    let (low, high) = (turn(BENT[0]), turn(BENT[0] + BENT[1]));
    q[1] = q[0] + low * (p[1] - p[0]) * short;
    q[2] = q[1] + low * (p[2] - p[1]) * short;
    q[3] = q[2] + high * (p[3] - p[2]) * short;
    q[4] = q[3] + high * (p[4] - p[3]) * short;
    for (hip, knee, foot) in [(5, 6, 7), (11, 12, 13)] {
        q[hip] = q[0] + (p[hip] - p[0]) * wide;
        let (a, b) = (p[hip].distance(p[knee]), p[knee].distance(p[foot]));
        q[knee] = middle(
            q[hip],
            q[foot],
            a * short,
            b * short,
            p[knee] + ahead * 0.25,
        );
    }
    for (shoulder, elbow, hand) in [(8, 9, 10), (14, 15, 16)] {
        q[shoulder] = q[2] + high * (p[shoulder] - p[2]) * wide;
        q[hand] += (q[shoulder] - p[shoulder]) * WITH;
        let (a, b) = (p[shoulder].distance(p[elbow]), p[elbow].distance(p[hand]));
        let out = right * if shoulder == 14 { 0.06 } else { -0.06 };
        q[elbow] = middle(q[shoulder], q[hand], a, b, p[elbow] + out - ahead * 0.1);
    }
    q
}

/// The bones, thick or thin about their own joints. What the hands hold keeps its size.
pub(super) fn broad(human: usize, body: &Human, bones: &[Mat4; BONES]) -> [Mat4; BONES] {
    if human != GOBLIN {
        return *bones;
    }
    std::array::from_fn(|i| {
        let (rest, size) = match i {
            0..=2 => (i, vec3(BROAD, SHORT, BROAD)),
            3 => (3, vec3(1.25, SHORT, 1.25)),
            5 | 6 | 11 | 12 => (i, vec3(BROAD, SHORT, BROAD)),
            7 | 13 => (i, vec3(1.12, 1., 1.08)),
            8 | 14 => (i, vec3(1.14, 1., 1.14)),
            9 | 15 => (i, vec3(1.3, 1., 1.3)),
            10 | 16 => (i, Vec3::splat(1.12)),
            17..=20 => (if i < 19 { 11 } else { 5 }, vec3(BROAD, SHORT, BROAD)),
            30 | 31 => (if i == 30 { 8 } else { 14 }, Vec3::splat(BROAD)),
            _ => (4, Vec3::splat(1.1)),
        };
        let b = body.rest[rest];
        bones[i] * Mat4::from_translation(b) * Mat4::from_scale(size) * Mat4::from_translation(-b)
    })
}
