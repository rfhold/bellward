use super::{geometry::*, *};
use crate::valley::*;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub fn grain() -> Image {
    const SIZE: usize = 512;
    let mut rng = Dice(3958);
    let mut values = vec![0.; SIZE * SIZE];
    for (n, m, amount) in [
        (6, 7, 0.25),
        (18, 24, 0.24),
        (29, 96, 0.21),
        (76, 192, 0.14),
        (324, 384, 0.09),
    ] {
        let lattice: Vec<_> = (0..n * m).map(|_| rng.range(-1., 1.)).collect();
        let at = |i: usize, j: usize| lattice[(i % n) + (j % m) * n];
        for (k, x) in values.iter_mut().enumerate() {
            let u = (k % SIZE) as f32 * n as f32 / SIZE as f32;
            let v = (k / SIZE) as f32 * m as f32 / SIZE as f32;
            let (i, j) = (u as usize, v as usize);
            let row = |j| at(i, j).lerp(at(i + 1, j), u.fract());
            *x += amount * row(j).lerp(row(j + 1), v.fract());
        }
    }
    // Short dry-brush marks in clusters; wrap them across the texture seam.
    for _ in 0..740 {
        let x = rng.pick(SIZE);
        let y = rng.pick(SIZE);
        let ink = rng.range(-0.38, 0.32);
        for _ in 0..rng.pick(6) + 2 {
            let u = x + rng.pick(17);
            let v = y + rng.pick(10);
            let width = rng.pick(10) + 2;
            for i in 0..width {
                let k = (u + i) % SIZE + ((v + i / 6) % SIZE) * SIZE;
                let amount = ink * (1. - i as f32 / width as f32);
                values[k] += amount;
                values[(k + SIZE) % (SIZE * SIZE)] += amount * 0.58;
            }
        }
    }
    let pixels = values
        .into_iter()
        .flat_map(|t| {
            let tone = 224. + t * 66. + (t * 6.).round() * 4.;
            let channel = |t: f32| t.clamp(138., 255.) as u8;
            [
                channel(tone + t * 15.),
                channel(tone),
                channel(tone - t * 10.),
                255,
            ]
        })
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

#[derive(Component)]
pub struct Landscape(Kind);

#[derive(Clone, Copy)]
enum Kind {
    Tile(Vec2),
    Town,
    Mountain,
}

#[derive(Default)]
pub struct Built {
    seed: Option<u64>,
    scars: Vec<(Vec2, f32)>,
    cuts: Vec<u16>,
    bridges: [bool; 3],
    wrecked: Vec<bool>,
}

pub fn landscape(
    // Reuse one allocator arena for the large vertex buffers on every reroll.
    _main_thread: bevy::ecs::system::NonSendMarker,
    mut commands: Commands,
    game: Res<Game>,
    library: Res<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    old: Query<(Entity, &Landscape)>,
    mut built: Local<Built>,
) {
    let v = &game.valley;
    let all = built.seed != Some(v.seed);
    let town_changed = built.wrecked != v.wrecked;
    if !all
        && !town_changed
        && built.bridges == v.bridges_down
        && built.scars == game.fort.scars
        && built.cuts == v.cuts
    {
        return;
    }
    built.seed = Some(v.seed);
    let mut changes: Vec<_> = built
        .scars
        .iter()
        .filter(|s| !game.fort.scars.contains(s))
        .chain(game.fort.scars.iter().filter(|s| !built.scars.contains(s)))
        .copied()
        .collect();
    if built.cuts != v.cuts {
        for (&i, other) in built
            .cuts
            .iter()
            .map(|i| (i, &v.cuts))
            .chain(v.cuts.iter().map(|i| (i, &built.cuts)))
        {
            if other.binary_search(&i).is_err() {
                changes.push((position(i as usize), 4.));
            }
        }
    }
    for (i, &z) in v.bridges.iter().enumerate() {
        if built.bridges[i] != v.bridges_down[i] {
            changes.push((vec2(v.river(z), z), 8.));
        }
    }
    built.bridges = v.bridges_down;
    built.cuts.clone_from(&v.cuts);
    built.wrecked.clone_from(&v.wrecked);
    built.scars.clone_from(&game.fort.scars);
    let dirty = |kind: Kind| {
        all || match kind {
            Kind::Tile(center) => changes
                .iter()
                .any(|&(p, r)| (center - p).abs().max_element() <= 17. + r),
            Kind::Town => {
                town_changed
                    || changes
                        .iter()
                        .any(|&(p, r)| p.abs().max_element() <= 11. + r)
            }
            Kind::Mountain => false,
        }
    };
    for (e, l) in &old {
        if dirty(l.0) {
            commands.entity(e).despawn();
        }
    }
    let mut spawn = |kind, batch: Geometry| {
        let uv: Vec<_> = batch
            .points
            .iter()
            .map(|&[x, y, z]| {
                [
                    (x + z * 0.31 + y * 0.5) * 0.128,
                    (z - x * 0.31 + y * 0.84) * 0.128,
                ]
            })
            .collect();
        commands.spawn((
            Landscape(kind),
            Mesh3d(
                meshes.add(
                    batch
                        .finish()
                        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv),
                ),
            ),
            MeshMaterial3d(library.terrain.clone()),
        ));
    };
    for row in (0..SIDE - 1).step_by(32) {
        for col in (0..SIDE - 1).step_by(32) {
            let kind = Kind::Tile(position(col + row * SIDE) + Vec2::splat(16.));
            if !dirty(kind) {
                continue;
            }
            let mut batch = Geometry::default();
            for j in row..row + 32 {
                for i in col..col + 32 {
                    let k = i + j * SIDE;
                    let mut rng = Dice(v.seed ^ (k as u64).wrapping_mul(0x9e3779b97f4a7c15));
                    terrain(&mut batch, v, k, &mut rng);
                    if v.cells[k].cliff || v.disturbed_soil(position(k)) < 0.04 {
                        scatter(&mut batch, v, position(k), &mut rng);
                    }
                }
            }
            spawn(kind, batch);
        }
    }
    if !dirty(Kind::Town) {
        return;
    }
    let mut rng = Dice(v.seed ^ 0x9912);
    let mut town = Geometry::default();
    courtyard(&mut town, &mut rng, v);
    for (i, plot) in v.plots.iter().enumerate() {
        if v.wrecked[i] || plot.p.length() < 10. {
            continue;
        }
        let p = v.at(plot.p);
        town.block(
            p - Vec3::Y * 0.4,
            ground(plot.half * 1.7, 0.84),
            rgb(0xa59584),
        );
    }
    spawn(Kind::Town, town);
    if !all {
        return;
    }
    for axis in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
        let mut mountains = Geometry::default();
        for i in -50..=50 {
            let p = axis * EDGE + axis.perp() * i as f32 * 3.;
            let a = v.at(p);
            let b = v.at(p + axis.perp() * 3.);
            let away = ground(axis * 55., -2.);
            mountains.quad(a, b, b + away, a + away, rgb(0x566c62));
            let paint = [0x716c68, 0x949088, 0x848380, 0x9a9a8c][rng.pick(4)];
            mountains.stone(
                a + ground(axis * 1.7, -0.6),
                Vec3::new(2.6, rng.range(1.35, 3.2), 2.8),
                5,
                rgb(paint),
            );
            if i % 2 == 0 {
                let height = rng.range(6., 15.);
                let pos = a + ground(axis * rng.range(10., 18.), -2.5);
                mountains.stone(
                    pos,
                    Vec3::new(9., height, 9.),
                    5,
                    rgb([0x5d6d80, 0x758193, 0x465975][rng.pick(3)]),
                );
                mountains.stone(
                    pos + ground(axis * 19., -3.),
                    Vec3::new(15., height + 12., 15.),
                    5,
                    rgb(0x536783),
                );
            }
        }
        spawn(Kind::Mountain, mountains);
    }
}

fn mix(a: Paint, b: Paint, t: f32) -> Paint {
    Vec4::from(a)
        .lerp(Vec4::from(b), t.clamp(0., 1.))
        .to_array()
}

fn surface(v: &Valley, q: Vec3, edge: f32) -> Paint {
    let p = q.xz();
    let bank = v.bank(p);
    let swirl = (p.y * 0.34 + v.phase).cos();
    let patch = (p.x * 0.32 + v.phase + swirl).sin() * 0.24
        + (p.x * 0.63 - p.y * 0.33).sin() * 0.16
        + (p.y * 0.18 + p.x * 0.14).cos() * 0.22;
    let meadow = mix(rgb(0x447653), rgb(0x99ad48), 0.55 + patch);
    let field = mix(
        meadow,
        rgb(0x456b54),
        q.y * 0.07 + (4. - bank).max(0.) * 0.14,
    );
    if bank > 2.5 && edge > 0.5 {
        return field;
    }
    let dust = mix(rgb(0xb6774d), rgb(0xe1b57b), 0.69 + patch);
    let shoulder = mix(rgb(0x907041), dust, -edge + 0.16);
    let track = mix(shoulder, field, (edge + 0.21) * 1.46);
    if bank < 2.5 {
        let wet = mix(rgb(0x846951), rgb(0xd5b782), bank * 1.42);
        mix(wet, track, bank - 0.84 + patch)
    } else {
        track
    }
}

fn terrain(batch: &mut Geometry, v: &Valley, k: usize, rng: &mut Dice) {
    let p = position(k);
    let vert = |i| {
        let c: Cell = v.cells[i];
        let q = position(i);
        let edge = c.road - 1.98 - 0.33 * (q.x * 0.9 + q.y * 0.52).sin()
            + 0.18 * (q.x * 1.37 - q.y * 1.67 + v.phase).cos();
        (ground(q, c.y), edge)
    };
    let corners = [k, k + 1, k + SIDE, k + SIDE + 1].map(vert);
    let bank = v.bank(p);
    let colors = corners.map(|(q, edge)| surface(v, q, edge));
    for ids in [[0, 2, 1], [3, 1, 2]] {
        let tri = ids.map(|i| corners[i]);
        let [(u, _), (w, _), (t, _)] = tri;
        let slope = (w - u).cross(t - u).normalize().y;
        let f = rng.range(0.972, 1.028);
        let begin = batch.points.len();
        let scar = tri.map(|(q, _)| (q, v.disturbed_soil(q.xz())));
        let disturbed = scar.iter().any(|&(_, d)| d > 0.005);
        if disturbed {
            // Keep the original collision triangle and interpolate through the burnt soil.
            batch.tri(u, w, t, colors[0]);
            for (j, &(q, depth)) in scar.iter().enumerate() {
                let mottling = 0.84 + 0.17 * (q.x * 5.67 + q.z * 3.41).sin();
                let dirt = mix(rgb(0xb68355), rgb(0x483338), depth * 2.4 * mottling);
                let base = mix(colors[ids[j]], shade(dirt, mottling), depth * 7.);
                batch.colors[begin + j] = shade(base, f);
            }
            if scar.iter().any(|&(_, d)| (0.03..0.39).contains(&d)) {
                let mut chips = Dice(rng.next());
                for _ in 0..chips.pick(4) + 2 {
                    let a = u
                        .lerp(w, chips.range(0., 1.))
                        .lerp(t, chips.range(0., 0.87));
                    let scale = chips.range(0.038, 0.175);
                    let color = shade(
                        rgb(if chips.pick(3) == 0 {
                            0x624d40
                        } else {
                            0x99775b
                        }),
                        chips.range(0.67, 1.26),
                    );
                    batch.stone(a, vec3(scale, 0.61 * scale, scale * 0.84), 6, color);
                }
            }
        } else if slope < 0.8 {
            batch.tri(
                u,
                w,
                t,
                shade(
                    rgb(if slope > 0.5 { 0xb1ad9e } else { 0x858a89 }),
                    rng.range(0.84, 1.1),
                ),
            );
        } else {
            batch.tri(u, w, t, colors[0]);
            batch.colors[begin..].copy_from_slice(&ids.map(|i| shade(colors[i], f)));
        }
        if slope > 0.8 || disturbed {
            for i in begin..begin + 3 {
                let q = Vec3::from(batch.points[i]).xz();
                let dx = v.height(q - Vec2::X * 0.63) - v.height(q + Vec2::X * 0.63);
                let dz = v.height(q - Vec2::Y * 0.63) - v.height(q + Vec2::Y * 0.63);
                batch.normals[i] = vec3(dx, 1.26, dz).normalize().to_array();
            }
        }
        if bank < 1.94 {
            river(batch, v, tri.map(|(q, _)| q), rng);
        } else if slope > 0.96
            && tri.iter().any(|(_, d)| *d < 0.)
            && !scar.iter().any(|(_, d)| *d > 0.01)
            && (p.x.abs() > 8. || p.y > 4. || p.y < -6.)
        {
            let wheel = tri.map(|(q, _)| {
                (
                    q.xz(),
                    v.cell(q.xz()).road - 0.92 + 0.1 * (q.x * 0.68 + q.z * 0.53).cos(),
                )
            });
            if let Some([a, b]) = contour(wheel) {
                let wear = |p: Vec2| {
                    (0.52
                        + 0.46 * (p.x * 0.81 + p.y * 0.62).sin()
                        + 0.3 * (p.x * 1.11 - p.y * 1.42).cos())
                    .clamp(0., 1.)
                };
                let side = (b - a).normalize().perp();
                let da = side * (0.014 + 0.092 * wear(a));
                let db = side * (0.014 + 0.092 * wear(b));
                let paint = shade(rgb(0xb98056), rng.range(0.99, 1.22));
                let at = |q| ground(q, v.height(q) + 0.006);
                batch.quad(at(a - da), at(a + da), at(b + db), at(b - db), paint);
            }
        }
    }
}

fn contour(tri: [(Vec2, f32); 3]) -> Option<[Vec2; 2]> {
    let mut hits = (0..3).filter_map(|i| {
        let (a, da) = tri[i];
        let (b, db) = tri[(i + 1) % 3];
        ((da > 0.) != (db > 0.)).then(|| a.lerp(b, da / (da - db)))
    });
    let span = [hits.next()?, hits.next()?];
    (span[0].distance_squared(span[1]) > 0.001).then_some(span)
}

fn river(out: &mut Geometry, v: &Valley, tri: [Vec3; 3], rng: &mut Dice) {
    const WATER: f32 = -0.048;
    if tri.iter().all(|q| v.bank(q.xz()) > 0.01) {
        return;
    }
    let [a, b, c] = tri.map(|q| ground(q.xz(), WATER));
    let colors = tri.map(|q| {
        let ripple = (q.z * 1.93 + (q.x * 1.27).sin()).sin();
        let channel = -v.bank(q.xz()) + 0.31 * ripple;
        let deep = mix(rgb(0x239998), rgb(0x185578), (channel - 1.) / 3.2);
        let depth = (WATER - q.y) * 2.7 + channel * 0.14;
        shade(mix(rgb(0x8ad4bc), deep, depth), 1. + ripple * 0.08)
    });
    let start = out.points.len();
    out.tri(a, b, c, colors[0]);
    out.colors[start..].copy_from_slice(&colors);
    if let Some([a, b]) = contour(tri.map(|q| (q.xz(), q.y - WATER))) {
        let side = (b - a).normalize().perp();
        let pos = |q| ground(q, WATER + 0.005);
        let width = rng.range(0.046, 0.16);
        let mid = a.lerp(b, rng.range(0.35, 0.72));
        out.quad(
            pos(a),
            pos(mid + side * width),
            pos(b),
            pos(mid - side * width),
            rgb(0xc1edd6),
        );
        for _ in 0..rng.pick(4) {
            let center = mid + rng.offset(0.28);
            let along = side.perp() * rng.range(0.05, 0.17);
            let across = side * rng.range(0.014, 0.042);
            diamond(
                out,
                pos(center),
                ground(along, 0.),
                ground(across, 0.),
                rgb(0xa8e2d0),
            );
        }
    }
}

fn scatter(out: &mut Geometry, v: &Valley, p: Vec2, rng: &mut Dice) {
    if rng.pick(3) == 0 {
        return;
    }
    let p = p + rng.offset(0.49);
    let pos = ground(p, v.height(p));
    let c = v.cell(p);
    if p.x.abs() < 8.8 && p.y > -8. && p.y < 4.9 {
        return;
    }
    if v.bridge(p) {
        return;
    }
    if c.cliff {
        let size = rng.range(0.35, 0.78);
        out.stone(
            pos,
            Vec3::new(1., 1.26, 1.) * size,
            5,
            rgb([0x989691, 0xbeb7a4, 0x979ca2][rng.pick(3)]),
        );
    } else if v.bank(p).abs() < 1.15 && c.road > 2.5 {
        if rng.pick(3) == 0 {
            let size = rng.range(0.13, 0.45);
            for scale in [1., 0.57, 0.31] {
                let q = p + rng.offset(size);
                let rock = rgb([0x786e65, 0xa39380, 0x9a9284][rng.pick(3)]);
                out.stone(
                    ground(q, v.height(q)),
                    vec3(1.24, 0.65, 0.95) * size * scale,
                    5,
                    rock,
                );
            }
        } else {
            for _ in 0..rng.pick(4) + 2 {
                let q = pos + ground(rng.offset(0.33), -0.21);
                let tip = q + ground(rng.offset(0.24), rng.range(0.61, 1.14));
                out.taper(
                    q,
                    tip,
                    [0.056, 0.014],
                    3,
                    rgb([0x7a9441, 0x8ba938, 0x576f2a][rng.pick(3)]),
                );
                if rng.pick(3) == 0 {
                    out.taper(tip, tip + Vec3::Y * 0.2, [0.043, 0.037], 4, rgb(0x994f29));
                }
            }
        }
    } else if c.road > 2.35 && v.bank(p) > 1.3 {
        let choice = rng.pick(15);
        if choice < 2 && rng.pick(3) == 0 {
            let size = rng.range(0.24, 0.68);
            let pal = if choice == 0 {
                [0x8aae42, 0x668d3c, 0x759c30]
            } else {
                [0xc4bc9a, 0x9c9c8d, 0xadae97]
            };
            for _ in 0..rng.pick(3) + 2 {
                let q = p + rng.offset(size);
                out.stone(
                    v.at(q),
                    Vec3::new(1., if choice == 0 { 1.1 } else { 0.7 }, 0.87)
                        * size
                        * rng.range(0.37, 1.),
                    5,
                    rgb(pal[rng.pick(3)]),
                );
            }
        } else if choice == 14 || (c.road < 3.4 && rng.pick(3) == 0) {
            rosette(out, pos, rng);
        } else {
            let flower = [0xffebaa, 0xe5b53b, 0xf6f3da, 0x9487d1][rng.pick(4)];
            let green = rgb([0x46633b, 0x658535, 0x7f9c38, 0x95a546][rng.pick(4)]);
            for blade in 0..5 {
                let q = p + rng.offset(0.27);
                let s = v.at(q) - Vec3::Y * 0.016;
                let t = s + ground(rng.offset(0.17) + Vec2::X * 0.07, rng.range(0.11, 0.33));
                let axis =
                    ground(Vec2::from_angle(rng.range(0., std::f32::consts::TAU)), 0.) * 0.035;
                let color = shade(green, rng.range(0.88, 1.23));
                let start = out.points.len();
                let mid = s.lerp(t, 0.52) + Vec3::Y * 0.057;
                out.quad(
                    s + axis,
                    s - axis,
                    mid - axis * 0.66,
                    mid + axis * 0.66,
                    color,
                );
                out.colors[start..start + 2].fill(shade(color, 0.47));
                out.tri(mid + axis * 0.66, mid - axis * 0.66, t, shade(color, 1.16));
                out.colors[start + 6] = mix(color, rgb(0xd4d467), 0.64);
                for n in out.normals.iter_mut().rev().take(7) {
                    *n = Vec3::Y.to_array()
                }
                let k = out.indices.len() - 9;
                for j in (k..k + 9).rev() {
                    out.indices.push(out.indices[j]);
                }
                if choice == 2 && blade < 3 {
                    let petals = rgb(flower);
                    for i in 0..5 {
                        let axis = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 5.);
                        let side = ground(axis.perp() * 0.031, 0.);
                        let mid = t + ground(axis * 0.048, 0.019);
                        out.quad(
                            t,
                            mid + side,
                            t + ground(axis * 0.078, 0.024),
                            mid - side,
                            petals,
                        );
                    }
                    diamond(
                        out,
                        t + Vec3::Y * 0.017,
                        Vec3::Z * 0.034,
                        Vec3::X * 0.034,
                        rgb(0xe79e35),
                    );
                }
            }
        }
    } else if c.road <= 2.35 && v.bank(p) > 0.4 && rng.pick(2) == 0 {
        for _ in 0..rng.pick(4) + 2 {
            let q = p + rng.offset(0.35);
            let size = rng.range(0.031, 0.142);
            let paint = rgb([0xad7648, 0xc99866, 0xeec695, 0xac916e][rng.pick(4)]);
            let u = Vec2::from_angle(rng.range(-0.6, 0.6)) * size;
            let w = u.perp() * rng.range(0.34, 0.78);
            let mid = v.at(q) + Vec3::Y * 0.23 * size;
            let [a, b, c, d] = [-u, w, u, -w].map(|offset| v.at(q + offset));
            out.tri(a, b, mid, paint);
            out.tri(b, c, mid, shade(paint, 0.83));
            out.tri(c, d, mid, shade(paint, 0.73));
            out.tri(d, a, mid, shade(paint, 1.12));
        }
    }
}

pub(super) fn bridge() -> Geometry {
    let mut out = Geometry::default();
    let mut rng = Dice(0x98b2);
    for i in 0..30 {
        let x = i as f32 * 0.5 - 7.25;
        let color = shade(rgb(0xb67c49), rng.range(0.82, 1.14));
        let split = rng.range(-0.74, 0.74);
        for side in [-1., 1.] {
            let end = side * rng.range(2.03, 2.1);
            out.block(
                vec3(x, 0.328, (split + end) * 0.5),
                vec3(0.487, 0.2, (end - split).abs() - 0.002),
                color,
            );
        }
    }
    for side in [-1., 1.] {
        let q = Vec2::Y * 1.99 * side;
        for i in 0..6 {
            out.block(
                ground(q + Vec2::X * (i as f32 * 2.5 - 6.25), 0.18),
                vec3(2.495, 0.23, 0.34),
                rgb(0x815132),
            );
        }
        for x in [-6.5, -3., 0., 3., 6.5] {
            let a = ground(q + Vec2::X * x, 0.33);
            out.block(a, Vec3::new(0.27, 1.57, 0.27), rgb(0x83563b));
            out.block(a + Vec3::Y * 0.59, Vec3::new(0.3, 0.16, 0.3), rgb(0xdba344));
        }
    }
    out
}

fn courtyard(out: &mut Geometry, rng: &mut Dice, v: &Valley) {
    let mut z = -4.8;
    while z < 5.7 {
        let depth = rng.range(0.51, 0.78);
        for (left, right, trim) in [
            (-9.3, -2.24, false),
            (-2.24, -1.81, true),
            (-1.81, 1.81, false),
            (1.81, 2.24, true),
            (2.24, 9.3, false),
        ] {
            let mut x = left;
            while x < right - 0.001 {
                let mut width = rng.range(0.62, 1.21);
                if right - x - width < 0.54 {
                    width = right - x;
                }
                let p = vec2(x + width * 0.5, z + depth * 0.5);
                x += width;
                let mut stone = Dice(rng.next());
                let edge = (p.x.abs() - 8.25).max(p.y - 4.72 + 0.012 * p.x * p.x);
                if edge > stone.range(-0.07, 0.78) {
                    continue;
                }
                let half = vec2(width, depth) * 0.5;
                // The unbroken court is level at 0.21. Remove the whole slab if
                // the blast has lowered its center or a corner.
                if [
                    Vec2::ZERO,
                    Vec2::ONE,
                    -Vec2::ONE,
                    vec2(1., -1.),
                    vec2(-1., 1.),
                ]
                .iter()
                .any(|&d| v.height(p + d * half) < 0.202)
                {
                    continue;
                }
                let verge = ((p.x.abs() - 3.6) * 0.19)
                    .max((edge + 1.) * 0.65)
                    .clamp(0., 1.);
                let base = if trim {
                    rgb(0x827976)
                } else {
                    let rock = [0xb6a38e, 0xc2ad94, 0xbba995, 0xb6a798, 0xc5ae95, 0xaca098];
                    mix(
                        rgb(rock[stone.pick(rock.len())]),
                        rgb(0x878675),
                        verge * 0.48,
                    )
                };
                let pos = ground(p, stone.range(0.239, 0.256));
                flagstone(out, &mut stone, pos, half, base, verge);
                if trim {
                    let at = pos + Vec3::Y * 0.003;
                    diamond(
                        out,
                        at,
                        Vec3::Z * (half.y - 0.084),
                        Vec3::X * 0.12,
                        rgb(0xd3a461),
                    );
                    diamond(
                        out,
                        at + Vec3::Y * 0.002,
                        Vec3::Z * (half.y - 0.144),
                        Vec3::X * 0.071,
                        rgb(0x86614a),
                    );
                } else if stone.range(0., 1.) < verge * 0.49 {
                    let root = ground(p + half * vec2(-0.96, 0.94), 0.237);
                    rosette(out, root, &mut stone);
                }
            }
        }
        z += depth;
    }
}

fn diamond(out: &mut Geometry, p: Vec3, u: Vec3, w: Vec3, color: Paint) {
    out.quad(p - u, p - w, p + u, p + w, color);
}

fn flagstone(out: &mut Geometry, rng: &mut Dice, pos: Vec3, half: Vec2, base: Paint, verge: f32) {
    let corners = [vec2(-1., -1.), vec2(-1., 1.), vec2(1., 1.), vec2(1., -1.)];
    let [a, b, c, d] = corners.map(|s| ground(pos.xz() + s * half, 0.215));
    let moss = verge * rng.range(0.08, 1.);
    out.quad(a, b, c, d, mix(rgb(0x77614f), rgb(0x536637), moss));

    // Vary each broken corner independently while keeping the bevel inside its joint.
    let mut rim = [Vec2::ZERO; 8];
    for (i, sign) in corners.into_iter().enumerate() {
        let corner = half - vec2(rng.range(0.026, 0.046), rng.range(0.023, 0.043));
        let chip = if rng.pick(6) == 0 { 0.132 } else { 0.068 };
        let cut = vec2(rng.range(0.019, chip), rng.range(0.017, chip));
        rim[2 * i + i % 2] = sign * (corner - Vec2::X * cut.x);
        rim[2 * i + 1 - i % 2] = sign * (corner - Vec2::Y * cut.y);
    }
    let paint = shade(base, rng.range(0.91, 1.05));
    let top = |q: Vec2| pos + ground(q, 0.);
    let outer = |q: Vec2| ground(pos.xz() + q * (half / (half - Vec2::splat(0.022))), 0.215);
    for i in 0..8 {
        let a = rim[i];
        let b = rim[(i + 1) % 8];
        let start = out.points.len();
        out.tri(pos, top(a), top(b), paint);
        out.colors[start] = shade(paint, 1.075);
        out.colors[start + 1] = shade(paint, rng.range(0.86, 1.));
        out.colors[start + 2] = shade(paint, rng.range(0.86, 1.));
        let lip = shade(paint, rng.range(1.1, 1.34));
        out.quad(top(a), outer(a), outer(b), top(b), lip);
        out.colors[start + 4] = shade(paint, 0.64);
        out.colors[start + 5] = shade(paint, 0.64);
    }
    for _ in 0..rng.pick(4) {
        let p = pos
            + ground(
                vec2(rng.range(-0.62, 0.62), rng.range(-0.56, 0.56)) * half,
                0.002,
            );
        let tint = if rng.pick(3) == 0 { 1.21 } else { 0.74 };
        let u = vec3(0.98, 0., -0.19) * rng.range(0.021, 0.084);
        diamond(
            out,
            p,
            u,
            -Vec3::Z * rng.range(0.009, 0.022),
            shade(paint, tint),
        );
    }
    if rng.pick(7) == 0 {
        let mut a = top(rim[rng.pick(8)]) + Vec3::Y * 0.003;
        for i in 0..3 {
            let b = a.lerp(pos, 0.34) + ground(rng.offset(0.064), 0.001);
            let side =
                ground((b - a).xz().normalize_or_zero().perp(), 0.) * (0.013 - i as f32 * 0.003);
            out.quad(
                a - side,
                a + side,
                b + side * 0.65,
                b - side * 0.65,
                shade(paint, 0.56),
            );
            a = b;
        }
    }
}

fn rosette(out: &mut Geometry, root: Vec3, rng: &mut Dice) {
    for i in 0..7 {
        let axis = Vec2::from_angle(i as f32 * 2.4 + rng.range(-0.3, 0.3));
        let length = rng.range(0.11, 0.28);
        let mid = root + ground(axis * length * 0.48, rng.range(0.048, 0.109));
        let tip = root + ground(axis * length, rng.range(0.038, 0.17));
        let side = ground(axis.perp() * length * 0.24, -0.018);
        let color = rgb([0x567336, 0x84973b, 0x598043, 0x94a541][rng.pick(4)]);
        let start = out.points.len();
        out.quad(root, mid + side, tip, mid - side, color);
        out.colors[start] = shade(color, 0.38);
        out.colors[start + 2] = shade(color, 1.54);
    }
}
