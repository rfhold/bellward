//! Where feet can go in the world: all places on a fine grid, on every floor, and which of them
//! hang together. It is made once and holds only what stands still.
use crate::sim::{
    Actor, Server, Solid, WORLD,
    land::depth_at,
    solid::{SIDEWAYS, STEP, level},
};
use glam::{Vec2, vec2};
use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

/// Metres between two places.
pub(super) const PITCH: f32 = 0.25;
/// The furthest that a place moves out of a wall, so that no door falls between two of them.
const LOOSE: f32 = 0.2;
/// Unit of that shift.
const FINE: f32 = 0.002;
/// Water up to this depth is waded, and up to the first it does not count.
const WET: f32 = 0.1;
pub(super) const DEEP: f32 = 0.9;
/// Fewer places than this that hang together are the top of a wall or a cupboard.
const FEW: usize = 64;
/// Prices are twentieths of a metre: a step, one at an angle, and more beside something.
const PRICE: [u32; 2] = [5, 7];
const BESIDE: u32 = 2;
/// More where one has to squeeze round a corner.
const TIGHT: u32 = 6;
const WADING: u32 = 4;
/// What the shortest way costs for each step of its line, and a third more.
const SWIM: f32 = 6.5;
/// More for a place that a tree or a rock takes in the untouched world. Going round costs less.
const WILD: u32 = 24;
/// Above any price.
const RING: usize = 64;
/// From the middle of a trunk to a place where one passes, more than its radius.
const TRUNK: f32 = 0.5;
/// Reference points on the coast and in the central cave.
const COAST: usize = 12;
const MARKS: usize = COAST + 1;
const FAR: u16 = u16::MAX;
/// Steps to the neighbours, in a circle.
pub(super) const WAYS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Water {
    Dry,
    Shallow,
    Deep,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub cell: u32,
    pub height: f32,
    /// Places with the same number are reached without a stair. 0 on a stair.
    pub floor: u16,
    /// Places with the same number are reached without swimming.
    pub area: u16,
    pub stair: bool,
    /// From the middle of the cell, in units of `FINE`.
    off: [i8; 2],
    /// A bit for each neighbour that one can walk to.
    pub ways: u8,
    /// Those of them that one gets to without touching anything on the way.
    pub plain: u8,
    pub water: Water,
    /// In deep water the neighbour on the way to the shore.
    ashore: u8,
}
pub(crate) struct Map {
    low: Vec2,
    pub(super) wide: usize,
    pub(super) deep: usize,
    /// The first node of each cell, and the end. The nodes of a cell go upward.
    first: Vec<u32>,
    pub(super) nodes: Vec<Node>,
    marks: Vec<[u16; MARKS]>,
}
pub(crate) static MAP: LazyLock<Map> = LazyLock::new(|| {
    let world = Server::world();
    let wild = world.snapshot().actors.iter().filter(|a| a.kind.rooted());
    Map::new(&WORLD, wild)
});

/// Does the same work for many numbers on all processors.
fn each<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(16));
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..threads.min(count) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    if i >= count {
                        return;
                    }
                    let one = work(i);
                    done.lock().unwrap().push((i, one));
                }
            });
        }
    });
    let mut all = done.into_inner().unwrap();
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, one)| one).collect()
}

impl Map {
    fn new<'a>(solid: &Solid, wild: impl Iterator<Item = &'a Actor>) -> Self {
        let size = ((solid.high - solid.low) / PITCH).floor();
        let mut map = Self {
            low: solid.low,
            wide: size.x as usize + 1,
            deep: size.y as usize + 1,
            first: vec![0],
            nodes: vec![],
            marks: vec![],
        };
        for row in each(map.deep, |z| map.row(solid, z)) {
            for cell in row {
                map.nodes.extend(cell);
                map.first.push(map.nodes.len() as u32);
            }
        }
        map.connect(solid);
        map.sort_out();
        map.name_floors();
        map.find_shores();
        map.survey(wild);
        map
    }
    fn row(&self, solid: &Solid, z: usize) -> Vec<Vec<Node>> {
        let cell = |x: usize| {
            let cell = z * self.wide + x;
            let p = self.middle(cell);
            let land = &crate::terrain::TERRAIN;
            // Nobody is led over the edge of the island in the sky.
            if land.ocean(p) > crate::terrain::TIDE || land.sky(p) && land.shore(p) > -0.2 {
                return vec![];
            }
            let bare = solid.bare(p);
            let mut found: Vec<Node> = vec![];
            for h in solid.surfaces(p) {
                let mut h = solid.stand(p, h);
                let mut at = p;
                if !bare {
                    at = solid.slide(p, p, h).0;
                    h = solid.stand(at, h);
                }
                let off = (at - p) / FINE;
                if off.length() > LOOSE / FINE
                    || found.iter().any(|n| (n.height - h).abs() < 0.02)
                    || (solid.stand(at, h) - h).abs() > 0.001
                {
                    continue;
                }
                let off = [off.x.round() as i8, off.y.round() as i8];
                let node = Node {
                    cell: cell as u32,
                    height: h,
                    floor: 0,
                    area: 0,
                    stair: h.abs() > 0.06 && solid.on_stair(at, h),
                    off,
                    ways: 0,
                    plain: 0,
                    water: match depth_at(at, h) {
                        d if d < WET => Water::Dry,
                        d if d < DEEP => Water::Shallow,
                        _ => Water::Deep,
                    },
                    ashore: 0,
                };
                if solid.room(self.place(&node), h) {
                    found.push(node);
                }
            }
            found.sort_by(|a, b| a.height.total_cmp(&b.height));
            found
        };
        (0..self.wide).map(cell).collect()
    }
    pub(super) fn middle(&self, cell: usize) -> Vec2 {
        self.low + vec2((cell % self.wide) as f32, (cell / self.wide) as f32) * PITCH
    }
    fn place(&self, n: &Node) -> Vec2 {
        self.middle(n.cell as usize) + vec2(n.off[0].into(), n.off[1].into()) * FINE
    }
    pub(super) fn at(&self, node: u32) -> Vec2 {
        self.place(&self.nodes[node as usize])
    }
    /// The number of the cell at a place, or the closest one in the world.
    pub(super) fn cell(&self, p: Vec2) -> usize {
        let at = ((p - self.low) / PITCH).round();
        let x = at.x.clamp(0., self.wide as f32 - 1.) as usize;
        let z = at.y.clamp(0., self.deep as f32 - 1.) as usize;
        z * self.wide + x
    }
    /// All cells in which one cannot walk because of this tree or rock.
    pub(super) fn under(&self, tree: &Actor) -> impl Iterator<Item = usize> + use<> {
        let (at, far) = (tree.at, tree.radius() + TRUNK);
        let (a, b) = (self.cell(at - far), self.cell(at + far));
        let (wide, low) = (self.wide, self.low);
        (a / wide..=b / wide)
            .flat_map(move |z| (z * wide + a % wide)..=(z * wide + b % wide))
            .filter(move |c| {
                let p = low + vec2((c % wide) as f32, (c / wide) as f32) * PITCH;
                p.distance(at) < far
            })
    }
    /// All nodes in a square around a place.
    pub(super) fn around(&self, p: Vec2, by: f32) -> impl Iterator<Item = u32> + '_ {
        let (a, b) = (self.cell(p - by), self.cell(p + by));
        let (left, right) = (a % self.wide, b % self.wide);
        (a / self.wide..=b / self.wide).flat_map(move |z| {
            let row = z * self.wide;
            self.first[row + left]..self.first[row + right + 1]
        })
    }
    /// The highest node of the next cell to which feet can go up from this one.
    fn next(&self, n: &Node, way: usize) -> Option<u32> {
        let (x, z) = WAYS[way];
        let (wide, cell) = (self.wide as i32, n.cell as i32);
        let (x, z) = (cell % wide + x, cell / wide + z);
        if x < 0 || x >= wide || z < 0 || z >= self.deep as i32 {
            return None;
        }
        let cell = (z * wide + x) as usize;
        let all = self.first[cell]..self.first[cell + 1];
        if all.len() < 2 {
            return all.last();
        }
        let most = n.height + if n.water == Water::Deep { 0.62 } else { STEP } + 0.01;
        (all.rev()).find(|&i| {
            let next = &self.nodes[i as usize];
            next.height <= most + if next.stair { SIDEWAYS } else { 0. }
        })
    }
    /// The neighbour that one can walk to on this side.
    pub(super) fn step(&self, node: u32, way: usize) -> Option<u32> {
        let n = &self.nodes[node as usize];
        if n.ways & 1 << way == 0 {
            return None;
        }
        self.next(n, way)
    }
    /// The same, for some also into deep water. `step` only leads out of it.
    pub(super) fn go(&self, node: u32, way: usize, swims: bool) -> Option<u32> {
        if !swims {
            return self.step(node, way);
        }
        let next = self.next(&self.nodes[node as usize], way)?;
        let back = (way + 4) % 8;
        // From under the edge of a deck one gets out beside it, but the way back leads onto it.
        let same = self.next(&self.nodes[next as usize], back) == Some(node);
        let free = self.step(node, way).is_some() || self.step(next, back).is_some();
        (same && free).then_some(next)
    }
    /// Where one lands who steps over an edge on this side. There is no way back up.
    pub(super) fn fall(&self, node: u32, way: usize) -> Option<u32> {
        let high = self.nodes[node as usize].height;
        let next = self.next(&self.nodes[node as usize], way)?;
        let (to, low) = (self.at(next), self.nodes[next as usize].height);
        let free = WORLD.slide(self.at(node), to, high).0.distance(to) < 0.04;
        let lands = (WORLD.stand(to, high) - low).abs() < 0.02;
        (low < high && free && lands).then_some(next)
    }
    /// Tries every step with the rules for bodies.
    fn connect(&mut self, solid: &Solid) {
        const ROOMFUL: usize = 4096;
        let map = &*self;
        let ways = |i: usize| -> (u8, u8) {
            let n = &map.nodes[i];
            let (from, bare) = (map.place(n), solid.bare(map.middle(n.cell as usize)));
            let (mut ways, mut plain) = (0, 0);
            for way in 0..8 {
                let Some(next) = map.next(n, way).map(|j| &map.nodes[j as usize]) else {
                    continue;
                };
                let to = map.place(next);
                let free = bare && (n.height - next.height).abs() <= STEP || {
                    let end = solid.slide(from, to, n.height).0;
                    end.distance(to) < 0.04
                        && (solid.stand(to, n.height) - next.height).abs() < 0.02
                        && n.height - next.height <= STEP + if n.stair { SIDEWAYS } else { 0. }
                };
                ways |= u8::from(free) << way;
                let mut p = from;
                let straight = |k: i32| {
                    let on = from.lerp(to, k as f32 / 3.);
                    p = solid.slide(p, on, n.height).0;
                    p.distance(on) < 0.03
                };
                plain |= u8::from(free && (bare || (1..=3).all(straight))) << way;
            }
            (ways, plain)
        };
        let count = map.nodes.len();
        let all = each(count.div_ceil(ROOMFUL), |k| {
            let part = k * ROOMFUL..((k + 1) * ROOMFUL).min(count);
            part.map(ways).collect::<Vec<_>>()
        });
        for (n, all) in self.nodes.iter_mut().zip(all.concat()) {
            (n.ways, n.plain) = all;
        }
        // Only what can be walked back is a way, but one can always leave deep water.
        let both: Vec<u8> = (0..self.nodes.len() as u32)
            .map(|i| {
                let from = self.nodes[i as usize].water;
                let fine = |way: &usize| {
                    self.step(i, *way).is_some_and(|j| {
                        let back = || self.step(j, (way + 4) % 8) == Some(i);
                        let to = self.nodes[j as usize].water;
                        match from {
                            Water::Deep => to != Water::Deep || back(),
                            _ => to != Water::Deep && back(),
                        }
                    })
                };
                (0..8).filter(fine).fold(0, |all, way| all | 1 << way)
            })
            .collect();
        for (n, ways) in self.nodes.iter_mut().zip(both) {
            n.ways = ways;
        }
    }
    /// Numbers groups of nodes that hang together, from 1, and gives their sizes.
    fn groups(&self, part: impl Fn(&Node) -> bool) -> (Vec<u32>, Vec<usize>) {
        let (mut group, mut sizes) = (vec![0; self.nodes.len()], vec![0]);
        let mut open = vec![];
        for i in 0..self.nodes.len() as u32 {
            if group[i as usize] > 0 || !part(&self.nodes[i as usize]) {
                continue;
            }
            let name = sizes.len() as u32;
            sizes.push(0);
            group[i as usize] = name;
            open.push(i);
            while let Some(i) = open.pop() {
                sizes[name as usize] += 1;
                for j in (0..8).filter_map(|way| self.step(i, way)) {
                    if group[j as usize] == 0 && part(&self.nodes[j as usize]) {
                        group[j as usize] = name;
                        open.push(j);
                    }
                }
            }
        }
        (group, sizes)
    }
    /// Names the areas and forgets the tops of walls and all that leads nowhere.
    fn sort_out(&mut self) {
        let (group, sizes) = self.groups(|n| n.water != Water::Deep);
        let mut names = vec![0; sizes.len()];
        let big = (1..sizes.len()).filter(|&g| sizes[g] >= FEW);
        for (name, g) in big.enumerate() {
            names[g] = name as u16 + 1;
        }
        for (n, g) in self.nodes.iter_mut().zip(group) {
            n.area = names[g as usize];
        }
        let kept = |n: &Node| n.area > 0 || n.water == Water::Deep && n.ways > 0;
        let mut first = vec![0];
        let mut left = 0;
        for cell in 0..self.wide * self.deep {
            let all = self.first[cell] as usize..self.first[cell + 1] as usize;
            left += self.nodes[all].iter().filter(|n| kept(n)).count() as u32;
            first.push(left);
        }
        self.nodes.retain(kept);
        self.nodes.shrink_to_fit();
        self.first = first;
    }
    fn name_floors(&mut self) {
        let (group, _) = self.groups(|n| !n.stair && n.water != Water::Deep);
        for (n, g) in self.nodes.iter_mut().zip(group) {
            n.floor = g.min(u16::MAX.into()) as u16;
        }
    }
    /// From every place in deep water the way out of it.
    fn find_shores(&mut self) {
        let mut best = vec![u32::MAX; self.nodes.len()];
        let mut open = BinaryHeap::new();
        for i in 0..self.nodes.len() as u32 {
            if self.nodes[i as usize].water != Water::Deep {
                continue;
            }
            let land = |way: &usize| {
                let next = self.step(i, *way);
                next.is_some_and(|j| self.nodes[j as usize].area > 0)
            };
            if let Some(way) = (0..8).filter(land).min_by_key(|way| PRICE[way % 2]) {
                best[i as usize] = PRICE[way % 2];
                self.nodes[i as usize].ashore = way as u8;
                open.push(Reverse((PRICE[way % 2], i)));
            }
        }
        while let Some(Reverse((price, i))) = open.pop() {
            if price > best[i as usize] {
                continue;
            }
            for way in 0..8 {
                let Some(j) = self.step(i, way) else { continue };
                let (more, back) = (price + PRICE[way % 2], (way + 4) % 8);
                if self.nodes[j as usize].water == Water::Deep
                    && more < best[j as usize]
                    && self.step(j, back) == Some(i)
                {
                    best[j as usize] = more;
                    self.nodes[j as usize].ashore = back as u8;
                    open.push(Reverse((more, j)));
                }
            }
        }
        for (n, best) in self.nodes.iter_mut().zip(best) {
            if best == u32::MAX && n.water == Water::Deep {
                n.ways = 0;
            }
        }
    }
    /// The way out of deep water. It ends on the first place that is not deep.
    pub(super) fn ashore(&self, mut node: u32) -> Vec<u32> {
        let mut all = vec![node];
        while self.nodes[node as usize].water == Water::Deep {
            let way = self.nodes[node as usize].ashore.into();
            let Some(next) = self.step(node, way) else {
                break;
            };
            node = next;
            all.push(node);
        }
        all
    }
    /// What a step costs, the same in both directions.
    pub(super) fn price(&self, a: u32, b: u32, way: usize) -> u32 {
        let (a, b) = (&self.nodes[a as usize], &self.nodes[b as usize]);
        let wet = if a.water.max(b.water) == Water::Dry {
            1
        } else {
            WADING
        };
        let plain = a.plain & 1 << way != 0 && b.plain & 1 << ((way + 4) % 8) != 0;
        let more = match a.ways & b.ways {
            _ if !plain => TIGHT,
            0xff => 0,
            _ => BESIDE,
        };
        PRICE[way % 2] * wet + more
    }
    /// Prices of the way from the ends of the world to every place.
    fn survey<'a>(&mut self, wild: impl Iterator<Item = &'a Actor>) {
        let map = &*self;
        let mut taken = vec![false; map.nodes.len()];
        for a in wild {
            for c in map.under(a) {
                for n in map.first[c]..map.first[c + 1] {
                    taken[n as usize] |= level(map.nodes[n as usize].height, a.lift);
                }
            }
        }
        let taken = |i: u32| taken[i as usize];
        let home = {
            let (group, sizes) = (map.nodes.iter().map(|n| n.area), &mut vec![0; 1 << 16]);
            group.for_each(|a| sizes[usize::from(a)] += 1);
            (1..sizes.len()).max_by_key(|&a| sizes[a]).unwrap_or(0) as u16
        };
        let coast = |k: usize| {
            let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / COAST as f32 + 0.4);
            let middle = map.middle(map.deep / 2 * map.wide + map.wide / 2);
            let far = |i: u32| {
                let to = map.at(i) - middle;
                to.dot(way) - 3. * to.perp_dot(way).abs()
            };
            (0..map.nodes.len() as u32)
                .filter(|i| map.nodes[*i as usize].area == home)
                .max_by(|a, b| far(*a).total_cmp(&far(*b)))
        };
        let all = each(MARKS, |k| {
            use crate::terrain::cave;
            // Above a tunnel, progress means getting closer to a stair.
            let from = if k == COAST {
                map.here(cave::HALL, cave::FLOOR)
            } else {
                coast(k)
            };
            let mut best = vec![FAR; map.nodes.len()];
            let mut ring = vec![vec![]; RING];
            let (mut now, mut left) = (0, 0);
            if let Some(from) = from {
                best[from as usize] = 0;
                ring[0].push(from);
                left = 1;
            }
            while left > 0 {
                while let Some(i) = ring[now % RING].pop() {
                    left -= 1;
                    if usize::from(best[i as usize]) != now {
                        continue;
                    }
                    for way in 0..8 {
                        let Some(j) = map.step(i, way) else { continue };
                        let tree = if taken(i) || taken(j) { WILD } else { 0 };
                        let more = now + (map.price(i, j, way) + tree) as usize;
                        if more < best[j as usize].into() {
                            best[j as usize] = more as u16;
                            ring[more % RING].push(j);
                            left += 1;
                        }
                    }
                }
                now += 1;
            }
            best
        });
        self.marks = (0..self.nodes.len())
            .map(|i| std::array::from_fn(|k| all[k][i]))
            .collect();
    }
    /// The way between two places costs about this at least. Where trees have been felled it can
    /// be less.
    pub(super) fn least(&self, a: u32, b: u32) -> u32 {
        let (a, b) = (&self.marks[a as usize], &self.marks[b as usize]);
        let mut least = 0;
        for (a, b) in a.iter().zip(b) {
            if *a != FAR && *b != FAR {
                least = least.max(a.abs_diff(*b));
            }
        }
        least.into()
    }
    /// The same where one may swim, which the prices to the marks do not know. It says a little too
    /// much: half as many places are looked at, and hardly any way gets longer.
    pub(super) fn least_wet(&self, a: u32, b: u32) -> u32 {
        let [a, b] = [a, b].map(|i| self.middle(self.nodes[i as usize].cell as usize));
        self.direct(a, b)
    }
    pub(super) fn direct(&self, a: Vec2, b: Vec2) -> u32 {
        (a.distance(b) / PITCH * SWIM) as u32
    }
    /// The node on which somebody stands.
    pub(super) fn here(&self, at: Vec2, height: f32) -> Option<u32> {
        let mut best = (0.45, None);
        for i in self.around(at, 0.4) {
            let n = &self.nodes[i as usize];
            // Feet follow a stair a little late.
            let off = (n.height - height).abs();
            let far = self.place(n).distance(at) + off * 0.3;
            if off < 0.7 && far < best.0 {
                best = (far, Some(i));
            }
        }
        best.1
    }
    #[cfg(test)]
    pub(super) fn bytes(&self) -> usize {
        self.first.len() * 4
            + self.nodes.len() * size_of::<Node>()
            + self.marks.len() * size_of::<[u16; MARKS]>()
    }
}
