//! Oaks, birches and fruit trees. They share the trunk, the wounds and the fall of the pine in
//! `landscape.rs`; here are their bark, their limbs and their leaves.
use crate::{
    draw::*,
    terrain::{TERRAIN, Tree},
    world::{ground::PALETTE, wild::Crown},
};
use glam::{Vec2, Vec3, vec3};
use std::f32::consts::TAU;

/// What sets one kind of tree apart from a pine: thickness of the trunk, height and bark.
#[derive(Clone, Copy)]
pub(crate) struct Habit {
    pub tree: Tree,
    pub girth: f32,
    pub tall: f32,
    pub bark: [u32; 2],
}
impl Frame {
    /// The kind of tree at a place. Cliffs and the training field have pines only.
    pub(crate) fn habit(&self, at: Vec2) -> Habit {
        let tree = if self.world.wide && TERRAIN.cliff(at).is_none() {
            crate::sim::start::species(at)
        } else {
            Tree::Pine
        };
        let (girth, tall, bark) = match tree {
            Tree::Pine => (1., 1., [0x825e46, 0x725748]),
            Tree::Oak => (1.16, 0.90, [0x5f5146, 0x6d5d4c]),
            Tree::Gold => (0.60, 1.08, [0xa09a8e, 0x8f8a82]),
            Tree::Fruit => (0.60, 0.50, [0x6b5a4c, 0x5f5349]),
        };
        Habit {
            tree,
            girth,
            tall,
            bark,
        }
    }

    pub(crate) fn leaf_crown(&mut self, t: Crown, tree: Tree) {
        let key = t.key;
        let up = t.turn * UP;
        let pick = |n: usize| rand(key + n);
        let leaf = match tree {
            Tree::Gold => [0xb1812f, 0xa06a2b, 0xbd9540][key / 37 % 3],
            Tree::Fruit => [0x53683c, 0x5d6b3b, 0x4a6340][key / 37 % 3],
            _ => [0x465a35, 0x54602f, 0x3d5639][key / 37 % 3],
        };
        let leaf = rgb(leaf)
            .lerp(
                rgb(PALETTE.grass[1]),
                if tree == Tree::Gold { 0.05 } else { 0.14 },
            )
            .lerp(rgb(0x372721), t.charred)
            .lerp(rgb(0xa7d9dc), t.chill.min(1.) * 0.44);
        // Every clump of leaves: height on the trunk, metres out, angle, radius.
        let mut clumps: Vec<(f32, f32, f32, f32)> = vec![];
        let start = key as f32;
        match tree {
            Tree::Gold => {
                let n = 9 + key % 3;
                for i in 0..n {
                    let h = i as f32 / (n - 1) as f32;
                    let out = (0.66 - 0.56 * h) * (0.75 + 0.5 * pick(i * 5));
                    let r = (0.53 - 0.20 * h) * (0.85 + 0.35 * pick(i * 5 + 1));
                    let y = 1.95 + 1.95 * h + 0.2 * (pick(i * 5 + 2) - 0.5);
                    clumps.push((y, out, start + i as f32 * 2.4, r));
                }
            }
            Tree::Fruit => {
                let n = 4 + key % 2;
                for i in 0..n {
                    let a = start + (i as f32 + 0.5 * pick(i * 5)) * TAU / n as f32;
                    let y = 2.45 + 0.75 * pick(i * 5 + 1);
                    clumps.push((
                        y,
                        0.55 + 0.20 * pick(i * 5 + 2),
                        a,
                        0.46 + 0.14 * pick(i * 5 + 3),
                    ));
                }
                clumps.push((3.55, 0.12, start, 0.50));
            }
            _ => {
                // A low ring of uneven boughs with gaps, a second one over it, and a broken top.
                let n = 6 + key % 2;
                for i in 0..n {
                    let a = start + (i as f32 + 0.75 * pick(i * 5)) * TAU / n as f32;
                    let y = 2.15 + 0.95 * pick(i * 5 + 1);
                    let r = 0.46 + 0.34 * pick(i * 5 + 3);
                    clumps.push((y, 1.62 - r + 0.40 * pick(i * 5 + 2), a, r));
                }
                for i in 0..4 {
                    let k = 60 + i * 5;
                    let a = start + 0.5 + (i as f32 + 0.6 * pick(k)) * TAU / 4.;
                    clumps.push((
                        3.05 + 0.6 * pick(k + 1),
                        0.55 + 0.35 * pick(k + 2),
                        a,
                        0.46 + 0.22 * pick(k + 3),
                    ));
                }
                clumps.push((4.05, 0.22, start, 0.42 + 0.14 * pick(90)));
            }
        }
        let wide = t.spread / 1.0;
        let forks = match tree {
            Tree::Gold => 0.45,
            Tree::Fruit => 1.6,
            _ => 1.75,
        };
        for (i, &(y, out, angle, r)) in clumps.iter().enumerate() {
            let k = key + i * 83 + 200;
            let axis = t.turn * pos(circle(angle), 0.);
            let size = if tree == Tree::Gold {
                0.95
            } else {
                wide.clamp(0.85, 1.2)
            };
            let r = r * size;
            let middle =
                (t.trunk)(y.min(3.68)) + up * (y - 3.68).max(0.) * t.scale + axis * out * size;
            // Limbs reach up into the leaves.
            let from = if tree == Tree::Gold {
                (y - forks).max(1.2)
            } else {
                forks + 0.35 * rand(k)
            };
            if t.bounce <= 0. || rand(k + 3) < 0.6 {
                let root = (t.trunk)(from);
                let elbow = root.lerp(middle, 0.55) - up * 0.08 * out;
                let thick = match tree {
                    Tree::Gold => 0.026,
                    Tree::Fruit => 0.045,
                    _ => 0.080,
                };
                let c = t.bark * if tree == Tree::Gold { 0.62 } else { 0.85 };
                self.stick(root, elbow, thick, thick * 0.75, c);
                self.stick(elbow, middle, thick * 0.75, thick * 0.4, c);
            }
            // Boughs differ in tone, and those further up stand in the light.
            let high = if tree == Tree::Gold {
                1.
            } else {
                0.72 + 0.17 * (y - 2.)
            };
            let tone = leaf * (0.84 + 0.32 * rand(k + 5)) * high;
            let tone = tone.lerp(
                tone * if tree == Tree::Gold {
                    vec3(1.20, 1.0, 0.80)
                } else {
                    vec3(1.10, 1.0, 0.86)
                },
                rand(k + 6),
            );
            self.clump(&t, tree, middle, axis, r, tone, k);
            if tree == Tree::Fruit && t.charred < 0.5 && t.bounce <= 0. {
                for n in 0..3 {
                    let d = circle(angle + (rand(k + n * 3 + 40) - 0.5) * 2.6);
                    let p = middle + (t.turn * pos(d, 0.)) * r * 0.92
                        - up * r * (0.10 + 0.45 * rand(k + n + 41));
                    let red = rgb([0xa8321f, 0x9a4522, 0xb0562a][n]);
                    self.apple(p, 0.058, k + n, red);
                }
            }
        }
    }

    /// One mass of leaves: a dark heart under ragged sprays that lie over each other like shingles.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn clump(
        &mut self,
        t: &Crown,
        tree: Tree,
        middle: Vec3,
        out: Vec3,
        r: f32,
        leaf: Vec3,
        k: usize,
    ) {
        let up = t.turn * UP;
        let side = out.cross(up).normalize_or(Vec3::X);
        // It leaves the tree in pieces when the trunk strikes the ground.
        let mut middle = middle;
        if t.bounce > 0. {
            let broken = ((t.bounce - rand(k + 9) * 6.) / 6.).clamp(0., 1.);
            if broken >= 1. {
                return;
            }
            middle += pos(flat(out) * 0.42, 0.25 - middle.y) * broken.powi(2);
        }
        let flatness = if tree == Tree::Gold { 1.12 } else { 0.74 };
        let on = |a: f32, high: f32, r: f32| {
            let level = (1. - high * high).max(0.).sqrt();
            let d = circle(a) * level;
            middle + (out * d.x + side * d.y) * r + up * high * r * flatness
        };
        let turn = rand(k) * TAU;
        let ring = |j: usize, row: usize| {
            let a = turn + (j % 6) as f32 * TAU / 6. + row as f32 * 0.5;
            on(a, [-0.62, 0.12, 0.78][row], r * 0.74)
        };
        for j in 0..6 {
            for row in 0..2 {
                let [a, b, d, e] = [
                    ring(j, row),
                    ring(j + 1, row),
                    ring(j, row + 1),
                    ring(j + 1, row + 1),
                ];
                let c = leaf * [0.20, 0.34][row];
                self.face([a, d, b], c, 1.);
                self.face([b, d, e], c, 1.);
            }
            self.face(
                [ring(j, 2), on(0., 1., r * 0.74), ring(j + 1, 2)],
                leaf * 0.5,
                1.,
            );
            self.face(
                [ring(j, 0), ring(j + 1, 0), on(0., -1., r * 0.5)],
                leaf * 0.15,
                1.,
            );
        }
        // Rows of sprays from the skirt up to the crown of the clump.
        let rows: [(f32, usize); 4] = if tree == Tree::Gold {
            [(-0.45, 6), (0.05, 6), (0.50, 5), (0.86, 3)]
        } else {
            [(-0.34, 7), (0.10, 7), (0.52, 5), (0.88, 3)]
        };
        for (row, (high, count)) in rows.into_iter().enumerate() {
            for j in 0..count {
                let n = k + row * 41 + j * 7;
                let s = rand(n);
                if s < 0.13 {
                    continue;
                }
                let a = turn
                    + (j as f32 + 0.5 * (row % 2) as f32 + 0.45 * (rand(n + 1) - 0.5)) * TAU
                        / count as f32;
                let high = high + 0.16 * (rand(n + 2) - 0.5);
                let half = (0.62 + 0.25 * rand(n + 3)) * TAU / count as f32 * 0.86;
                let half = half.min(0.95);
                let lift = up * t.gust * (0.6 + s) * r * 1.6;
                let root = on(a, (high + 0.34).min(0.99), r * 0.90);
                let droop = if tree == Tree::Gold { 0.52 } else { 0.40 };
                let long = r * (1.02 + 0.42 * s);
                let tip = on(a, (high - droop).max(-0.97), long) + lift;
                let left = on(a - half, high - 0.04, r * (1.00 + 0.14 * rand(n + 4))) + lift * 0.6;
                let right = on(a + half, high - 0.04, r * (1.00 + 0.14 * rand(n + 5))) + lift * 0.6;
                let tone = leaf * (0.40 + 0.62 * (high + 0.45) + 0.34 * s);
                // Two notched halves: the edge of a spray is never a straight line.
                let notch = |p: Vec3| p.lerp(tip, 0.55).lerp(root, 0.11);
                self.face([root, left, notch(left)], tone * 0.88, 1.);
                self.face([root, notch(left), tip], tone, 1.);
                self.face([root, tip, notch(right)], tone * 1.10, 1.);
                self.face([root, notch(right), right], tone * 1.02, 1.);
            }
        }
        // One ragged shadow for the whole mass, with a few bites of light.
        let rim = |j: usize| {
            let j = j % 9;
            on(
                j as f32 * TAU / 9. + turn,
                0.05,
                r * (0.80 + 0.38 * rand(k + j * 3 + 11)),
            )
        };
        for j in 0..9 {
            self.shadow([middle, rim(j), rim(j + 1)].map(|p| pos(flat(p), p.y.max(0.))));
        }
    }

    /// Dark marks round a birch.
    pub(crate) fn birch_marks(
        &mut self,
        trunk: &dyn Fn(f32) -> Vec3,
        low: Vec3,
        key: usize,
        charred: f32,
    ) {
        if charred > 0.6 {
            return;
        }
        let dark = rgb(0x2f2a28);
        for j in 0..17 {
            let k = key + j * 11 + 500;
            let y = 0.10 + 2.7 * rand(k);
            // Below the notch the trunk stands straight on its foot.
            let (p, r) = if y < 0.71 {
                (low + UP * y, 0.36 - 0.17 * (y / 0.71).sqrt())
            } else {
                (
                    trunk(y),
                    0.224 - 0.118 * ((y - 0.71) / 1.39).min(1.) - 0.05 * (y - 2.1).max(0.),
                )
            };
            let r = r * 0.60 + 0.006;
            let a = rand(k + 1) * TAU;
            let w = 0.35 + 0.65 * rand(k + 2);
            let h = 0.014 + 0.030 * rand(k + 3);
            let at = |t: f32, y: f32| p + pos(circle(a + t), 0.) * r + UP * y;
            self.face([at(-w, 0.), at(0., h), at(0., -h)], dark, 1.);
            self.face([at(w, 0.), at(0., h), at(0., -h)], dark, 1.);
        }
    }
}

#[test]
#[allow(clippy::field_reassign_with_default)]
fn every_kind_of_tree_stands_burns_freezes_and_falls() {
    use crate::{
        sim::{
            Body,
            land::{BREAKUP, Damage},
            start::{species, untouched},
        },
        world::{ground::World, wild::Sway},
    };
    let mut f = Frame::default();
    f.grounds = true;
    f.world = World {
        wide: true,
        ..Default::default()
    };
    let mut seen = vec![];
    // The orchard, then a line through the mixed woods.
    let line = (0..400).map(|i| Vec2::new(-80. + 0.31 * i as f32, 25.));
    for at in TERRAIN.orchard.iter().copied().take(1).chain(line) {
        let tree = species(at);
        if seen.contains(&tree) {
            continue;
        }
        seen.push(tree);
        let whole = untouched(at, Body::Post);
        let mut draw = |hp: f32, chill: f32, damage: Damage| {
            let mut a = whole;
            (a.hp, a.chill) = (hp, chill);
            let first = f.solid.len();
            f.pine(a, 37, Sway::default(), damage);
            let all = f.solid.split_off(first);
            assert!(all.iter().all(|v| v.position.iter().all(|p| p.is_finite())));
            all
        };
        let fell = |fall| {
            let mut d = Damage::default();
            d.fall = fall;
            d
        };
        let green = draw(100., 0., Damage::default());
        let top = |all: &[Vertex]| all.iter().map(|v| v.position[1]).fold(0., f32::max);
        assert!(top(&green) > 2.2, "{tree:?} {}", top(&green));
        let cold = draw(100., 1., Damage::default());
        let mut burnt = Damage::default();
        burnt.charred = 0.8;
        let black = draw(100., 0., burnt);
        for other in [&cold, &black] {
            assert!(green.iter().zip(other).any(|(a, b)| a.color != b.color));
        }
        let down = draw(0., 0., fell(BREAKUP - 13));
        assert!(top(&down) < 0.75 * top(&green), "{tree:?} still stands");
        let stump = draw(0., 0., fell(BREAKUP));
        assert!(
            stump.len() + 600 < green.len() && top(&stump) < 1.4,
            "{tree:?} {} {}",
            stump.len(),
            top(&stump)
        );
    }
    assert_eq!(seen.len(), 4, "{seen:?}");
}
