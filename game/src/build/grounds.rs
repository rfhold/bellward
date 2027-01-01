//! Places what `yard.rs` builds. `beside` gives a building its earth and beds. `pave` lays the stones
//! and boards of the whole world at once, on one pattern, so a path runs into a yard without a seam.
use super::{
    CELL, Recipe,
    land::{
        Cover, Edging, Foot, Patch, Planting, Shape, Soil, doors, floors, foot, metres, pieces,
        rim, to_segment, wave,
    },
    plan::{Edge, Plan, Storey, covers},
    props::Kind,
    resolve::{Cut, Part},
    shape::{area, clip, hull, rectangle},
    yard::{
        Bank, FITTED, LOOSE, Mound, Paving, Plant, Rim, SQUARE, SUNK, Treads, WHOLE, across,
        chance, room, rows, stone_at, within,
    },
};
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::FRAC_PI_4,
};

fn part(recipe: Recipe, at: Vec2, along: Vec2) -> Part {
    Part {
        recipe,
        low: None,
        cut: Cut::Keep,
        at: vec3(at.x, 0., at.y),
        turn: f32::atan2(-along.y, along.x),
        level: 0,
    }
}
fn cm(v: f32) -> i32 {
    (v * 100.).round() as i32
}
fn short(p: Vec2) -> [i16; 2] {
    [cm(p.x) as i16, cm(p.y) as i16]
}
fn is_bed(cover: &Cover) -> bool {
    cover.edging != Edging::None || cover.planting != Planting::None
}
/// What belongs to one building: earth along its outer edges, and its beds.
pub fn beside(plan: &Plan) -> Vec<Part> {
    let mut out = vec![];
    let sides = all_sides(plan);
    if let Some(ground) = plan.storeys.first() {
        banks(&mut out, ground, &sides);
    }
    for cover in plan.covers.iter().filter(|c| is_bed(c)) {
        bed(&mut out, cover, &sides);
    }
    out
}
fn all_sides(plan: &Plan) -> Vec<Side> {
    let ground = plan.storeys.first();
    ground.map(|g| sides(plan, g)).unwrap_or_default()
}
fn to_wall(sides: &[Side], p: Vec2) -> f32 {
    let to = sides.iter().map(|s| to_segment(p, s.a, s.b));
    to.fold(f32::MAX, f32::min)
}

/// Everything a plan does to the ground, placed by `to`.
pub fn patches(plan: &Plan, to: impl Fn(Vec2) -> Vec2) -> Vec<Patch> {
    let sides = all_sides(plan);
    let mut out: Vec<Patch> = vec![];
    let mut add = |soil, shape: Shape, stray, swell, foot| {
        let fitted = plan.covers.iter().any(|c| c.fitted && c.shape == shape);
        out.push(Patch {
            soil,
            shape: shape.placed(&to),
            stray,
            swell,
            fades: [false; 2],
            foot,
            fitted,
        });
    };
    for c in &plan.covers {
        if is_bed(c) {
            let stray = if c.edging == Edging::None { 0.12 } else { 0. };
            add(c.soil, Shape::Area(outline(c, &sides)), stray, 0., false);
            continue;
        }
        let (stray, swell) = match (&c.shape, c.soil) {
            (Shape::Area(_), _) => (0.42, 0.),
            (_, Soil::Planks) => (0.25, 0.),
            (_, Soil::Flags | Soil::Cobbles) => (0.32, 0.20),
            _ => (0.40, 0.30),
        };
        add(c.soil, c.shape.clone(), stray, swell, false);
    }
    for s in sides.iter().filter(|s| s.foot.soil != Soil::Water) {
        let half = s.foot.reach as f32 / 100. + 0.14;
        add(
            s.foot.soil,
            Shape::Line(vec![s.a, s.b], half),
            0.12,
            0.42,
            true,
        );
    }
    let Some(ground) = plan.storeys.first() else {
        return out;
    };
    let wet = |p| {
        let mut wet = sides.iter().filter(|s| s.foot.soil == Soil::Water);
        wet.any(|s| to_segment(p, s.a, s.b) < 0.05)
    };
    for (p, n, half) in doors(ground).into_iter().filter(|d| !wet(d.0)) {
        let way = Shape::Line(vec![p, p + n * 1.35], half * 0.9);
        add(Soil::Dirt, way, 0.2, 0.25, false);
    }
    let laid = floors(ground);
    for prop in &ground.props {
        let plant = matches!(prop.kind, Kind::Plant(_));
        if prop.lift == 0. && !covers(&laid, prop.at) && !prop.kind.hung() && !plant {
            let size = if prop.kind == Kind::Lantern {
                0.16
            } else {
                0.3
            };
            let at = prop.at * CELL;
            let round = (0..6).map(|i| at + Vec2::from_angle(i as f32 * 1.047) * size);
            add(Soil::Dirt, Shape::Area(round.collect()), 0.22, 0., false);
        }
    }
    out
}
/// Convex outlines that stones are cut round, placed by `to`: floors, walls, door stones and beds.
pub fn blocks(plan: &Plan, parts: &[Part], to: impl Fn(Vec2) -> Vec2) -> Vec<Vec<Vec2>> {
    let mut out = vec![];
    if let Some(ground) = plan.storeys.first() {
        out.extend(pieces(&floors(ground)));
        for e in ground.walls.keys() {
            let (a, b) = (metres(e.0), metres(e.1));
            let n = (b - a).normalize().perp() * 0.2;
            out.push(vec![a - n, b - n, b + n, a + n]);
        }
    }
    for part in parts {
        if part.recipe == Recipe::Prop(Kind::Step) && part.at.y < 0.05 {
            let turn = Quat::from_rotation_y(part.turn);
            let step = rectangle(vec2(-0.86, -0.4), vec2(0.86, 0.36));
            let place = |p: Vec2| part.at + turn * vec3(p.x, 0., p.y);
            out.push(
                step.into_iter()
                    .map(|p| place(p))
                    .map(|p| vec2(p.x, p.z))
                    .collect(),
            );
        }
    }
    let sides = all_sides(plan);
    for cover in plan.covers.iter().filter(|c| is_bed(c)) {
        let points = hull(outline(cover, &sides));
        let middle = points.iter().sum::<Vec2>() / points.len() as f32;
        let more = if cover.edging == Edging::None {
            0.
        } else {
            0.1
        };
        let wider = |p: &Vec2| *p + (*p - middle).normalize_or_zero() * more;
        out.push(points.iter().map(wider).collect());
    }
    out.into_iter()
        .map(|b| b.into_iter().map(&to).collect())
        .collect()
}
/// Finds the ends of paths that lead nowhere.
pub fn fade(patches: &mut [Patch], blocks: &[Vec<Vec2>]) {
    let free = |i: usize, p: Vec2| {
        let mut others = patches.iter().enumerate().filter(|(k, _)| *k != i);
        let block = |b: &Vec<Vec2>| Shape::Area(b.clone()).distance(p) < 0.8;
        !others.any(|(_, o)| o.distance(p) < 0.3) && !blocks.iter().any(block)
    };
    let ends: Vec<[bool; 2]> = patches
        .iter()
        .enumerate()
        .map(|(i, patch)| match &patch.shape {
            Shape::Line(points, _) if !patch.foot => {
                [points[0], points[points.len() - 1]].map(|p| free(i, p))
            }
            _ => [false; 2],
        })
        .collect();
    for (patch, ends) in patches.iter_mut().zip(ends) {
        patch.fades = ends;
    }
}

/// The middle of every paving stone.
pub fn stones(parts: &[Part]) -> Vec<(Soil, Vec2)> {
    let mut out = vec![];
    for part in parts {
        if let Recipe::Paving(paving) = &part.recipe {
            let n = across(paving.soil);
            let ids = paving.stones.iter().map(|s| s.0);
            for id in ids.chain(paving.cut.iter().map(|s| s.0)) {
                let at = stone_at(paving.soil, i32::from(id) % n, i32::from(id) / n);
                out.push((paving.soil, vec2(part.at.x, part.at.z) + at));
            }
        }
    }
    out
}
/// One stretch of outer edge. The way out is to the right of a to b, as `Vec2::perp`.
struct Side {
    a: Vec2,
    b: Vec2,
    foot: Foot,
}
impl Side {
    fn along(&self) -> Vec2 {
        (self.b - self.a).normalize()
    }
}
fn sides(plan: &Plan, ground: &Storey) -> Vec<Side> {
    let mut left: Vec<Side> = rim(ground)
        .into_iter()
        .map(|(e, n): (Edge, Vec2)| {
            let (a, b) = (metres(e.0), metres(e.1));
            let (a, b) = if (b - a).perp().dot(n) > 0. {
                (a, b)
            } else {
                (b, a)
            };
            let mut foot = foot(plan, ground, e);
            // Only walls stand on stones in the water, a deck has its posts.
            if foot.soil == Soil::Water && !ground.walls.contains_key(&e) {
                foot.high = 0;
            }
            Side { a, b, foot }
        })
        .collect();
    let mut out: Vec<Side> = vec![];
    while let Some(mut s) = left.pop() {
        // Straight on with the same foot is still the same side.
        let fits = |s: &Side, o: &Side| s.foot == o.foot && s.along().dot(o.along()) > 0.99;
        loop {
            if let Some(i) = left
                .iter()
                .position(|o| o.a.distance(s.b) < 0.01 && fits(&s, o))
            {
                s.b = left.swap_remove(i).b;
            } else if let Some(i) = left
                .iter()
                .position(|o| o.b.distance(s.a) < 0.01 && fits(&s, o))
            {
                s.a = left.swap_remove(i).a;
            } else {
                break;
            }
        }
        out.push(s);
    }
    out.sort_by_key(|s| (cm(s.a.y), cm(s.a.x), cm(s.b.y), cm(s.b.x)));
    out
}
fn banks(out: &mut Vec<Part>, ground: &Storey, sides: &[Side]) {
    let doors = doors(ground);
    for s in sides.iter().filter(|s| s.foot.high > 0) {
        let along = s.along();
        // Eighths of a turn to the next side, as one follows the wall. A free end turns by four.
        let turn = |from: Vec2, to: Vec2| {
            let turn = (-from.angle_to(to) / FRAC_PI_4).round() as i8;
            if turn == -4 { 4 } else { turn }
        };
        let next = sides
            .iter()
            .filter(|o| o.a.distance(s.b) < 0.01)
            .map(|o| turn(along, o.along()))
            .min();
        let last = sides
            .iter()
            .filter(|o| o.b.distance(s.a) < 0.01)
            .map(|o| turn(o.along(), along))
            .min();
        if next == Some(4) {
            // Round the end of a wall that stands free.
            let bank = Bank {
                foot: s.foot,
                length: 0,
                ends: [2, 2],
                gaps: vec![],
                seed: 0,
            };
            out.push(part(Recipe::Bank(bank), s.b, -along.perp()));
        }
        let gaps = doors
            .iter()
            .filter(|(p, n, _)| n.dot(along.perp()) > 0.9 && to_segment(*p, s.a, s.b) < 0.05)
            .map(|(p, _, half)| (cm(p.distance(s.a)), cm(*half)));
        let mut gaps: Vec<_> = gaps.collect();
        gaps.sort_unstable();
        let bank = Bank {
            foot: s.foot,
            length: cm(s.a.distance(s.b)),
            ends: [last, next].map(|e| match e.unwrap_or(0) {
                4 => 2,
                e => e,
            }),
            gaps,
            seed: (cm(s.a.x + s.a.y * 3.) / 200).rem_euclid(4) as u8,
        };
        out.push(part(Recipe::Bank(bank), s.a, along));
    }
}

/// Convex outlines, found by place.
#[derive(Default)]
struct Blocks {
    all: Vec<Vec<Vec2>>,
    near: BTreeMap<(i32, i32), Vec<usize>>,
}
impl Blocks {
    fn add(&mut self, block: Vec<Vec2>) {
        let low = block
            .iter()
            .copied()
            .reduce(Vec2::min)
            .unwrap_or_default()
            .floor();
        let high = block
            .iter()
            .copied()
            .reduce(Vec2::max)
            .unwrap_or_default()
            .floor();
        for z in low.y as i32..=high.y as i32 {
            for x in low.x as i32..=high.x as i32 {
                self.near.entry((x, z)).or_default().push(self.all.len());
            }
        }
        self.all.push(block);
    }
    fn round(&self, p: Vec2, reach: f32) -> BTreeSet<usize> {
        let (low, high) = ((p - reach).floor(), (p + reach).floor());
        let mut out = BTreeSet::new();
        for z in low.y as i32..=high.y as i32 {
            for x in low.x as i32..=high.x as i32 {
                out.extend(self.near.get(&(x, z)).into_iter().flatten());
            }
        }
        out
    }
    fn hold(&self, p: Vec2) -> bool {
        let mut near = self.round(p, 0.).into_iter();
        near.any(|i| Shape::Area(self.all[i].clone()).distance(p) < 0.)
    }
    /// The stone cut to fit beside everything it touches, and whether it was cut.
    fn fit(&self, mut stone: Vec<Vec2>, at: Vec2) -> Option<(Vec<Vec2>, bool)> {
        let whole = area(&stone);
        let mut cut = false;
        for i in self.round(at, 0.6) {
            let block = &self.all[i];
            if within(stone.clone(), block).is_empty() {
                continue;
            }
            // The side of the block that faces the middle of the stone most.
            let middle = block.iter().sum::<Vec2>() / block.len() as f32;
            let sides = (0..block.len()).map(|k| {
                let (a, b) = (block[k], block[(k + 1) % block.len()]);
                let n = (b - a).perp().normalize_or_zero();
                let n = if n.dot(a - middle) < 0. { -n } else { n };
                (n.dot(at - a), n, n.dot(a))
            });
            let (far, n, limit) = sides.max_by(|a, b| a.0.total_cmp(&b.0))?;
            if far <= 0. {
                return None;
            }
            stone = clip(&stone, -n, -limit - 0.022);
            cut = true;
        }
        (area(&stone) > whole * 0.3).then_some((stone, cut))
    }
}
/// Distance to the rim of all patches with one soil. They grow together where they meet.
fn field(patches: &[&Patch], p: Vec2) -> f32 {
    patches.iter().fold(9., |near: f32, patch| {
        let d = patch.distance(p);
        let h = (0.6 - (near - d).abs()).max(0.) / 0.6;
        near.min(d) - h * h * 0.15
    })
}
type Square = (i32, i32);
/// Stones, boards and pebbles for the whole world. Where two kinds of stone meet, the larger ones
/// lie first and the smaller ones are cut to fit.
pub fn pave(patches: &[Patch], solid: &[Vec<Vec2>]) -> Vec<Part> {
    let mut out = vec![];
    let mut blocks = Blocks::default();
    solid.iter().for_each(|b| blocks.add(b.clone()));
    let of = |soil: Soil| -> Vec<&Patch> { patches.iter().filter(|p| p.soil == soil).collect() };
    let (flags, cobbles) = (of(Soil::Flags), of(Soil::Cobbles));
    let paved = |p: Vec2| field(&flags, p).min(field(&cobbles, p));
    for patch in patches
        .iter()
        .filter(|p| matches!(p.soil, Soil::Steps | Soil::Planks))
    {
        treads(&mut out, patch, &mut blocks, &paved);
    }
    for (soil, patches) in [(Soil::Flags, &flags), (Soil::Cobbles, &cobbles)] {
        let mut squares: BTreeMap<Square, Paving> = BTreeMap::new();
        let mut done: Vec<Vec<Vec2>> = vec![];
        let n = across(soil);
        let pitch = SQUARE / n as f32;
        spots(soil, patches, |x, z, p| {
            let d = field(patches, p) + 0.16 * wave(p * 0.9, 21);
            if d > 0.6 {
                return;
            }
            let id = (z.rem_euclid(n) * n + x.rem_euclid(n)) as u8;
            let square = (x.div_euclid(n), z.div_euclid(n));
            let low = vec2(square.0 as f32, square.1 as f32) * SQUARE;
            let [edge, moss, tuft] = [6, 7, 8].map(|salt| chance(x, z, salt));
            let paving = squares.entry(square).or_insert_with(|| Paving::new(soil));
            // A stone is missing more often the further out it would be.
            let there = edge > ((d + 0.12) / 0.5).clamp(0., 1.);
            let fitted = there.then(|| blocks.fit(room(soil, x, z), p)).flatten();
            let Some((mut shape, mut cut)) = fitted else {
                if blocks.hold(p) {
                    return;
                }
                if d > 0. && edge < 0.07 {
                    paving.stones.push((id, LOOSE));
                } else if d > -0.5 && tuft < 0.42 {
                    paving.tufts.push(grass(p - low, 0.6 + tuft));
                }
                return;
            };
            let outer = d > -0.24;
            if outer {
                // Worn round where no neighbour holds it.
                for i in 0..7 {
                    let n = Vec2::from_angle(i as f32 * 0.8976 + edge * 6.);
                    shape = clip(
                        &shape,
                        n,
                        n.dot(p) + pitch * (0.42 + 0.13 * chance(x, z, 30 + i)),
                    );
                }
                cut = true;
            }
            // Only the place in the square counts inside, so full squares are equal.
            let inner = chance(x.rem_euclid(n), z.rem_euclid(n), 5) < 0.07;
            let sunk = inner || (outer && moss < 0.25 + 1.4 * (d + 0.24));
            let close = patches.iter().any(|q| q.fitted && q.distance(p) < 0.3);
            let look = match (sunk, close) {
                (true, false) => SUNK,
                (false, false) => WHOLE,
                (true, true) => SUNK + FITTED,
                (false, true) => WHOLE + FITTED,
            };
            let often = match d {
                d if d > -0.3 => 0.30,
                d if d > -0.9 => 0.07,
                _ if cut => 0.16,
                _ => 0.,
            };
            if tuft < often
                && let Some(p) = shape.first()
            {
                paving.tufts.push(grass(*p - low, 0.35 + tuft));
            }
            done.push(shape.clone());
            if cut {
                let shape = shape.iter().map(|p| short(*p - low)).collect();
                paving.cut.push((id, look, shape));
            } else {
                paving.stones.push((id, look));
            }
        });
        done.into_iter().for_each(|s| blocks.add(s));
        lay(&mut out, squares);
    }
    for soil in [Soil::Gravel, Soil::Dirt] {
        let patches: Vec<&Patch> = of(soil).into_iter().filter(|p| !p.foot).collect();
        let mut squares: BTreeMap<Square, Paving> = BTreeMap::new();
        let n = across(soil);
        spots(soil, &patches, |x, z, p| {
            let d = field(&patches, p);
            let dense = match (soil, d < -0.3, d < 0.2, d < 0.7) {
                (Soil::Gravel, true, ..) => 0.05,
                (Soil::Gravel, _, true, _) => 0.20,
                (Soil::Gravel, .., true) => 0.06,
                (_, true, ..) => 0.012,
                (_, _, true, _) => 0.06,
                (.., true) => 0.03,
                _ => return,
            };
            // They gather in some places and lack in others.
            let some = wave(p * 0.8, 9) * 0.5 + 0.5;
            if chance(x, z, 6) > dense * (0.15 + 3.2 * some * some * some) || blocks.hold(p) {
                return;
            }
            let id = (z.rem_euclid(n) * n + x.rem_euclid(n)) as u8;
            let square = (x.div_euclid(n), z.div_euclid(n));
            let paving = squares.entry(square).or_insert_with(|| Paving::new(soil));
            paving.stones.push((id, LOOSE));
        });
        lay(&mut out, squares);
    }
    out
}
/// Place and size of a tuft in a square.
fn grass(p: Vec2, size: f32) -> [i16; 3] {
    let [x, z] = short(p);
    [x, z, cm(size) as i16]
}
/// Every place of a pattern on or near some patches, once.
fn spots(soil: Soil, patches: &[&Patch], mut at: impl FnMut(i32, i32, Vec2)) {
    let pitch = SQUARE / across(soil) as f32;
    let mut done = BTreeSet::new();
    for patch in patches {
        let (low, high) = patch.shape.bounds();
        let from = ((low - 1.2) / pitch).floor();
        let to = ((high + 1.2) / pitch).ceil();
        for z in from.y as i32..to.y as i32 {
            for x in from.x as i32..to.x as i32 {
                let p = stone_at(soil, x, z);
                if patch.shape.distance(p) < 1.3 && done.insert((x, z)) {
                    at(x, z, p);
                }
            }
        }
    }
}
fn lay(out: &mut Vec<Part>, squares: BTreeMap<Square, Paving>) {
    for ((x, z), mut paving) in squares {
        if paving.stones.is_empty() && paving.cut.is_empty() && paving.tufts.is_empty() {
            continue;
        }
        paving.stones.sort_unstable();
        paving.cut.sort_unstable();
        let at = vec2(x as f32, z as f32) * SQUARE;
        out.push(part(Recipe::Paving(paving), at, Vec2::X));
    }
}

/// Single stones or boards, one after the other. Every few of them are one part.
fn treads(out: &mut Vec<Part>, patch: &Patch, blocks: &mut Blocks, paved: &dyn Fn(Vec2) -> f32) {
    let Shape::Line(points, half) = &patch.shape else {
        return;
    };
    let steps = patch.soil == Soil::Steps;
    let long: f32 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    let on = |at: f32| -> Vec2 {
        let mut left = at.clamp(0., long);
        for w in points.windows(2) {
            let d = w[0].distance(w[1]);
            if left <= d {
                return w[0].lerp(w[1], left / d.max(1e-6));
            }
            left -= d;
        }
        points[points.len() - 1]
    };
    let key = cm(points[0].x + points[0].y * 3.);
    let luck = |i: i32, salt: i32| chance(key + i, salt, 40);
    let (mut at, mut i) = (0.1, 0);
    let mut spots: Vec<(Vec2, [f32; 3])> = vec![];
    while at < long {
        let [a, b, c, d] = [1, 2, 3, 4].map(|salt| luck(i, salt));
        let ahead = patch.moved(on(at + 0.2)) - patch.moved(on(at - 0.2));
        let along = ahead.normalize_or(Vec2::X);
        let mut p = patch.moved(on(at));
        let (size, turn) = if steps {
            let side = if i % 2 == 0 { 0.2 } else { -0.2 };
            p += along.perp() * half * (side + 0.9 * (a - 0.5));
            at += 0.52 + 0.26 * b;
            let size = vec2(0.22 + 0.14 * c, 0.18 + 0.13 * d) * (half / 0.45).clamp(0.8, 1.3);
            (size, (b - 0.5) * 1.2)
        } else {
            let thin = 0.075 + 0.045 * a;
            p += along.perp() * 0.14 * (b - 0.5);
            at += thin * 2. + 0.012 + 0.03 * c;
            // One in a dozen broke off.
            let left = if d < 0.08 { 0.62 } else { 0.94 + 0.14 * d };
            (vec2(thin, half * left), (c - 0.5) * 0.08)
        };
        i += 1;
        let gone = !steps && luck(i, 5) < 0.04;
        if gone || blocks.hold(p) || paved(p) < if steps { -0.1 } else { -0.3 } {
            continue;
        }
        spots.push((p, [along.to_angle() + turn, size.x, size.y]));
    }
    for (p, [turn, u, v]) in &spots {
        let x = Vec2::from_angle(*turn);
        let corner = |a: f32, b: f32| *p + x * a * u * 0.9 + x.perp() * b * v * 0.9;
        blocks.add(vec![
            corner(-1., -1.),
            corner(1., -1.),
            corner(1., 1.),
            corner(-1., 1.),
        ]);
    }
    for group in spots.chunks(if steps { 6 } else { 12 }) {
        let at = group[0].0;
        let items = group.iter().map(|(p, [turn, u, v])| {
            let [x, z] = short(*p - at);
            [
                x,
                z,
                turn.to_degrees().round() as i16,
                cm(*u) as i16,
                cm(*v) as i16,
            ]
        });
        let treads = Treads {
            soil: patch.soil,
            items: items.collect(),
        };
        out.push(part(Recipe::Treads(treads), at, Vec2::X));
    }
}

/// The outline of a bed, with the bed to the left of every side. Carpentry is straight, and so is
/// the side at a wall. All else swells and has round corners.
fn outline(cover: &Cover, sides: &[Side]) -> Vec<Vec2> {
    let mut points = cover.shape.points().to_vec();
    let middle = points.iter().sum::<Vec2>() / points.len() as f32;
    if (points[1] - points[0]).perp().dot(middle - points[0]) > 0. {
        points.reverse();
    }
    if matches!(cover.edging, Edging::Logs | Edging::Boards) {
        return points;
    }
    let mut out: Vec<Vec2> = vec![];
    let n = points.len();
    for i in 0..n {
        let (a, p, b) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
        let cut = |to: Vec2| p + (to - p) * (0.42 / p.distance(to)).min(0.38);
        if to_wall(sides, p) < 0.45 {
            out.push(p);
        } else {
            let (u, v) = (cut(a), cut(b));
            out.extend((0..5).map(|k| {
                let t = k as f32 / 4.;
                u.lerp(p, t).lerp(p.lerp(v, t), t)
            }));
        }
        let (from, to) = (out[out.len() - 1], cut(b));
        let k = (from.distance(to) / 0.3).round().max(1.) as usize;
        out.extend((1..k).map(|j| from.lerp(to, j as f32 / k as f32)));
    }
    for p in &mut out {
        let by = 0.10 * wave(*p * 1.4, 11) + 0.15 * wave(*p * 0.6, 12);
        *p += (*p - middle).normalize_or_zero()
            * by
            * ((to_wall(sides, *p) - 0.45) / 0.3).clamp(0., 1.);
    }
    out
}
fn bed(out: &mut Vec<Part>, cover: &Cover, sides: &[Side]) {
    let wall = |p: Vec2| to_wall(sides, p);
    let points = outline(cover, sides);
    let shape = Shape::Area(points.clone());
    let low = points.iter().copied().reduce(Vec2::min).unwrap_or_default();
    let mound = Mound {
        outline: points.iter().map(|p| short(*p - low)).collect(),
        rows: cover.soil == Soil::Tilled,
    };
    out.push(part(Recipe::Mound(mound), low, Vec2::X));
    let n = points.len();
    let key = (cm(low.x), cm(low.y));
    if cover.edging == Edging::Stones {
        // A wall holds its own side, so the stones start and end there.
        let first = (0..n).find(|&i| wall(points[i]) < 0.45 && wall(points[(i + 1) % n]) >= 0.45);
        let mut line: Vec<Vec2> = vec![];
        for k in 0..=n {
            let p = points[(first.unwrap_or(0) + k) % n];
            if k > 0 && first.is_some() && wall(p) < 0.45 {
                line.push(p);
                break;
            }
            line.push(p);
        }
        let rim = Rim {
            edging: cover.edging,
            line: line.iter().map(|p| short(*p - low)).collect(),
            seed: (chance(key.0, key.1, 9) * 200.) as u8,
        };
        out.push(part(Recipe::Rim(rim), low, Vec2::X));
    } else if cover.edging != Edging::None {
        for (i, &a) in points.iter().enumerate() {
            let b = points[(i + 1) % n];
            if wall(a.lerp(b, 0.5)) > 0.45 {
                let rim = Rim {
                    edging: cover.edging,
                    line: vec![[0, 0], [cm(a.distance(b)) as i16, 0]],
                    seed: i as u8 % 3,
                };
                out.push(part(Recipe::Rim(rim), a, (b - a).normalize()));
            }
        }
    }
    let mut plant = |plant: Plant, p: Vec2, i: i32, lift: f32| {
        let variant = (chance(key.0 + i, key.1, 1) * 3.99) as u8;
        let turn = Vec2::from_angle(chance(i, key.1, 2) * 6.28);
        let mut part = part(Recipe::Plant(plant, variant), p, turn);
        part.at += Vec3::Y * lift;
        out.push(part);
    };
    if cover.planting == Planting::Greens {
        let local: Vec<Vec2> = hull(points.iter().map(|p| *p - low).collect());
        for (r, (a, b)) in rows(&local).into_iter().enumerate() {
            let kind = if r % 2 == 0 {
                Plant::Cabbage
            } else {
                Plant::Leek
            };
            let n = (a.distance(b) / 0.46).floor().max(1.) as i32;
            for i in 0..=n {
                // A few were picked, and nobody plants to the centimetre.
                let k = i + r as i32 * 40;
                if chance(key.0 + i, key.1 + r as i32, 3) > 0.12 {
                    let off = vec2(chance(k, key.0, 13) - 0.5, chance(k, key.0, 14) - 0.5) * 0.12;
                    plant(kind, low + a.lerp(b, i as f32 / n as f32) + off, k, 0.07);
                }
            }
        }
        return;
    }
    let every = match cover.planting {
        Planting::None => return,
        Planting::Shrubs => 0.62,
        Planting::Mixed => 0.44,
        _ => 0.40,
    };
    let two = [chance(key.0, key.1, 4), chance(key.0, key.1, 5)].map(|c| (c * 3.99) as u8);
    let high = points.iter().copied().reduce(Vec2::max).unwrap_or_default();
    let count = ((high - low) / every).ceil();
    for z in 0..count.y as i32 {
        for x in 0..count.x as i32 {
            let i = z * 64 + x;
            let shift = vec2(chance(x + key.0, z, 6) - 0.5, chance(x, z + key.1, 7) - 0.5) * 0.9;
            let p = low + (vec2(x as f32, z as f32) + 0.5 + shift) * every;
            // Some spots stay bare.
            if shape.distance(p) > -0.08 || chance(x + key.0, z + key.1, 15) < 0.10 {
                continue;
            }
            // One kind grows in drifts beside another.
            let pick = (chance(x + key.1, z + key.0, 8) * 0.45 + wave(p * 1.1, 16) * 0.55 + 0.27)
                .clamp(0., 0.999);
            let flowers = Plant::Flowers(two[usize::from(pick > 0.42)]);
            let kind = match cover.planting {
                Planting::Flowers if pick > 0.80 => Plant::Grass,
                Planting::Flowers => flowers,
                Planting::Herbs if pick > 0.72 => Plant::Grass,
                Planting::Herbs => Plant::Lavender,
                Planting::Shrubs if pick > 0.72 => Plant::Grass,
                Planting::Shrubs => Plant::Bush,
                // Tall ones stand at the wall, flowers in front.
                _ if wall(p) < 0.66 && pick < 0.6 => Plant::Bush,
                _ if pick > 0.66 => Plant::Lavender,
                _ if pick > 0.52 => Plant::Grass,
                _ => flowers,
            };
            plant(kind, p, i, 0.07);
        }
    }
    // A few came up outside.
    let middle = (low + high) / 2.;
    for (i, p) in points.iter().enumerate() {
        let i = i as i32 + 9000;
        let luck = chance(key.0 + i, key.1, 17);
        if luck < 0.16 && wall(*p) > 0.7 {
            let p = *p + (*p - middle).normalize_or_zero() * (0.2 + luck * 2.);
            let kind = if luck < 0.07 {
                Plant::Flowers(two[0])
            } else {
                Plant::Grass
            };
            plant(kind, p, i, 0.);
        }
    }
}
