//! What hands, hips and feet do in each action, as timed keys that a smooth curve runs through.
//!
//! Hands are given from their shoulder as (outwards, up, forward) and mirror with the leading arm.
//! A positive turn brings the leading side forward. Ticks match the simulation: a strike has its
//! contact key on the tick when the hit counts.
use crate::sim::{
    CHARGE_TICKS, Spell,
    arrow::draw,
    items::{CAPE, MAIN},
    play::{Action, Fighter, Hand},
};
use glam::{Vec3, vec3};

pub(crate) fn ease(start: f32, end: f32, t: f32) -> f32 {
    let u = ((t - start) / (end - start)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

const SIZE: usize = 18;
#[derive(Clone, Copy)]
struct Key {
    t: f32,
    v: [f32; SIZE],
}
/// `hand` leads and `other` supports. `tip` is where a held blade points.
/// `turn` is chest and hips, `lean` forward and to the leading side.
/// `hips` move to the leading side, up and forward. `step` is how far the other foot goes forward,
/// then the leading one.
#[allow(clippy::too_many_arguments)]
const fn key(
    t: f32,
    hand: [f32; 3],
    other: [f32; 3],
    tip: [f32; 3],
    turn: [f32; 2],
    lean: [f32; 2],
    hips: [f32; 3],
    step: [f32; 2],
) -> Key {
    let mut v = [0.; SIZE];
    let mut i = 0;
    while i < 3 {
        v[i] = hand[i];
        v[3 + i] = other[i];
        v[6 + i] = tip[i];
        v[13 + i] = hips[i];
        i += 1;
    }
    (v[9], v[10], v[11], v[12]) = (turn[0], turn[1], lean[0], lean[1]);
    (v[16], v[17]) = (step[0], step[1]);
    Key { t, v }
}

const SWORD: [Key; 7] = [
    key(
        0.,
        [0.16, -0.3, 0.2],
        [0.1, -0.3, 0.16],
        [0.1, 0.3, 0.9],
        [-0.1, 0.],
        [0.03, 0.],
        [0., -0.02, 0.],
        [0., 0.],
    ),
    key(
        3.,
        [0.33, 0.1, -0.08],
        [-0.02, -0.12, 0.33],
        [0.6, 0.72, -0.45],
        [-0.72, -0.3],
        [-0.03, 0.07],
        [0.025, -0.03, -0.05],
        [0.09, 0.],
    ),
    key(
        6.,
        [0.02, -0.07, 0.5],
        [0.14, -0.22, 0.08],
        [0.08, -0.03, 1.],
        [0.3, 0.22],
        [0.17, 0.],
        [-0.01, -0.075, 0.1],
        [0.2, 0.],
    ),
    key(
        9.,
        [-0.3, -0.24, 0.3],
        [0.2, -0.34, -0.08],
        [-0.95, -0.34, 0.25],
        [0.74, 0.34],
        [0.23, -0.05],
        [-0.03, -0.085, 0.115],
        [0.2, 0.],
    ),
    key(
        13.,
        [-0.24, -0.3, 0.25],
        [0.17, -0.38, -0.02],
        [-0.72, -0.32, 0.55],
        [0.52, 0.24],
        [0.15, -0.03],
        [-0.02, -0.06, 0.09],
        [0.2, 0.],
    ),
    key(
        19.,
        [0.06, -0.34, 0.2],
        [0.12, -0.42, 0.08],
        [0., 0.1, 1.],
        [0.08, 0.05],
        [0.05, 0.],
        [0., -0.02, 0.03],
        [0.05, 0.],
    ),
    key(
        22.,
        [0.1, -0.36, 0.18],
        [0.1, -0.45, 0.08],
        [0.1, 0., 1.],
        [0., 0.],
        [0., 0.],
        [0., 0., 0.],
        [0., 0.],
    ),
];
const SWORD_BACK: [Key; 7] = [
    key(
        0.,
        [-0.2, -0.24, 0.26],
        [0.14, -0.36, 0.],
        [-0.8, 0.1, 0.4],
        [0.5, 0.22],
        [0.1, 0.],
        [0., -0.04, 0.04],
        [0.06, 0.],
    ),
    key(
        3.,
        [-0.27, 0.05, 0.22],
        [0.1, -0.24, 0.16],
        [-0.85, 0.6, -0.15],
        [0.78, 0.3],
        [0.04, -0.04],
        [-0.025, -0.045, 0.01],
        [0.1, 0.],
    ),
    key(
        6.,
        [0., -0.05, 0.51],
        [0.05, -0.26, 0.2],
        [-0.05, 0.02, 1.],
        [0.16, 0.08],
        [0.16, 0.],
        [0., -0.075, 0.1],
        [0.2, 0.],
    ),
    key(
        9.,
        [0.38, -0.06, 0.2],
        [-0.04, -0.24, 0.28],
        [0.97, 0.12, 0.05],
        [-0.46, -0.14],
        [0.1, 0.06],
        [0.03, -0.07, 0.09],
        [0.2, 0.],
    ),
    key(
        13.,
        [0.34, -0.2, 0.12],
        [0.02, -0.32, 0.2],
        [0.8, 0.05, 0.4],
        [-0.34, -0.1],
        [0.07, 0.03],
        [0.02, -0.05, 0.07],
        [0.2, 0.],
    ),
    key(
        19.,
        [0.14, -0.36, 0.18],
        [0.1, -0.42, 0.1],
        [0.2, 0., 1.],
        [-0.05, 0.],
        [0.03, 0.],
        [0., -0.02, 0.02],
        [0.05, 0.],
    ),
    key(
        22.,
        [0.1, -0.38, 0.18],
        [0.1, -0.45, 0.08],
        [0.1, 0., 1.],
        [0., 0.],
        [0., 0.],
        [0., 0., 0.],
        [0., 0.],
    ),
];
/// Low and close. The body coils at once, the point goes straight in, and the recovery is already
/// the load for the slash.
const THRUST: [Key; 7] = [
    key(
        0.0,
        [0.17, -0.2, 0.0],
        [-0.04, -0.06, 0.3],
        [0.0, 0.05, 1.0],
        [-0.6, -0.25],
        [0.1, 0.0],
        [0.0, -0.075, 0.0],
        [0.05, 0.0],
    ),
    key(
        1.4,
        [0.19, -0.18, -0.04],
        [-0.05, -0.03, 0.34],
        [0.0, 0.03, 1.0],
        [-0.7, -0.3],
        [0.1, 0.03],
        [0.01, -0.095, 0.03],
        [0.09, 0.0],
    ),
    key(
        3.0,
        [-0.07, -0.08, 0.515],
        [0.08, -0.2, 0.06],
        [0.0, 0.0, 1.0],
        [0.7, 0.34],
        [0.24, 0.0],
        [0.0, -0.12, 0.13],
        [0.21, 0.0],
    ),
    key(
        5.2,
        [-0.07, -0.09, 0.5],
        [0.09, -0.21, 0.05],
        [0.0, 0.0, 1.0],
        [0.72, 0.34],
        [0.25, 0.0],
        [0.0, -0.125, 0.135],
        [0.21, 0.0],
    ),
    key(
        9.0,
        [-0.22, -0.02, 0.25],
        [0.06, -0.2, 0.14],
        [-0.85, 0.2, 0.45],
        [0.62, 0.24],
        [0.12, -0.02],
        [-0.01, -0.085, 0.05],
        [0.16, 0.0],
    ),
    key(
        12.0,
        [-0.2, -0.05, 0.25],
        [0.06, -0.21, 0.14],
        [-0.75, 0.2, 0.6],
        [0.52, 0.2],
        [0.1, -0.02],
        [-0.01, -0.075, 0.04],
        [0.15, 0.0],
    ),
    key(
        19.0,
        [0.08, -0.32, 0.18],
        [0.05, -0.32, 0.18],
        [0.0, 0.05, 1.0],
        [0.0, 0.0],
        [0.02, 0.0],
        [0.0, -0.02, 0.0],
        [0.0, 0.0],
    ),
];
/// A short backhand across the throat, coiled at the far shoulder. It ends loaded for the thrust.
const SLASH: [Key; 7] = [
    key(
        0.0,
        [-0.21, -0.03, 0.25],
        [0.06, -0.2, 0.14],
        [-0.8, 0.2, 0.5],
        [0.58, 0.22],
        [0.11, -0.02],
        [-0.01, -0.08, 0.05],
        [0.15, 0.0],
    ),
    key(
        1.4,
        [-0.3, 0.03, 0.19],
        [0.08, -0.22, 0.1],
        [-0.97, 0.25, 0.05],
        [0.8, 0.3],
        [0.09, -0.04],
        [-0.02, -0.085, 0.05],
        [0.16, 0.0],
    ),
    key(
        3.0,
        [-0.02, -0.03, 0.47],
        [0.05, -0.18, 0.18],
        [-0.1, 0.0, 1.0],
        [0.22, 0.1],
        [0.18, 0.0],
        [0.0, -0.1, 0.1],
        [0.19, 0.0],
    ),
    key(
        5.2,
        [0.33, -0.09, 0.22],
        [-0.03, -0.12, 0.28],
        [0.97, -0.05, 0.2],
        [-0.52, -0.18],
        [0.14, 0.05],
        [0.02, -0.095, 0.08],
        [0.19, 0.0],
    ),
    key(
        9.0,
        [0.2, -0.19, 0.02],
        [-0.04, -0.08, 0.3],
        [0.1, 0.08, 1.0],
        [-0.55, -0.2],
        [0.1, 0.02],
        [0.01, -0.08, 0.03],
        [0.14, 0.0],
    ),
    key(
        12.0,
        [0.18, -0.2, 0.03],
        [-0.04, -0.09, 0.29],
        [0.0, 0.06, 1.0],
        [-0.5, -0.2],
        [0.1, 0.0],
        [0.0, -0.075, 0.02],
        [0.12, 0.0],
    ),
    key(
        19.0,
        [0.1, -0.34, 0.18],
        [0.05, -0.32, 0.18],
        [0.0, 0.05, 1.0],
        [0.0, 0.0],
        [0.02, 0.0],
        [0.0, -0.02, 0.0],
        [0.0, 0.0],
    ),
];
const JAB: [Key; 5] = [
    key(
        0.,
        [0.04, -0.12, 0.2],
        [-0.03, -0.08, 0.26],
        [0., 0., 1.],
        [-0.2, -0.1],
        [0.05, 0.],
        [0., -0.05, 0.],
        [0.05, 0.],
    ),
    key(
        2.,
        [0.12, -0.12, 0.02],
        [-0.04, -0.03, 0.27],
        [0., 0., 1.],
        [-0.6, -0.25],
        [0.04, 0.],
        [0., -0.06, -0.03],
        [0.1, 0.],
    ),
    key(
        4.,
        [-0.08, 0.03, 0.52],
        [0.04, -0.12, 0.16],
        [0., 0., 1.],
        [0.66, 0.36],
        [0.17, 0.],
        [0., -0.085, 0.11],
        [0.18, 0.],
    ),
    key(
        8.,
        [0.03, -0.1, 0.24],
        [-0.03, -0.08, 0.26],
        [0., 0., 1.],
        [0.12, 0.05],
        [0.07, 0.],
        [0., -0.05, 0.04],
        [0.16, 0.],
    ),
    key(
        18.,
        [0.08, -0.32, 0.16],
        [0.08, -0.32, 0.16],
        [0., 0., 1.],
        [0., 0.],
        [0., 0.],
        [0., 0., 0.],
        [0., 0.],
    ),
];
const HOOK: [Key; 5] = [
    key(
        0.,
        [0.06, -0.12, 0.2],
        [-0.03, -0.08, 0.26],
        [0., 0., 1.],
        [-0.2, -0.1],
        [0.05, 0.],
        [0., -0.05, 0.02],
        [0.12, 0.],
    ),
    key(
        2.,
        [0.31, -0.06, 0.04],
        [-0.04, -0.03, 0.27],
        [0., 0., 1.],
        [-0.7, -0.3],
        [0.03, 0.06],
        [0.02, -0.07, -0.02],
        [0.14, 0.],
    ),
    key(
        4.,
        [-0.1, 0.02, 0.46],
        [0.05, -0.12, 0.14],
        [0., 0., 1.],
        [0.5, 0.3],
        [0.15, -0.03],
        [0., -0.085, 0.09],
        [0.18, 0.],
    ),
    key(
        7.,
        [-0.26, -0.03, 0.26],
        [0.06, -0.12, 0.16],
        [0., 0., 1.],
        [0.75, 0.36],
        [0.14, -0.05],
        [0., -0.07, 0.07],
        [0.18, 0.],
    ),
    key(
        18.,
        [0.08, -0.32, 0.16],
        [0.08, -0.32, 0.16],
        [0., 0., 1.],
        [0., 0.],
        [0., 0.],
        [0., 0., 0.],
        [0., 0.],
    ),
];
/// Both hands on the shaft: heaved up behind the shoulder, then swung through with the hips.
const STAFF: [Key; 7] = [
    key(
        0.,
        [0.12, -0.24, 0.24],
        [-0.14, -0.34, 0.24],
        [0., 1., 0.],
        [-0.15, -0.05],
        [0.04, 0.],
        [0., -0.02, 0.],
        [0., 0.],
    ),
    key(
        6.4,
        [0.24, 0.16, -0.02],
        [-0.33, -0.06, 0.24],
        [0., 1., 0.],
        [-0.78, -0.42],
        [-0.05, 0.12],
        [0.05, -0.05, -0.075],
        [0.08, 0.],
    ),
    key(
        10.,
        [-0.09, -0.12, 0.48],
        [-0.15, -0.38, 0.18],
        [0., 0., 1.],
        [0.3, 0.25],
        [0.24, 0.],
        [-0.01, -0.13, 0.12],
        [0.26, 0.],
    ),
    key(
        13.5,
        [-0.3, -0.3, 0.32],
        [0.0, -0.4, 0.04],
        [0., 0., 1.],
        [0.86, 0.44],
        [0.3, -0.07],
        [-0.03, -0.15, 0.13],
        [0.26, 0.],
    ),
    key(
        17.,
        [-0.26, -0.32, 0.3],
        [-0.02, -0.4, 0.06],
        [0., 0., 1.],
        [0.74, 0.36],
        [0.26, -0.05],
        [-0.03, -0.13, 0.11],
        [0.26, 0.],
    ),
    key(
        23.,
        [0.06, -0.28, 0.26],
        [-0.12, -0.38, 0.2],
        [0., 1., 0.4],
        [0.1, 0.05],
        [0.08, 0.],
        [0., -0.04, 0.03],
        [0.05, 0.],
    ),
    key(
        28.,
        [0.12, -0.3, 0.22],
        [0.05, -0.42, 0.12],
        [0., 1., 0.],
        [0., 0.],
        [0., 0.],
        [0., 0., 0.],
        [0., 0.],
    ),
];
const WAND: [Key; 6] = [
    key(
        0.,
        [0.1, -0.2, 0.2],
        [0.1, -0.36, 0.1],
        [0., 0.4, 1.],
        [-0.1, 0.],
        [0.02, 0.],
        [0., -0.02, 0.],
        [0., 0.],
    ),
    key(
        3.,
        [0.18, 0.06, 0.06],
        [0.05, -0.28, 0.2],
        [0.25, 0.95, -0.35],
        [-0.42, -0.15],
        [-0.03, 0.03],
        [0.01, -0.02, -0.03],
        [0.05, 0.],
    ),
    key(
        6.,
        [-0.05, -0.02, 0.5],
        [0.12, -0.34, 0.04],
        [0., -0.05, 1.],
        [0.42, 0.2],
        [0.13, 0.],
        [0., -0.05, 0.08],
        [0.13, 0.],
    ),
    key(
        8.5,
        [-0.07, -0.13, 0.46],
        [0.12, -0.36, 0.04],
        [0., -0.4, 1.],
        [0.45, 0.2],
        [0.13, 0.],
        [0., -0.05, 0.08],
        [0.13, 0.],
    ),
    key(
        14.,
        [0.02, -0.24, 0.3],
        [0.1, -0.42, 0.08],
        [0., 0.25, 1.],
        [0.12, 0.05],
        [0.05, 0.],
        [0., -0.02, 0.03],
        [0.1, 0.],
    ),
    key(
        22.,
        [0.08, -0.34, 0.2],
        [0.1, -0.45, 0.08],
        [0., 0.28, 1.],
        [0., 0.],
        [0., 0.],
        [0., 0., 0.],
        [0., 0.],
    ),
];

/// A curve through all keys, flat at both ends.
fn sample(keys: &[Key], t: f32) -> [f32; SIZE] {
    let t = t.clamp(keys[0].t, keys[keys.len() - 1].t);
    let i = keys.partition_point(|k| k.t <= t).clamp(1, keys.len() - 1) - 1;
    let (a, b) = (keys[i], keys[i + 1]);
    let h = b.t - a.t;
    let u = (t - a.t) / h;
    let slope = |i: usize, k: usize| {
        if i == 0 || i == keys.len() - 1 {
            return 0.;
        }
        (keys[i + 1].v[k] - keys[i - 1].v[k]) / (keys[i + 1].t - keys[i - 1].t)
    };
    let (u2, u3) = (u * u, u * u * u);
    std::array::from_fn(|k| {
        // Feet and hips never run past a key.
        if k >= 13 {
            return a.v[k] + (b.v[k] - a.v[k]) * ease(0., 1., u);
        }
        a.v[k] * (2. * u3 - 3. * u2 + 1.)
            + slope(i, k) * h * (u3 - 2. * u2 + u)
            + b.v[k] * (3. * u2 - 2. * u3)
            + slope(i + 1, k) * h * (u3 - u2)
    })
}

/// One moment of an action. Index 0 is the left side.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Act {
    pub hand: [Vec3; 2],
    pub weight: [f32; 2],
    pub pole: [Vec3; 2],
    /// Where the leading hand points its blade: outwards, up, forward.
    pub tip: Option<Vec3>,
    /// Chest and hip turn, left side forward.
    pub turn: [f32; 2],
    /// Forward, then to the left.
    pub lean: [f32; 2],
    /// Hip movement: left, up, forward.
    pub hips: Vec3,
    /// How far each foot steps forward, and how high it is meanwhile.
    pub step: [f32; 2],
    pub lift: [f32; 2],
    /// Hands stay with the body instead of following the aim.
    pub fixed: bool,
}
const ELBOW: Vec3 = vec3(0.68, -0.72, -1.);
/// Elbows hang under the hands, so that sleeves and capes stay low.
const LOW: Vec3 = vec3(0.3, -1., -0.3);

fn unpack(v: [f32; SIZE], lead: usize, poles: [Vec3; 2], fade: f32) -> Act {
    let s = if lead == 0 { 1. } else { -1. };
    let take = |i: usize| vec3(v[i], v[i + 1], v[i + 2]);
    let mut act = Act {
        tip: Some(take(6)),
        turn: [v[9] * s * fade, v[10] * s * fade],
        lean: [v[11] * fade, v[12] * s * fade],
        hips: vec3(v[13] * s, v[14], v[15]) * fade,
        ..Act::default()
    };
    for (slot, i) in [(lead, 0), (1 - lead, 1)] {
        act.hand[slot] = take(i * 3);
        act.pole[slot] = poles[i];
        act.weight[slot] = fade;
        act.step[slot] = v[17 - i];
    }
    act
}
fn keyed(keys: &[Key], age: f32, lead: usize, poles: [Vec3; 2], fade: [f32; 2]) -> Act {
    let mut act = unpack(
        sample(keys, age),
        lead,
        poles,
        1. - ease(fade[0], fade[1], age),
    );
    // A foot is off the ground for as long as it moves.
    // It is down again just before the hit.
    let age = age + 1.5;
    let now = sample(keys, age);
    let (a, b) = (sample(keys, age - 0.6), sample(keys, age + 0.6));
    for (slot, i) in [(lead, 0), (1 - lead, 1)] {
        act.step[slot] = now[17 - i];
        act.lift[slot] = ((b[17 - i] - a[17 - i]).abs() * 0.9).min(0.055);
    }
    act
}
/// Feet of an action that is held: a wide stance, stepped into and out of.
fn stand(act: &mut Act, lead: usize, step: [f32; 2], age: f32, release: f32) {
    for (slot, z, at) in [(1 - lead, step[0], 0.), (lead, step[1], 2.)] {
        let on = ease(at, at + 6., age);
        let off = ease(1. + at, 9. + at, release);
        act.step[slot] = z * on * (1. - off);
        act.lift[slot] = 4. * 0.05 * (on * (1. - on) + off * (1. - off)) * (z.abs() * 9.).min(1.);
    }
}

struct Form {
    windup: Vec3,
    reach: Vec3,
    follow: Vec3,
    /// Chest turn of the windup, of the reach and of the follow-through.
    turn: [f32; 3],
    lean: [f32; 3],
    drop: [f32; 3],
}
fn form(spell: Spell) -> Form {
    use Spell::*;
    let throw = Form {
        windup: vec3(0.24, 0.1, -0.06),
        reach: vec3(-0.08, 0.01, 0.54),
        follow: vec3(-0.16, -0.16, 0.42),
        turn: [-0.6, 0.45, 0.55],
        lean: [-0.03, 0.15, 0.17],
        drop: [0.03, 0.025, 0.04],
    };
    let both = Form {
        windup: vec3(0.155, -0.24, 0.035),
        reach: vec3(-0.065, 0.02, 0.535),
        follow: vec3(-0.065, -0.025, 0.479),
        turn: [-0.12, 0.1, 0.06],
        lean: [-0.03, 0.2, 0.15],
        drop: [0.05, 0.04, 0.045],
    };
    let open = Form {
        windup: vec3(-0.12, -0.16, 0.16),
        reach: vec3(0.1, -0.055, 0.53),
        follow: vec3(0.36, -0.04, 0.22),
        turn: [0., 0., 0.],
        lean: [0.16, 0.14, -0.02],
        drop: [0.13, 0.035, 0.02],
    };
    match spell {
        // Bowled underarm.
        Orb => Form {
            windup: vec3(0.14, -0.34, -0.06),
            reach: vec3(-0.07, 0.09, 0.52),
            follow: vec3(-0.06, 0.2, 0.4),
            drop: [0.09, 0.025, 0.01],
            ..throw
        },
        // A palm heel from the ribs.
        Push => Form {
            windup: vec3(0.12, -0.18, -0.02),
            reach: vec3(0.1, -0.055, 0.53),
            follow: vec3(0.08, -0.06, 0.5),
            turn: [-0.62, 0.5, 0.44],
            lean: [-0.03, 0.22, 0.18],
            drop: [0.06, 0.055, 0.06],
        },
        Spark | Chain | Lance => throw,
        // Called down from above.
        Strike => Form {
            windup: vec3(0.08, 0.36, 0.12),
            reach: vec3(-0.065, 0.02, 0.535),
            follow: vec3(-0.08, -0.22, 0.4),
            turn: [-0.35, 0.3, 0.4],
            lean: [-0.08, 0.2, 0.24],
            drop: [0., 0.045, 0.08],
        },
        Gust | Burst | Nova => open,
        Flash => Form {
            reach: vec3(-0.065, 0.02, 0.535),
            ..open
        },
        Vortex => Form {
            windup: vec3(0.2, -0.1, 0.2),
            reach: vec3(-0.11, 0.18, 0.35),
            follow: vec3(0.1, 0.24, 0.32),
            turn: [-0.35, 0.3, 0.45],
            lean: [0.05, 0.08, 0.],
            drop: [0.08, 0.015, 0.01],
        },
        Revive => Form {
            windup: vec3(-0.08, -0.36, 0.2),
            reach: vec3(0.06, 0.41, 0.31),
            follow: vec3(0.14, 0.39, 0.24),
            turn: [0., 0., 0.],
            lean: [0.32, -0.03, -0.07],
            drop: [0.17, 0.01, 0.01],
        },
        Mend => Form {
            windup: vec3(-0.11, 0.08, 0.25),
            reach: vec3(0.18, -0.21, 0.39),
            follow: vec3(0.3, -0.16, 0.28),
            lean: [-0.03, 0.14, 0.04],
            ..open
        },
        Wall => Form {
            windup: vec3(-0.02, -0.36, 0.2),
            follow: vec3(-0.03, 0.22, 0.42),
            lean: [0.3, 0.13, 0.],
            drop: [0.17, 0.035, 0.01],
            ..both
        },
        Dome => Form {
            windup: vec3(-0.02, -0.36, 0.2),
            follow: vec3(0.26, 0.2, 0.2),
            lean: [0.3, 0.12, -0.05],
            drop: [0.17, 0.035, 0.01],
            ..both
        },
        Link => Form {
            windup: vec3(-0.12, -0.2, 0.19),
            reach: vec3(0., 0.16, 0.46),
            follow: vec3(0., 0.115, 0.404),
            lean: [0.02, 0.1, 0.07],
            drop: [0.04, 0.01, 0.01],
            ..both
        },
        _ => both,
    }
}

fn cast(h: Hand, spell: Spell, time: f32) -> Act {
    let release = h.release as f32;
    let age = h.age as f32 + release;
    let channel = Action::Cast(spell).channel();
    let lead = h.lead();
    let braced = spell.braced();
    let f = form(spell);
    // More runes load deeper and lean in harder. The hands stay where the spell starts.
    let more = 1. + 0.24 * f32::from(h.power.clamp(1, 3) - 1);
    let extension = if channel { 5. } else { 4. };
    let near = vec3(-0.082, f.reach.y - 0.048, f.reach.z - 0.052);
    let back = vec3(0.12, -0.32, 0.);
    let rest = [0.06, -0.3, 0.2];
    let k = |t: f32, hand: Vec3, other: Vec3, n: usize, z: f32| {
        let scale = if braced { 0.6 } else { 0.8 };
        key(
            t,
            hand.into(),
            other.into(),
            [0.; 3],
            [f.turn[n] * more, f.turn[n] * more * scale * 0.6],
            [f.lean[n] * more, 0.],
            [0., -f.drop[n] * more, z],
            [0.; 2],
        )
    };
    // The body goes in behind the hands, up to where the spell has to start.
    let push = match spell {
        Spell::Vortex | Spell::Revive | Spell::Link => 0.165,
        _ if braced => 0.125,
        _ => 0.1,
    };
    let pair = |lead: Vec3, near: Vec3| if braced { near } else { lead };
    let w = k(
        2.,
        f.windup,
        pair(vec3(0., -0.2, 0.28), f.windup),
        0,
        push * 0.3,
    );
    let r = k(extension, f.reach, pair(back, near), 1, push);
    let settle = if channel { extension + 8. } else { 8. };
    let near = if channel {
        vec3(-0.082, f.follow.y - 0.048, f.follow.z - 0.052)
    } else {
        f.follow
    };
    let e = k(settle, f.follow, pair(back, near), 2, push * 0.85);
    let mut start = w;
    start.t = 0.;
    start.v = start.v.map(|x| x * 0.4);
    start.v[..3].copy_from_slice(&rest);
    start.v[3..6].copy_from_slice(&rest);
    let mut hold = r;
    hold.t = extension + 2.;
    for i in [2, 5] {
        hold.v[i] -= 0.012 * more;
    }
    let t = if channel { h.age as f32 } else { age };
    let fade = if channel {
        1. - ease(0., 9., release)
    } else {
        1. - ease(10., 19., t)
    };
    let mut act = unpack(sample(&[start, w, r, hold, e], t), lead, [LOW; 2], fade);
    if channel {
        // The stream pushes back a little against both palms.
        let ripple = (time * 11.).sin() * 0.009 * ease(5., 9., t);
        let shake = (time * 31.).sin() * 0.004 * (more - 1.) * 4. * ease(5., 9., t);
        for hand in &mut act.hand {
            *hand += vec3(0., ripple, shake);
        }
    }
    let step = if braced { [0.17, -0.07] } else { [0.15, -0.04] };
    let after = if channel { release } else { (t - 7.).max(0.) };
    stand(&mut act, lead, step, t * 1.5, after);
    act
}

fn bow(h: Hand, time: f32, caped: bool) -> Act {
    let (age, release) = (h.age as f32, h.release as f32);
    let pull = draw(h.age);
    let loosed = if h.loosed { ease(0., 2.2, release) } else { 0. };
    // Over the shoulder for an arrow, down to the string, then back to the cheek.
    let mut hand = if age < 4.5 {
        vec3(0.1, -0.25, 0.14).lerp(vec3(0.13, 0.15, -0.1), ease(0., 4.5, age))
    } else {
        let t = ease(4.5, 9.5, age);
        vec3(0.13, 0.15, -0.1).lerp(vec3(-0.2, -0.02, 0.41), t)
            + vec3(0.08, 0.1, 0.02) * (4. * t * (1. - t))
    };
    let full = ease(0.75, 1., pull);
    let strain = (time * 23.).sin() * 0.0022 * full;
    // Under a cape the elbow stays down, inside the cloth.
    let (cheek, elbow, open) = if caped {
        (vec3(-0.13, 0.05, 0.06), vec3(0.5, -1., -0.45), 0.08)
    } else {
        (vec3(-0.12, 0.06, -0.045), vec3(1., 0.05, -0.8), 0.24)
    };
    let cheek = cheek + Vec3::Y * strain;
    hand = hand.lerp(cheek, pull);
    // The string leaves, and the hand flies on past the ear.
    hand += vec3(0.12, 0.01, -0.13) * loosed * (0.35 + 0.65 * pull) * (1. - ease(6., 13., release));
    let up = ease(1., 9., age);
    let kick = loosed * (1. - ease(2., 8., release));
    let arm = vec3(0.03, -0.32, 0.24).lerp(vec3(-0.06, 0.045 + strain, 0.522), up)
        + vec3(0.015, -0.03, 0.) * kick;
    let fade = if h.loosed {
        1. - ease(7., 15., release)
    } else {
        1. - ease(0., 10., release)
    };
    let side = ease(0., 9., age);
    let reach = ease(0., 4., age) * (1. - ease(5., 10., age));
    let lead = h.lead();
    let mut act = unpack(
        key(
            0.,
            hand.into(),
            arm.into(),
            [0.; 3],
            [
                -0.42 * side + open * pull + 0.25 * reach + 0.1 * loosed,
                -0.42 * side,
            ],
            [0.02 * side - 0.05 * pull - 0.03 * kick, 0.035 * pull],
            [0.02 * pull, -0.02 * side - 0.015 * pull, 0.],
            [0.; 2],
        )
        .v,
        lead,
        [
            vec3(0.75, -0.55, -0.5).lerp(elbow, pull),
            vec3(0.5, -1., 0.),
        ],
        fade,
    );
    act.tip = None;
    stand(&mut act, lead, [0.1, -0.09], age, (release - 4.).max(0.));
    act
}

pub(crate) fn act(f: &Fighter, time: f32) -> Act {
    use Action::*;
    use Spell::*;
    let h = f.gesture.posed();
    let Some(action) = h.action else {
        return Act::default();
    };
    let lead = h.lead();
    let release = h.release as f32;
    let age = h.age as f32 + release;
    let ripple = (time * 11.).sin() * 0.013;
    let swing = [vec3(0.6, -0.8, -0.5), ELBOW];
    let short = [vec3(0.4, -0.9, -0.55), LOW];
    match action {
        // The clip of the animal does it all.
        Butt => Act::default(),
        Cast(Shield) => {
            let hand = [-0.115, 0.05 + ripple, 0.395];
            let near = [-0.082, hand[1] - 0.048, hand[2] - 0.052];
            let t = age + 1.;
            let mut act = unpack(
                key(
                    0.,
                    hand,
                    near,
                    [0.; 3],
                    [0.12, 0.06],
                    [0.12, 0.],
                    [0., -0.1, 0.03],
                    [0.; 2],
                )
                .v,
                lead,
                [LOW; 2],
                ease(0., 2., t) * (1. - ease(0., 7., release)),
            );
            stand(&mut act, lead, [0.14, -0.1], t * 2., release);
            act.fixed = true;
            act.tip = None;
            act
        }
        Cast(Inferno) => {
            let power = ease(0., CHARGE_TICKS as f32, h.age as f32);
            let thrust = ease(0., 3., release);
            let more = 1. + 0.2 * f32::from(h.power.clamp(1, 3) - 1);
            let gather = vec3(0.065, -0.25 + power * 0.26 + ripple, 0.12 - power * 0.23);
            let shake = (time * 37.).sin() * 0.006 * power * more * (1. - thrust);
            let hand = gather.lerp(vec3(0.065, 0.015, 0.54), thrust)
                + Vec3::Y * (0.38 * thrust * (1. - thrust) + shake);
            let near = hand - vec3(0., 0.048, 0.052);
            let load = (0.25 + 0.75 * power) * (1. - thrust);
            let mut act = unpack(
                key(
                    0.,
                    hand.into(),
                    near.into(),
                    [0.; 3],
                    [-0.4 * load + 0.2 * thrust, -0.2 * load],
                    [(0.02 - 0.1 * load) * more + 0.3 * thrust, 0.05 * load],
                    [
                        0.,
                        -0.05 - 0.09 * power * more * (1. - 0.4 * thrust),
                        -0.05 * load + 0.09 * thrust,
                    ],
                    [0.; 2],
                )
                .v,
                lead,
                [vec3(0.55, -0.9, -0.7).lerp(LOW, thrust); 2],
                ease(0., 5., age + release * 2.) * (1. - ease(5., 14., release)),
            );
            stand(&mut act, lead, [0.19, -0.12], age, (release - 5.).max(0.));
            act.tip = None;
            act
        }
        Cast(spell) => Act {
            tip: None,
            ..cast(h, spell, time)
        },
        // `Chop` in stance.rs guides both hands along the handle.
        Axe | Pick => Act::default(),
        Sword if h.step == 0 => keyed(&SWORD, age, lead, swing, [14., 22.]),
        Sword => keyed(&SWORD_BACK, age, lead, swing, [14., 22.]),
        Knife if h.step == 0 => keyed(&THRUST, age, lead, short, [12., 19.]),
        Knife => keyed(&SLASH, age, lead, short, [12., 19.]),
        // A small tool moves like a knife, but lands as late as the fist it counts as.
        Punch if lead == 1 && f.gear.item(MAIN).is_some_and(|i| i.kind.small_tool()) => {
            keyed(&SLASH, (age - 1.).max(0.), lead, short, [11., 17.])
        }
        Punch if h.step == 0 => keyed(&JAB, age, lead, short, [9., 18.]),
        Punch => keyed(&HOOK, age, lead, [vec3(1., -0.35, -0.6), LOW], [9., 18.]),
        Staff => Act {
            tip: None,
            ..keyed(&STAFF, age, lead, [vec3(0.75, -0.6, -0.4), LOW], [19., 27.])
        },
        Wand => keyed(&WAND, age, lead, short, [12., 21.]),
        Bow => bow(h, time, f.gear.worn[CAPE].is_some()),
        Block => {
            let up = ease(-1., 3., age);
            let mut act = unpack(
                key(
                    0.,
                    [-0.13, 0.04 + ripple * 0.6, 0.35],
                    [0.1, -0.3, 0.05],
                    [0.; 3],
                    [0.36, 0.26],
                    [0.12, 0.],
                    [0., -0.085, 0.02],
                    [0.; 2],
                )
                .v,
                lead,
                [LOW, ELBOW],
                up * (1. - ease(0., 8., release)),
            );
            stand(&mut act, 1 - lead, [0.13, -0.09], age * 1.6, release);
            act.tip = None;
            act
        }
    }
}
/// How far empty palms bend back to face the target.
#[cfg(feature = "native")]
pub(crate) fn flat_palms(h: Hand) -> f32 {
    use Spell::*;
    let h = h.posed();
    let Some(Action::Cast(spell)) = h.action else {
        return 0.;
    };
    let most = match spell {
        Push | Gust | Burst | Nova | Flash | Shield | Wall | Dome | Mend => 1.05,
        Orb | Revive => 0.25,
        _ => 0.6,
    };
    most * ease(2., 4.5, (h.age + h.release) as f32)
}
