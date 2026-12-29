//! Oaks, birches and fruit trees. They share the trunk, the wounds and the fall of the pine in
//! `landscape.rs`; here are their bark, their limbs and their leaves.
use crate::{
    draw::*,
    terrain::{Area, TERRAIN, Tree},
    world::{ground::PALETTE, wild::Crown},
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// What sets one kind of tree apart from a pine: thickness of the trunk, height and bark.
#[derive(Clone, Copy)]
pub(crate) struct Habit {
    pub tree: Tree,
    pub girth: f32,
    pub tall: f32,
    pub bark: [u32; 2],
    pub form: Form,
}
/// How a tree with leaves has grown. Rules and routes do not know it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Form {
    Round,
    /// Flat storeys of leaves with air between them.
    Tiered,
    /// Low and wide, and heavier on one side.
    Leaning,
    /// Leaves hang down in curtains. Only in the swamp.
    Willow,
    /// Dead limbs. Only in the haunted forest.
    Bare,
}
impl Form {
    fn at(at: Vec2, tree: Tree) -> Self {
        let key = (at.x * 23.).to_bits() as usize ^ (at.y * 41.).to_bits() as usize;
        let luck = rand(key / 5 % 100_003);
        match (tree, TERRAIN.flora(at)) {
            (Tree::Pine | Tree::Fruit, _) => Self::Round,
            (Tree::Oak, Area::Swamp) if luck < 0.72 => Self::Willow,
            (Tree::Oak, Area::Haunted) if luck < 0.55 => Self::Bare,
            _ => [Self::Round, Self::Tiered, Self::Leaning][key / 11 % 3],
        }
    }
    /// Thickness and height, next to those of its kind.
    fn build(self) -> [f32; 2] {
        match self {
            Self::Round => [1., 1.],
            Self::Tiered => [0.94, 1.14],
            Self::Leaning => [1.08, 0.86],
            Self::Willow => [1.16, 0.98],
            Self::Bare => [0.92, 1.],
        }
    }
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
        let form = if self.world.wide {
            Form::at(at, tree)
        } else {
            Form::Round
        };
        let [wide, high] = form.build();
        // Pines stay low in the cold and grow tall in the hills.
        let high = match TERRAIN.flora(at) {
            Area::Tundra if self.world.wide => high * 0.84,
            Area::Hills if self.world.wide && tree == Tree::Pine => high * 1.08,
            _ => high,
        };
        Habit {
            tree,
            girth: girth * wide,
            tall: tall * high,
            bark,
            form,
        }
    }

    pub(crate) fn leaf_crown(&mut self, t: Crown, tree: Tree, form: Form) {
        if form == Form::Bare {
            return self.dead_limbs(&t);
        }
        let key = t.key;
        let up = t.turn * UP;
        let pick = |n: usize| rand(key + n);
        let leaf = match tree {
            Tree::Gold => [0xb1812f, 0xa06a2b, 0xbd9540][key / 37 % 3],
            Tree::Fruit => [0x53683c, 0x5d6b3b, 0x4a6340][key / 37 % 3],
            _ if form == Form::Willow => [0x6a7a38, 0x74803a, 0x5d7038][key / 37 % 3],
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
            Tree::Gold if form == Form::Tiered => {
                // Slender, with its leaves in a few small clouds.
                for i in 0..6 {
                    let h = i as f32 / 5.;
                    let out = (0.62 - 0.50 * h) * (0.8 + 0.4 * pick(i * 5));
                    let r = (0.42 - 0.12 * h) * (0.85 + 0.35 * pick(i * 5 + 1));
                    clumps.push((2.35 + 1.75 * h, out, start + i as f32 * 2.4, r));
                }
            }
            Tree::Gold if form == Form::Leaning => {
                // Bushy from low down.
                for i in 0..11 {
                    let h = i as f32 / 10.;
                    let out = (0.86 - 0.66 * h) * (0.75 + 0.5 * pick(i * 5));
                    let r = (0.50 - 0.16 * h) * (0.85 + 0.35 * pick(i * 5 + 1));
                    clumps.push((1.35 + 2.3 * h, out, start + i as f32 * 2.4, r));
                }
            }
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
            _ if form == Form::Tiered => {
                for (row, (y, wide, n)) in [(2.05, 1.42, 5), (2.95, 1.05, 5), (3.75, 0.62, 3)]
                    .into_iter()
                    .enumerate()
                {
                    for i in 0..n {
                        let k = row * 50 + i * 5;
                        let a = start + row as f32 + (i as f32 + 0.6 * pick(k)) * TAU / n as f32;
                        let r = 0.40 + 0.18 * pick(k + 1);
                        let y = y + 0.22 * (pick(k + 2) - 0.5);
                        clumps.push((y, wide * (0.72 + 0.35 * pick(k + 3)), a, r));
                    }
                }
                clumps.push((4.25, 0.10, start, 0.36));
            }
            _ if form == Form::Leaning => {
                for i in 0..9 {
                    // Most of it lies on one side, the other reaches out with one long bough.
                    let a = start + 1.9 * (pick(i * 5) - 0.5) * 1.6 + if i > 6 { 3.1 } else { 0. };
                    let out = if i > 6 {
                        0.95
                    } else {
                        0.35 + 1.35 * pick(i * 5 + 1)
                    };
                    let y = 3.35 - 0.62 * out + 0.45 * pick(i * 5 + 2);
                    clumps.push((y, out, a, 0.46 + 0.30 * pick(i * 5 + 3)));
                }
                clumps.push((3.65, 0.25, start, 0.55));
            }
            _ if form == Form::Willow => {
                for i in 0..7 {
                    let a = start + (i as f32 + 0.5 * pick(i * 5)) * TAU / 7.;
                    let y = 3.0 + 0.5 * pick(i * 5 + 1);
                    clumps.push((
                        y,
                        0.92 + 0.3 * pick(i * 5 + 2),
                        a,
                        0.42 + 0.18 * pick(i * 5 + 3),
                    ));
                }
                clumps.push((3.9, 0.15, start, 0.62));
                clumps.push((3.6, 0.55, start + 2., 0.5));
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
        if form == Form::Willow {
            self.curtains(&t, leaf);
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

    /// The hanging leaves of a willow.
    fn curtains(&mut self, t: &Crown, leaf: Vec3) {
        if t.bounce > 0. {
            return;
        }
        let up = t.turn * UP;
        for j in 0..26 {
            let k = t.key + j * 31 + 700;
            let axis = t.turn
                * pos(
                    circle(t.key as f32 + (j as f32 + 0.7 * rand(k)) * TAU / 26.),
                    0.,
                );
            let side = axis.cross(up);
            let out = (0.95 + 0.50 * rand(k + 1)) * t.spread.clamp(0.85, 1.2);
            let top = (t.trunk)(2.95 + 0.55 * rand(k + 2)) + axis * out;
            let long = (1.15 + 0.85 * rand(k + 3)) * t.scale;
            let on = |u: f32| {
                top + axis * 0.24 * (u * 2.2).sin() - up * long * u
                    + axis * t.gust * 3. * u
                    + (pos(flat((t.stem)(3.) - (t.trunk)(0.75)), 0.)) * 0.25 * u
            };
            let tone = leaf * (0.62 + 0.55 * rand(k + 4));
            for s in 0..4 {
                let (a, b) = (on(s as f32 / 4.), on((s + 1) as f32 / 4.));
                let w = side * 0.12 * (1.15 - s as f32 * 0.18);
                let c = tone * (1.05 - 0.13 * s as f32);
                self.face([a - w, a + w * 0.3, b - w * 0.5], c * 0.72, 1.);
                self.face([a + w, b + w * 0.6, a - w * 0.3], c, 1.);
                self.face([a - w * 0.3, b + w * 0.6, b - w * 0.5], c * 0.86, 1.);
            }
            let w = side * 0.12;
            self.shadow([top - w, top + w, on(1.)].map(|p| pos(flat(p), p.y.max(0.))));
        }
    }
    /// The limbs of a tree that has no leaves any more.
    fn dead_limbs(&mut self, t: &Crown) {
        let up = t.turn * UP;
        let bark = t.bark * vec3(1.25, 1.2, 1.2);
        for i in 0..8 {
            let k = t.key + i * 71 + 300;
            let high = i as f32 / 7.;
            let mut at = (t.trunk)(1.55 + 1.95 * high);
            let axis = t.turn * pos(circle(t.key as f32 + i as f32 * 2.4 + rand(k)), 0.);
            let side = axis.cross(up);
            let mut dir = (axis + up * (0.25 + 0.9 * high)).normalize();
            let mut thick = 0.085 - 0.045 * high;
            let step = (0.62 - 0.26 * high) * (0.8 + 0.4 * rand(k + 1)) * t.spread;
            for s in 0..3 {
                let bent = vec2(rand(k + s * 3 + 2) - 0.5, rand(k + s * 3 + 3) - 0.35) * 1.5;
                let next = at + dir * step * (1. - 0.16 * s as f32);
                self.stick(at, next, thick, thick * 0.62, bark);
                self.shadow(
                    [at + side * thick, at - side * thick, next].map(|p| pos(flat(p), p.y.max(0.))),
                );
                thick *= 0.62;
                dir = (dir + side * bent.x + up * bent.y).normalize();
                let twig = next + (dir - side * (rand(k + s + 20) - 0.5) * 2.4) * step * 0.55;
                self.stick(next, twig, thick * 0.7, 0.006, bark * 0.92);
                at = next;
            }
            // Grey moss hangs from some of them.
            if rand(k + 30) < 0.6 && t.charred < 0.3 && t.bounce <= 0. {
                let w = axis * 0.09;
                let low = at - up * (0.35 + 0.4 * rand(k + 31)) + axis * t.gust * 4.;
                let c = rgb(0x8d9a86) * (0.8 + 0.4 * rand(k + 32));
                self.face([at - w, at + w, low], c, 1.);
                self.face([at - dir * 0.2 - w, at, low + up * 0.16], c * 0.7, 1.);
            }
        }
        let top = (t.stem)(3.68);
        let tip = top + (up + t.turn * pos(circle(t.key as f32), 0.) * 0.4) * 0.5 * t.scale;
        self.stick(top, tip, 0.03, 0.006, bark);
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

/// Swamp and haunted forest have trees of their own, and no wood has only one shape.
#[test]
fn every_area_has_its_own_trees() {
    use crate::sim::{Body, start};
    use std::collections::BTreeMap;
    let mut f = Frame::default();
    f.world.wide = true;
    let mut found: BTreeMap<(&str, String), usize> = BTreeMap::new();
    let mut drawn = vec![];
    for (i, (at, kind)) in start::GROWN.iter().enumerate() {
        if *kind != Body::Post || TERRAIN.cliff(*at).is_some() {
            continue;
        }
        let habit = f.habit(*at);
        let name = format!("{:?} {:?}", habit.tree, habit.form);
        *found.entry((TERRAIN.flora(*at).key(), name)).or_default() += 1;
        if !drawn.contains(&(habit.tree, habit.form)) {
            drawn.push((habit.tree, habit.form));
            let first = f.solid.len();
            let whole = start::untouched(*at, *kind);
            f.pine(whole, i * 37, Default::default(), Default::default());
            let all = f.solid.split_off(first);
            let top = all.iter().map(|v| v.position[1]).fold(0., f32::max);
            println!(
                "{:?} {:?}: {} corners, {top:.1} m",
                habit.tree,
                habit.form,
                all.len()
            );
            assert!((2.2..7.).contains(&top));
        }
    }
    println!("{found:#?}");
    let many = |area: &str, name: &str| found.get(&(area, name.into())).copied().unwrap_or(0);
    assert!(many("swamp", "Oak Willow") > 30 && many("haunted", "Oak Bare") > 100);
    for form in ["Round", "Tiered", "Leaning"] {
        assert!(many("hills", &format!("Oak {form}")) > 20);
        assert!(many("hills", &format!("Gold {form}")) > 20);
    }
    assert_eq!(many("hills", "Oak Willow") + many("hills", "Oak Bare"), 0);
}
