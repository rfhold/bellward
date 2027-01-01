//! The wail of a ghost, which is a breath of cold air, the roar of a troll, and a vampire as a bat.
//! Neither glows: mist and wings cover what is behind them.
use crate::{
    draw::*,
    sim::{
        Actor, Beast, Snapshot,
        beasts::{Animal, Clip},
    },
    spells::{air::STREAK, beam::smooth},
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// Metres that a wail reaches, as in `Animal::fits` and `upright.rs`.
const WAIL: f32 = 6.;
/// Seconds until the breath is there, and until its mist is gone.
const FRONT: f32 = 0.42;
const HANGS: f32 = 1.5;
/// Metres that the roar of a troll reaches, as in `boss.rs`, and seconds until its dust is gone.
const ROAR: f32 = 8.;
const RINGS_OUT: f32 = 1.1;
/// Tongues of a breath.
const TONGUES: usize = 5;
const COLD: Vec3 = vec3(1.05, 1.28, 1.46);
/// Dust that lies in the evening light.
pub(super) const DUSK: Vec3 = vec3(0.62, 0.86, 0.98);
/// The soft lump in the shader, as in `Frame::dust`.
pub(super) const LUMP: f32 = 114.;
/// How much larger than a real bat a vampire is, or nobody would see it.
#[cfg(feature = "native")]
const GREAT: f32 = 4.;
const NIGHT: Vec3 = vec3(0.12, 0.095, 0.17);

/// Share of the way that the front of a breath has gone.
fn front(age: f32) -> f32 {
    1. - (1. - (age / FRONT).clamp(0., 1.)).powf(2.4)
}
/// Which way a tongue goes, and its share of the reach. No two gaps are the same.
fn tongue(k: usize, seed: usize) -> (f32, f32) {
    let turn = rand(seed) * TAU;
    let angle = turn + (k as f32 + 1.1 * (rand(seed + k * 7 + 1) - 0.5)) * TAU / TONGUES as f32;
    (angle, 0.66 + 0.34 * rand(seed + k * 7 + 2).sqrt())
}
/// Share of the reach that the breath has in this direction.
pub(super) fn bulge(angle: f32, seed: usize) -> f32 {
    (0..TONGUES)
        .map(|k| {
            let (way, far) = tongue(k, seed);
            let off = (angle - way + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
            far * (0.45 + 0.55 * smooth(1. - off.abs() / 0.8))
        })
        .fold(0., f32::max)
}
/// How strongly a roar goes this way: 1 straight ahead, little to the sides and behind.
fn ahead(off: f32) -> f32 {
    0.42 + 0.58 * smooth(1.25 - off.abs() / 0.95)
}
/// The same for the grass. It shows how far a roar reaches, so it bends well behind him too.
fn bends(off: f32) -> f32 {
    0.8 + 0.2 * smooth(1.25 - off.abs() / 0.95)
}
/// A breath that breaks out of a body.
pub(crate) struct Gust {
    at: Vec2,
    /// Seconds since then.
    age: f32,
    /// A number of its own.
    seed: usize,
    /// Which way a roar goes. A wail goes all ways alike.
    roar: Option<Vec2>,
}
/// Whoever wails or roars now.
pub(crate) fn wails(state: &Snapshot) -> Vec<Gust> {
    let Some(play) = &state.play else {
        return vec![];
    };
    (play.fighters.iter().zip(&state.actors).enumerate())
        .filter_map(|(i, (f, a))| {
            let b = f.beast.as_ref().filter(|_| a.hp > 0.)?;
            let act = b.act?;
            let m = b.model();
            let (starts, ends, roar) = match act.clip {
                Clip::Wail => (m.hits(act.clip)[0], HANGS, None),
                Clip::Roar if b.kind == Beast::Troll => {
                    (m.hold(act.clip)?[0], RINGS_OUT, Some(a.dir))
                }
                _ => return None,
            };
            let age = act.time - starts;
            (0. ..ends).contains(&age).then_some(Gust {
                at: a.at,
                age,
                seed: i,
                roar,
            })
        })
        .collect()
}
/// Circles round all of them, for the wind in the grass.
pub(crate) fn chilled(wails: &[Gust]) -> impl Iterator<Item = (Vec2, f32)> {
    (wails.iter()).map(|w| (w.at, w.roar.map_or(WAIL, |_| ROAR) + 0.4))
}
/// How the air bends the grass: outward as it passes, and a shiver after it.
pub(crate) fn chill(wails: &[Gust], at: Vec2) -> Vec2 {
    let mut sum = Vec2::ZERO;
    for w in wails {
        let (age, seed) = (w.age, w.seed);
        let to = at - w.at;
        let d = to.length();
        if let Some(dir) = w.roar {
            let come = smooth((front(age) * ROAR - d) / 0.9 + 0.6);
            let calm = 1. - smooth((age - 0.35) / (RINGS_OUT - 0.35));
            let shiver = 0.8 + 0.2 * (age * 34. - d * 2.3).sin();
            let edge = smooth((ROAR + 0.2 - d) / 0.4);
            let push = come * calm * shiver * edge * bends(dir.angle_to(to));
            sum += to.normalize_or_zero() * push;
            continue;
        }
        let angle = to.to_angle();
        // Strong within a tongue, weak between two.
        let near = (0..TONGUES)
            .map(|k| {
                let (way, far) = tongue(k, seed);
                let off = (angle - way + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
                smooth(1. - off.abs() / 0.62) * smooth((WAIL * far - d) / 0.8 + 0.5)
            })
            .fold(0., f32::max);
        let come = smooth((front(age) * WAIL - d) / 0.9 + 0.6);
        let calm = 1. - smooth((age - 0.25) / (HANGS - 0.25));
        let shiver = 0.8 + 0.2 * (age * 26. - d * 2.3).sin();
        let push = come * calm * shiver * (0.25 + 0.75 * near) * smooth((WAIL + 0.4 - d) / 0.5);
        sum += to.normalize_or_zero() * push;
    }
    sum.clamp_length_max(1.)
}

impl Frame {
    /// Cold air that breaks out of a ghost. `age` is in seconds.
    pub(crate) fn wail(&mut self, a: &Actor, age: f32, seed: usize) {
        if !(0. ..HANGS).contains(&age) {
            return;
        }
        let gone = front(age);
        let thins = 1. - smooth((age - 0.3) / (HANGS - 0.3));
        // Low mist in flat torn sheets. Most of it lies near the front, and it rolls as it slows.
        for k in 0..64 {
            let s = seed * 31 + k * 13;
            let angle = k as f32 * 2.4 + rand(s) * 0.9;
            let edge = bulge(angle, seed) * WAIL;
            let share = if k % 3 == 0 {
                0.15 + 0.6 * rand(s + 1)
            } else {
                0.68 + 0.3 * rand(s + 1)
            };
            let way = circle(angle + (rand(s + 2) - 0.5) * age * 0.35);
            let at = a.at + way * (edge * share * gone + 0.12 * age);
            let long = (0.75 + 0.85 * rand(s + 3)) * (0.35 + 0.65 * gone) * (1. + 0.25 * age);
            // Across the way at the front, along it behind.
            let lies = (rand(s + 4) - 0.5) * 1.7 + if k % 3 == 0 { 0. } else { TAU * 0.25 };
            let x = Vec2::from_angle(lies + (rand(s + 5) - 0.5) * age * 1.6).rotate(way) * long;
            let y = x.perp() * (0.36 + 0.3 * rand(s + 6));
            let late = smooth((age - 0.05 * rand(s + 7)) / 0.07);
            let holds = smooth(thins * 1.5 - 0.5 * rand(s + 8));
            let alpha = (0.12 + 0.18 * rand(s + 9)) * late * holds;
            if alpha < 0.012 {
                continue;
            }
            let high = rand(s + 10);
            let tint = COLD * (0.62 + 0.5 * high);
            self.card(
                pos(at, 0.12 + 0.32 * high + 0.5 * (1. - gone)),
                pos(x, 0.),
                pos(y, 0.1),
                tint.extend(alpha),
                LUMP,
                rand(s + 11) * 60.,
            );
        }
        // A few thin threads show which way it went.
        for k in 0..9 {
            let s = seed * 37 + 900 + k * 17;
            let angle = k as f32 * 2.4 + rand(s) * 1.3;
            let way = circle(angle);
            let end = bulge(angle, seed) * WAIL * gone * (0.75 + 0.25 * rand(s + 1));
            let start = end * (0.35 + 0.45 * smooth(age / 0.7));
            let bend = way.perp() * ((rand(s + 2) - 0.5) * (1.6 + 1.5 * age));
            let wide = 0.1 + 0.16 * rand(s + 3);
            let alpha = (0.2 + 0.2 * rand(s + 4)) * smooth(age / 0.05) * thins * thins;
            if alpha < 0.012 {
                continue;
            }
            let (from, to) = (a.at + way * start, a.at + way * end);
            self.strip(12, COLD.extend(alpha), STREAK, rand(s + 5) * 50., |u| {
                let at = from.lerp(to, u) + bend * (u * u);
                (pos(at, 0.3 - 0.12 * u), pos(way.perp() * wide, 0.))
            });
        }
    }
    /// Air that a troll roars out: from its mouth down to the ground and on toward its foe, thin to
    /// the other sides. It ends where the rule ends. `age` is in seconds.
    pub(crate) fn roar(&mut self, a: &Actor, b: &Animal, age: f32, seed: usize) {
        if !(0. ..RINGS_OUT).contains(&age) {
            return;
        }
        let gone = front(age);
        let [tint, _] = super::blows::ground(self.base, a.at + a.dir * 3.);
        // On bright ground only brighter dust can be seen. Elsewhere it is as dark and cool as the
        // evening that lies on it.
        let bright = smooth((tint.x - 1.) / 0.4);
        let tint = (DUSK * tint.y).lerp(tint * (0.7 + 0.45 * tint.x), bright);
        // Low drifts: which way each goes, and how far to its sides it lies. Four lie before the
        // foe and run into each other, and only traces go the other ways.
        let drifts = [
            (0.08, 0.34),
            (-0.42, 0.3),
            (0.55, 0.28),
            (-0.85, 0.26),
            (1.25, 0.3),
            (-1.75, 0.34),
            (2.35, 0.36),
            (-2.8, 0.36),
        ];
        for (n, (turn, wide)) in drifts.into_iter().enumerate() {
            let s = seed * 43 + n * 307;
            let turn = turn + (rand(s) - 0.5) * 0.22;
            let ends = 0.7 + (RINGS_OUT - 0.7) * rand(s + 1);
            let thins = 1. - smooth((age - 0.22) / (ends - 0.22));
            let many = if n < 4 { 13 } else { 7 };
            for k in 0..many {
                let s = s + 11 + k * 19;
                // From the edge inward, so that a drift trails off toward the troll.
                let back = k as f32 / many as f32;
                let off = turn + (rand(s) - 0.5) * 2. * wide * (1. - 0.45 * back);
                let strong = ahead(off);
                let way = Vec2::from_angle(off).rotate(a.dir);
                let long = (1.25 + 0.95 * rand(s + 1)) * (0.45 + 0.55 * gone) * (1. - 0.25 * back);
                let share = 1. - 0.52 * back * (0.8 + 0.4 * rand(s + 2));
                let far = (ROAR - long * 0.75) * share * gone;
                let thick = strong.powf(1.3) * (0.85 - 0.35 * back);
                let alpha = (0.28 + 0.34 * bright) * thick * smooth(age / 0.07) * thins;
                if alpha < 0.012 {
                    continue;
                }
                let x = Vec2::from_angle((rand(s + 3) - 0.5) * 1.1).rotate(way.perp()) * long;
                let y = x.perp() * (0.5 + 0.25 * rand(s + 4));
                self.card(
                    pos(a.at + way * far, 0.08 + 0.14 * rand(s + 5)),
                    pos(x, 0.),
                    pos(y, 0.08),
                    (tint * (0.85 + 0.2 * rand(s + 6))).extend(alpha),
                    LUMP,
                    rand(s + 7) * 60.,
                );
            }
        }
        // The breath itself, in torn threads that leave the mouth one after the other.
        let (joint, local) = b.model().mouth;
        let mouth = b.limbs(a, 0.)[joint].point(local);
        for k in 0..13 {
            let s = seed * 53 + 700 + k * 23;
            let t = (age - 0.2 * rand(s)) / (0.4 + 0.15 * rand(s + 1));
            if !(0. ..1.).contains(&t) {
                continue;
            }
            let way = Vec2::from_angle((rand(s + 2) - 0.5) * 1.1).rotate(a.dir);
            let far = ROAR * (0.72 + 0.28 * rand(s + 3));
            let end = pos(a.at + way * far, 0.25);
            let dip = pos(a.at + way * (far * 0.42), 0.35 + 0.5 * rand(s + 4));
            let (head, tail) = (front(t * FRONT), front((t - 0.3).max(0.) * FRONT));
            let bend = pos(way.perp(), 0.) * ((rand(s + 5) - 0.5) * 1.3);
            let wide = 0.2 + 0.25 * rand(s + 6);
            let alpha = (0.18 + 0.08 * bright + 0.2 * rand(s + 7)) * smooth(t * 8.);
            let alpha = alpha * smooth((1. - t) * 1.3);
            let (eye, up) = (self.cam.eye, self.cam.up);
            let pale = tint.lerp(Vec3::splat(1.15), 0.3 + 0.3 * bright);
            self.strip(14, pale.extend(alpha), STREAK, rand(s + 8) * 50., |u| {
                let v = tail + (head - tail) * u;
                let at = mouth.lerp(dip, v).lerp(dip.lerp(end, v), v) + bend * (v * v);
                let along = (dip - mouth).lerp(end - dip, v);
                let r = wide * (0.5 + 1.1 * v);
                (at, eye.cross(along).normalize_or(up) * r)
            });
        }
    }
    /// The body of a vampire that is a bat, large enough to be seen, and dark mist behind it.
    #[cfg(feature = "native")]
    pub(crate) fn great_bat(&mut self, i: usize, b: &Animal, a: &Actor) {
        use crate::{dress::Shape, sim::beasts::BAT};
        use glam::Mat4;
        let limbs = b.bat_limbs(a);
        let heart = limbs[0].at;
        let grow = Mat4::from_translation(heart)
            * Mat4::from_scale(Vec3::splat(GREAT))
            * Mat4::from_translation(-heart);
        let mats: Vec<_> = (limbs.iter().zip(&BAT.joints))
            .map(|(l, j)| {
                let place = Mat4::from_rotation_translation(l.turn, l.at);
                [
                    grow * place * Mat4::from_translation(-j.rest),
                    Mat4::IDENTITY,
                ]
            })
            .collect();
        self.hands[i] = [heart; 2];
        if let Some(owner) = self.figures.owner(i) {
            self.figures.add([Shape::Bat], owner, &mats);
            if !self.moon_shadows {
                let tip = |x: f32| {
                    (mats.iter().zip(&BAT.joints))
                        .map(|(m, j)| (j.rest.x * x, m[0].transform_point3(j.rest)))
                        .max_by(|a, b| a.0.total_cmp(&b.0))
                        .map_or(heart, |t| t.1)
                };
                let along = pos(a.dir * 0.22, 0.);
                self.shadow([tip(1.), heart + along, heart - along]);
                self.shadow([tip(-1.), heart - along, heart + along]);
            }
        }
    }
    /// Dark mist: a cloud as a vampire turns into a bat or back, and a short trail between.
    pub(crate) fn dark_mist(&mut self, b: &Animal, a: &Actor, seed: usize) {
        let Some(act) = b.act.filter(|act| act.clip == Clip::Dash) else {
            return;
        };
        for (at, from) in [(0.6, 0.), (1.5, 7.)] {
            let age = act.time - at + 0.12;
            if !(0. ..0.6).contains(&age) {
                continue;
            }
            let thins = 1. - smooth((age - 0.12) / 0.48);
            for k in 0..9 {
                let s = seed * 13 + k * 7 + from as usize;
                let way = circle(k as f32 * 2.4 + rand(s));
                let place = a.at - a.dir * (age * 2.) + way * (0.12 + age * (0.4 + rand(s + 1)));
                let y = 0.35 + 1.2 * rand(s + 2);
                let r = 0.26 + 0.5 * age;
                let alpha = 0.72 * thins * smooth(age / 0.08);
                self.dust(pos(place, y), vec3(way.x, 0.4, way.y), r, NIGHT, alpha, s);
            }
        }
        if !b.bat() {
            return;
        }
        for k in 0..16 {
            let s = seed * 17 + k * 5;
            let u = (rand(s) + act.time * 2.6).fract();
            let side = a.dir.perp() * ((rand(s + 1) - 0.5) * (0.35 + 0.3 * u));
            let at = a.at - a.dir * (0.3 + u * 1.8) + side;
            let y = 1.1 + (rand(s + 2) - 0.5) * 0.35 - 0.2 * u;
            let alpha = 0.8 * smooth(u / 0.12) * (1. - u * u);
            let roll = vec3(-a.dir.x, 0.1, -a.dir.y);
            self.dust(pos(at, y), roll, 0.2 + 0.24 * u, NIGHT, alpha, s);
        }
    }
}
