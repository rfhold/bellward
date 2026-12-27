//! The circles on the ground around the friends and the party of the player, and the marks of a
//! walk to the cursor.
use crate::{
    build::STOREY,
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
/// The ring at the goal of a walk: its size and width, and a warm apricot.
const GOAL: (f32, f32, u32) = (0.24, 0.024, 0xffc47a);
/// So much closer to the viewer it lies over cobbles, and over the treads that stand out of the
/// slope of a stair.
const OVER: [f32; 2] = [0.07, 0.14];
/// Half the length and width of the strokes of the sign for no way, and its red.
const SIGN: (f32, f32, u32) = (0.21, 0.032, 0xd8452f);
/// It is brighter than the dusk around it, so that one sees it at once.
const BRIGHT: f32 = 2.4;
/// So far toward the viewer nothing hides it.
const FRONT: f32 = 8.;

impl Frame {
    pub(crate) fn circles(&mut self, state: &Snapshot, play: &Play) {
        for (id, party) in std::mem::take(&mut self.company) {
            let (Some(a), Some(f)) = (state.actors.get(id), play.fighters.get(id)) else {
                continue;
            };
            // The body of a free ghost lies in its grave.
            if a.kind == Body::Gone || self.covered(a.at, a.lift) || !self.shows(a.at, 1., 0.2) {
                continue;
            }
            let (at, wide) = match f.doll {
                Some(_) => (flat(f.joints(a, state.tick)[0]), WIDER),
                None => (a.at, 1.),
            };
            // On the bed of the pond like the shadows.
            let ground = |p: Vec2| pos(p, LIFT - depth(p).max(0.));
            let tone = rgb(TONES[usize::from(party)]);
            self.circle(at, (REACH * wide, HALF), id, tone, ground);
        }
        self.goal(state);
        self.sign();
    }
    /// A small ring where the player walks to. It follows stairs and bridges, and lies on water.
    fn goal(&mut self, state: &Snapshot) {
        let Some((at, height)) = self.goal.take().filter(|g| self.shows(g.0, 1., 4.)) else {
            return;
        };
        let (reach, half, tone) = GOAL;
        let solid = state.solid();
        let eye = self.cam.eye;
        // The upper steps of a stair show with the storey below them.
        let stair = solid.is_some_and(|s| s.on_stair(at, height));
        let base = if stair {
            (height / STOREY).floor() * STOREY
        } else {
            height
        };
        self.level(base);
        self.circle(at, (reach, half), 0, rgb(tone), |p| {
            let ground = solid.map_or(0., |s| s.stand(p, height));
            let stair = solid.is_some_and(|s| s.on_stair(p, ground));
            // Over the edge of a floor it goes on as if the floor did.
            let ground = if (ground - height).abs() < 0.6 {
                ground
            } else {
                height
            };
            pos(p, LIFT + ground - base) + eye * OVER[usize::from(stair)]
        });
        self.level(0.);
    }
    /// A small red cross where nobody gets to. It shrinks away.
    fn sign(&mut self) {
        let Some((at, height, age)) = self.sign.take() else {
            return;
        };
        let (long, half, tone) = SIGN;
        let size = (age * 12.).min(1.) * ((1. - age) * 4.).min(1.);
        let middle = pos(at, height) + self.cam.eye * FRONT;
        let (right, up) = (self.cam.right, self.cam.up);
        for side in [-1., 1.] {
            let along = (right * side + up) * std::f32::consts::FRAC_1_SQRT_2;
            let across = (up * side - right) * std::f32::consts::FRAC_1_SQRT_2;
            // A stroke of a brush, thick at first and thin at its end.
            let point = |end: f32, wide: f32| {
                middle + (along * end * long + across * wide * half * (1. - 0.35 * end)) * size
            };
            let [a, b, c, d] =
                [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)].map(|(e, w)| point(e, w));
            self.face([a, b, c], rgb(tone) * BRIGHT, 1.);
            self.face([a, c, d], rgb(tone) * BRIGHT, 1.);
        }
    }
    /// `place` puts a point on the ground.
    fn circle(
        &mut self,
        at: Vec2,
        (reach, half): (f32, f32),
        id: usize,
        tone: Vec3,
        place: impl Fn(Vec2) -> Vec3,
    ) {
        // One stroke of a brush: a little uneven, and closed.
        let edge = |i: usize, side: f32| {
            let turn = i as f32 / PARTS as f32 * TAU;
            let waver = |n: f32| (turn * n + id as f32 * 1.9).sin();
            let reach = reach + 0.008 * waver(2.) + side * half * (1. + 0.22 * waver(5.));
            place(at + vec2(turn.cos(), turn.sin()) * reach)
        };
        for i in 0..PARTS {
            let [a, b, c, d] = [(i, -1.), (i, 1.), (i + 1, 1.), (i + 1, -1.)]
                .map(|(i, side)| edge(i % PARTS, side));
            self.face([a, c, b], tone, 1.);
            self.face([a, d, c], tone, 1.);
        }
    }
}
