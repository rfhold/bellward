//! Moves whose own clip is not in the file yet, put together from poses of clips that are. Once a
//! file brings the clip, its row here is not looked at any more.
use super::{
    Beast,
    model::{Clip, Model, Pose, RATE, Track},
};
use Clip::*;

struct StandIn {
    kind: Beast,
    clip: Clip,
    /// Second of the new clip, and the clip and the second in it that it shows then. One that goes
    /// round goes on over its end.
    keys: &'static [(f32, Clip, f32)],
    /// The clip whose striking part it takes over.
    by: Clip,
    hits: &'static [f32],
    air: [f32; 2],
}
const ALL: &[StandIn] = &[
    StandIn {
        kind: Beast::Goblin,
        clip: Pounce,
        keys: &[
            (0., Leaping, 0.),
            (0.42, Leaping, 0.28),
            (0.5, Leaping, 0.34),
            (0.74, Striking, 0.4333),
            (1.1, Striking, 0.7),
            (1.45, Striking, 1.07),
        ],
        by: Striking,
        hits: &[0.74],
        air: [0.5, 0.74],
    },
    StandIn {
        kind: Beast::Goblin,
        clip: Hop,
        keys: &[
            (0., Leaping, 0.2),
            (0.1, Leaping, 0.333),
            (0.36, Leaping, 0.567),
            (0.6, Leaping, 1.1),
        ],
        by: Leaping,
        hits: &[],
        air: [0.1, 0.36],
    },
    StandIn {
        kind: Beast::Spider,
        clip: Pounce,
        keys: &[
            (0., Leaping, 0.),
            (0.2, Leaping, 0.22),
            (0.5, Leaping, 0.27),
            (0.6, Leaping, 0.32),
            (0.86, Striking, 0.5),
            (1.1, Striking, 0.7),
            (1.5, Striking, 1.13),
        ],
        by: Striking,
        hits: &[0.86],
        air: [0.6, 0.86],
    },
    // Up on its hind legs, and then at whoever it sees.
    StandIn {
        kind: Beast::Bear,
        clip: Dash,
        keys: &[
            (0., Roar, 0.),
            (0.6, Roar, 0.95),
            (0.8, Roar, 1.05),
            (0.95, Running, 0.),
            (1.95, Running, 1.),
            (2., Striking, 0.8),
            (2.3, Striking, 0.95),
            (2.9, Striking, 1.5),
        ],
        by: Striking,
        hits: &[2.],
        air: [0.95, 2.],
    },
    StandIn {
        kind: Beast::Crocodile,
        clip: Pounce,
        keys: &[
            (0., Lunge, 0.),
            (0.7, Lunge, 0.5),
            (0.85, Lunge, 0.6),
            (1.5, Lunge, 0.74),
            (1.8, Lunge, 0.95),
            (2.3, Lunge, 1.4),
        ],
        by: Lunge,
        hits: &[1.5],
        air: [0.85, 1.5],
    },
    // It lets itself fall at the legs of somebody.
    StandIn {
        kind: Beast::Zombie,
        clip: Lunge,
        keys: &[
            (0., Striking, 0.),
            (0.65, Striking, 0.5),
            (0.95, Falling, 1.),
            (1.4, Falling, 1.35),
            (1.7, Rising, 0.2),
            (2.9, Rising, 2.13),
        ],
        by: Grab,
        hits: &[0.95],
        air: [0.65, 0.95],
    },
    // Into the ground up to its chest, or nobody would see it come, and up again before somebody.
    StandIn {
        kind: Beast::Zombie,
        clip: Dash,
        keys: &[
            (0., Unearth, 4.9),
            (0.9, Unearth, 2.4),
            (1.3, Unearth, 2.1),
            (1.6, Unearth, 2.4),
            (2.2, Unearth, 3.),
            (2.6, Unearth, 3.5),
            (3.3, Unearth, 5.),
        ],
        by: Grab,
        hits: &[2.2],
        air: [0.9, 2.2],
    },
    // Into the sand as far as the root of its tail, and out of it with open pincers.
    StandIn {
        kind: Beast::Scorpion,
        clip: Dash,
        keys: &[
            (0., Dig, 0.),
            (0.6, Dig, 1.),
            (1.1, Dig, 1.15),
            (1.4, Emerge, 0.35),
            (1.65, Striking, 0.4),
            (1.75, Striking, 0.4667),
            (2.2, Striking, 1.),
            (2.6, Striking, 1.6),
            (3., Striking, 2.),
        ],
        by: Striking,
        hits: &[1.75],
        air: [0.6, 1.75],
    },
    // It melts away, is behind them, and glides on with its hand out.
    StandIn {
        kind: Beast::Ghost,
        clip: Dash,
        keys: &[
            (0., Pass, 0.),
            (0.5, Pass, 0.5),
            (0.75, Striking, 0.3),
            (1.1, Striking, 0.45),
            (1.2, Striking, 0.5667),
            (2.05, Striking, 1.43),
        ],
        by: Striking,
        hits: &[1.2],
        air: [0., 0.],
    },
    // It springs up into a bat, flits over the ground, and drops out of it with its claw drawn.
    StandIn {
        kind: Beast::Vampire,
        clip: Dash,
        keys: &[
            (0., ToBat, 0.),
            (0.6, ToBat, 0.9),
            (1.5, ToBat, 0.9),
            (1.75, Striking, 0.35),
            (1.9, Striking, 0.5),
            (2.65, Striking, 1.23),
        ],
        by: Striking,
        hits: &[1.9],
        air: [0.6, 1.9],
    },
    // It lowers its horn, and that stays down for the whole run.
    StandIn {
        kind: Beast::Unicorn,
        clip: Dash,
        keys: &[
            (0., Striking, 0.),
            (0.5, Striking, 0.3),
            (0.7, Running, 0.),
            (1.55, Running, 0.85),
            (1.75, Striking, 0.52),
            (2.1, Striking, 0.85),
            (2.45, Striking, 1.2),
        ],
        by: Striking,
        hits: &[1.75],
        air: [0.7, 1.75],
    },
    StandIn {
        kind: Beast::Crab,
        clip: Pounce,
        keys: &[
            (0., Striking, 0.),
            (0.4, Striking, 0.25),
            (0.5, Dash, 0.),
            (1., Dash, 0.6),
            (1.15, Striking, 0.467),
            (1.4, Striking, 0.7),
            (1.75, Striking, 1.2),
        ],
        by: Striking,
        hits: &[1.15],
        air: [0.5, 1.15],
    },
];

/// Gives a body the clips that its file lacks.
pub(super) fn fill(model: &mut Model, kind: Beast) {
    for row in ALL.iter().filter(|r| r.kind == kind) {
        if model.has(row.clip) {
            continue;
        }
        let last = row.keys[row.keys.len() - 1].0;
        let frames =
            (0..=(last * RATE).round() as usize).map(|i| pose(model, row.keys, i as f32 / RATE));
        let track = Track {
            frames: frames.collect(),
            hits: row.hits.to_vec(),
            by: model.by(row.by),
            hold: None,
            air: row.air,
            rise: 0.,
            ground: 0.,
            stride: 0.,
            tip: (!row.hits.is_empty()).then_some(0.),
        };
        model.put(row.clip, track);
    }
}
fn pose(model: &Model, keys: &[(f32, Clip, f32)], time: f32) -> Pose {
    let i = keys
        .partition_point(|k| k.0 <= time)
        .clamp(1, keys.len() - 1)
        - 1;
    let ((from, a, old), (to, b, new)) = (keys[i], keys[i + 1]);
    let t = ((time - from) / (to - from)).clamp(0., 1.);
    let show = |clip, at| match clip {
        Running | Walking | Swimming => model.round(clip, at),
        _ => model.sample(clip, at),
    };
    if a == b {
        return show(a, old + (new - old) * t);
    }
    show(a, old).mix(&show(b, new), t * t * (3. - 2. * t))
}
