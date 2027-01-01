use crate::{
    draw::*,
    sim::{
        DT, Effect,
        Kind::{Hit, Ray, Tail},
        Snapshot,
        Spell::*,
    },
    spells::beam::{PINK, smooth},
    spells::magic::{FROST, MINT},
};
use glam::Vec3;

pub(crate) fn entry(ray: Effect) -> Vec3 {
    let depth = if matches!(ray.kind, Ray(Beam) | Tail(Beam)) {
        0.18
    } else {
        0.
    };
    pos(ray.b + ray.heading() * depth, ray.height.max(0.12))
}

impl Frame {
    pub(crate) fn character_impact(&mut self, state: &Snapshot, id: usize) {
        let burst = |e: &&Effect| matches!(e.kind, Hit(Lance)) && e.direct == Some(id);
        if let Some(e) = state.effects.iter().find(burst) {
            let left = (1. - (e.age + DT) / 0.14).max(0.);
            if left > 0. {
                self.character_light[id] = FROST.extend(0.70 * left).to_array();
                return;
            }
        }
        let contact = |e: &&Effect| {
            matches!(e.kind, Ray(Beam | Link | Ice) | Tail(Beam | Ice))
                && e.direct == Some(id)
                && e.arrived()
                && !e.quenched
        };
        let Some(&ray) = state.effects.iter().find(contact).or_else(|| {
            state
                .beam_history
                .iter()
                .map(|(_, e)| e)
                .chain(&state.stream_history)
                .filter(contact)
                .max_by_key(|e| e.born)
        }) else {
            return;
        };
        let fade = smooth(1. - self.ticks(state.tick.saturating_sub(ray.born)) / 12.);
        if fade <= 0. || ray.b.distance_squared(state.actors[id].closest(ray.b)) > 1. {
            return;
        }
        let (tint, intensity) = match ray.kind {
            Ray(Beam) | Tail(Beam) => (PINK, 0.52),
            Ray(Link) => (MINT, 0.87),
            // Ice lies on the body and hardly lights it, so its color is dark.
            _ => (FROST * 0.58, 0.52),
        };
        if matches!(ray.kind, Ray(Link)) {
            self.heal_touch(id, state, intensity * fade);
            return;
        }
        self.character_light[id] = tint.extend(intensity * fade).to_array();
    }
}
