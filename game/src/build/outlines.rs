//! Where bodies and shots meet a prop.
//!
//! The solids come from the meshes, so a wider foot would push whoever stands beside it, also in a
//! saved world, and could close a narrow way. This table holds the solids, whatever the shape.
use super::{
    crafts::Craft,
    props::Kind::{self, *},
    shape::{Corner, Mesh},
};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// The points of an outline as x and z round the middle of the prop, its bottom and its top.
pub type Ring = (&'static [(f32, f32)], f32, f32);

/// One ring for each part that stops bodies by itself. Empty for what has no fixed outline.
pub fn of(kind: Kind) -> &'static [Ring] {
    match kind {
        Table => &[(
            &[(-1., -0.45), (1., -0.45), (1., 0.435), (-1., 0.435)],
            0.,
            0.82,
        )],
        Bench => &[(
            &[(-0.9, -0.17), (0.9, -0.17), (0.9, 0.17), (-0.9, 0.17)],
            0.,
            0.65,
        )],
        Chair => &[(
            &[(-0.24, -0.26), (0.24, -0.26), (0.24, 0.24), (-0.24, 0.24)],
            0.,
            1.08,
        )],
        Stool => &[(
            &[
                (-0.2, 0.),
                (-0.1247, -0.1564),
                (0.0445, -0.195),
                (0.1802, -0.0868),
                (0.1802, 0.0868),
                (0.0445, 0.195),
                (-0.1247, 0.1564),
            ],
            0.,
            0.65,
        )],
        Counter => &[(
            &[(-1.5, -0.45), (1.5, -0.45), (1.5, 0.45), (-1.5, 0.45)],
            0.,
            1.11,
        )],
        Shelf => &[(
            &[(-1., -0.0012), (1., -0.0012), (1., 0.4), (-1., 0.4)],
            0.,
            2.,
        )],
        Bed(_) => &[(
            &[(-0.6, -1.1), (0.6, -1.1), (0.6, 1.2), (-0.6, 1.2)],
            0.,
            1.,
        )],
        Barrel => &[(
            &[
                (-0.3709, 0.1205),
                (-0.3709, -0.1205),
                (-0.2292, -0.3155),
                (0., -0.39),
                (0.2292, -0.3155),
                (0.3709, -0.1205),
                (0.3709, 0.1205),
                (0.2292, 0.3155),
                (0., 0.39),
                (-0.2292, 0.3155),
            ],
            0.,
            0.86,
        )],
        Crate => &[(
            &[(-0.43, -0.43), (0.43, -0.43), (0.43, 0.43), (-0.43, 0.43)],
            0.,
            0.7,
        )],
        Sack => &[(
            &[
                (-0.28, 0.),
                (-0.1746, -0.2189),
                (0.0623, -0.273),
                (0.2523, -0.1215),
                (0.2523, 0.1215),
                (0.0623, 0.273),
                (-0.1746, 0.2189),
            ],
            0.,
            0.65,
        )],
        Chest => &[(
            &[
                (-0.52, -0.32),
                (-0.37, -0.34),
                (0.37, -0.34),
                (0.52, -0.32),
                (0.52, 0.32),
                (0.37, 0.34),
                (-0.37, 0.34),
                (-0.52, 0.32),
            ],
            0.,
            0.66,
        )],
        Lantern => &[(
            &[
                (-0.2338, 0.135),
                (-0.2338, -0.135),
                (0., -0.27),
                (0.2338, -0.135),
                (0.2338, 0.135),
                (0., 0.27),
            ],
            0.,
            1.05,
        )],
        Hearth => &[(
            &[
                (-1.3, 0.),
                (-1.2085, -0.0076),
                (-1.1992, -0.0081),
                (1.1858, -0.0147),
                (1.3, 0.),
                (1.3, 1.4),
                (-1.3, 1.4),
            ],
            -0.009,
            1.8,
        )],
        Campfire => &[(
            &[
                (-0.7672, -0.085),
                (-0.5856, -0.5234),
                (-0.4384, -0.6084),
                (0., -0.79),
                (0.4384, -0.6084),
                (0.5856, -0.5234),
                (0.7672, -0.085),
                (0.7672, 0.085),
                (0.5856, 0.5234),
                (0.4384, 0.6084),
                (0., 0.79),
                (-0.4384, 0.6084),
                (-0.5856, 0.5234),
                (-0.7672, 0.085),
            ],
            0.,
            1.,
        )],
        Well => &[(
            &[
                (-1.14, -0.09),
                (-1.0893, -0.2931),
                (-1.0565, -0.405),
                (-0.7196, -0.8679),
                (-0.6125, -0.9383),
                (-0.0752, -1.1253),
                (-0.0696, -1.1265),
                (-0.0651, -1.1272),
                (0.0655, -1.1291),
                (0.6141, -0.9504),
                (0.7015, -0.8602),
                (1.0459, -0.4154),
                (1.0925, -0.2652),
                (1.14, -0.09),
                (1.14, 0.09),
                (1.087, 0.2848),
                (1.04, 0.3947),
                (1.0288, 0.4139),
                (0.7173, 0.8537),
                (0.6039, 0.9413),
                (0.0697, 1.1287),
                (-0.07, 1.1224),
                (-0.0779, 1.1214),
                (-0.6083, 0.9498),
                (-0.7004, 0.873),
                (-1.0556, 0.4045),
                (-1.0905, 0.2868),
                (-1.14, 0.09),
            ],
            -0.009,
            2.4,
        )],
        Fence => &[(
            &[
                (-0.015, -0.065),
                (2.015, -0.065),
                (2.015, 0.065),
                (-0.015, 0.065),
            ],
            0.,
            1.02,
        )],
        Anvil => &[(
            &[
                (-0.38, -0.14),
                (-0.1621, -0.2033),
                (0.0579, -0.2535),
                (0.38, -0.14),
                (0.38, 0.14),
                (0.0579, 0.2535),
                (-0.1621, 0.2033),
                (-0.38, 0.14),
            ],
            0.,
            0.79,
        )],
        Cart => &[
            (
                &[
                    (-2.4108, -0.445),
                    (-1.1, -0.6),
                    (1.1, -0.6),
                    (1.1, 0.6),
                    (-1.1, 0.6),
                    (-2.4108, 0.445),
                ],
                0.256,
                1.1,
            ),
            (
                &[(-0.45, -0.72), (0.65, -0.72), (0.65, -0.63), (-0.45, -0.63)],
                0.027,
                1.073,
            ),
            (
                &[(-0.45, 0.64), (0.65, 0.64), (0.65, 0.73), (-0.45, 0.73)],
                0.027,
                1.073,
            ),
        ],
        Stall(_) => &[
            (
                &[
                    (-1.67, -0.57),
                    (-1.53, -0.57),
                    (-1.53, -0.43),
                    (-1.67, -0.43),
                ],
                0.,
                2.7,
            ),
            (
                &[(-1.67, 1.35), (-1.53, 1.35), (-1.53, 1.49), (-1.67, 1.49)],
                0.,
                2.1,
            ),
            (
                &[(-1.6, 0.3), (1.6, 0.3), (1.6, 1.3), (-1.6, 1.3)],
                0.,
                1.47,
            ),
            (
                &[(1.53, -0.57), (1.67, -0.57), (1.67, -0.43), (1.53, -0.43)],
                0.,
                2.7,
            ),
            (
                &[(1.53, 1.35), (1.67, 1.35), (1.67, 1.49), (1.53, 1.49)],
                0.,
                2.1,
            ),
        ],
        _ => &[],
    }
}
/// Crafts have their outline in `Craft::solid`, but how high they stop shots is up to the mesh.
fn tall(kind: Kind) -> Option<f32> {
    match kind {
        Table | Chair | Counter | Bed(_) | Barrel | Crate | Chest | Lantern | Fence | Anvil
        | Cart => Some(of(kind)[0].2),
        Kind::Craft(craft) => Some(match craft {
            Craft::Orecart => 1.049,
            Craft::Altar => 0.984,
            Craft::Cross => 1.152,
            Craft::Drying => 2.,
            Craft::Furnace => 2.995,
            Craft::Grave => 0.954,
            Craft::Hay => 1.184,
            Craft::Sawbench => 1.24,
            Craft::Stack => 10.59,
            _ => return None,
        }),
        _ => None,
    }
}
/// How far a place is outside a ring. Less than 0 inside.
pub fn outside(ring: &[(f32, f32)], p: Vec2) -> f32 {
    let edge = |i: usize| {
        let (a, b) = (Vec2::from(ring[i]), Vec2::from(ring[(i + 1) % ring.len()]));
        (a - b).perp().normalize().dot(p - a)
    };
    (0..ring.len()).map(edge).fold(f32::MIN, f32::max)
}
fn bounds(points: impl Iterator<Item = Vec2>) -> (Vec2, Vec2) {
    points.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p)))
}
/// What is higher hangs over the heads.
pub const OVER: f32 = 1.7;

/// Brings a finished mesh to its height and into its rings, and gives it edges without any area
/// along them. Nobody sees these, but with them the solid is the ring and not what the shape left.
pub fn fit(kind: Kind, mesh: &mut Mesh) {
    if let Some(tall) = tall(kind) {
        let high = mesh.corners.iter().map(|c| c.position[1]);
        let k = tall / high.fold(0., f32::max);
        for c in &mut mesh.corners {
            c.position[1] *= k;
        }
    }
    let rings = of(kind);
    let low = |c: &&mut Corner| c.position[1] < OVER;
    if let [(ring, ..)] = rings {
        let (a, b) = bounds(ring.iter().map(|p| Vec2::from(*p)));
        let (from, to) = bounds(
            mesh.corners
                .iter_mut()
                .filter(low)
                .map(|c| Vec3::from(c.position).xz()),
        );
        for c in &mut mesh.corners {
            let p = a + (Vec3::from(c.position).xz() - from) * (b - a) / (to - from);
            c.position = [p.x, c.position[1], p.y];
        }
    }
    for c in mesh.corners.iter_mut().filter(low) {
        let p = Vec3::from(c.position).xz();
        let out = |r: &Ring| outside(r.0, p);
        let Some((ring, bottom, _)) = rings.iter().min_by(|a, b| out(a).total_cmp(&out(b))) else {
            return;
        };
        let (a, b) = bounds(ring.iter().map(|p| Vec2::from(*p)));
        let middle = (a + b) / 2.;
        let mut p = p - middle;
        for (i, &a) in ring.iter().enumerate() {
            let (a, b) = (Vec2::from(a), Vec2::from(ring[(i + 1) % ring.len()]));
            let out = (a - b).perp();
            p *= (out.dot(a - middle) / out.dot(p).max(1e-6)).min(1.);
        }
        let p = p + middle;
        c.position = [p.x, c.position[1].max(*bottom), p.y];
    }
    for (ring, bottom, top) in rings {
        let first = mesh.corners.len() as u32;
        let n = ring.len() as u32;
        let mut add = |(x, z): (f32, f32), y: f32| {
            mesh.corners.push(Corner {
                position: [x, y, z],
                ..mesh.corners[0]
            });
        };
        ring.iter().for_each(|p| add(*p, *bottom));
        add(ring[0], *top);
        for i in 1..=n {
            mesh.indices
                .extend([first + i - 1, first + i % n, first + i % n]);
        }
        mesh.indices.extend([first, first + n, first + n]);
    }
}
