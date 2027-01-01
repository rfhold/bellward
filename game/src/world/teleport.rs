//! The teleport circles as one sees them: old rune stones round a floor of flags, with the sigil of
//! the place cut into them. `light.rs` draws what shines.
use crate::{
    draw::*,
    models::{Facet, facets, item_facets},
    sim::teleport::{CIRCLES, Circle, rings},
};
use glam::{Vec2, Vec3, vec2};
use std::sync::LazyLock;

mod light;

const FILE: &[u8] = include_bytes!("../../assets/world/circle.glb");
/// How large a sigil is on the middle stone and on the stones of the ring, and how deep it is cut.
const LARGE: (f32, f32) = (1.75, 0.026);
const SMALL: (f32, f32) = (0.60, 0.022);
/// How far a sigil keeps from the edge of its stone.
const MARGIN: f32 = 0.045;
/// How far the walls of a groove lean inward, and how far inside its light is full. Both are shares
/// of a sigil. Thin strokes take a proportionately narrower cut.
const WALL: f32 = 0.013;
const CORE: f32 = 0.030;
/// How far light spills over the stone round a sigil.
const SPILL: f32 = 0.07;
/// Light can change along an outline at places this far apart.
const STEP: f32 = 0.11;
/// Stone that lies on the ground is lit half as much as stone that stands.
const LYING: f32 = 1.55;

type Shape = Vec<Vec2>;

/// Above 0 if it turns left.
fn area(p: &[Vec2]) -> f32 {
    sides(p).map(|(a, b)| a.perp_dot(b)).sum::<f32>() / 2.
}
fn sides(p: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()]))
}
fn turned(p: &[Vec2], left: bool) -> Shape {
    let mut p = p.to_vec();
    if (area(&p) > 0.) != left {
        p.reverse();
    }
    p
}
/// An outline that turns left, with every side moved inward, or outward if `by` is less than 0.
fn inset(p: &[Vec2], by: f32) -> Shape {
    let n = p.len();
    let by = if by > 0. {
        let gap = p
            .iter()
            .flat_map(|&q| {
                sides(p)
                    .filter(move |&(a, b)| a != q && b != q)
                    .map(move |(a, b)| {
                        let k = ((q - a).dot(b - a) / a.distance_squared(b)).clamp(0., 1.);
                        q.distance(a.lerp(b, k))
                    })
            })
            .fold(f32::MAX, f32::min);
        by * (gap * 0.35 / CORE).min(1.)
    } else {
        by
    };
    let least = if by < 0. { 0.5 } else { 0.15 };
    let corner = |i: usize| {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let (u, v) = ((b - a).normalize().perp(), (c - b).normalize().perp());
        b + (u + v) * by / (1. + u.dot(v)).max(least)
    };
    (0..n).map(corner).collect()
}
/// The same outline with more corners: as many on each side as are `STEP` apart on that of `rim`.
fn divided(p: &[Vec2], rim: &[Vec2]) -> Shape {
    let part = |((a, b), (c, d)): ((Vec2, Vec2), (Vec2, Vec2))| {
        let n = (c.distance(d) / STEP).ceil().max(1.) as usize;
        (0..n).map(move |i| a.lerp(b, i as f32 / n as f32))
    };
    sides(p).zip(sides(rim)).flat_map(part).collect()
}
/// On which side of the line from `a` to `b` this lies, above 0 on the left.
fn side(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    (b - a).perp_dot(p - a)
}
fn cross(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0.
}
/// Cuts an outline with holes into triangles that turn left. No corner is added, so the faces around
/// it still fit.
fn fill(rim: &[Vec2], holes: &[Shape]) -> Vec<[Vec2; 3]> {
    let mut ring = turned(rim, true);
    let mut holes: Vec<Shape> = holes.iter().map(|h| turned(h, false)).collect();
    // The nearest hole is joined to the outline by a seam, until there is one outline.
    while !holes.is_empty() {
        let n = ring.len();
        let mut seams = vec![];
        for (h, hole) in holes.iter().enumerate() {
            for (i, p) in hole.iter().enumerate() {
                let far = |(j, q): (usize, &Vec2)| (p.distance_squared(*q), h, i, j);
                seams.extend(ring.iter().enumerate().map(far));
            }
        }
        seams.sort_by(|a, b| a.0.total_cmp(&b.0));
        let free = |&&(_, h, i, j): &&(f32, usize, usize, usize)| {
            let (p, q) = (holes[h][i], ring[j]);
            let (a, c) = (ring[(j + n - 1) % n], ring[(j + 1) % n]);
            let (from, to) = (side(a, q, p) > 0., side(q, c, p) > 0.);
            let within = if side(a, q, c) >= 0. {
                from && to
            } else {
                from || to
            };
            let mut all = holes.iter().chain([&ring]).flat_map(|o| sides(o));
            within && all.all(|(a, b)| !cross(p, q, a, b))
        };
        let &(_, h, i, j) = seams.iter().find(free).expect("a sigil within its face");
        let mut hole = holes.swap_remove(h);
        hole.rotate_left(i);
        hole.extend([hole[0], ring[j]]);
        ring.splice(j + 1..j + 1, hole);
    }
    let mut out = vec![];
    while ring.len() > 2 {
        let n = ring.len();
        let corner = |i: usize| [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
        let mut ears: Vec<usize> = (0..n).collect();
        let long = |i: usize| corner(i)[0].distance_squared(corner(i)[2]);
        ears.sort_by(|&i, &j| long(i).total_cmp(&long(j)));
        let clear = |&i: &usize| {
            let [a, b, c] = corner(i);
            let covers =
                |p: Vec2| side(a, b, p) >= 0. && side(b, c, p) >= 0. && side(c, a, p) >= 0.;
            side(a, b, c) > 1e-9
                && ring.iter().all(|p| [a, b, c].contains(p) || !covers(*p))
                && sides(&ring).all(|(p, q)| !cross(a, c, p, q))
        };
        // What is left without an ear has no area.
        let Some(i) = ears.into_iter().find(clear) else {
            break;
        };
        out.push(corner(i));
        ring.remove(i);
    }
    out
}

/// A corner of the light of a sigil: where it is and how bright.
#[derive(Clone, Copy)]
struct Spark {
    at: Vec2,
    light: f32,
}
/// A sigil in a square of 1 round its middle, y up.
struct Sigil {
    shapes: Vec<Shape>,
    /// The same outlines, divided.
    rims: Vec<Shape>,
    /// Dark at the edge and full in the middle of every stroke.
    light: Vec<[Spark; 3]>,
    /// What spills over the ground round it, and over the stone round a groove, whose edge stays dark.
    spill: Vec<[Spark; 3]>,
    spill_cut: Vec<[Spark; 3]>,
}
static SIGILS: LazyLock<Vec<Sigil>> = LazyLock::new(|| {
    let up = |p: &Vec2| vec2(p.x, -p.y);
    let read = |c: &Circle| {
        let shapes = c.sigil.iter().map(|o| o.iter().map(up).collect::<Shape>());
        let shapes: Vec<_> = shapes.map(|o| turned(&o, true)).collect();
        let rims: Vec<_> = shapes.iter().map(|o| divided(o, o)).collect();
        // Strips between an outline and others within or round it.
        let strips = |rim: &Shape, levels: &[(f32, f32)]| {
            let rings = levels.iter().map(|&(by, light)| {
                let spark = |at| Spark { at, light };
                let ring = divided(&inset(rim, by), rim).into_iter();
                ring.map(spark).collect::<Vec<_>>()
            });
            let rings: Vec<_> = rings.collect();
            let mut out = vec![];
            for w in rings.windows(2) {
                for i in 0..w[0].len() {
                    let j = (i + 1) % w[0].len();
                    let [a, b, d, e] = [w[0][i], w[0][j], w[1][i], w[1][j]];
                    out.extend([[a, b, e], [a, e, d]]);
                }
            }
            out
        };
        let (mut light, mut spill, mut spill_cut) = (vec![], vec![], vec![]);
        for rim in &shapes {
            light.extend(strips(rim, &[(0., 0.), (WALL, 0.4), (CORE, 1.)]));
            let core = |at| Spark { at, light: 1. };
            let heart = divided(&inset(rim, CORE), rim);
            light.extend(fill(&heart, &[]).iter().map(|t| t.map(core)));
            let (near, far) = ((-SPILL * 0.35, 0.42), (-SPILL, 0.));
            spill.extend(strips(rim, &[(0., 1.), near, far]));
            spill_cut.extend(strips(rim, &[(0., 0.), (-WALL, 0.8), near, far]));
        }
        Sigil {
            shapes,
            rims,
            light,
            spill,
            spill_cut,
        }
    };
    CIRCLES.iter().map(read).collect()
});

/// Where a sigil lies: its middle, what is right and up on it, its size, and how deep it is cut.
#[derive(Clone, Copy)]
struct Seat {
    middle: Vec3,
    right: Vec3,
    up: Vec3,
    size: f32,
    deep: f32,
}
impl Seat {
    fn out(&self) -> Vec3 {
        self.right.cross(self.up)
    }
    fn at(&self, p: Vec2, deep: f32) -> Vec3 {
        self.middle + (self.right * p.x + self.up * p.y) * self.size - self.out() * deep
    }
}

/// A flat face of the model with a sigil in it.
struct Plate {
    /// The outline of the face, seen from `right` and `up`.
    rim: Shape,
    color: Vec3,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    middle: Vec2,
    size: f32,
    deep: f32,
}
impl Plate {
    fn point(&self, p: Vec2, deep: f32) -> Vec3 {
        let out = self.right.cross(self.up);
        self.origin + self.right * p.x + self.up * p.y - out * deep
    }
    fn seat(&self) -> Seat {
        Seat {
            middle: self.point(self.middle, 0.),
            right: self.right,
            up: self.up,
            size: self.size,
            deep: self.deep,
        }
    }
    fn on(&self, p: Vec2) -> Vec2 {
        self.middle + p * self.size
    }
    /// The faces of the model that lie in one plane.
    fn new(faces: &[&Facet]) -> Self {
        let out: Vec3 = faces.iter().map(|f| normal(f)).sum();
        let out = out.normalize();
        let floor = out.y > 0.9;
        // On the floor it stands upright for whoever looks north.
        let up = if floor { -Vec3::Z } else { Vec3::Y };
        let up = up.reject_from_normalized(out).normalize();
        let (right, origin) = (up.cross(out), faces[0].corners[0]);
        let edges: Vec<(Vec3, Vec3)> = (faces.iter())
            .flat_map(|f| (0..3).map(|i| (f.corners[i], f.corners[(i + 1) % 3])))
            .collect();
        let mut edge = edges.iter().filter(|e| !edges.contains(&(e.1, e.0)));
        let first = edge.next().unwrap();
        let mut rim = vec![first.0];
        let mut at = first.1;
        while at != first.0 && rim.len() < edges.len() {
            rim.push(at);
            at = edge.clone().chain([first]).find(|e| e.0 == at).unwrap().1;
        }
        let flat = |p: &Vec3| vec2((p - origin).dot(right), (p - origin).dot(up));
        let rim: Shape = rim.iter().map(flat).collect();
        let (size, deep) = if floor { LARGE } else { SMALL };
        Self {
            middle: rim.iter().sum::<Vec2>() / rim.len() as f32,
            rim,
            color: faces[0].color,
            origin,
            right,
            up,
            size,
            deep,
        }
    }
    /// Moves the sigil away from the edges, and makes it smaller if it has no room.
    fn fit(&mut self, sigil: &Sigil) {
        while self.size > 0.1 {
            for _ in 0..40 {
                let mut moved = false;
                for (a, b) in sides(&self.rim) {
                    let inward = (b - a).normalize().perp();
                    let far = |p: &Vec2| (self.middle + *p * self.size - a).dot(inward);
                    let least = sigil
                        .shapes
                        .iter()
                        .flatten()
                        .map(far)
                        .fold(f32::MAX, f32::min);
                    if least < MARGIN - 1e-3 {
                        self.middle += inward * (MARGIN - least);
                        moved = true;
                    }
                }
                if !moved {
                    return;
                }
            }
            self.size *= 0.96;
        }
    }
    /// The face with the groove in it.
    fn cut(&self, sigil: &Sigil, tone: Vec3) -> Vec<([Vec3; 3], Vec3)> {
        let holes: Vec<Shape> = (sigil.shapes.iter())
            .map(|o| o.iter().map(|p| self.on(*p)).collect())
            .collect();
        let face = fill(&self.rim, &holes).into_iter();
        let mut out: Vec<_> = face
            .map(|t| (t.map(|p| self.point(p, 0.)), self.color))
            .collect();
        for rim in &sigil.shapes {
            let foot: Shape = inset(rim, WALL).iter().map(|p| self.on(*p)).collect();
            for (i, p) in rim.iter().enumerate() {
                let j = (i + 1) % rim.len();
                let [a, b] = [self.on(*p), self.on(rim[j])].map(|p| self.point(p, 0.));
                let [d, e] = [foot[i], foot[j]].map(|p| self.point(p, self.deep));
                let wall = self.color * [0.62, 0.70][i % 2];
                out.extend([([a, b, e], wall), ([a, e, d], wall)]);
            }
            let bed = fill(&foot, &[]).into_iter();
            out.extend(bed.map(|t| (t.map(|p| self.point(p, self.deep)), tone)));
        }
        out
    }
}
fn normal(f: &Facet) -> Vec3 {
    let [a, b, c] = f.corners;
    (b - a).cross(c - a)
}

/// The ring as it was built: its plain faces and its plates.
static RING: LazyLock<(Vec<Facet>, Vec<Plate>)> = LazyLock::new(|| {
    let (runes, plain): (Vec<Facet>, Vec<Facet>) = facets(FILE).into_iter().partition(|f| f.rune);
    let mut plates: Vec<Vec<&Facet>> = vec![];
    for f in &runes {
        let same = |g: &&mut Vec<&Facet>| {
            g[0].part == f.part && normal(g[0]).normalize().dot(normal(f).normalize()) > 0.9
        };
        match plates.iter_mut().find(same) {
            Some(g) => g.push(f),
            None => plates.push(vec![f]),
        }
    }
    let plates = plates.iter().map(|g| Plate::new(g)).collect();
    (plain, plates)
});
/// The plates of every circle where they stand in the world.
static PLATES: LazyLock<Vec<Vec<Plate>>> = LazyLock::new(|| {
    let stand = |(c, sigil): (&Circle, &Sigil)| {
        let turn = |v: Vec3| pos(c.place(flat(v)) - c.at, v.y);
        let plate = |p: &Plate| {
            let mut p = Plate {
                rim: p.rim.clone(),
                origin: pos(c.at, 0.) + turn(p.origin),
                right: turn(p.right),
                up: turn(p.up),
                ..*p
            };
            p.fit(sigil);
            p
        };
        RING.1.iter().map(plate).collect()
    };
    CIRCLES.iter().zip(SIGILS.iter()).map(stand).collect()
});

/// Where the sigil lies on the tablet of every circle.
static TABLETS: LazyLock<Vec<Seat>> = LazyLock::new(|| {
    let size = |all: &[Vec3]| {
        let low = all.iter().copied().fold(Vec3::MAX, Vec3::min);
        (low, all.iter().copied().fold(Vec3::MIN, Vec3::max))
    };
    let read = |(c, sigil): (&Circle, &Sigil)| {
        let runes = item_facets(c.tablet).into_iter().filter(|f| f.rune);
        let (low, high) = size(&runes.flat_map(|f| f.corners).collect::<Vec<_>>());
        let own: Vec<Vec3> = sigil
            .shapes
            .iter()
            .flatten()
            .map(|p| p.extend(0.))
            .collect();
        let (from, to) = size(&own);
        let scale = (high.y - low.y) / (to.y - from.y);
        let middle = (low + high - (from + to) * scale) / 2.;
        Seat {
            middle: middle.with_z(0.),
            right: Vec3::X,
            up: Vec3::Y,
            size: scale,
            deep: -low.z,
        }
    };
    CIRCLES.iter().zip(SIGILS.iter()).map(read).collect()
});

impl Frame {
    /// The stones and the floor of one circle.
    pub(crate) fn rune_stones(&mut self, i: usize) {
        let c = &CIRCLES[i];
        let mut shapes: Vec<([Vec3; 3], Vec3, bool)> = vec![];
        for f in &RING.0 {
            let p = f.corners.map(|v| pos(c.place(flat(v)), v.y));
            // Moss keeps its color, stone is gray in any light.
            shapes.push((p, f.color, f.color.y < f.color.x * 1.1));
        }
        for p in &PLATES[i] {
            let bed = rgb(c.color) * 0.5;
            let cut = p.cut(&SIGILS[i], bed).into_iter();
            shapes.extend(cut.map(|(t, color)| (t, color, color != bed)));
        }
        for (p, color, stone) in shapes {
            let high = p.iter().fold(0f32, |a, v| a.max(v.y));
            let color = color * if high < 0.03 { LYING } else { 1. };
            let mat = if stone { 0.5 } else { 0. };
            let corner = |v| Vertex::new(v, color.extend(1.), 1., mat, 0., 0.);
            self.solid.extend(p.map(corner));
            if high > 0.02 && self.faces_light(p) {
                self.shadow(p.map(|v| v.with_y(v.y.max(0.))));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(t: &[[Vec2; 3]]) -> f32 {
        t.iter().map(|t| area(t)).sum()
    }
    /// The model of a tablet is built from the same row. Has it been built since the row changed?
    #[test]
    fn every_tablet_carries_the_sigil_of_its_circle() {
        for ((c, sigil), seat) in CIRCLES.iter().zip(SIGILS.iter()).zip(TABLETS.iter()) {
            let runes = item_facets(c.tablet).into_iter().filter(|f| f.rune);
            let runes: Vec<Facet> = runes.collect();
            let count = sigil.shapes.iter().map(|o| o.len() - 2).sum::<usize>();
            assert_eq!(runes.len(), count, "{}", c.name);
            for p in sigil.shapes.iter().flatten() {
                let corners = runes.iter().flat_map(|f| f.corners);
                let far = corners.map(|v| v.distance(seat.at(*p, seat.deep)));
                let far = far.fold(f32::MAX, f32::min);
                // The foot of a groove is narrower than its rim, most of all in a pointed corner.
                assert!(far < 0.005, "{}: {p} is {far} away", c.name);
            }
            let tone = [16, 8, 0].map(|k| ((c.color >> k & 255) as f32 / 255.).powf(2.2));
            assert!(
                runes.iter().all(|f| f.color.distance(tone.into()) < 0.03),
                "{}",
                c.name
            );
            assert!(seat.size > 0.11, "{}: {}", c.name, seat.size);
        }
    }
    /// Whatever spell somebody holds who is taken along: neither at the old place nor at the new one
    /// does a picture show a trail of it that runs over the map.
    #[test]
    fn no_trail_follows_whoever_travels() {
        use crate::{
            Frame, LIVE,
            sim::{Action, Pad, Part, Server, Spell::*, items::Pick},
        };
        let from = CIRCLES[1].at;
        let spells = [Beam, Spark, Fire, Inferno, Link, Ice, Lance, Vortex];
        for (spell, stays) in spells.into_iter().flat_map(|s| [(s, false), (s, true)]) {
            let part = |x: f32, kit: &[&'static str]| Part {
                name: String::new(),
                at: from + vec2(x, 0.),
                dir: Vec2::X,
                human: 0,
                kit: kit.to_vec(),
                runes: 7,
                skills: Default::default(),
            };
            // The picture follows the first, who travels or is the aim of the second and stays.
            // Only the spells of these three, without distant fights or wing shadows.
            let mut s = Server::river_with(
                &[part(-1.2, &["S04"]), part(0., &[]), part(1.4, &["S04"])],
                |_| false,
            );
            let (caster, aim) = if stays { (2, 0) } else { (0, 2) };
            let (actors, play) = s.stage();
            actors[aim].hp = 60.;
            for f in &mut play.fighters[..3] {
                (f.circles, f.endless) = (u32::MAX, true);
            }
            play.fighters[caster].party = 1;
            play.fighters[1].party = 1;
            let mut f = Frame::default();
            f.cam.zoom = 0.79;
            let (mut after, mut ground) = (0, None);
            for tick in 0..400 {
                let all = &s.snapshot().actors;
                let mut pads = [0, 1, 2].map(|i| Pad {
                    aim: all[i].at + all[i].dir * 10.,
                    ..Pad::default()
                });
                if tick == 0 {
                    let pick = Pick::Travel {
                        tablet: CIRCLES[3].tablet,
                        party: true,
                    };
                    pads[caster].pick = Some(pick);
                }
                if tick > 90 {
                    let at = from + vec2(if stays { -1.2 } else { 1.4 }, 0.);
                    (pads[1].aim, pads[1].ground) = (at, at);
                    pads[1].action = Some(Action::Cast(spell));
                }
                s.play_step(pads);
                let state = s.snapshot();
                let gone = state.actors[1].at.distance(from) > 50.;
                if !gone && tick % 10 != 0 {
                    continue;
                }
                f.cam.update(LIVE, state);
                f.paint(state);
                // Whoever stays may leave something where it was, but nothing lies between.
                let astray = |t: &&[Vertex]| {
                    let t = [0, 1, 2].map(|i| vec2(t[i].position[0], t[i].position[2]));
                    let near = |p: Vec2| p.distance(from).min(p.distance(CIRCLES[3].at)) < 40.;
                    !t.into_iter().all(near) || t[0].distance(t[1]).max(t[0].distance(t[2])) > 40.
                };
                let count = f.fx.chunks(3).filter(astray).count();
                // The ground itself reaches farther than that.
                let ground = *ground.get_or_insert(count);
                assert_eq!(
                    count, ground,
                    "{spell:?}, {after} ticks after, stays: {stays}"
                );
                after += u32::from(gone);
                if after > 45 {
                    break;
                }
            }
            assert!(after > 45, "{spell:?} {stays}");
        }
    }
    /// So a new row of `circles.txt` cannot leave a hole in a stone.
    #[test]
    fn every_sigil_is_cut_out_of_every_stone() {
        for (c, (sigil, plates)) in CIRCLES.iter().zip(SIGILS.iter().zip(PLATES.iter())) {
            assert_eq!(plates.len(), 15, "{}", c.name);
            let whole: f32 = sigil.shapes.iter().map(|o| area(o)).sum();
            let light: Vec<_> = sigil.light.iter().map(|t| t.map(|s| s.at)).collect();
            assert!((sum(&light) - whole).abs() < 1e-4, "{}", c.name);
            assert!(light.iter().all(|t| area(t) > -1e-6), "{}", c.name);
            for p in plates {
                let floor = p.seat().out().y > 0.9;
                let least = if floor { 1.7 } else { 0.5 };
                assert!(p.size > least, "{}: {} of {:?}", c.name, p.size, p.rim);
                let holes: Vec<Shape> = (sigil.shapes.iter())
                    .map(|o| o.iter().map(|q| p.on(*q)).collect())
                    .collect();
                let face = fill(&p.rim, &holes);
                let hope = area(&p.rim) - whole * p.size * p.size;
                assert!((sum(&face) - hope).abs() < 1e-4, "{}", c.name);
                let corners = p.rim.len() + holes.iter().map(Vec::len).sum::<usize>();
                assert_eq!(face.len(), corners + 2 * holes.len() - 2, "{}", c.name);
            }
        }
    }
}
