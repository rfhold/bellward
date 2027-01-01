//! How a fallen animal hangs together: a table of parts for each build.
use super::{
    Beast,
    model::{Build, Limb},
};
use crate::sim::doll::{Bond, Piece};
use glam::Vec3;

/// A stiff part of the body. It takes along every joint from its first one on that has no part of
/// its own.
#[derive(Clone, Copy)]
struct Part {
    /// Its first joint, where it hangs on the part `onto`.
    from: &'static str,
    to: &'static str,
    onto: usize,
    /// Share of the weight.
    share: f32,
    /// Thickness against the skin around the first joint.
    thick: f32,
    twist: f32,
    /// How far it swings to all sides. 0 for a hinge that bends by `twist`.
    cone: f32,
}
const fn part(from: &'static str, to: &'static str, onto: usize, rest: [f32; 4]) -> Part {
    let [share, thick, twist, cone] = rest;
    Part {
        from,
        to,
        onto,
        share,
        thick,
        twist,
        cone,
    }
}
/// The first part hangs on nothing.
const FOUR_LEGS: &[Part] = &[
    part("Hips", "Spine", 0, [0.24, 0.95, 0., 0.]),
    part("Chest", "Neck", 0, [0.34, 0.95, 0.25, 0.3]),
    part("Neck", "Head", 1, [0.07, 0.8, 0.5, 0.75]),
    part("Head", "Mouth", 2, [0.05, 0.8, 0.45, 0.6]),
    part("Upper.L", "Fore.L", 1, [0.035, 0.8, 0.3, 0.7]),
    part("Fore.L", "ForeFoot.L", 4, [0.02, 0.8, 0.7, 0.]),
    part("Thigh.L", "Shin.L", 0, [0.055, 0.7, 0.3, 0.7]),
    part("Shin.L", "Foot.L", 6, [0.04, 0.7, 0.7, 0.]),
    part("Upper.R", "Fore.R", 1, [0.035, 0.8, 0.3, 0.7]),
    part("Fore.R", "ForeFoot.R", 8, [0.02, 0.8, 0.7, 0.]),
    part("Thigh.R", "Shin.R", 0, [0.055, 0.7, 0.3, 0.7]),
    part("Shin.R", "Foot.R", 10, [0.04, 0.7, 0.7, 0.]),
];
/// Few parts, for the smaller they are the less still they lie.
const BIRD: &[Part] = &[
    part("Hips", "Chest", 0, [0.72, 0.95, 0., 0.]),
    part("Neck", "Head", 0, [0.12, 0.8, 0.4, 0.9]),
    part("Thigh.L", "Foot.L", 0, [0.08, 0.6, 0.3, 0.9]),
    part("Thigh.R", "Foot.R", 0, [0.08, 0.6, 0.3, 0.9]),
];
/// The legs keep the bend that they had, so it lies there with some of them in the air.
const MANY_LEGS: &[Part] = &[
    part("Hips", "Head", 0, [0.42, 0.95, 0., 0.]),
    part("Abdomen", "TailEnd", 0, [0.34, 0.95, 0.3, 0.5]),
    part("Coxa1.L", "Foot1.L", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa2.L", "Foot2.L", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa3.L", "Foot3.L", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa4.L", "Foot4.L", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa1.R", "Foot1.R", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa2.R", "Foot2.R", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa3.R", "Foot3.R", 0, [0.03, 0.8, 0.3, 0.8]),
    part("Coxa4.R", "Foot4.R", 0, [0.03, 0.8, 0.3, 0.8]),
];
const UPRIGHT: &[Part] = &[
    part("Hips", "Spine", 0, [0.18, 0.95, 0., 0.]),
    part("Chest", "Neck", 0, [0.28, 0.95, 0.3, 0.5]),
    part("Head", "Mouth", 1, [0.1, 0.9, 0.4, 0.6]),
    part("UpperArm.L", "Forearm.L", 1, [0.035, 0.8, 0.5, 1.]),
    part("Forearm.L", "Hand.L", 3, [0.025, 0.8, 0.9, 0.]),
    part("Thigh.L", "Shin.L", 0, [0.1, 0.8, 0.4, 0.9]),
    part("Shin.L", "Foot.L", 5, [0.06, 0.8, 0.9, 0.]),
    part("UpperArm.R", "Forearm.R", 1, [0.035, 0.8, 0.5, 1.]),
    part("Forearm.R", "Hand.R", 7, [0.025, 0.8, 0.9, 0.]),
    part("Thigh.R", "Shin.R", 0, [0.1, 0.8, 0.4, 0.9]),
    part("Shin.R", "Foot.R", 9, [0.06, 0.8, 0.9, 0.]),
];
const CRAB: &[Part] = &[
    part("Hips", "Head", 0, [0.6, 0.95, 0., 0.]),
    part("Arm.L", "Hand.L", 0, [0.08, 0.8, 0.4, 0.9]),
    part("Arm.R", "Hand.R", 0, [0.08, 0.8, 0.4, 0.9]),
    MANY_LEGS[2],
    MANY_LEGS[3],
    MANY_LEGS[4],
    MANY_LEGS[5],
    MANY_LEGS[6],
    MANY_LEGS[7],
    MANY_LEGS[8],
    MANY_LEGS[9],
];
const LONG: &[Part] = &[
    part("Hips", "Spine", 0, [0.26, 0.95, 0., 0.]),
    part("Chest", "Neck2", 0, [0.3, 0.95, 0.25, 0.3]),
    part("Head", "Mouth", 1, [0.12, 0.8, 0.3, 0.4]),
    part("Tail", "Tail3", 0, [0.13, 0.9, 0.2, 0.5]),
    part("Tail3", "Tail5", 3, [0.06, 0.9, 0.2, 0.5]),
    part("Tail5", "TailEnd", 4, [0.03, 0.9, 0.2, 0.5]),
    part("Upper.L", "ForeFoot.L", 1, [0.025, 0.8, 0.3, 0.6]),
    part("Thigh.L", "Foot.L", 0, [0.025, 0.8, 0.3, 0.6]),
    part("Upper.R", "ForeFoot.R", 1, [0.025, 0.8, 0.3, 0.6]),
    part("Thigh.R", "Foot.R", 0, [0.025, 0.8, 0.3, 0.6]),
];
const DRAGON: &[Part] = &[
    part("Hips", "Chest", 0, [0.28, 0.95, 0., 0.]),
    part("Chest", "Neck", 0, [0.24, 0.95, 0.2, 0.25]),
    part("Neck", "Neck3", 1, [0.06, 0.85, 0.3, 0.5]),
    part("Neck3", "Head", 2, [0.04, 0.85, 0.3, 0.5]),
    part("Head", "Mouth", 3, [0.04, 0.8, 0.3, 0.5]),
    part("Tail", "Tail3", 0, [0.06, 0.9, 0.2, 0.5]),
    part("Tail3", "TailEnd", 5, [0.03, 0.9, 0.2, 0.5]),
    part("Upper.L", "Fore.L", 1, [0.03, 0.8, 0.3, 0.6]),
    part("Fore.L", "ForeFoot.L", 7, [0.015, 0.8, 0.7, 0.]),
    part("Thigh.L", "Shin.L", 0, [0.04, 0.8, 0.3, 0.6]),
    part("Shin.L", "Foot.L", 9, [0.02, 0.8, 0.7, 0.]),
    part("Wing.L", "Wing2.L", 1, [0.012, 0.8, 0.4, 0.9]),
    part("Wing2.L", "Wing3.L", 11, [0.008, 0.8, 0.4, 0.9]),
    part("Upper.R", "Fore.R", 1, [0.03, 0.8, 0.3, 0.6]),
    part("Fore.R", "ForeFoot.R", 13, [0.015, 0.8, 0.7, 0.]),
    part("Thigh.R", "Shin.R", 0, [0.04, 0.8, 0.3, 0.6]),
    part("Shin.R", "Foot.R", 15, [0.02, 0.8, 0.7, 0.]),
    part("Wing.R", "Wing2.R", 1, [0.012, 0.8, 0.4, 0.9]),
    part("Wing2.R", "Wing3.R", 17, [0.008, 0.8, 0.4, 0.9]),
];
/// A person's weight, for which the push of spells is meant.
const PERSON: f32 = 75.;

pub(crate) struct Rigged {
    pub pieces: Vec<Piece>,
    pub bonds: Vec<Bond>,
    /// The part that each joint goes with.
    pub part: Vec<usize>,
    /// Limit the impulse on light bodies. The bones already account for mass.
    pub force: f32,
    /// Heights of hips and chest below which it lies.
    pub flat: [f32; 2],
}
/// `limbs` with heights in the world. `way` is how the body moves.
pub(crate) fn rigged(kind: Beast, limbs: &[Limb], way: Vec3) -> Rigged {
    let m = kind.model();
    let plan = match m.build {
        Build::FourLegs => FOUR_LEGS,
        Build::Bird => BIRD,
        Build::ManyLegs if kind == Beast::Crab => CRAB,
        Build::ManyLegs => MANY_LEGS,
        Build::Long => LONG,
        Build::Dragon => DRAGON,
        Build::Upright => UPRIGHT,
    };
    let at = |name: &str| match name {
        "Head" if kind == Beast::Scorpion => limbs[m.mouth.0].point(m.mouth.1),
        "Mouth" => limbs[m.mouth.0].point(m.mouth.1),
        "TailEnd" => (m.tail).map_or(limbs[0].at, |(i, end)| limbs[i].point(end)),
        _ => limbs[m.joint(name)].at,
    };
    let side = limbs[0].turn * Vec3::X;
    // It tips over to the side it is pushed to: the back goes there and the feet slip away.
    // The ogre falls on its face, as in its clip.
    let over = if kind == Beast::Ogre {
        limbs[0].turn * Vec3::Z
    } else if way.dot(side) < 0. {
        -side
    } else {
        side
    } * (m.shoulder / 1.25).sqrt();
    let pieces: Vec<_> = (plan.iter())
        .map(|p| {
            let (a, b) = (at(p.from), at(p.to));
            // Its barrel of a chest would rest on its thighs and keep it on its knees.
            let slim = if (kind, p.from) == (Beast::Ogre, "Chest") {
                0.65
            } else {
                1.
            };
            let r = (m.girth[m.joint(p.from)] * p.thick * slim).max(0.008);
            let deep = (a.lerp(b, 0.5).y - limbs[0].at.y) / m.shoulder;
            let mut segments = vec![(a, b, r)];
            if p.from.starts_with("Coxa") && !matches!(kind, Beast::Scorpion | Beast::Crab) {
                let knee = at(&p.from.replace("Coxa", "Knee"));
                segments = vec![(a, knee, r), (knee, b, r * 0.6)];
            }
            if p.from == "Head" {
                // Horns and antlers keep a head off the ground.
                let head = limbs[m.joint("Head")];
                let tips = m.horns.map(|tip| head.point(tip));
                segments.extend(tips.map(|tip| (a, tip, r * 0.4)));
            }
            Piece {
                segments,
                mass: m.mass * p.share,
                speed: way + over * (1.1 + 4. * deep),
            }
        })
        .collect();
    let bonds = (plan.iter().enumerate().skip(1))
        .map(|(i, p)| {
            let bends = [-p.twist, p.twist];
            Bond {
                parts: [p.onto, i],
                at: at(p.from),
                axis: if p.cone > 0. {
                    (at(p.to) - at(p.from)).normalize_or(side)
                } else {
                    side
                },
                limits: bends,
                cone: p.cone,
            }
        })
        .collect();
    let mut part = vec![0; m.joints.len()];
    for (i, joint) in m.joints.iter().enumerate() {
        let own = plan.iter().position(|p| p.from == joint.name);
        part[i] = own.unwrap_or_else(|| joint.parent.map_or(0, |up| part[up]));
    }
    let weight = m.mass / PERSON;
    Rigged {
        pieces,
        bonds,
        part,
        force: weight.powf(0.75).min(weight * 1.7).min(1.),
        flat: [m.shoulder
            * match m.build {
                Build::ManyLegs | Build::Long => 0.7,
                _ => 0.36,
            }; 2],
    }
}
