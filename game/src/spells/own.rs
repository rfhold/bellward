//! An element cast on oneself, for 0.75 seconds. Fire starts in the hands and runs over hem and shoulders,
//! life rises as clear mist, and wind shows only by cloth, hair, grass and the water it takes along.
use crate::{
    draw::*,
    plume::Show,
    sim::{DT, Snapshot, play::Cue},
    spells::{
        beam::smooth,
        healing::{Body, LIGHT, hump},
    },
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

const LASTS: f32 = 45.;
const STEAM: Vec3 = vec3(0.74, 0.70, 0.66);
const WATER: Vec3 = vec3(0.42, 0.66, 0.80);

fn flat3(v: Vec3) -> Vec3 {
    v.with_y(0.).normalize_or(Vec3::Z)
}

impl Frame {
    pub(crate) fn own(&mut self, cue: Cue, state: &Snapshot, element: usize, level: u8) {
        let t = self.ticks(cue.age) / LASTS;
        if t >= 1. {
            return;
        }
        let level = level.clamp(1, 3);
        match element {
            1 => self.own_fire(&cue, state, t, level),
            4 => self.own_life(&cue, state, t, level),
            5 => self.own_wind(&cue, state, t, level),
            _ => {}
        }
    }

    /// Fire bursts out of both hands, runs down over the clothes, round the hem and up behind the shoulders.
    fn own_fire(&mut self, cue: &Cue, state: &Snapshot, t: f32, level: u8) {
        let Some(play) = &state.play else { return };
        let actor = &state.actors[cue.owner];
        let j = play.fighters[cue.owner].joints(actor, state.tick);
        let (bulk, at) = (actor.bulk(), flat(j[0]));
        let seed = cue.owner * 107 + 5000 + state.tick.saturating_sub(cue.age) as usize % 977 * 13;
        let rank = usize::from(level - 1);
        let now = t * LASTS * DT;
        let (right, eye) = (self.cam.right, self.cam.eye);
        let side = right;
        let face = j[3] + UP * (0.10 * bulk);
        let chest = j[0].lerp(j[2], 0.6);
        let peak = (1. - now / 0.11).max(0.);
        let on = smooth(now / 0.03) * smooth((1. - t) * 2.2) * (0.62 + 0.6 * peak);
        self.fire_glow(
            at,
            at,
            Vec3::X * ([0.70, 0.95, 1.75][rank] * on),
            [1.1, 1.45, 2.3][rank] * bulk,
        );
        // A flame ends below the chin, and a little higher out beside the shoulders.
        let above = self.cam.up;
        let under = |root: Vec3, half: f32| {
            let to = face - root;
            let free = smooth((to.dot(right).abs() / bulk - 0.16) / 0.14);
            let room = (to.dot(above) + 0.02 * bulk).max(0.08 * bulk) / 1.66;
            half.min(room * (1. + 0.35 * free))
        };
        let hands = [j[10], j[16]];
        for (h, hand) in hands.into_iter().enumerate() {
            let p = hand + eye * 0.12;
            // It breaks out of the palm as small torn flames, each its own way.
            for i in 0..5 + 2 * rank {
                let k = seed + 300 + h * 97 + i * 41;
                let u = (now - 0.07 * rand(k)) / (0.15 + 0.12 * rand(k + 1));
                if !(0. ..1.).contains(&u) {
                    continue;
                }
                let way = side * (1.8 * (rand(k + 2) - 0.5)) + UP * (0.5 + 0.7 * rand(k + 3));
                let half = (0.055 + 0.05 * rand(k + 4)) * (0.6 + 0.6 * smooth(u * 3.)) * bulk;
                let from = hand + eye * 0.05 + way * (0.5 * half + 0.20 * u);
                let mut f = self.jet(k, from, way, half, 1.6, 0.12 + 0.6 * u);
                (f.heat, f.cover) = (1.35 - 0.5 * u, smooth(u * 8. + 0.4) * (1. - u * u));
                (f.worn, f.deep) = (0.25 + 0.6 * u, 0.10);
                (f.hollow, f.open) = (face, 0.30 * bulk);
                self.gas(f);
            }
            for i in 0..2 + 2 * rank {
                let k = seed + 400 + h * 211 + i * 37;
                let v = side * (4. * (rand(k) - 0.5)) + UP * (0.5 + 2.6 * rand(k + 1));
                self.spark(
                    p,
                    v,
                    now - 0.05 * rand(k + 2),
                    0.5,
                    0.012 + 0.012 * rand(k + 3),
                );
            }
        }
        // Tongues that sit on the cloth: broad where they join at the hem, then up along the dress, each as
        // high as it likes. Here and there none starts, so they never close to a wreath.
        let body = Body::of(state, cue.owner);
        let tongues = [11, 14, 19][rank];
        let (low, high) = (0.255, [0.20, 0.31, 0.62][rank]);
        for i in 0..tongues {
            let Some(body) = body else { break };
            let c = seed + 1200 + i * 131;
            if rand(c) < 0.16 {
                continue;
            }
            let angle = TAU * (0.382 * i as f32 + 0.25 * rand(c + 1));
            let late = 0.03 + 0.15 * rand(c + 2);
            let u = (now - late) / (0.40 + 0.14 * rand(c + 3));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let out =
                (body.wrap(0, 0.3, angle, 1.) - body.wrap(0, 0.3, angle, 0.)).normalize_or(side);
            let front = smooth(out.dot(flat3(eye)) * 1.6);
            // What burns before the body stays lower, so that one still sees who it is.
            let tall = high
                * (0.45 + 0.75 * rand(c + 4))
                * (1. - [0.45, 0.45, 0.22][rank] * front)
                * smooth(u * 3.2);
            let steps = 3 + rank + usize::from(rank == 2);
            for n in 0..steps {
                let k = c + 7 + n * 17;
                let up = (n as f32 + 0.5 * rand(k)) / steps as f32;
                let s = low + 0.07 * rand(c + 5) + tall * up;
                let root = body.wrap(0, s.min(0.72), angle + 0.35 * (rand(k + 1) - 0.5), 0.52);
                let half = (0.185 - 0.085 * up + 0.05 * rand(k + 2)) * bulk * [0.9, 1., 1.15][rank];
                let half = half * (0.65 + 0.35 * smooth(u * 5.));
                let half = if rank == 2 { under(root, half) } else { half };
                let age = (now * (1.1 + 0.5 * rand(k + 3)) + rand(k + 4)).fract();
                let at = root + self.cam.up * (0.62 * half);
                let mut p = self.billow(Show::Lick, k, at, half, age);
                // Narrow and leaning with the cloth.
                p.x *= 1.30 - 0.55 * up;
                p.y += side * (0.22 * half * (rand(k + 5) - 0.5)) - out * (0.12 * half);
                p.heat = 1.75 - 0.45 * up - 0.75 * smooth(u * 1.25);
                p.cover =
                    smooth(u * 9. + 0.2) * (1. - smooth((u - 0.5) / 0.5)) * (1. - 0.22 * front);
                (p.worn, p.deep) = (0.10 + 0.20 * up + 0.45 * smooth((u - 0.4) / 0.6), 0.12);
                (p.hollow, p.open) = (face, [0.34, 0.34, 0.25][rank] * bulk);
                self.gas(p);
                if n + 1 == steps && i % 3 == 0 {
                    let v = out * 0.7 + UP * (1.6 + 1.2 * rand(k + 9));
                    self.spark(root, v, now - late - 0.08, 0.5, 0.013);
                }
            }
        }
        // The strongest stands on the shoulders too.
        for i in 0..if rank == 2 { 26 } else { 0 } {
            let k = seed + 4200 + i * 53;
            let u = (now - 0.08 - 0.16 * rand(k)) / (0.34 + 0.14 * rand(k + 1));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let arm = if i % 2 == 0 { j[14] } else { j[8] };
            let out = (arm - j[2]).with_y(0.).normalize_or(side);
            let root = arm + out * (0.12 * rand(k + 2)) - UP * (0.30 * rand(k + 3).powi(2) - 0.02);
            let half = under(root, (0.15 + 0.10 * rand(k + 4)) * bulk);
            let age = (now * 1.3 + rand(k + 5)).fract();
            let mut p = self.billow(Show::Lick, k, root + self.cam.up * (0.66 * half), half, age);
            (p.heat, p.deep) = (1.65 - 0.7 * u, 0.12);
            p.cover = smooth(u * 7.) * (1. - smooth((u - 0.5) / 0.5));
            p.worn = 0.15 + 0.5 * u;
            (p.hollow, p.open) = (face, 0.20 * bulk);
            self.gas(p);
        }
        self.shimmer(
            chest + UP * (0.5 * bulk),
            0.6 * bulk,
            0.5 * on.min(1.),
            seed,
        );
        // What was wet leaves as steam: from shoulders, back and hem, past the face and not before it.
        let wet = cue.amount > 0.1;
        let n = if wet { 5 + 3 * usize::from(level) } else { 2 };
        for i in 0..n {
            let k = seed + 900 + i * 67;
            let u = (t * LASTS * DT - 0.12 - 0.26 * rand(k)) / (0.30 + 0.22 * rand(k + 1));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            // More of it on one side, and never two alike beside the head.
            let hand = if rand(k + 8) < 0.64 { 1. } else { -1. };
            let high = 0.25 + 0.85 * rand(k + 2);
            let root = pos(at, high * bulk) + side * (hand * (0.20 + 0.10 * rand(k + 3)) * bulk);
            let way = UP + side * (hand * 0.28 * rand(k + 4));
            let p = root + way * ((0.35 + 0.35 * rand(k + 5)) * (1. - (1. - u).powi(2)));
            let half = (0.13 + 0.11 * rand(k + 6)) * (0.7 + 0.9 * u);
            let show = 0.27 * smooth(u * 5.) * (1. - u).powf(1.4);
            self.dust(p, way, half, STEAM, show, k);
        }
    }

    /// The clear mist of a Heal climbs from the hem to the chest and goes in there.
    fn own_life(&mut self, cue: &Cue, state: &Snapshot, t: f32, level: u8) {
        let Some(body) = Body::of(state, cue.owner) else {
            return;
        };
        let seed = cue.owner * 107 + 6000;
        let rank = usize::from(level - 1);
        let size = [1.0, 1.2, 1.45][rank];
        let (right, eye) = (self.cam.right, self.cam.eye);
        let chest = body.chest();
        let (at, high) = (flat(chest), chest.y.max(0.5));
        let on = smooth(t * 6.) * smooth((1. - t) * 2.5);
        self.glow(at, at, LIGHT * (0.42 * on * size), 0.9 * size);
        // The body itself takes it up, as under a Heal.
        if self.soothed[cue.owner][1] < 0.5 {
            let had = self.soothed[cue.owner][0].max(0.);
            self.soothed[cue.owner] = [had.max(on), 0.];
        }
        // Puffs of it start at the feet, climb close to the clothes and draw together at the chest.
        let now = t * LASTS * DT;
        let n = [15, 18, 25][rank];
        for i in 0..n {
            let k = seed + i * 83;
            let share = (i as f32 + rand(k)) / n as f32;
            let u = (now - 0.30 * share) / (0.32 + 0.14 * rand(k + 1));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let hand = if i % 2 == 0 { 1. } else { -1. };
            let wide = hand * (0.06 + 0.24 * rand(k + 2)) * size * (1. - 0.62 * smooth(u));
            let from = 0.08 + 0.36 * rand(k + 3);
            let y = from + (0.92 * high - from) * smooth(0.15 + 0.85 * u);
            let deep = if i % 3 == 0 { 0.30 } else { -0.24 };
            let half = (0.20 + 0.13 * rand(k + 4)) * size.sqrt() * (0.8 + 0.4 * u);
            let gold = 0.10 * rand(k + 5) + 0.10 * u + 0.04 * rank as f32;
            let place = pos(at, y) + right * wide + eye * deep;
            let mut p = self.balm(k, place, half, 0.95 - 0.35 * u, gold);
            // Upright and drawn out, each leaning its own way toward the chest.
            let lean = 0.35 * (rand(k + 6) - 0.5) - 0.3 * hand * u;
            p.x = right * (0.72 * half * if rand(k + 7) < 0.5 { -1. } else { 1. });
            p.y = (self.cam.up + right * lean) * (1.55 * half);
            let thin = if deep > 0. { 0.34 } else { 0.62 } * [1.5, 1.1, 1.][rank];
            (p.cover, p.worn) = (thin * hump(u.powf(0.8)), 0.16 + 0.45 * u);
            (p.hollow, p.open) = (body.head(), 0.26);
            self.gas(p);
        }
        // Grains of light go the same way.
        for i in 0..2 + 2 * usize::from(level) {
            let k = seed + 700 + i * 61;
            let u = (t * 1.35 - 0.35 * rand(k)).clamp(0., 1.);
            let x = (rand(k + 1) - 0.5) * 1.1 * size * (1. - 0.75 * u);
            let y = 0.1 + (0.25 * rand(k + 2) + 0.75 * u) * high;
            let p = pos(at, y) + right * x + eye * 0.35;
            self.grain(p, 0.007 + 0.007 * rand(k + 3), 0.08, 0.8 * hump(u));
        }
        let lit = smooth((t - 0.35) * 3.) * smooth((1. - t) * 3.);
        self.blush(
            chest + eye * 0.25,
            0.26 * size,
            vec3(0.42, 0.76, 0.24),
            0.45 * lit,
        );
    }

    /// Nobody sees the wind itself. Cloth and hair whip round, the grass lies down in gusts, and the water
    /// in the clothes goes with it.
    fn own_wind(&mut self, cue: &Cue, state: &Snapshot, t: f32, level: u8) {
        let Some(body) = Body::of(state, cue.owner) else {
            return;
        };
        let seconds = t * LASTS * DT;
        let much = [0.85, 1.1, 1.4][usize::from(level - 1)];
        let seed = cue.owner * 107 + 7000;
        let first = TAU * rand(seed + state.tick.saturating_sub(cue.age) as usize % 977);
        // It goes once round the body, in beats, and lets go.
        let beat = 0.74 + 0.16 * (seconds * 23.).sin() + 0.10 * (seconds * 37. + 1.).sin();
        let pull = 0.42 * much * smooth(seconds / 0.06) * smooth((1. - t) * 2.6) * beat;
        let toward = circle(first + 7.5 * seconds);
        self.whirl_cloth(state, cue.owner, toward * pull);
        self.own_gusts(state, cue, level, seconds);
        if cue.amount <= 0.1 {
            return;
        }
        for i in 0..10 + 8 * usize::from(level) {
            let k = seed + i * 59;
            let start = 0.05 + 0.34 * rand(k);
            let since = seconds - start;
            if !(0. ..0.45).contains(&since) {
                continue;
            }
            // Off the lee side, where the cloth flies at that moment.
            let way = circle(first + 7.5 * start + 1.1 * (rand(k + 1) - 0.5));
            let from = body.wrap(i, 0.15 + 0.65 * rand(k + 2), 0., 0.) + pos(way * 0.30, 0.);
            let v = pos(
                way * (2.2 + 3.0 * rand(k + 3)) * much,
                0.3 + 1.2 * rand(k + 4),
            );
            let (p, _) = Self::thrown(from, v, since, 0.02);
            let left = smooth((0.45 - since) * 9.);
            self.crumb(p, (0.012 + 0.012 * rand(k + 5)) * left, WATER, k);
            // A little spray beside the drops.
            if i % 3 == 0 {
                let u = since / 0.3;
                if u < 1. {
                    let mut g = self.rag(k, p, v, [0.10 + 0.10 * u, 2.2], u, WATER * 1.3);
                    (g.cover, g.worn) = (0.30 * (1. - u), 0.35 + 0.5 * u);
                    self.gas(g);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Server;
    use glam::Vec2;

    fn stage() -> (Server, Frame) {
        let s = Server::grounds(35);
        let mut f = Frame::default();
        let n = s.snapshot().actors.len();
        f.gusts.resize(n, [0.; 4]);
        f.whirls.resize(n, [0.; 2]);
        (s, f)
    }
    /// Many blows at one moment are strong, but they are not a wind that somebody lets run over themselves.
    #[test]
    fn many_pushes_are_no_wind_of_ones_own() {
        let (s, mut f) = stage();
        for _ in 0..8 {
            f.tug(s.snapshot(), 0, Vec2::X * 1.4);
        }
        assert!(f.gusts[0][0] > 10.);
        assert_eq!(f.whirls[0], [0.; 2]);
    }
    /// A Push that hits somebody in their own wind takes nothing from it, in either order.
    #[test]
    fn a_push_does_not_end_the_wind_of_ones_own() {
        let (own, push) = (Vec2::new(0.1, 0.4), Vec2::new(-0.9, 0.2));
        for first in [true, false] {
            let (s, mut f) = stage();
            if first {
                f.whirl_cloth(s.snapshot(), 0, own);
            }
            f.tug(s.snapshot(), 0, push);
            if !first {
                f.whirl_cloth(s.snapshot(), 0, own);
            }
            assert_eq!(f.whirls[0], own.to_array());
            assert_eq!(f.gusts[0][..2], push.to_array());
        }
    }
}
