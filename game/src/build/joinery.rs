//! Shapes that furniture and goods are made of: stout wood with worn edges, vessels, cloth, wheels.
use super::{material::*, props::Triple, shape::*};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::f32::consts::TAU;

/// A square leg from its foot to its head, with the width of both.
pub fn leg(m: &mut Mason, foot: Vec3, head: Vec3, (low, high): (f32, f32), color: Vec3) {
    let ring = |p: Vec3, wide: f32| {
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
            .map(|(x, z)| p + vec3(x * wide, 0., z * wide))
    };
    m.solid(&ring(foot, low), &ring(head, high), color, 0.);
}
/// A box without edges: cloth, dough, a full bag. `soft` is how much of it is round.
pub fn cushion(m: &mut Mason, low: Vec3, high: Vec3, soft: f32, color: Vec3) {
    let ring = |by: f32, y: f32| -> Vec<Vec3> {
        let (a, b) = (low.xz() + by, high.xz() - by);
        let c = soft * 0.8;
        [
            (a.x + c, a.y),
            (b.x - c, a.y),
            (b.x, a.y + c),
            (b.x, b.y - c),
            (b.x - c, b.y),
            (a.x + c, b.y),
            (a.x, b.y - c),
            (a.x, a.y + c),
        ]
        .map(|(x, z)| vec3(x, y, z))
        .into()
    };
    let tall = high.y - low.y;
    let up = [(0.3, 0.), (0., 0.35), (0., 0.62), (0.45, 0.9), (1., 1.)];
    let rings = up.map(|(by, y)| ring(by * soft, low.y + y * tall));
    let inside = (low + high) / 2.;
    for (i, w) in rings.windows(2).enumerate() {
        let color = color * (0.92 + 0.05 * i as f32);
        for k in 0..8 {
            let n = (k + 1) % 8;
            m.face(&[w[0][k], w[0][n], w[1][n], w[1][k]], inside, color, 0.);
        }
    }
    m.face(&rings[4], inside, color * 1.08, 0.);
}
/// A vessel with `n` sides: rows of radius and height from below. `paint` gets the row and the side.
pub fn lathe(
    m: &mut Mason,
    at: Vec3,
    n: usize,
    rows: &[(f32, f32)],
    rough: f32,
    paint: &dyn Fn(usize, usize) -> Vec3,
) {
    let turn = m.random(0., 1.);
    let rings: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|&(r, y)| {
            (0..n)
                .map(|i| {
                    let r = r * (1. + m.random(-rough, rough));
                    let p = Vec2::from_angle(TAU * (i as f32 + turn) / n as f32) * r;
                    at + vec3(p.x, y, p.y)
                })
                .collect()
        })
        .collect();
    for (row, w) in rings.windows(2).enumerate() {
        let inside = at + Vec3::Y * (rows[row].1 + rows[row + 1].1) / 2.;
        for i in 0..n {
            let k = (i + 1) % n;
            // A flat rim is turned up or down, never aside.
            let inside = if (rows[row].1 - rows[row + 1].1).abs() < 0.01 {
                inside - Vec3::Y
            } else {
                inside
            };
            m.face(
                &[w[0][i], w[0][k], w[1][k], w[1][i]],
                inside,
                paint(row, i),
                0.,
            );
        }
    }
    let last = rows.len() - 1;
    if rows[last].0 > 0.01 {
        m.face(&rings[last], at - Vec3::Y * 9., paint(last, 0), 0.);
    }
}
/// The same with one color.
pub fn pot(m: &mut Mason, at: Vec3, n: usize, rows: &[(f32, f32)], color: Vec3) {
    let color = m.tint(color, 0.05);
    lathe(m, at, n, rows, 0.02, &|row, _| {
        color * if row + 1 >= rows.len() { 0.55 } else { 1. }
    });
}
/// Staves with two pairs of hoops. `size` is the radius at its ends, at its belly, and its height.
pub fn barrel(m: &mut Mason, at: Vec3, (end, belly, tall): Triple, wood: Vec3) {
    let staves: Vec<Vec3> = (0..10).map(|_| m.tint(wood, 0.11)).collect();
    let lid = m.tint(wood * 1.12, 0.03);
    let mid = (end + belly * 2.) / 3.;
    let rim = end * 0.84;
    let rows = [
        (end, 0.),
        (mid + 0.01, tall * 0.25),
        (belly, tall * 0.5),
        (mid + 0.01, tall * 0.75),
        (end, tall),
        (rim, tall),
    ];
    lathe(m, at, 10, &rows, 0., &|row, i| match row {
        4 => staves[i] * 1.2,
        5 => lid * 0.8,
        _ => staves[i],
    });
    // The lid lies a little deeper than the staves.
    let half = rim * 0.80;
    let plank = |a: f32, b: f32| {
        [vec2(-half, a), vec2(half, a), vec2(half, b), vec2(-half, b)]
            .map(|p| at + vec3(p.x, tall + 0.012, p.y))
    };
    for (a, b, k) in [(-0.62, -0.22, 1.06), (-0.19, 0.2, 0.94), (0.23, 0.62, 1.02)] {
        m.face(&plank(a * rim, b * rim), at, lid * k, 0.);
    }
    let iron = tone(IRON) * 1.25;
    for (y, r) in [
        (0.10, end + 0.022),
        (0.32, mid + 0.03),
        (0.64, mid + 0.03),
        (0.86, end + 0.022),
    ] {
        let out = [(r, y * tall), (r, y * tall + 0.055)];
        lathe(m, at, 10, &out, 0., &|_, _| iron);
    }
}
/// A bag with a tied neck.
pub fn bag(m: &mut Mason, at: Vec3, size: f32, color: Vec3) {
    let color = m.tint(color, 0.08);
    let rows = [
        (0.22, 0.),
        (0.30, 0.12),
        (0.285, 0.28),
        (0.18, 0.43),
        (0.075, 0.49),
        (0.15, 0.60),
    ];
    let rows = rows.map(|(r, y)| (r * size, y * size));
    lathe(m, at, 8, &rows, 0.07, &|row, i| {
        color * (0.93 + 0.05 * ((i * 3 + row) % 4) as f32) * if row == 5 { 0.6 } else { 1. }
    });
    let tie = [(0.095, 0.455), (0.095, 0.51)].map(|(r, y)| (r * size, y * size));
    lathe(m, at, 6, &tie, 0., &|_, _| tone(0x6a5236));
}
/// A bar along x with a cross cut in z and y.
pub fn bar(m: &mut Mason, shape: &[Vec2], (from, to): (f32, f32), color: Vec3) {
    let ring = |x: f32| shape.iter().map(|p| vec3(x, p.y, p.x)).collect::<Vec<_>>();
    m.solid(&ring(from), &ring(to), color, 0.);
}
/// A wheel with a rim, a hub and spokes that stands along x, from z forward.
pub fn spoked(m: &mut Mason, at: Vec3, r: f32, wide: f32, spokes: usize) {
    let n = 12;
    let p = |i: usize, r: f32, z: f32| {
        let d = Vec2::from_angle(TAU * i as f32 / n as f32) * r;
        at + vec3(d.x, d.y, z)
    };
    let (wood, iron) = (tone(WOOD), tone(IRON) * 1.3);
    let inner = r * 0.78;
    for i in 0..n {
        let k = i + 1;
        let color = m.tint(wood, 0.07);
        let mid = (p(i, (r + inner) / 2., wide / 2.) + p(k, (r + inner) / 2., wide / 2.)) / 2.;
        for z in [0., wide] {
            m.face(
                &[p(i, inner, z), p(k, inner, z), p(k, r, z), p(i, r, z)],
                mid,
                color,
                0.,
            );
        }
        m.face(
            &[p(i, r, 0.), p(k, r, 0.), p(k, r, wide), p(i, r, wide)],
            mid,
            iron,
            0.,
        );
        let hole = [
            p(i, inner, 0.),
            p(k, inner, 0.),
            p(k, inner, wide),
            p(i, inner, wide),
        ];
        m.face(&hole, mid, color * 0.8, 0.);
    }
    for i in 0..spokes {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.3) / spokes as f32);
        let side = d.perp() * r * 0.055;
        let ring = |z: f32| {
            [
                d * r * 0.1 - side,
                d * inner * 1.02 - side,
                d * inner * 1.02 + side,
                d * r * 0.1 + side,
            ]
            .map(|q| at + q.extend(z))
        };
        let color = m.tint(wood * 1.12, 0.06);
        m.solid(&ring(wide * 0.25), &ring(wide * 0.75), color, 0.);
    }
    let axle = at + Vec3::Z * wide / 2.;
    m.log(
        axle - Vec3::Z * wide * 0.9,
        axle + Vec3::Z * wide * 0.9,
        r * 0.19,
        tone(DARK),
        iron,
    );
}
/// Cloth over a grid of `nu` by `nv` fields, seen from the side that `out` points to.
pub fn cloth(
    m: &mut Mason,
    (nu, nv): (usize, usize),
    out: Vec3,
    at: &dyn Fn(f32, f32) -> Vec3,
    paint: &dyn Fn(f32, f32) -> Vec3,
) {
    let e = 0.03;
    let corner = |i: usize, k: usize, color: Vec3| {
        let (u, v) = (i as f32 / nu as f32, k as f32 / nv as f32);
        let n = (at(u + e, v) - at(u - e, v)).cross(at(u, v + e) - at(u, v - e));
        let n = n.normalize_or(out);
        (at(u, v), if n.dot(out) < 0. { -n } else { n }, color)
    };
    for i in 0..nu {
        for k in 0..nv {
            let (u, v) = ((i as f32 + 0.5) / nu as f32, (k as f32 + 0.5) / nv as f32);
            let color = paint(u, v);
            m.skin(
                &[(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)].map(|(i, k)| corner(i, k, color)),
            );
        }
    }
}
/// Round things in a heap: fruit, bread, roots.
pub fn goods(m: &mut Mason, (low, high): (Vec2, Vec2), y: f32, r: f32, color: Vec3) {
    let step = r * 1.75;
    let n = ((high - low) / step).max(Vec2::ONE).floor();
    for i in 0..n.x as usize {
        for k in 0..n.y as usize {
            let p = low + (vec2(i as f32, k as f32) + 0.5) * (high - low) / n;
            let up = m.random(0., r * 0.6);
            let at = vec3(p.x + m.random(-0.2, 0.2) * r, y + up, p.y);
            let color = m.tint(color, 0.13);
            let rows = [(0.7, 0.2), (1., 0.8), (0.62, 1.45), (0.12, 1.6)];
            let rows = rows.map(|(a, b)| (a * r, b * r));
            lathe(m, at, 6, &rows, 0.05, &|row, _| {
                color * (0.92 + 0.06 * row as f32)
            });
        }
    }
}
