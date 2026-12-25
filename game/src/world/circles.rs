//! The circles on the ground around the friends and the party of the player.
use crate::{
    draw::*,
    sim::{Body, Snapshot, land::depth, play::Play},
};
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::TAU;

/// Middle of the stroke, and half of its width.
const REACH: f32 = 0.47;
const HALF: f32 = 0.026;
/// Around somebody who lies there it is wider, or the body would cover it.
const WIDER: f32 = 1.4;
/// Above the painted ground and its shadows, below everything that stands on it.
const LIFT: f32 = 0.011;
const PARTS: usize = 40;
/// Ochre for friends, pale blue for the party.
const TONES: [u32; 2] = [0xf2b63c, 0xb9dfe0];

impl Frame {
    pub(crate) fn circles(&mut self, state: &Snapshot, play: &Play) {
        for (id, party) in std::mem::take(&mut self.company) {
            let (Some(a), Some(f)) = (state.actors.get(id), play.fighters.get(id)) else {
                continue;
            };
            // The body of a free ghost lies in its grave.
            if a.kind == Body::Gone || !self.shows(a.at, 1., 0.2) {
                continue;
            }
            let (at, wide) = match f.doll {
                Some(_) => (flat(f.joints(a, state.tick)[0]), WIDER),
                None => (a.at, 1.),
            };
            self.circle(at, REACH * wide, id, rgb(TONES[usize::from(party)]));
        }
    }
    fn circle(&mut self, at: Vec2, reach: f32, id: usize, tone: Vec3) {
        // One stroke of a brush: a little uneven, and closed.
        let edge = |i: usize, side: f32| {
            let turn = i as f32 / PARTS as f32 * TAU;
            let waver = |n: f32| (turn * n + id as f32 * 1.9).sin();
            let reach = reach + 0.008 * waver(2.) + side * HALF * (1. + 0.22 * waver(5.));
            let p = at + vec2(turn.cos(), turn.sin()) * reach;
            // On the bed of the pond like the shadows.
            pos(p, LIFT - depth(p).max(0.))
        };
        for i in 0..PARTS {
            let [a, b, c, d] = [(i, -1.), (i, 1.), (i + 1, 1.), (i + 1, -1.)]
                .map(|(i, side)| edge(i % PARTS, side));
            self.face([a, c, b], tone, 1.);
            self.face([a, d, c], tone, 1.);
        }
    }
}
