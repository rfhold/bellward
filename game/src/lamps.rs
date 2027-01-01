//! Lights on the ground and who gets one. The shader reads only a few, so every picture gathers all
//! of them and picks here. Nothing is remembered: the same tick gives the same picture.
use crate::draw::Camera;
use glam::{Vec2, Vec3, vec2};
use std::f32::consts::TAU;

/// Two ends, or a middle and a radius for a ring; then the color, and the width, below 0 for a ring.
pub(crate) type Lamp = [[f32; 4]; 2];

/// A light that loses its place is dark before it does. It has all its strength from this much more
/// than the strongest one without a place.
const BAND: f32 = 0.30;
/// Lights that the shaders take in the training grounds and in the world.
pub(crate) const MOST: usize = 20;
/// Rows of the frame: the camera, four numbers of its own, and two for each light. The shaders have
/// the same number written out.
pub const ROWS: usize = 4 + 2 * MOST;
/// The rows themselves. So many have no default of their own.
#[derive(Clone, Copy, PartialEq)]
pub struct Rows([[f32; 4]; ROWS]);
impl Default for Rows {
    fn default() -> Self {
        Self([[0.; 4]; ROWS])
    }
}
impl std::ops::Deref for Rows {
    type Target = [[f32; 4]; ROWS];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for Rows {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
/// Lanterns and other lights of the world hold on to their place this much harder. Nobody minds one
/// flash less among many, but a lantern that blinks is seen at once.
const STEADY: f32 = 1.7;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn ring(l: &Lamp) -> bool {
    l[1][3] < 0.
}
fn middle(l: &Lamp) -> Vec2 {
    let [x, y, z, w] = l[0];
    if ring(l) {
        vec2(x, y)
    } else {
        (vec2(x, y) + vec2(z, w)) * 0.5
    }
}
/// How far it reaches from its middle.
fn reach(l: &Lamp) -> f32 {
    let [x, y, z, w] = l[0];
    let wide = l[1][3].abs();
    if ring(l) {
        z + wide
    } else {
        vec2(x, y).distance(vec2(z, w)) * 0.5 + wide
    }
}
/// How much would be missing without it: its brightness, by the width it lights, as far as the
/// picture shows it.
fn worth(l: &Lamp, cam: &Camera) -> f32 {
    let c = Vec3::from_slice(&l[1]);
    let bright = c.dot(Vec3::new(0.40, 0.45, 0.15));
    let far = reach(l);
    let d = middle(l) - cam.center;
    let d = Vec3::new(d.x, 0., d.y);
    let half = cam.width * 0.5;
    let out = (d.dot(cam.right).abs() - half).max(d.dot(cam.up).abs() - half / cam.ratio);
    bright * far.sqrt() * (1. - smooth(out / (1.2 * far)))
}
/// The caster of a light when it is not known.
pub(crate) const NOBODY: usize = usize::MAX;
/// Spells of many people in one place would bleach the ground. This much light they may always throw
/// there. What the strongest of them throws alone counts less, the more the others add.
const LEVEL: f32 = 2.2;
/// In a large crowd it falls to this, all the way once the others add up to `MANY`.
const LOW: f32 = 0.4;
const MANY: [f32; 2] = [2.5, 7.];
/// How much of the others' light brings a strong one down to the level, and what they still add.
const CROWD: f32 = 1.6;
const OVER: f32 = 0.08;
/// Holds back the light of several casters in one place. One alone always keeps all of it.
pub(crate) fn level(cast: &mut [Lamp], whose: &[usize]) {
    let left = |l: &Lamp| {
        let at = middle(l);
        // What nobody is known for goes with every caster.
        let (mut all, mut free, mut each) = (0., 0., vec![]);
        for (m, &who) in cast.iter().zip(whose) {
            let n = m[1][0].max(m[1][1]).max(m[1][2]) * falls(m, at);
            all += n;
            if who == NOBODY {
                free += n;
            } else if let Some((_, sum)) = each.iter_mut().find(|e: &&mut (usize, f32)| e.0 == who)
            {
                *sum += n;
            } else {
                each.push((who, n));
            }
        }
        let most = free + each.iter().map(|e| e.1).fold(0., f32::max);
        let others = all - most;
        let many = smooth((others - MANY[0]) / (MANY[1] - MANY[0]));
        let level = LEVEL + (LOW - LEVEL) * many;
        if each.len() < 2 || all <= level {
            return 1.;
        }
        let cap = level + (most - level).max(0.) * (-others / CROWD).exp();
        let over = OVER * (1. - 0.75 * many);
        ((cap + over * (all - cap)) / all).min(1.).min(1.)
    };
    let left: Vec<_> = cast.iter().map(left).collect();
    for (l, k) in cast.iter_mut().zip(left) {
        l[1][..3].iter_mut().for_each(|c| *c *= k);
    }
}
/// The lights of this picture, at most `most`. With no more than that all stay as they are. The first
/// `steady` belong to the world.
pub(crate) fn share(all: &[Lamp], steady: usize, most: usize, cam: &Camera) -> Vec<Lamp> {
    if all.len() <= most {
        return all.to_vec();
    }
    let hold = |i| if i < steady { STEADY } else { 1. };
    let worths = all.iter().enumerate().map(|(i, l)| worth(l, cam) * hold(i));
    let worths: Vec<_> = worths.collect();
    // A light inside a stronger one is missed less.
    let scores = all.iter().zip(&worths).map(|(l, &w)| {
        let hidden = all.iter().zip(&worths).map(|(m, &v)| {
            let near = 1. - smooth(middle(l).distance(middle(m)) / (0.8 * reach(m)).max(0.1));
            near * smooth((v / w.max(1e-4) - 1.) / 1.5)
        });
        w * (1. - 0.55 * hidden.fold(0., f32::max))
    });
    let mut order: Vec<_> = scores.enumerate().collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let left = order[most].1;
    // How much of its own strength each keeps.
    let mut keeps = vec![0.; all.len()];
    for &(i, s) in &order[..most] {
        keeps[i] = smooth((s / left.max(1e-6) - 1.) / BAND);
    }
    let mut few: Vec<_> = (0..all.len()).filter(|&i| keeps[i] > 0.).collect();
    few.sort_unstable();
    let mut shown: Vec<Lamp> = few.iter().map(|&i| all[i]).collect();
    for (l, &i) in shown.iter_mut().zip(&few) {
        l[1][..3].iter_mut().for_each(|c| *c *= keeps[i]);
    }
    // What gives way hands its light on to those that shine on the same place.
    for (l, k) in all.iter().zip(&keeps).filter(|(_, k)| **k < 1.) {
        let at = middle(l);
        let shares: Vec<_> = few.iter().map(|&j| keeps[j] * falls(&all[j], at)).collect();
        let sum: f32 = shares.iter().sum();
        for (to, (&j, share)) in shown.iter_mut().zip(few.iter().zip(shares)) {
            let part = (1. - k) * share / (sum + 0.12) * (area(l) / area(&all[j])).min(1.);
            for c in 0..3 {
                to[1][c] += part * l[1][c];
            }
        }
    }
    shown
}
/// What is left of a light in that place, 0 to 1.
fn falls(l: &Lamp, p: Vec2) -> f32 {
    let ([x, y, z, w], wide) = (l[0], l[1][3]);
    let (a, d) = (p - vec2(x, y), vec2(z - x, w - y));
    let off = if ring(l) {
        a.length() - z
    } else {
        (a - d * (a.dot(d) / d.length_squared().max(1e-4)).clamp(0., 1.)).length()
    };
    (-2.6 * (off / wide).powi(2)).exp2()
}
fn area(l: &Lamp) -> f32 {
    let wide = l[1][3].abs();
    let long = if ring(l) {
        TAU * l[0][2]
    } else {
        2. * (reach(l) - wide)
    };
    wide * (0.5 * TAU * wide + 2. * long)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(x: f32, bright: f32) -> Lamp {
        [[x, 0., x, 0.], [bright, bright, bright, 1.5]]
    }
    fn at(lamps: &[Lamp], x: f32) -> f32 {
        let one = |l: &Lamp| l[1][0] * (-3.3 * ((x - l[0][0]) / l[1][3]).powi(2)).exp2();
        lamps.iter().map(one).sum()
    }
    #[test]
    fn few_lights_stay_exactly_as_they_are() {
        let cam = Camera::default();
        let all: Vec<_> = (0..12).map(|i| lamp(i as f32, 0.1 * i as f32)).collect();
        assert_eq!(share(&all, 0, 12, &cam), all);
    }
    #[test]
    fn a_light_that_loses_its_place_is_dark_before_it_goes() {
        let cam = Camera::default();
        // One grows slowly past eleven others, one after another.
        let mut was: Option<Vec<f32>> = None;
        for step in 0..=600 {
            let mut all: Vec<_> = (0..13)
                .map(|i| lamp(0.8 * i as f32 - 5., 0.3 + 0.12 * i as f32))
                .collect();
            all[0] = lamp(-5., 0.1 + 0.004 * step as f32);
            let few = share(&all, 0, 12, &cam);
            assert!(few.len() <= 12);
            let now: Vec<_> = (0..60).map(|i| at(&few, 0.2 * i as f32 - 6.)).collect();
            if let Some(was) = &was {
                let jump = now.iter().zip(was).map(|(a, b)| (a - b).abs());
                let jump = jump.fold(0., f32::max);
                assert!(jump < 0.05, "{jump} at step {step}");
            }
            was = Some(now);
        }
    }
    #[test]
    fn only_light_of_several_casters_is_held_back() {
        let all = vec![lamp(0., 1.5); 4];
        let sum = |whose: &[usize]| {
            let mut few = all.clone();
            level(&mut few, whose);
            at(&few, 0.)
        };
        assert_eq!(sum(&[3; 4]), 6.);
        assert_eq!(sum(&[3, NOBODY, 3, 3]), 6.);
        assert!((1.2..3.2).contains(&sum(&[0, 1, 2, 3])));
        // It fades in with the others' light, without a jump.
        let mut was = 6.;
        for i in 0..=100 {
            let mut few = all.clone();
            few.push(lamp(0., 0.03 * i as f32));
            level(&mut few, &[0, 0, 0, 0, 1]);
            let now = at(&few, 0.);
            assert!((now - was).abs() < 0.13, "{was} to {now}");
            was = now;
        }
    }
    #[test]
    fn what_nobody_sees_gives_way_first() {
        let cam = Camera::default();
        let mut all = vec![lamp(60., 9.); 12];
        all.push(lamp(0., 0.4));
        assert_eq!(share(&all, 0, 12, &cam), vec![lamp(0., 0.4)]);
    }
}

/// Many casters at once: nothing may flicker that would hold still with every light, and no place may
/// go dark that has a light of its own.
#[cfg(test)]
mod crowds {
    use super::*;
    use crate::{
        Frame, LIVE,
        sim::{
            Action::Cast,
            Pad, Server,
            Spell::{self, *},
        },
    };

    /// Light in a place as the ground shader sums it up, leveled off as the picture is.
    fn lit(lamps: &[Lamp], p: Vec2) -> Vec3 {
        let one = |l: &Lamp| {
            let near = falls(l, p);
            Vec3::from_slice(&l[1]) * (0.82 * near + 0.18 * near.powf(0.53 / 2.6))
        };
        let sum: Vec3 = lamps.iter().map(one).sum();
        sum / (sum + 1.)
    }
    fn place(i: usize) -> Vec2 {
        let turn = std::f32::consts::TAU * i as f32 / 6.;
        vec2(3.6 * turn.cos(), 2.8 * turn.sin())
    }
    /// Worst loss of light in any place, mean loss, and worst jump beyond what all lights would do.
    fn measure(name: &str, casts: &[(Spell, usize)], old: bool) -> [f32; 3] {
        let mut s = Server::grounds(35);
        let (actors, play) = s.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = if i < 6 { place(i) } else { vec2(16., i as f32) };
            // Two are wounded, the others outlast everything.
            a.hp = if matches!(i, 1 | 3) { 60. } else { 900. };
        }
        let mut frame = Frame::default();
        let (mut worst, mut sum, mut n, mut jump, mut most) = (0f32, 0., 0, 0f32, 0);
        let mut wild = (0usize, 0usize);
        let mut was: Option<Vec<(Vec3, Vec3)>> = None;
        for t in 0..240 {
            let pads = casts.iter().enumerate().map(|(i, &(spell, to))| Pad {
                aim: place(to),
                ground: place(to),
                power: 1,
                action: (t >= 6 + 3 * i as u32).then_some(Cast(spell)),
                ..Pad::default()
            });
            s.play_step(pads.collect::<Vec<_>>());
            frame.cam.center = Vec2::ZERO;
            frame.cam.update(LIVE, s.snapshot());
            frame.paint(s.snapshot());
            // The picture has leveled them off already.
            let all = frame.every_lamp().to_vec();
            most = most.max(all.len());
            let few = if old {
                all[..all.len().min(12)].to_vec()
            } else {
                share(&all, frame.steady, MOST, &frame.cam)
            };
            let spots = (0..17 * 11).map(|i| vec2((i % 17) as f32 - 8., (i / 17) as f32 - 5.));
            let now: Vec<_> = spots.map(|p| (lit(&all, p), lit(&few, p))).collect();
            for (a, b) in &now {
                let lost = (*a - *b).max_element();
                (worst, sum, n) = (worst.max(lost), sum + lost, n + 1);
            }
            if let Some(was) = &was {
                for ((a, b), (c, d)) in now.iter().zip(was) {
                    // Only a jump of what is shown counts, when all lights together hold still.
                    let extra = (*b - *d).abs().max_element() - (*a - *c).abs().max_element();
                    jump = jump.max(extra);
                    wild.0 += usize::from(extra > 0.06);
                    wild.1 += 1;
                }
            }
            was = Some(now);
        }
        let mean = sum / n as f32;
        let wild = 100. * wild.0 as f32 / wild.1 as f32;
        println!(
            "LAMPS {name} old {old}: at most {most} lights, worst loss {worst:.3}, mean {mean:.4}, extra jump {jump:.3}, over 0.06 in {wild:.3} %"
        );
        [worst, mean, jump]
    }
    #[test]
    fn the_light_of_one_caster_is_known_to_be_theirs_and_is_never_held_back() {
        let spells = [
            Beam, Orb, Nova, Chain, Strike, Burst, Fire, Breath, Spark, Inferno, Link, Mend,
            Revive, Ice, Lance, Flash, Push, Vortex, Gust, Shield, Wall, Dome,
        ];
        for spell in spells {
            let mut named = 0;
            for power in 1..=3 {
                let mut s = Server::grounds(35);
                let (actors, play) = s.stage();
                play.items.clear();
                play.fighters[0].endless = true;
                for (i, a) in actors.iter_mut().enumerate() {
                    a.at = if i < 6 {
                        place(i) * if i == 0 { 1. } else { 0.7 }
                    } else {
                        vec2(16., i as f32)
                    };
                    a.hp = 900.;
                }
                let mut frame = Frame::default();
                for t in 0..200 {
                    let pad = Pad {
                        aim: place(3) * 0.7,
                        ground: place(3) * 0.7,
                        power,
                        action: (t % 70 > 4).then_some(Cast(spell)),
                        ..Pad::default()
                    };
                    s.play_step([pad]);
                    frame.cam.center = Vec2::ZERO;
                    frame.cam.update(LIVE, s.snapshot());
                    frame.paint(s.snapshot());
                    let whose = frame.casters();
                    let known = whose.iter().filter(|w| **w != NOBODY);
                    assert!(known.clone().all(|w| *w == 0), "{spell:?}: {whose:?}");
                    named += known.count();
                }
            }
            println!("LAMPS of {spell:?} with a caster: {named}");
        }
    }
    #[test]
    fn crowds_neither_flicker_nor_go_dark() {
        let healers = [(Mend, 1), (Mend, 0), (Link, 3), (Link, 2)];
        let mixed = [
            (Chain, 2),
            (Mend, 3),
            (Beam, 4),
            (Burst, 5),
            (Fire, 0),
            (Link, 1),
        ];
        let chains = [2, 3, 4, 5, 0, 1].map(|to| (Chain, to));
        let menders = [0, 1, 2, 3].map(|to| (Mend, to));
        for (name, casts) in [
            ("four healers", &healers[..]),
            ("four Mend", &menders),
            ("six mixed", &mixed),
            ("six Chain", &chains),
        ] {
            measure(name, casts, true);
            let [_, mean, jump] = measure(name, casts, false);
            assert!(mean < 0.01, "{name}: {mean} goes dark");
            assert!(jump < 0.15, "{name}: {jump} flickers");
        }
    }
}
