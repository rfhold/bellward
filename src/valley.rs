use bevy::prelude::*;
use std::{cmp::Reverse, collections::BinaryHeap};

mod breach;
pub use breach::{Prop, castle_side};

pub const EDGE: f32 = 112.;
pub const SIDE: usize = EDGE as usize * 2 + 1;
pub const GATE: Vec2 = Vec2::new(0., -1.);
pub const START: Vec2 = Vec2::new(0., 3.6);
pub const SHOP: Vec2 = Vec2::new(-6., 0.35);
pub const BELL: Vec2 = Vec2::new(6., 0.1);
pub const ROADS: [&str; 4] = ["Mill Road", "Glass Ford", "Cinder Wood", "High Orchard"];
pub const KEEP: Vec2 = Vec2::new(0., -7.);
pub const WALLS: [&str; 4] = ["Gatehouse", "East wall", "West wall", "North wall"];
pub const SIDES: [&str; 4] = ["south", "east", "west", "north"];

pub fn wall(side: usize) -> Vec2 {
    [
        GATE,
        Vec2::new(10., -7.),
        Vec2::new(-10., -7.),
        Vec2::new(0., -13.),
    ][side]
}

pub fn wall_target(side: usize, id: u32) -> Vec2 {
    let spread = [0., 0., -1., 1., -2., 2., -3., 3., 0.][id as usize % 9];
    let lateral = if side == 0 || side == 3 {
        Vec2::X
    } else {
        Vec2::Y
    };
    wall(side) + lateral * spread
}
const RIVER_WIDTH: f32 = 4.8;
const MOVES: [isize; 8] = [
    1,
    -1,
    SIDE as isize,
    -(SIDE as isize),
    SIDE as isize + 1,
    SIDE as isize - 1,
    1 - SIDE as isize,
    -1 - SIDE as isize,
];

#[derive(Clone, Default)]
pub struct Dice(pub u64);
impl Dice {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.next() >> 40) as f32 / 16777216.
    }
    pub fn offset(&mut self, r: f32) -> Vec2 {
        Vec2::from_angle(self.range(0., std::f32::consts::TAU)) * self.range(0., r)
    }
}

pub fn ground(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn smooth(t: f32) -> f32 {
    let s = t.clamp(0., 1.);
    s * s * (3. - 2. * s)
}

#[derive(Clone, Copy, Debug)]
pub struct Plot {
    pub p: Vec2,
    pub model: &'static str,
    pub yaw: f32,
    pub half: Vec2,
}
impl Plot {
    pub fn house(&self) -> bool {
        matches!(self.model, "cottage" | "inn" | "mill" | "smithy")
    }

    pub fn distance(&self, p: Vec2) -> f32 {
        ((p - self.p).abs() - self.half).max(Vec2::ZERO).length()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub p: Vec2,
    pub size: f32,
    pub style: u8,
    pub fire: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Cache {
    pub p: Vec2,
    pub full: bool,
    pub roll: u64,
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub y: f32,
    pub road: f32,
    pub cliff: bool,
    solid: bool,
    distance: u32,
    next: usize,
    base: f32,
    grade: f32,
}

#[derive(Default)]
pub struct Valley {
    pub seed: u64,
    pub routes: Vec<Vec<Vec2>>,
    pub breaches: [Vec2; 4],
    pub plots: Vec<Plot>,
    pub bells: Vec<Vec2>,
    pub trees: Vec<Tree>,
    pub props: Vec<Prop>,
    pub chests: Vec<Cache>,
    pub pots: Vec<Cache>,
    pub cells: Vec<Cell>,
    pub bridges: [f32; 3],
    pub bridges_down: [bool; 3],
    pub openings: [bool; 4],
    pub cuts: Vec<u16>,
    pub phase: f32,
    pub wrecked: Vec<bool>,
    pub scars: Vec<(Vec2, f32)>,
    pub topology: u32,
}

pub fn index(p: Vec2) -> usize {
    let q = (p.round() + Vec2::splat(EDGE)).clamp(Vec2::ZERO, Vec2::splat(2. * EDGE));
    q.y as usize * SIDE + q.x as usize
}
pub fn position(i: usize) -> Vec2 {
    Vec2::new((i % SIDE) as f32 - EDGE, (i / SIDE) as f32 - EDGE)
}
fn neighbors(i: usize) -> impl Iterator<Item = (usize, u32)> {
    MOVES.into_iter().enumerate().filter_map(move |(k, d)| {
        let j = i.wrapping_add_signed(d);
        (j < SIDE * SIDE && (i % SIDE).abs_diff(j % SIDE) <= 1)
            .then_some((j, if k < 4 { 10 } else { 14 }))
    })
}

impl Valley {
    pub fn new(seed: u64) -> Self {
        let mut candidate = seed;
        for _ in 0..4 {
            let valley = Self::generate(candidate);
            if valley.connected() {
                return valley;
            }
            candidate = Dice(candidate).next() % 1_000_000;
        }
        Self::generate(738492)
    }

    fn connected(&self) -> bool {
        self.walkable(START)
            && self.breaches.iter().all(|&p| self.walkable(p))
            && (0..4).all(|s| (0..9).all(|i| self.walkable(wall_target(s, i))))
            && self.chests.len() >= 8
            && self.bells.iter().chain([&SHOP]).all(|&p| {
                (0..16).any(|i| {
                    self.walkable(
                        p + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8) * 2.3,
                    )
                })
            })
    }

    fn generate(seed: u64) -> Self {
        let mut rng = Dice(seed ^ 0x5611);
        let mut v = Self {
            seed,
            routes: vec![],
            breaches: [Vec2::ZERO; 4],
            plots: vec![],
            trees: vec![],
            props: vec![],
            bells: vec![BELL],
            pots: vec![],
            chests: vec![],
            cells: vec![
                Cell {
                    y: 0.,
                    road: 100.,
                    cliff: false,
                    solid: false,
                    distance: u32::MAX,
                    next: 0,
                    base: 0.,
                    grade: 0.,
                };
                SIDE * SIDE
            ],
            bridges: [-55., 55., 22.],
            bridges_down: [false; 3],
            openings: [false; 4],
            cuts: vec![],
            phase: rng.range(0., std::f32::consts::TAU),
            wrecked: Vec::new(),
            scars: Vec::new(),
            topology: 0,
        };
        v.lay_roads(&mut rng);
        v.sculpt();
        v.build(&mut Dice(seed ^ 0x9374));
        v.dress();
        v.wrecked.resize(v.plots.len(), false);
        v.plant(&mut Dice(seed ^ 0xbaa2));
        v.navigate();
        v.place_loot(&mut Dice(seed ^ 0xff81));
        v
    }

    pub fn river(&self, z: f32) -> f32 {
        44. + 6. * (z * 0.049 + self.phase).sin() + 2.8 * (z * 0.103 - self.phase).sin()
    }
    pub fn bank(&self, p: Vec2) -> f32 {
        (p.x - self.river(p.y)).abs() - RIVER_WIDTH - 0.62 * (p.y * 0.33 + self.phase).sin()
    }
    pub fn bridge(&self, p: Vec2) -> bool {
        self.bridges.iter().enumerate().any(|(i, &z)| {
            !self.bridges_down[i] && (p.y - z).abs() < 2.05 && (p.x - self.river(z)).abs() < 7.5
        })
    }
    pub fn water(&self, p: Vec2) -> bool {
        self.bank(p) < 0. && !self.bridge(p)
    }
    pub fn downstream(&self, p: Vec2, seconds: f32) -> Vec2 {
        let width = |z: f32| RIVER_WIDTH + 0.62 * (z * 0.33 + self.phase).sin();
        let side = (p.x - self.river(p.y)) / width(p.y);
        let z = p.y + seconds * (0.74 - 0.32 * side * side);
        vec2(self.river(z) + side * width(z), z)
    }
    pub fn cell(&self, p: Vec2) -> &Cell {
        &self.cells[index(p)]
    }
    pub fn height(&self, p: Vec2) -> f32 {
        let p = p.clamp(Vec2::splat(-EDGE), Vec2::splat(EDGE - 0.001));
        let frac = p - p.floor();
        let i = index(p.floor());
        let [a, b, c, d] = [i, i + 1, i + SIDE, i + SIDE + 1].map(|j| self.cells[j].y);
        if frac.x + frac.y < 1. {
            a + frac.x * (b - a) + frac.y * (c - a)
        } else {
            d + (1. - frac.x) * (c - d) + (1. - frac.y) * (b - d)
        }
    }
    pub fn floor(&self, p: Vec2) -> f32 {
        if self.bridge(p) {
            0.43
        } else if self.water(p) {
            -0.19
        } else {
            self.height(p)
        }
    }
    pub fn at(&self, p: Vec2) -> Vec3 {
        ground(p, self.floor(p))
    }

    fn lay_roads(&mut self, rng: &mut Dice) {
        let s = rng.range(-24., 24.);
        let e = rng.range(-27., 25.);
        let w = rng.range(-26., 22.);
        let n = rng.range(-30., 24.);
        let bend = rng.range(-11., 12.);
        let cross = rng.range(-14., 16.);
        self.road(&[
            (0., 0.),
            (0., 9.),
            (bend, 31.),
            (s, 55.),
            (s + 9., 80.),
            (s, EDGE),
        ]);
        self.road(&[
            (0., 4.),
            (13., 4.),
            (27., -2.),
            (54., 0.),
            (78., e + 8.),
            (EDGE, e),
        ]);
        self.road(&[
            (0., 4.),
            (-13., 4.),
            (-29., cross),
            (-53., w),
            (-84., w - 12.),
            (-EDGE, w),
        ]);
        self.road(&[
            (-12., 4.),
            (-15., -4.),
            (-15., -18.),
            (0., -31.),
            (n, -55.),
            (n - 10., -80.),
            (n, -EDGE),
        ]);
        for i in 0..4 {
            self.breaches[i] = *self.routes[i].last().unwrap();
        }
        self.road(&[
            (n, -55.),
            (11., -60.),
            (32., -55.),
            (60., -55.),
            (68., -40.),
            (62., 4.),
            (64., 36.),
            (57., 55.),
            (32., 55.),
            (s, 55.),
        ]);
        self.road(&[
            (s, 55.),
            (-36., 62.),
            (-55., 42.),
            (-53., w),
            (-60., -38.),
            (-40., -60.),
            (n, -55.),
        ]);
        self.road(&[(13., 4.), (15., -15.), (0., -31.)]);
        self.road(&[(0., 9.), (16., 19.), (32., 22.), (56., 22.), (64., 20.)]);
        self.road(&[(-53., w), (-45., 19.), (-28., 30.), (bend, 31.)]);
    }

    fn road(&mut self, points: &[(f32, f32)]) {
        let pts: Vec<Vec2> = points.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
        let mut path = vec![pts[0]];
        for i in 0..pts.len() - 1 {
            let a = pts[i];
            let b = pts[i + 1];
            let ma = (b - pts[i.saturating_sub(1)]) * 0.42;
            let mb = (pts[(i + 2).min(pts.len() - 1)] - a) * 0.42;
            let steps = (a.distance(b) * 2.).ceil() as usize;
            for j in 1..=steps {
                let t = j as f32 / steps as f32;
                let mut p = a.lerp(b, smooth(t)) + (ma * (1. - t) - mb * t) * t * (1. - t);
                for &z in &self.bridges {
                    let f = smooth((14. - (p.x - self.river(z)).abs()) / 6.);
                    if (p.y - z).abs() < 7. {
                        p.y += (z - p.y) * f;
                    }
                }
                path.push(p);
            }
        }
        for &p in &path {
            for x in -9..=9 {
                for z in -9..=9 {
                    let i = index(p + Vec2::new(x as f32, z as f32));
                    self.cells[i].road = self.cells[i].road.min(position(i).distance(p));
                }
            }
        }
        self.routes.push(path);
    }

    fn sculpt(&mut self) {
        for i in 0..self.cells.len() {
            let p = position(i);
            let x = p.x;
            let z = p.y;
            let k = self.phase;
            let d = self.cells[i].road;
            let transition = 1.9 + 15. * smooth((7.8 - d) / 4.1);
            let ridge = |a: f32| 3.65 * smooth(0.5 + a / transition);
            let west = -x - 39. + 3.7 * (z * 0.114 + k).sin() + 1.2 * (z * 0.295).cos();
            let north = -z - 41. + 4. * (x * 0.095 - k).sin() + 1.6 * (x * 0.245 + k).cos();
            let shelf = 21. - p.distance(Vec2::new(83., 64.)) + (z * 0.33 + k).cos() * 2.;
            let hills = (x * 0.097 + k).sin() * (z * 0.126).cos() * 0.46
                + (z * 0.084 + x * 0.035).sin() * 0.42;
            let h = (ridge(west)
                + ridge(north) * smooth((33. - x) / 21.)
                + ridge(shelf)
                + hills * smooth((p.length() - 13.) / 10.))
                * smooth((self.bank(p) - 1.) / 10.);
            let bank = self.bank(p);
            self.cells[i].y = h - 0.31 + 0.52 * smooth((bank + 1.15) / 2.3);
            self.cells[i].base = self.cells[i].y;
            self.cells[i].grade = self.cells[i].y;
            self.cells[i].solid = p.abs().max_element() > EDGE - 0.51;
        }
        for i in 0..self.cells.len() {
            self.cells[i].cliff = neighbors(i)
                .take(4)
                .any(|(j, _)| (self.cells[i].y - self.cells[j].y).abs() > 0.77);
        }
        for &p in &self.breaches {
            self.cells[index(p)].solid = false;
        }
    }

    fn plot(&mut self, model: &'static str, p: Vec2, width: f32, depth: f32, yaw: f32) {
        let half = if yaw.sin().abs() > 0.5 {
            Vec2::new(depth, width)
        } else {
            Vec2::new(width, depth)
        } * 0.5;
        self.plots.push(Plot {
            p,
            model,
            yaw,
            half,
        });
        self.stamp(self.plots.len() - 1);
    }

    fn suitable(&self, p: Vec2, half: f32) -> bool {
        if self.cell(p).road < half + 2.3
            || p.abs().max_element() > EDGE - half - 4.
            || self.bank(p) < half + 2.
            || self
                .plots
                .iter()
                .any(|a| (a.p - p).abs().cmple(a.half + Vec2::splat(half + 2.)).all())
        {
            return false;
        }
        let r = half.ceil() as i32;
        for x in -r..=r {
            for z in -r..=r {
                let c = self.cell(p + Vec2::new(x as f32, z as f32));
                if c.cliff || c.solid || (c.y - self.cell(p).y).abs() > 0.51 || c.road < 1.8 {
                    return false;
                }
            }
        }
        true
    }

    fn build(&mut self, rng: &mut Dice) {
        use std::f32::consts::{FRAC_PI_2, PI};
        self.plot("castle", KEEP, 18., 11., 0.);
        self.plot("stall", SHOP, 4.6, 2.6, 0.);
        self.plot("shrine", BELL, 2.2, 1.6, 0.);
        self.plot("cottage", Vec2::new(12., 10.), 6., 5., -FRAC_PI_2);
        self.plot("smithy", Vec2::new(-12., 11.), 6., 5., FRAC_PI_2);
        for i in 0..4 {
            let path = &self.routes[i];
            let b = path[path.len() * 2 / 3];
            for _ in 0..60 {
                let p = (b + rng.offset(13.)).round();
                if self.suitable(p, 1.) && self.cell(p).road < 5.5 {
                    self.plot("shrine", p, 2.2, 1.6, 0.);
                    self.bells.push(p);
                    break;
                }
            }
        }
        for i in 0..9 {
            let mut built = 0;
            let count = 4 + rng.pick(4);
            for _ in 0..120 {
                let path = &self.routes[i];
                let t = 2 + rng.pick(path.len() - 4);
                let road = path[t];
                let side = (path[t + 2] - path[t - 2]).normalize_or_zero().perp();
                let off = if rng.pick(2) == 0 { side } else { -side };
                let p = (road + off * rng.range(6.4, 9.4)).round();
                if !self.suitable(p, 3.) || p.length() < 17. {
                    continue;
                }
                let yaw = if off.x.abs() > off.y.abs() {
                    -off.x.signum() * FRAC_PI_2
                } else if off.y > 0. {
                    PI
                } else {
                    0.
                };
                let name = if built == 0 && i == 0 {
                    "mill"
                } else {
                    ["cottage", "inn", "smithy", "ruin", "cottage"][rng.pick(5)]
                };
                self.plot(name, p, 6., 5., yaw);
                built += 1;
                if built == count {
                    break;
                }
            }
        }
    }

    fn plant(&mut self, rng: &mut Dice) {
        for _ in 0..230 {
            let center = Vec2::new(rng.range(-EDGE, EDGE), rng.range(-EDGE, EDGE));
            let style = rng.pick(4) as u8;
            for _ in 0..rng.pick(17) + 5 {
                let p = (center + rng.offset(9.)).round();
                if p.abs().max_element() > EDGE - 2.
                    || self.cell(p).road < 3.1
                    || p.length() < 13.
                    || self.bank(p) < 1.
                    || self.cell(p).cliff
                    || self
                        .plots
                        .iter()
                        .any(|a| (a.p - p).abs().cmple(a.half + Vec2::splat(2.2)).all())
                    || self.trees.iter().any(|a| a.p.distance_squared(p) < 4.7)
                {
                    continue;
                }
                self.trees.push(Tree {
                    p,
                    size: rng.range(0.68, 1.38),
                    style,
                    fire: 0.,
                });
                self.cells[index(p)].solid = true;
            }
        }
    }

    fn navigate(&mut self) {
        for c in &mut self.cells {
            c.distance = u32::MAX;
        }
        let root = index(GATE);
        self.cells[root].distance = 0;
        self.cells[root].next = root;
        let mut edges = BinaryHeap::from([Reverse((0, root))]);
        while let Some(Reverse((dist, i))) = edges.pop() {
            if self.cells[i].distance != dist {
                continue;
            }
            for (j, step) in neighbors(i) {
                let c = self.cells[j];
                if c.solid || c.cliff {
                    continue;
                }
                if step == 14 {
                    let a = self.cells[i / SIDE * SIDE + j % SIDE];
                    let b = self.cells[j / SIDE * SIDE + i % SIDE];
                    if a.solid || b.solid || a.cliff || b.cliff {
                        continue;
                    }
                }
                let cost = dist
                    + step
                        * if c.road <= 1.6 {
                            1
                        } else if c.road <= 2.4 {
                            2
                        } else {
                            4
                        };
                if cost < c.distance {
                    self.cells[j].distance = cost;
                    self.cells[j].next = i;
                    edges.push(Reverse((cost, j)));
                }
            }
        }
    }
    pub fn walkable(&self, p: Vec2) -> bool {
        p.abs().max_element() <= EDGE && self.cell(p).distance < u32::MAX
    }
    pub fn sculpt_impacts(&mut self, scars: &[(Vec2, f32)]) {
        if self.scars == scars {
            return;
        }
        self.scars = scars.to_vec();
        self.sculpt_damage();
    }
    fn sculpt_damage(&mut self) {
        for c in &mut self.cells {
            c.y = c.grade;
        }
        for &(center, radius) in &self.scars {
            let r = radius.ceil() as i32;
            for x in -r..=r {
                for z in -r..=r {
                    let p = center.round() + Vec2::new(x as f32, z as f32);
                    let t = p.distance(center) / radius;
                    if t >= 1. || p.abs().max_element() > EDGE {
                        continue;
                    }
                    let depth = 0.62 * (1. - t * t).powi(2) * self.erodibility(p);
                    let cell = &mut self.cells[index(p)];
                    cell.y = cell.y.min(cell.grade - depth);
                }
            }
        }
    }
    fn erodibility(&self, p: Vec2) -> f32 {
        if self.bridge(p)
            || (p.x.abs() <= 10. && (-14. ..=2.).contains(&p.y))
            || self.plots.iter().any(|a| a.distance(p) < 0.35)
        {
            return 0.;
        }
        smooth((self.bank(p) - 1.) / 3.4)
    }
    pub fn depression(&self, p: Vec2) -> f32 {
        let c = self.cell(p);
        c.grade - c.y
    }
    pub fn disturbed_soil(&self, p: Vec2) -> f32 {
        let c = self.cell(p);
        self.depression(p) + (c.grade - c.base).abs() * 0.21
    }
    pub fn approach(&self, side: usize) -> Vec<Vec2> {
        self.path(self.breaches[side], wall(side))
    }

    // Direct segments across open land, with a short detour around obstacles.
    pub fn path(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        if self.clear(from, to) {
            return vec![from, to];
        }
        let start = index(from);
        let end = index(to);
        if !self.walkable(from) || !self.walkable(to) {
            return vec![];
        }
        let mut past = vec![(u32::MAX, 0usize); self.cells.len()];
        past[start] = (0, start);
        let mut queue = BinaryHeap::from([Reverse((0, 0, start))]);
        while let Some(Reverse((_, dist, i))) = queue.pop() {
            if i == end {
                break;
            }
            if dist != past[i].0 {
                continue;
            }
            for (j, cost) in neighbors(i) {
                if self.cells[j].distance == u32::MAX
                    || (cost == 14
                        && (self.cells[i / SIDE * SIDE + j % SIDE].distance == u32::MAX
                            || self.cells[j / SIDE * SIDE + i % SIDE].distance == u32::MAX))
                {
                    continue;
                }
                let next = dist + cost;
                if next >= past[j].0 {
                    continue;
                }
                let dx = (end % SIDE).abs_diff(j % SIDE) as u32;
                let dy = (end / SIDE).abs_diff(j / SIDE) as u32;
                let estimate = 10 * dx.max(dy) + 4 * dx.min(dy);
                past[j] = (next, i);
                queue.push(Reverse((next + estimate, next, j)));
            }
        }
        if past[end].0 == u32::MAX {
            return vec![];
        }
        let mut at = end;
        let mut points = vec![to];
        while at != start {
            let prev = past[at].1;
            if !self.clear(*points.last().unwrap(), position(prev)) {
                points.push(position(at));
            }
            at = prev;
        }
        points.push(position(start));
        points.push(from);
        points.reverse();
        points
    }
    pub fn advance(&self, p: Vec2, delta: Vec2) -> Vec2 {
        let mut q = p;
        let steps = (delta.length() / 0.22).ceil().max(1.) as i32;
        let d = delta / steps as f32;
        for _ in 0..steps {
            let x = q + Vec2::X * d.x;
            if self.walkable(x) {
                q = x;
            }
            let z = q + Vec2::Y * d.y;
            if self.walkable(z) {
                q = z;
            }
        }
        q
    }
    pub fn clear(&self, a: Vec2, b: Vec2) -> bool {
        if !self.walkable(a) || !self.walkable(b) {
            return false;
        }
        // Walk every crossed cell. Sampling at intervals can miss a corner,
        // making a path alternate between visible and blocked as a mob moves.
        let mut cell = a.round();
        let goal = b.round();
        let step = (b - a).signum();
        let size = (b - a).abs().max(Vec2::splat(1e-7)).recip();
        let mut edge = ((cell - a) * step + 0.5) * size;
        while cell != goal {
            if cell.x != goal.x && cell.y != goal.y && (edge.x - edge.y).abs() < 0.00002 {
                if !self.walkable(cell + Vec2::X * step.x)
                    || !self.walkable(cell + Vec2::Y * step.y)
                {
                    return false;
                }
                cell += step;
                edge += size;
            } else if cell.y == goal.y || (cell.x != goal.x && edge.x < edge.y) {
                cell.x += step.x;
                edge.x += size.x;
            } else {
                cell.y += step.y;
                edge.y += size.y;
            }
            if !self.walkable(cell) {
                return false;
            }
        }
        true
    }
    pub fn toward_gate(&self, p: Vec2) -> Vec2 {
        let mut i = index(p);
        for _ in 0..5 {
            let next = self.cells[i].next;
            if next == i || !self.clear(p, position(next)) {
                break;
            }
            i = next;
        }
        position(i)
    }
    #[cfg(test)]
    pub fn route_to_gate(&self, p: Vec2) -> Vec<Vec2> {
        let mut i = index(p);
        let mut route = vec![];
        if self.walkable(p) {
            while i != index(GATE) {
                route.push(position(i));
                i = self.cells[i].next;
            }
            route.push(GATE);
        }
        route
    }

    fn place_loot(&mut self, rng: &mut Dice) {
        let mut add = |list: &mut Vec<Cache>, p| {
            list.push(Cache {
                p,
                full: true,
                roll: rng.next(),
            })
        };
        add(&mut self.chests, Vec2::new(4., 5.));
        for p in [(-3., 1.), (-9., 2.), (8., 2.), (9., 2.2)] {
            add(&mut self.pots, Vec2::from(p));
        }
        for plot in self.plots.iter().skip(3) {
            let front = Vec2::new(plot.yaw.sin(), plot.yaw.cos());
            let doorstep = plot.p + front * 3.65;
            for j in [1., 2.] {
                let p = doorstep + front.perp() * j;
                if self.walkable(p) {
                    add(&mut self.pots, p);
                }
            }
        }
        for path in &self.routes {
            let mut attempts = 0;
            for _ in 0..2 {
                while attempts < 70 {
                    attempts += 1;
                    let p = (path[rng.pick(path.len())] + rng.offset(17.)).round();
                    if self.walkable(p)
                        && self.bank(p) > 1.5
                        && self.cell(p).road > 3.6
                        && self.chests.iter().all(|c| c.p.distance(p) > 22.)
                        && self.pots.iter().all(|c| c.p.distance(p) > 1.8)
                        && self.bells.iter().all(|&b| b.distance(p) > 4.)
                        && self.trees.iter().all(|t| t.p.distance(p) > 2.6)
                    {
                        self.chests.push(Cache {
                            p,
                            roll: rng.next(),
                            full: true,
                        });
                        break;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn craters_taper_before_the_waterline() {
        let mut v = Valley::new(738492);
        let p = vec2(v.river(0.) + RIVER_WIDTH + 1.7, 0.);
        v.sculpt_impacts(&[(p, 6.)]);
        let mut disturbed = false;
        for z in -7..=7 {
            for x in -7..=7 {
                let q = p.round() + vec2(x as f32, z as f32);
                let cell = v.cell(q);
                if v.bank(q) < 1. {
                    assert_eq!(cell.base, cell.y);
                } else if v.bank(q) < 2. {
                    assert!(cell.y > 0.);
                } else {
                    disturbed |= v.depression(q) > 0.08;
                }
            }
        }
        assert!(disturbed);
    }

    #[test]
    fn cliff_ramps_blend_out_and_survive_temporary_craters() {
        let mut v = Valley::new(738492);
        let cut = v
            .cells
            .iter()
            .enumerate()
            .find(|(i, c)| {
                let p = position(*i);
                c.cliff && p.abs().max_element() < 65. && v.erodibility(p) == 1.
            })
            .unwrap()
            .0;
        let p = position(cut);
        let houses = vec![100.; v.plots.len()];
        v.sync_damage(&houses, [100.; 4], [false; 3], &[cut as u16]);
        assert!(!v.cells[cut].cliff);
        let ramp: Vec<_> = v.cells.iter().map(|c| c.y).collect();
        assert!(neighbors(cut).any(|(i, _)| v.disturbed_soil(position(i)) > 0.01));
        assert!(
            v.cells
                .iter()
                .enumerate()
                .all(|(i, c)| position(i).distance(p) < 4. || c.base == c.y)
        );
        v.sculpt_impacts(&[(p, 4.)]);
        assert!((v.depression(p) - 0.62).abs() < 1e-5);
        v.sculpt_impacts(&[]);
        assert!(v.cells.iter().zip(ramp).all(|(c, h)| c.y == h));
        v.sync_damage(&houses, [100.; 4], [false; 3], &[]);
        assert!(v.cells.iter().all(|c| c.y == c.base));
        assert!(v.cells[cut].cliff);
    }

    #[test]
    #[ignore = "extended terrain sweep"]
    fn distant_seeds_and_edge_cases() {
        let mut rng = Dice(5199);
        for seed in [0, u64::MAX, 738492]
            .into_iter()
            .chain((0..1000).map(|_| rng.next()))
        {
            let v = Valley::new(seed);
            assert!(v.connected(), "seed {seed}");
            assert!(v.chests.iter().all(|c| v.walkable(c.p)));
            for lane in v.breaches {
                let path = v.route_to_gate(lane);
                assert!(
                    (100..240).contains(&path.len()),
                    "seed {seed}: {}",
                    path.len()
                );
            }
        }
    }

    #[test]
    fn stable_and_connected() {
        assert!(Valley::generate(738492).connected());
        let mut bad = Vec::new();
        for seed in 0..100 {
            let v = Valley::new(seed);
            let w = Valley::new(seed);
            assert!(
                v.cells
                    .iter()
                    .zip(w.cells)
                    .all(|(a, b)| a.y == b.y && a.next == b.next)
            );
            assert_eq!(v.trees.len(), w.trees.len());
            assert!(v.chests.len() >= 8);
            assert!(v.plots.len() >= 20);
            for b in v.breaches {
                if !v.walkable(b) {
                    bad.push((seed, b));
                    continue;
                }
                let path = v.route_to_gate(b);
                assert_eq!(path.last(), Some(&GATE));
                assert!(path.windows(2).all(|p| v.clear(p[0], p[1])));
            }
            assert!(v.walkable(START));
            assert!(v.chests.iter().all(|c| v.walkable(c.p)));
            for &p in v.bells.iter().chain([&SHOP]) {
                assert!((0..16).any(|i| v.walkable(p + Vec2::from_angle(i as f32 * 0.393) * 2.3)));
            }
            for z in v.bridges {
                let p = Vec2::new(v.river(z), z);
                assert!(v.walkable(p) && !v.water(p));
                assert!(v.water(p + Vec2::Y * 3.));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
