use super::*;
use crate::{
    game::{Missile, Shot},
    gear::Item,
    siege::Strike,
    valley::ground,
};
use std::f32::consts::{FRAC_PI_2, TAU};

// Profiles and the chain's long axis all point down local +Z.
fn turned(g: &mut Geometry, profile: &[(f32, f32)], paint: u32) {
    let base = g.points.len() as u32;
    const N: u32 = 20;
    for (i, &(z, r)) in profile.iter().enumerate() {
        let (a, b) = profile[i.saturating_sub(1)];
        let (c, d) = profile[(i + 1).min(profile.len() - 1)];
        for k in 0..N {
            let (s, t) = (k as f32 * TAU / N as f32).sin_cos();
            let normal = Vec3::new(t * (c - a), s * (c - a), b - d).normalize_or_zero();
            g.points.push([r * t, r * s, z]);
            g.normals.push(normal.to_array());
            g.colors.push(rgb(paint));
            if i + 1 < profile.len() {
                let j = base + i as u32 * N;
                let x = j + k;
                let y = j + (k + 1) % N;
                g.indices.extend([x, y, y + N, x, y + N, x + N]);
            }
        }
    }
}

fn arrow(hostile: bool) -> Geometry {
    let mut g = Geometry::default();
    let fletch = if hostile { 0xd9341a } else { 0x49abed };
    turned(
        &mut g,
        &[(-1.24, 0.), (-1.24, 0.024), (-0.18, 0.027)],
        0x99542a,
    );
    turned(
        &mut g,
        &[(-0.26, 0.035), (-0.21, 0.04), (-0.15, 0.033)],
        0xeeb864,
    );
    for i in 0..3 {
        let u = Quat::from_rotation_z(i as f32 * TAU / 3.) * Vec3::X;
        let z = Vec3::Z;
        g.quad(
            -z * 1.18,
            -z * 1.22 + u * 0.106,
            -z * 1.01 + u * 0.089,
            -z * 0.89,
            rgb(fletch),
        );
        g.tri(
            -z * 1.01 + u * 0.089,
            -z * 0.88,
            -z * 0.95 + u * 0.076,
            rgb(0xffedb2),
        );
    }
    for s in [-1., 1.] {
        let a = Vec3::X * 0.118 * s - Vec3::Z * 0.248;
        for k in [-1., 1.] {
            let ridge = Vec3::Y * 0.045 * k - Vec3::Z * 0.164;
            g.tri(
                Vec3::ZERO,
                ridge,
                a,
                rgb(if s * k > 0. { 0xe5efff } else { 0x8796ab }),
            );
        }
    }
    g
}

fn bottle(liquid: u32) -> Geometry {
    let mut g = Geometry::default();
    turned(
        &mut g,
        &[
            (-0.23, 0.),
            (-0.22, 0.104),
            (-0.19, 0.158),
            (-0.12, 0.204),
            (-0.04, 0.22),
            (0.054, 0.191),
            (0.12, 0.138),
            (0.16, 0.082),
        ],
        liquid,
    );
    turned(
        &mut g,
        &[(0.118, 0.14), (0.164, 0.092), (0.25, 0.086)],
        0xcbf7fe,
    );
    for (z, r) in [(-0.18, 0.18), (-0.1, 0.22), (0.12, 0.15), (0.239, 0.106)] {
        turned(
            &mut g,
            &[
                (z - 0.022, r - 0.014),
                (z - 0.014, r),
                (z + 0.014, r),
                (z + 0.022, r - 0.014),
            ],
            0xf2b951,
        );
    }
    turned(
        &mut g,
        &[(0.24, 0.066), (0.296, 0.077), (0.31, 0.068), (0.31, 0.)],
        0x914c26,
    );
    g
}

fn keg() -> Geometry {
    let mut g = Geometry::default();
    turned(
        &mut g,
        &[
            (-0.31, 0.),
            (-0.31, 0.255),
            (0., 0.294),
            (0.31, 0.255),
            (0.31, 0.),
        ],
        0x9e3020,
    );
    for z in [-0.25, 0., 0.25] {
        let r = if z == 0. { 0.31 } else { 0.284 };
        turned(
            &mut g,
            &[
                (z - 0.041, r - 0.019),
                (z - 0.033, r),
                (z + 0.033, r),
                (z + 0.041, r - 0.019),
            ],
            0x424057,
        );
    }
    for i in 0..12 {
        let a = Vec2::from_angle(i as f32 * TAU / 12.).extend(0.);
        g.taper(
            a * 0.26 - Vec3::Z * 0.30,
            a * 0.296,
            [0.008; 2],
            5,
            rgb(0x65261c),
        );
        g.taper(
            a * 0.296,
            a * 0.26 + Vec3::Z * 0.30,
            [0.008; 2],
            5,
            rgb(0x65261c),
        );
    }
    turned(&mut g, &[(0.31, 0.09), (0.39, 0.079), (0.39, 0.)], 0xc78a3e);
    g.taper(Vec3::Z * 0.38, Vec3::Z * 0.57, [0.024; 2], 8, rgb(0xffc866));
    g
}

fn link() -> Geometry {
    let mut g = Geometry::default();
    for i in 0..24 {
        let at = |i: i32, j: i32| {
            let (s, c) = (i as f32 * TAU / 24.).sin_cos();
            let (v, u) = (j as f32 * TAU / 8.).sin_cos();
            let n = vec3(c * 0.119, 0., s * 0.066).normalize() * u + Vec3::Y * v;
            (vec3(c * 0.066, 0., s * 0.119) + n * 0.022, n)
        };
        for j in 0..8 {
            let k = g.points.len() as u32;
            for (p, n) in [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)] {
                g.points.push(p.to_array());
                g.normals.push(n.to_array());
                g.colors
                    .push(rgb(if i % 12 == 0 { 0xffc966 } else { 0xa3c8dd }));
            }
            g.indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
        }
    }
    g
}
fn fork() -> Geometry {
    let mut g = Geometry::default();
    turned(
        &mut g,
        &[
            (-0.46, 0.),
            (-0.45, 0.067),
            (-0.3, 0.11),
            (-0.17, 0.17),
            (-0.13, 0.),
        ],
        0xefac40,
    );
    for s in [-1., 1.] {
        let a = vec3(s * 0.155, 0., -0.14);
        let b = vec3(s * 0.195, 0., 0.14);
        g.taper(-Vec3::Z * 0.29, a, [0.061, 0.083], 10, rgb(0x3a6b85));
        g.taper(a, b, [0.082, 0.058], 10, rgb(0x38d7e8));
        g.taper(
            b,
            vec3(s * 0.11, 0., 0.45 + s * 0.08),
            [0.063, 0.],
            10,
            rgb(0x9bffff),
        );
        g.taper(b, vec3(s * 0.31, 0., 0.), [0.063, 0.], 9, rgb(0x5ea6bd));
    }
    g
}

pub(super) fn load(models: &mut HashMap<&'static str, Vec<Part>>, meshes: &mut Assets<Mesh>) {
    let mut string = Geometry::default();
    turned(&mut string, &[(0., 0.007), (1., 0.007)], 0xffebb6);
    for (name, g) in [
        ("string", string),
        ("shaft", arrow(false)),
        ("barb", arrow(true)),
        ("link", link()),
        ("hook", fork()),
        ("powder", keg()),
        ("ichor", bottle(0x54b711)),
        ("spark", bottle(0x17c2f7)),
        ("resin", bottle(0xff5e0c)),
        ("tar", bottle(0x763986)),
    ] {
        models.insert(
            name,
            vec![Part {
                name: name.into(),
                mesh: meshes.add(g.finish()),
                pivot: Transform::IDENTITY,
                fracture: vec![],
            }],
        );
    }
}
fn orient(p: Vec3, d: Vec3) -> Transform {
    Transform::from_translation(p)
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z)))
}

pub(super) fn tumble(m: crate::game::Missile) -> Quat {
    Quat::from_axis_angle(vec3(0.7, 0.15, 0.49).normalize(), m.t * m.duration * 11.2)
        * Quat::from_rotation_x(-1.)
}

fn chain(
    g: &Game,
    start: Vec3,
    end: Vec3,
    pulling: bool,
    pose: &mut impl FnMut(&'static str, Transform),
) {
    let d = start.distance(end);
    if d < 0.15 {
        return;
    }
    let swing = ground((end - start).xz().normalize_or_zero().perp(), 0.);
    let bend = |t: f32| {
        let q = start.lerp(end, t);
        let slack = if pulling { 0.18 } else { 0.81 };
        let wobble = (g.time * 19. - t * 7.).sin();
        let amount = 4. * t * (1. - t) * d.min(9.) * 0.115 * slack;
        let mut pos = q + (swing * wobble * 0.37 - Vec3::Y) * amount;
        pos.y = pos.y.max(g.valley.floor(q.xz()) + 0.09);
        pos
    };
    let n = (d / 0.185).round().clamp(1., 138.) as usize;
    for i in 0..n {
        let a = bend(i as f32 / n as f32);
        let b = bend((i + 1) as f32 / n as f32);
        let mut tr = orient(a.lerp(b, 0.5), b - a);
        tr.rotate_local_z(0.61 + FRAC_PI_2 * (i % 2) as f32);
        tr.scale.z = (a.distance(b) / 0.185).clamp(0.8, 1.3);
        pose("link", tr);
    }
}

pub(super) struct Bow {
    pub grip: Transform,
    pub draw: f32,
    pub nocked: bool,
    pub hostile: bool,
}

#[derive(Default, Resource)]
pub(super) struct Sockets {
    pub feet: Vec<Vec3>,
    pub jaws: HashMap<u32, Vec3>,
    pub grips: [Option<Transform>; 2],
    pub bows: Vec<Bow>,
}

pub(super) fn point(weapon: Transform, length: f32) -> Vec3 {
    weapon.transform_point(vec3(-0.45, 0.59, 0.67).normalize() * length)
}

impl Sockets {
    fn reel(&self, g: &Game, guest: bool) -> Vec3 {
        let h = if guest == g.guest {
            &g.hero
        } else {
            g.ally.as_ref().map_or(&g.hero, |a| &a.hero)
        };
        self.grips[guest as usize].map_or_else(
            || g.valley.at(h.p) + ground(h.face * 0.46 + h.face.perp() * 0.32, 1.08),
            |grip| point(grip, 0.84),
        )
    }
    pub fn shot(&self, m: Missile, t: f32) -> Vec3 {
        let source = m.at(0.);
        let hand = self.grips[m.guest as usize];
        let origin = match m.shot {
            Shot::Arrow(..) | Shot::Enemy(Strike::Arrow, ..) => {
                let hostile = matches!(m.shot, Shot::Enemy(..));
                self.bows
                    .iter()
                    .filter(|b| b.hostile == hostile && (hostile || Some(b.grip) == hand))
                    .min_by(|a, b| {
                        a.grip
                            .translation
                            .distance_squared(source)
                            .total_cmp(&b.grip.translation.distance_squared(source))
                    })
                    .map(|b| b.grip.transform_point(vec3(0.033, 0.035, 0.32)))
            }
            Shot::Bolt(w, _) => hand.map(|h| point(h, if w == Item::Wand { 0.77 } else { 0.93 })),
            Shot::Enemy(..) | Shot::Echo(_) => None,
            _ => hand.map(|h| h.translation),
        };
        let blend =
            (1. - t / m.stop.max(0.01)).clamp(0., 1.) * (1. - t * m.duration * 7.).clamp(0., 1.);
        let delta = origin.unwrap_or(source) - source;
        m.at(t)
            + if delta.length_squared() < 6.25 {
                delta * blend * blend
            } else {
                Vec3::ZERO
            }
    }
}

pub(super) fn draw(
    g: &Game,
    view: &View,
    sockets: &Sockets,
    preview: bool,
    mut pose: impl FnMut(&'static str, Transform),
) {
    for bow in &sockets.bows {
        let (length, set) = if bow.hostile {
            (0.71, 0.256)
        } else {
            (0.63, 0.2855)
        };
        let nock = bow.grip.transform_point(vec3(
            0.027 * bow.draw,
            0.032 * bow.draw,
            -set - 0.015 - 0.379 * bow.draw,
        ));
        for dir in [-1., 1.] {
            let tip = bow.grip.transform_point(vec3(0., dir * length, -set));
            pose(
                "string",
                orient(tip, nock - tip).with_scale(vec3(1., 1., tip.distance(nock))),
            );
        }
        if bow.nocked {
            let tip = bow.grip.transform_point(vec3(0.033, 0.038, 0.4));
            let axis = (tip - nock).normalize_or(Vec3::Z);
            let scale = 0.824 * bow.grip.scale.x;
            pose(
                if bow.hostile { "barb" } else { "shaft" },
                orient(nock + axis * 1.24 * scale, axis).with_scale(vec3(0.57, 0.57, scale)),
            );
        }
    }
    if preview {
        return;
    }
    let user = |guest: bool| {
        if guest == g.guest {
            &g.hero
        } else {
            g.ally.as_ref().map_or(&g.hero, |a| &a.hero)
        }
    };
    for s in &g.shafts {
        if view.visible(s.tip.xz()) {
            pose(
                if s.hostile { "barb" } else { "shaft" },
                orient(s.tip + s.axis * (s.age - 5.).max(0.) * 1.2, s.axis),
            );
        }
    }
    for m in &g.missiles {
        let at = sockets.shot(*m, m.t);
        let dir = at - sockets.shot(*m, m.t - 0.01);
        let hook = matches!(m.shot, Shot::Bolt(Item::Tidefork, _));
        if !view.visible(m.p()) && !(hook && view.visible(m.from)) {
            continue;
        }
        match m.shot {
            Shot::Arrow(..) => pose("shaft", orient(at, dir).with_scale(vec3(0.73, 0.73, 0.87))),
            Shot::Enemy(Strike::Arrow, ..) => {
                pose("barb", orient(at, dir).with_scale(vec3(0.73, 0.73, 0.87)))
            }
            Shot::Bolt(Item::Tidefork, _) => {
                let h = user(m.guest);
                if at.xz().distance(h.p) < 28. {
                    chain(g, sockets.reel(g, m.guest), at, false, &mut pose);
                }
                pose("hook", orient(at, dir));
            }
            Shot::Enemy(..) | Shot::Echo(_) | Shot::Bolt(..) | Shot::Fireball(_) => (),
            shot => {
                let kind = match shot {
                    Shot::Bomb(_) => "powder",
                    Shot::Storm => "spark",
                    Shot::Oil => "resin",
                    Shot::Pitch(_) => "tar",
                    _ => "ichor",
                };
                pose(
                    kind,
                    Transform::from_translation(at).with_rotation(tumble(*m)),
                );
            }
        }
    }
    for c in &g.tethers {
        let h = user(c.guest);
        if !view.visible(c.tip.xz()) && !view.visible(h.p) {
            continue;
        }
        let base = sockets.reel(g, c.guest);
        let t = if c.enemy.is_some() {
            0.
        } else {
            (c.age / 0.2).min(1.)
        };
        let tip = c.tip.lerp(base, t * t) + Vec3::Y * (t * (1. - t) * 1.8);
        chain(g, base, tip, c.enemy.is_some(), &mut pose);
        pose(
            "hook",
            orient(tip, tip - base).with_scale(Vec3::splat(1. - t.powi(4))),
        );
    }
}
