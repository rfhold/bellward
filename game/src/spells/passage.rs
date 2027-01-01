//! A step through the air by somebody who is no arcane caster. The body tears away in the direction it
//! goes and comes together the same way. What it is made of says who it was.
use crate::{
    draw::*,
    plume::SMOKE,
    sim::{
        Actor, Body, DT, Snapshot,
        beasts::{Animal, Beast, Clip},
        play::Cue,
    },
    spells::{balm::LIGHT, beam::smooth, blow::PALE, storm::cast_seed, weft::round},
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

const NIGHT: Vec3 = vec3(0.060, 0.044, 0.088);
const DUSK: Vec3 = vec3(0.36, 0.29, 0.50);
/// The torn rim that sets the dark mist off against dark ground.
const RIM: Vec3 = vec3(0.60, 0.59, 0.66);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stuff {
    Arcane,
    Fire,
    Pale,
    Dark,
    Light,
}

pub(crate) fn stuff(state: &Snapshot, cue: &Cue) -> Stuff {
    let fighter = (state.play.as_ref()).and_then(|p| p.fighters.get(cue.owner));
    let kind = fighter.and_then(|f| f.beast.as_ref()).map(|b| b.kind);
    match kind {
        Some(Beast::Imp) => Stuff::Fire,
        Some(Beast::Ghost) => Stuff::Pale,
        Some(Beast::Vampire | Beast::Dracula) => Stuff::Dark,
        Some(Beast::Unicorn) => Stuff::Light,
        // Only a wisp leaves and comes back in one place.
        None if cue.at.distance(cue.end) < 0.01 => Stuff::Pale,
        _ => Stuff::Arcane,
    }
}

impl Frame {
    pub(super) fn steps_through(&mut self, state: &Snapshot, cue: Cue) {
        let stuff = stuff(state, &cue);
        let t = self.ticks(cue.age) * DT;
        let seed = cast_seed(cue.at, cue.owner as u32) % 4096 * 31;
        match stuff {
            Stuff::Arcane => return self.blinked(cue),
            Stuff::Light => return self.horn_flash(cue, t, seed),
            _ => {}
        }
        let tall = state.actors.get(cue.owner).map_or(1.7, |a| {
            if a.kind == Body::Gone {
                1.7
            } else {
                (1.75 * a.bulk()).clamp(0.9, 2.3)
            }
        });
        let d = pos(cue.end - cue.at, 0.);
        let long = d.length();
        if long < 0.1 {
            // It closes to a small light, or opens from one.
            let leaves = (state.play.as_ref())
                .and_then(|p| p.fighters.get(cue.owner))
                .is_some_and(|f| f.wisp.is_some());
            for i in 0..16 {
                let k = seed + 60 + i * 67;
                let u = t / (0.30 + 0.26 * rand(k));
                let run = 1. - (1. - u.min(1.)).powi(3);
                // Off the light when it lands, and into it when it leaves.
                let out = if leaves {
                    1. - 0.8 * run
                } else {
                    0.25 + 0.9 * run
                };
                let side = pos(circle(TAU * (0.382 * i as f32 + 0.3 * rand(k + 1))), 0.);
                let y = tall * 0.84 * (rand(k + 2) + rand(k + 3) - 1.) * 0.5;
                let at = pos(cue.at, 0.56 * tall) + (side * 0.26 + UP * y) * out;
                let way = (UP + side * (1.1 * (rand(k + 5) - 0.3))).normalize();
                self.tatter(stuff, k, at, way, tall * (0.13 + 0.10 * rand(k + 4)), u);
            }
            return;
        }
        let way = d / long;
        // It goes faster than anybody sees, and is still a movement.
        for i in 0..24 {
            let k = seed + 100 + i * 59;
            // Most of it in the middle of the body, as it stands or flies.
            let y = tall * (0.47 + 0.42 * (rand(k) + rand(k + 9) - 1.));
            let wide = round(way, TAU * rand(k + 1)) * (0.14 * tall * rand(k + 2));
            let fast = 0.20 + 1.35 * rand(k + 3).powi(2);
            let size = tall * (0.17 + 0.24 * rand(k + 4).powi(2));
            let life = 0.28 + 0.30 * rand(k + 5);
            let stray = (round(way, TAU * rand(k + 6)) * (0.75 * rand(k + 7)) + way).normalize();
            // Away from here: it draws together as it goes ...
            let u = t / life;
            let run = 1. - (1. - u.clamp(0., 1.)).powi(3);
            let high = y + (0.5 * tall - y) * 0.5 * run;
            let at = pos(cue.at, high) + wide * (1. - 0.5 * run) + way * (fast * run - 0.1);
            self.tatter(stuff, k, at, stray, size, u);
            // ... and into place there, where it spreads to the size of the body.
            let u = (t - 0.045) / life;
            let run = 1. - (1. - u.clamp(0., 1.)).powi(3);
            let high = 0.5 * tall + (y - 0.5 * tall) * (0.3 + 0.9 * run);
            let at = pos(cue.end, high) + wide * (0.4 + 1.4 * run) + way * (fast * (run - 0.9));
            self.tatter(stuff, k + 7001, at, stray, size, u);
        }
        let n = (long * 3.).ceil().min(18.) as usize;
        for i in 0..n {
            let k = seed + 3000 + i * 61;
            let u = (i as f32 + rand(k)) / n as f32;
            let since = (t - 0.05 * u) / (0.18 + 0.16 * rand(k + 1));
            let off = round(way, TAU * rand(k + 2)) * (0.16 * tall * rand(k + 3));
            let at = pos(cue.at, 0.52 * tall) + d * u + off + way * (0.3 * since.clamp(0., 1.));
            let stray = (round(way, TAU * rand(k + 6)) * (0.5 * rand(k + 7)) + way).normalize();
            self.tatter(
                stuff,
                k,
                at,
                stray,
                tall * (0.14 + 0.16 * rand(k + 4)),
                since,
            );
        }
        let light = (1. - t / 0.26).max(0.).powi(2);
        match stuff {
            Stuff::Fire => {
                self.fire_glow(cue.at, cue.end, Vec3::X * (0.9 * light), 1.1);
                for i in 0..18 {
                    let k = seed + 5000 + i * 47;
                    let from = if i % 2 == 0 { cue.at } else { cue.end };
                    let v = way * (0.6 + 2.8 * rand(k))
                        + round(way, TAU * rand(k + 1)) * (1.3 * rand(k + 2))
                        + UP * (0.4 + 1.6 * rand(k + 3));
                    let p = pos(from, tall * (0.2 + 0.6 * rand(k + 4)));
                    self.spark(p, v, t, 0.25 + 0.35 * rand(k + 5), 0.014);
                }
            }
            Stuff::Pale => self.glow(cue.at, cue.end, PALE * (0.42 * light), 1.2),
            _ => {}
        }
    }

    /// One shred of somebody.
    fn tatter(&mut self, stuff: Stuff, key: usize, at: Vec3, way: Vec3, half: f32, u: f32) {
        if !(0. ..1.).contains(&u) {
            return;
        }
        let grow = half * (0.65 + 0.55 * smooth(u));
        let show = (u * 9.).min(1.);
        let (tint, cover) = match stuff {
            Stuff::Dark if key % 3 == 0 => (DUSK, 0.62),
            Stuff::Dark => (NIGHT, 0.92),
            _ => (PALE * (1.00 + 0.65 * rand(key + 8)), 0.82),
        };
        let mut p = self.rag(key, at, way, [grow, 1.15 + 0.9 * rand(key + 11)], u, tint);
        p.cover = cover * show * (1. - u * u);
        p.worn = 0.16 + 0.60 * u;
        if stuff == Stuff::Fire {
            // Two of three burn, the rest is their smoke.
            let burns = key % 3 != 0;
            (p.heat, p.lit) = (if burns { 1.65 - 0.9 * u } else { 0. }, 1.);
            (p.tint, p.cover) = (SMOKE, 0.9 * show * (1. - u.powi(3)));
        }
        if stuff == Stuff::Dark {
            // Behind all of it, so that only what sticks out is seen.
            let mut rim = p;
            (rim.at, rim.tint) = (p.at - self.cam.eye * 0.45, RIM);
            (rim.x, rim.y) = (p.x * 1.20, p.y * 1.42);
            (rim.cover, rim.worn) = (0.52 * show * (1. - u * u), 0.24 + 0.50 * u);
            self.gas(rim);
        }
        self.gas(p);
    }

    /// The horn of a unicorn blazes with the light of life, and its mist is thrown off all round.
    fn horn_flash(&mut self, cue: Cue, t: f32, seed: usize) {
        let tip = pos(cue.end, 0.85);
        let light = (1. - t / 0.30).max(0.).powi(2);
        self.glow(cue.end, cue.end, LIGHT * (0.55 * light), 1.6);
        self.blush(
            tip,
            0.12,
            vec3(1.2, 1.25, 0.8),
            4. * (1. - t / 0.08).max(0.),
        );
        self.blush(tip, 1.1, vec3(0.8, 1.0, 0.42), 0.13 * light);
        for i in 0..13 {
            let k = seed + 200 + i * 83;
            let u = t / (0.38 + 0.42 * rand(k));
            if u >= 1. {
                continue;
            }
            let run = 1. - (1. - u).powi(6);
            let out = round(UP, TAU * rand(k + 1)) + UP * (1.3 * rand(k + 2) - 0.5);
            let at = tip + out * ((0.12 + 0.62 * rand(k + 3).powi(2)) * run) - UP * (0.22 * u * u);
            let half = (0.15 + 0.28 * rand(k + 4).powi(2)) * (0.5 + 0.9 * run);
            let mut p = self.balm(k, at, half, 1.45 - 0.8 * u, 0.30 + 0.45 * rand(k + 6));
            (p.cover, p.worn) = (0.8 * (1. - u * u), 0.12 + 0.6 * u);
            self.gas(p);
        }
        for i in 0..5 {
            let k = seed + 2200 + i * 37;
            let u = t / (0.5 + 0.35 * rand(k));
            if u < 1. {
                let way = round(self.cam.eye, TAU * rand(k + 1)) * (0.4 + 1.1 * rand(k + 2));
                let at = tip + way * (1. - (1. - u).powi(3)) + UP * (0.3 * u - 0.5 * u * u);
                self.grain(at, 0.014 + 0.016 * rand(k + 3), 0.5, 1. - u);
            }
        }
    }

    /// Before a ghost leaps at somebody, its own mist runs ahead toward them.
    pub(crate) fn haunts(&mut self, a: &Actor, b: &Animal, seed: usize) {
        let Some(act) = b.act.filter(|act| act.clip == Clip::Dash) else {
            return;
        };
        let Some(&hit) = b.model().hits(act.clip).first() else {
            return;
        };
        let on = smooth(act.time / (0.5 * hit)) * smooth((hit + 0.12 - act.time) / 0.12);
        if on <= 0.02 {
            return;
        }
        let way = pos(a.dir, 0.);
        for i in 0..20 {
            let k = seed * 733 + 90 + i * 67;
            let beat = act.time / (0.34 + 0.16 * rand(k)) + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 1871, beat.fract());
            // It leaves the body wide and draws together far ahead.
            let wide = round(way, TAU * rand(k + 2)) * (0.34 * rand(k + 3) * (1. - 0.7 * u));
            let far = 0.1 + (0.9 + 1.3 * rand(k + 4)) * u * (0.4 + 0.6 * act.time / hit);
            let at = pos(a.at, 0.95) + wide + way * far + UP * (0.25 * (rand(k + 5) - 0.5));
            let stray = (way + wide * 0.6).normalize();
            let size = (0.28 + 0.20 * rand(k + 6)) * on * (1. - 0.45 * u);
            self.tatter(Stuff::Pale, k, at, stray, size, u);
        }
    }
}
