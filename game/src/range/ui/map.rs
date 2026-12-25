//! The round map: shapes in world space, moved and turned as one stiff picture.
//!
//! A `Chart` holds the land as a list of features with bounds. It is made once per
//! layout. Each frame only picks the features in view and moves their points.
use super::{
    Motion,
    atlas::Icon,
    layout::{self, Spot},
    page::*,
};
use crate::grounds::Session;
use bellward_effects::{
    Camera, LANTERNS, Range, path,
    sim::{Body, Snapshot, land},
};
use bevy::math::{Vec2, Vec3};

/// Metres from the middle of the map to its rim, per zoom step.
pub const REACH: [f32; 3] = [8., 13., 21.];
/// Items further away than this, in metres, are not on the map.
const ITEMS_NEAR: f32 = 3.;
/// Half the width of the path, in metres.
const PATH_HALF: f32 = 0.78;
/// The path runs on past the edge of the field.
const PATH_END: f32 = 45.;
const PATH_STEP: f32 = 0.75;
/// Points in one feature of a long line.
const PIECE: usize = 16;
/// Page units.
const SHORE_WIDTH: f32 = 2.2;
const SYMBOL: f32 = 12.8;
const DOT: f32 = 1.5;
const TRIANGLE: Vec2 = Vec2::new(5.8, 8.8);

const LAND: u32 = 0x2d3c39;
const WATER: u32 = 0x294864;
const SHORE: u32 = 0x74958e;
const PATH: u32 = 0x655757;
const ITEM: u32 = 0xdfc091;
const FALLEN: u32 = 0x9a928a;
const PLAYER: u32 = 0xfff0cf;
/// The player's own grave.
const GRAVE: u32 = 0xc3dbe6;
/// Muted coat colors, in the order of `grounds::HUMANS`.
const TONES: [u32; 6] = [0x8fc0b4, 0xd59e75, 0xd6c97b, 0x99b3d4, 0xbe9fbe, 0xcd8879];

/// How the map lies: the ground directions of its right and its lower side.
#[derive(Clone, Copy)]
pub struct Lie {
    right: Vec2,
    down: Vec2,
}
impl Lie {
    pub fn new(turning: bool, cam: &Camera) -> Self {
        let [right, down] = if turning {
            [cam.walk(Vec2::X), cam.walk(Vec2::Y)]
        } else {
            [Vec2::X, Vec2::Y]
        };
        Self { right, down }
    }
    /// A step on the ground as a step on the map: x to the right, y down.
    pub fn on(self, step: Vec2) -> Vec2 {
        Vec2::new(step.dot(self.right), step.dot(self.down))
    }
    pub fn north(self) -> Vec2 {
        self.on(Vec2::NEG_Y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Tree,
    Rock,
    Lantern,
    Item,
    /// Someone else. On the rim when out of reach.
    Person(usize),
    /// Whose grave. A ghost's own is on the rim when out of reach.
    Grave(usize),
}
impl Mark {
    fn picture(self) -> Option<&'static str> {
        match self {
            Self::Tree => Some("map-tree"),
            Self::Rock => Some("map-rock"),
            Self::Lantern => Some("map-lantern"),
            _ => None,
        }
    }
}
/// A corner of a triangle on the ground. It may stick out along `normal` by a
/// width on the page, plus physical pixels for a soft edge.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec2,
    normal: Vec2,
    out: f32,
    soft: f32,
    color: Vec3,
    a: f32,
}
enum Shape {
    Area(Vec<Corner>),
    /// An upright symbol, and the actor that must still stand.
    Symbol(Mark, Option<usize>),
}
struct Feature {
    low: Vec2,
    high: Vec2,
    shape: Shape,
}
impl Feature {
    fn symbol(mark: Mark, at: Vec2, actor: Option<usize>) -> Self {
        Self {
            low: at,
            high: at,
            shape: Shape::Symbol(mark, actor),
        }
    }
    fn area(corners: Vec<Corner>) -> Self {
        let ends = |f: fn(Vec2, Vec2) -> Vec2| corners.iter().map(|c| c.at).reduce(f).unwrap();
        Self {
            low: ends(Vec2::min),
            high: ends(Vec2::max),
            shape: Shape::Area(corners),
        }
    }
    fn distance(&self, at: Vec2) -> f32 {
        at.distance(at.clamp(self.low, self.high))
    }
}

/// The land of one layout.
pub struct Chart {
    /// Areas from the lowest up, then symbols.
    features: Vec<Feature>,
    scenery: Vec<(Body, Vec2)>,
    pub large: bool,
}
fn scenery(s: &Snapshot) -> impl Iterator<Item = (Body, Vec2)> {
    let people = s.play.as_ref().unwrap().fighters.len();
    s.actors.iter().skip(people).map(|a| (a.kind, a.at))
}
impl Chart {
    pub fn new(s: &Snapshot) -> Self {
        let outline: Vec<_> = (0..72)
            .map(|i| land::contour(i as f32 * std::f32::consts::TAU / 72., 1.))
            .collect();
        let mut features = vec![water(&outline)];
        let steps = (2. * PATH_END / PATH_STEP) as usize;
        let line: Vec<_> = (0..=steps)
            .map(|i| -PATH_END + i as f32 * PATH_STEP)
            .map(|x| Vec2::new(x, path(x)))
            .collect();
        features.extend(road(&line));
        let people = s.play.as_ref().unwrap().fighters.len();
        for (i, (kind, at)) in scenery(s).enumerate() {
            let mark = match kind {
                Body::Post => Mark::Tree,
                Body::Rock => Mark::Rock,
                Body::Person | Body::Gone => continue,
            };
            features.push(Feature::symbol(mark, at, Some(people + i)));
        }
        features.extend(LANTERNS.map(|at| Feature::symbol(Mark::Lantern, at, None)));
        Self {
            features,
            scenery: scenery(s).collect(),
            large: false,
        }
    }
    pub fn fits(&self, s: &Snapshot) -> bool {
        self.scenery.iter().copied().eq(scenery(s))
    }
    /// A made-up world of 500 by 500 m with 5,000 features, for timing.
    pub fn large(s: &Snapshot) -> Self {
        let mut seed = 7u32;
        let mut roll = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        let mut place = || (Vec2::new(roll(), roll()) - 0.5) * 500.;
        let mut features = vec![];
        for _ in 0..40 {
            let shift = place() - land::contour(0., 0.);
            let outline: Vec<_> = (0..72)
                .map(|i| shift + land::contour(i as f32 * std::f32::consts::TAU / 72., 1.))
                .collect();
            features.push(water(&outline));
        }
        for k in 0..8 {
            let y = (k as f32 - 3.5) * 60. + 30.;
            let line: Vec<_> = (0..=666)
                .map(|i| -250. + i as f32 * PATH_STEP)
                .map(|x| Vec2::new(x, y + 9. * (x * 0.05 + y).sin()))
                .collect();
            features.extend(road(&line));
        }
        while features.len() < 5000 {
            let mark = match features.len() % 25 {
                0 => Mark::Lantern,
                1..=5 => Mark::Rock,
                _ => Mark::Tree,
            };
            features.push(Feature::symbol(mark, place(), None));
        }
        Self {
            features,
            scenery: scenery(s).collect(),
            large: true,
        }
    }
    /// The features that reach into a circle, in drawing order.
    fn seen(&self, at: Vec2, reach: f32) -> impl Iterator<Item = &Feature> {
        self.features
            .iter()
            .filter(move |f| f.distance(at) <= reach)
    }
}

fn corner(at: Vec2, rgb: u32) -> Corner {
    Corner {
        at,
        normal: Vec2::ZERO,
        out: 0.,
        soft: 0.,
        color: linear(rgb),
        a: 1.,
    }
}
/// Two triangles between two pairs of corners.
fn join(all: &mut Vec<Corner>, a: [Corner; 2], b: [Corner; 2]) {
    all.extend([a[0], a[1], b[1], b[1], b[0], a[0]]);
}
/// A closed shape with a shore line around it.
fn water(outline: &[Vec2]) -> Feature {
    let mut all: Vec<_> = triangles(outline)
        .into_iter()
        .map(|i| corner(outline[i], WATER))
        .collect();
    let n = outline.len();
    let ring = |i: usize| {
        let at = outline[i % n];
        let along = outline[(i + 1) % n] - outline[(i + n - 1) % n];
        let normal = along.perp().normalize_or_zero();
        [(-1., 1.), (-1., 0.), (1., 0.), (1., 1.)].map(|(side, soft)| Corner {
            normal,
            out: side * SHORE_WIDTH * 0.5,
            soft: side * soft,
            a: 1. - soft,
            ..corner(at, SHORE)
        })
    };
    for i in 0..n {
        let (a, b) = (ring(i), ring(i + 1));
        for k in 0..3 {
            join(&mut all, [a[k], a[k + 1]], [b[k], b[k + 1]]);
        }
    }
    Feature::area(all)
}
/// A line of even width, cut into short features so that only the near ones are drawn.
fn road(line: &[Vec2]) -> Vec<Feature> {
    let last = line.len() - 1;
    let cut = |i: usize| {
        let along = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
        let normal = along.perp().normalize_or_zero();
        [(-1., 1.), (-1., 0.), (1., 0.), (1., 1.)].map(|(side, soft)| Corner {
            normal,
            soft: side * soft,
            a: 1. - soft,
            ..corner(line[i] + normal * (side * PATH_HALF), PATH)
        })
    };
    let piece = |first: usize| {
        let mut all = vec![];
        for i in first..(first + PIECE).min(last) {
            let (a, b) = (cut(i), cut(i + 1));
            for k in 0..3 {
                join(&mut all, [a[k], a[k + 1]], [b[k], b[k + 1]]);
            }
        }
        Feature::area(all)
    };
    (0..last).step_by(PIECE).map(piece).collect()
}
/// Cut a simple outline into triangles, as indices.
fn triangles(outline: &[Vec2]) -> Vec<usize> {
    let turn = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - b);
    let area: f32 = (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum();
    let mut left: Vec<usize> = (0..outline.len()).collect();
    if area < 0. {
        left.reverse();
    }
    let mut all = vec![];
    while left.len() > 2 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let ids = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
            let [a, b, c] = ids.map(|i| outline[i]);
            turn(a, b, c) > 0.
                && left.iter().filter(|i| !ids.contains(i)).all(|&i| {
                    let p = outline[i];
                    turn(a, b, p) < 0. || turn(b, c, p) < 0. || turn(c, a, p) < 0.
                })
        });
        // Only a line that crosses itself has no ear.
        let i = ear.unwrap_or(0);
        all.extend([left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    all
}

/// Every mark in view, as a share of the map radius from the middle, in drawing order.
fn marks(s: &Snapshot, chart: &Chart, lie: Lie, reach: f32) -> Vec<(Mark, Vec2)> {
    let play = s.play.as_ref().unwrap();
    let me = s.self_of(0).at;
    let near = |at: Vec2| lie.on(at - me) / reach;
    // Symbols at the rim are cut by it, so take those just outside as well.
    let slack = SYMBOL * 0.5 / layout::MAP;
    let mut all: Vec<_> = chart
        .seen(me, reach * (1. + slack))
        .filter_map(|f| match f.shape {
            Shape::Symbol(mark, actor) if actor.is_none_or(|i| s.actors[i].hp > 0.) => {
                Some((mark, near(f.low)))
            }
            _ => None,
        })
        .collect();
    // The nearer to the lower side, the further in front.
    all.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    let close = play.items.iter().filter(|l| l.at.distance(me) < ITEMS_NEAR);
    all.extend(close.map(|l| (Mark::Item, near(l.at))));
    all.extend(play.graves.iter().filter_map(|g| {
        let at = near(g.at);
        let own = g.owner == 0;
        (own || at.length() < 1.).then_some((Mark::Grave(g.owner), at.clamp_length_max(1.)))
    }));
    let bodies = (1..play.fighters.len()).filter(|&j| s.actors[j].kind != Body::Gone);
    all.extend(bodies.map(|j| {
        let at = near(s.actors[j].at);
        (Mark::Person(j), at.clamp_length_max(1.))
    }));
    all
}

pub fn paint(o: &mut Page, p: &Session, g: &Range, m: &Motion) {
    let Some(chart) = &m.chart else { return };
    let size = Vec2::new(o.w, o.h);
    let (c, r) = layout::map(size);
    let s = super::state(g);
    let me = s.self_of(0);
    let lie = Lie::new(p.turning, &g.frame.cam);
    // The zoom glides between steps.
    let reach = m.reach;
    let k = r / reach;
    o.disc(c, r, LAND, 1.);
    let first = o.dots.len();
    let pixel = 1. / o.scale;
    for f in chart.seen(me.at, reach) {
        let Shape::Area(corners) = &f.shape else {
            break;
        };
        for q in corners {
            let at = c + lie.on(q.at - me.at) * k + lie.on(q.normal) * (q.out + q.soft * pixel);
            o.flat(at, q.color, q.a);
        }
    }
    let all = marks(s, chart, lie, reach);
    for &(mark, at) in &all {
        if let Some(name) = mark.picture() {
            o.sharp(Icon::named(name), c + at * r, SYMBOL, 1.);
        }
    }
    o.cut(first, c, r);
    for (mark, at) in all {
        let q = c + at * r;
        match mark {
            Mark::Item => o.disc(q, DOT, ITEM, 1.),
            Mark::Grave(owner) => {
                let tone = if owner == 0 { GRAVE } else { FALLEN };
                if at.length() > 0.96 {
                    let dir = at.normalize();
                    o.triangle(c + dir * (r - 8.5), dir, TRIANGLE * 1.5, tone);
                } else {
                    let stone = Rect::new(q.x - 3., q.y - 5., 6., 8.);
                    o.fill(stone.grow(1.), 3., INK, 0.9);
                    o.fill(stone, 2.5, tone, 1.);
                    o.fill(Rect::new(q.x - 5., q.y + 3., 10., 2.), 0., tone, 1.);
                }
            }
            Mark::Person(j) => {
                let tone = TONES[s.play.as_ref().unwrap().fighters[j].human];
                if at.length() > 0.96 {
                    let dir = at.normalize();
                    o.triangle(c + dir * (r - 5.5), dir, TRIANGLE * 0.9, tone);
                } else if s.actors[j].hp > 0. {
                    let dir = lie.on(s.actors[j].dir).normalize_or(Vec2::NEG_Y);
                    o.triangle(q, dir, TRIANGLE, tone);
                } else {
                    for side in [Vec2::ONE, Vec2::new(1., -1.)] {
                        o.line(q - side * 2.6, q + side * 2.6, 1.5, FALLEN);
                    }
                }
            }
            _ => {}
        }
    }
    let dir = lie.on(me.dir).normalize_or(Vec2::NEG_Y);
    o.triangle(c, dir, TRIANGLE * 1.1, PLAYER);
    o.rim(c, r + layout::RIM, layout::RIM + 0.5);

    let north = layout::north(size, lie.north());
    let over = p.hover == Some(Spot::North);
    if over {
        o.slot(north.grow(-1.), None, true);
    }
    let q = north.middle();
    o.rimmed(q.x, q.y + 4.8, "N", SMALL, CREAM);
    for (spot, last) in [(Spot::ZoomIn, 0), (Spot::ZoomOut, REACH.len() - 1)] {
        let b = layout::zoom_button(size, spot == Spot::ZoomIn);
        let end = p.zoom == last;
        o.slot(b, None, p.hover == Some(spot) && !end);
        let tone = if end { GHOST } else { CREAM };
        let q = b.middle();
        o.fill(Rect::new(q.x - 4., q.y - 1., 8., 2.), 0., tone, 1.);
        if spot == Spot::ZoomIn {
            o.fill(Rect::new(q.x - 1., q.y - 4., 2., 8.), 0., tone, 1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{LIVE, Pad, Server, items};

    const YAWS: [f32; 5] = [0., 0.7, 1.9, -2.4, 4.];
    fn cam(yaw: f32, s: &Snapshot) -> Camera {
        let mut cam = Camera {
            yaw,
            ..Default::default()
        };
        cam.update(LIVE, s);
        cam
    }
    fn lies(s: &Snapshot) -> Vec<Lie> {
        YAWS.iter()
            .flat_map(|&yaw| [false, true].map(|turning| Lie::new(turning, &cam(yaw, s))))
            .collect()
    }
    #[test]
    fn a_felled_tree_and_a_taken_item_leave_the_map() {
        let mut server = Server::sandbox(35);
        let chart = Chart::new(server.snapshot());
        let count = |server: &Server, mark: Mark| {
            let s = server.snapshot();
            assert!(chart.fits(s));
            let all = marks(s, &chart, Lie::new(true, &cam(0.3, s)), 21.);
            all.iter().filter(|(m, _)| *m == mark).count()
        };
        let trees = count(&server, Mark::Tree);
        assert!(trees > 3);
        // The real beam fells the pine beside the start.
        let aim = server.snapshot().actors[6].at;
        for _ in 0..400 {
            if server.snapshot().actors[6].hp <= 0. {
                break;
            }
            let pad = Pad {
                aim,
                ground: aim,
                action: Some(bellward_effects::sim::Action::Cast(
                    bellward_effects::sim::Spell::Beam,
                )),
                power: 3,
                ..Default::default()
            };
            server.play_step([pad, Pad::default()]);
        }
        assert!(server.snapshot().actors[6].hp <= 0.);
        assert_eq!(count(&server, Mark::Tree), trees - 1);
        server.stand_on(items::index("A01").unwrap());
        server.play_step([Pad::default(); 2]);
        let near = count(&server, Mark::Item);
        let all = server.snapshot().play.as_ref().unwrap().items.len();
        assert!(near > 0 && near < all, "{near} of {all}");
        let pickup = true;
        let pad = Pad {
            pickup,
            ..Default::default()
        };
        server.play_step([pad, Pad::default()]);
        assert_eq!(count(&server, Mark::Item), near - 1);
        // Another layout needs another chart.
        assert!(!chart.fits(Server::grounds(36).snapshot()));
    }
    #[test]
    fn distances_are_the_same_in_every_direction_and_at_every_angle() {
        let server = Server::grounds(35);
        let s = server.snapshot();
        for lie in lies(s) {
            for i in 0..24 {
                let step = Vec2::from_angle(i as f32 * 0.2618) * 7.;
                assert!((lie.on(step).length() - 7.).abs() < 0.001);
                // Right angles stay right, so nothing is bent or mirrored.
                let turned = lie.on(step.perp()) - lie.on(step).perp();
                assert!(turned.length() < 0.001);
            }
        }
    }
    #[test]
    fn a_turning_map_matches_the_screen_and_a_still_one_keeps_north_up() {
        let server = Server::sandbox(35);
        let s = server.snapshot();
        for yaw in YAWS {
            let cam = cam(yaw, s);
            assert_eq!(Lie::new(false, &cam).north(), Vec2::NEG_Y);
            let lie = Lie::new(true, &cam);
            for uv in [
                Vec2::new(0.4, 0.),
                Vec2::new(0., -0.5),
                Vec2::new(-0.3, 0.3),
            ] {
                let step = cam.mouse(uv, 0.) - cam.mouse(Vec2::ZERO, 0.);
                let at = lie.on(step);
                assert!(at.x.signum() == uv.x.signum() || uv.x == 0. && at.x.abs() < 0.001);
                assert!(at.y.signum() == uv.y.signum() || uv.y == 0. && at.y.abs() < 0.001);
            }
        }
    }
    #[test]
    fn a_triangle_points_where_its_person_looks() {
        let mut page = Page::sized(1280., 720.);
        let server = Server::grounds(35);
        let s = server.snapshot();
        for yaw in YAWS {
            let cam = cam(yaw, s);
            for turning in [false, true] {
                let lie = Lie::new(turning, &cam);
                // Toward the upper side of the screen.
                let away = cam.walk(Vec2::NEG_Y);
                let dir = lie.on(away);
                let up = if turning { Vec2::NEG_Y } else { away };
                assert!(dir.distance(up) < 0.001);
                page.dots.clear();
                page.triangle(Vec2::ZERO, dir, TRIANGLE, PLAYER);
                // The tip is where the drawing's own y is -1.
                let place = |d: &Dot| {
                    let [x, y, _] = d.position;
                    Vec2::new((x + 1.) * 640., (1. - y) * 360.)
                };
                let ends = |tip: bool| {
                    let side: Vec<_> = [0, 1, 2, 4]
                        .into_iter()
                        .map(|i| &page.dots[i])
                        .filter(|d| (d.uv[1] < 0.) == tip)
                        .map(place)
                        .collect();
                    side.iter().sum::<Vec2>() / side.len() as f32
                };
                assert!((ends(true) - ends(false)).normalize().dot(dir) > 0.99);
            }
        }
    }
    #[test]
    fn people_outside_the_map_stay_on_its_rim() {
        let server = Server::grounds(35);
        let s = server.snapshot();
        let chart = Chart::new(s);
        let mut out = 0;
        for lie in lies(s) {
            for (mark, at) in marks(s, &chart, lie, 5.) {
                let Mark::Person(j) = mark else { continue };
                let away = s.actors[j].at - s.actors[0].at;
                assert!(lie.on(away).normalize().dot(at.normalize()) > 0.999);
                let far = away.length() > 5.;
                assert_eq!(at.length() > 0.999, far);
                assert!(at.length() < 1.001);
                out += usize::from(far);
            }
        }
        assert!(out > 0);
    }
    #[test]
    fn the_map_shows_the_pond_and_path_of_the_game() {
        let server = Server::grounds(35);
        let chart = Chart::new(server.snapshot());
        let of = |rgb: u32| {
            let color = linear(rgb);
            let areas = chart.features.iter().filter_map(|f| match &f.shape {
                Shape::Area(all) => Some(all),
                _ => None,
            });
            areas
                .flatten()
                .filter(move |c| c.color == color)
                .collect::<Vec<_>>()
        };
        for c in of(SHORE) {
            assert!(land::depth(c.at) < 0.01);
            let inside = c.at.lerp(land::contour(0., 0.), 0.05);
            assert!(land::depth(inside) > 0.05);
        }
        // The triangles of the water cover its outline once.
        let all = of(WATER);
        let area: f32 = (all.chunks(3))
            .map(|t| (t[1].at - t[0].at).perp_dot(t[2].at - t[0].at) * 0.5)
            .sum();
        let cells = (0..200 * 200)
            .map(|i| Vec2::new((i % 200) as f32, (i / 200) as f32) * 0.08 + Vec2::new(-7., -14.))
            .filter(|&at| land::depth(at) > 0.);
        let real = cells.count() as f32 * 0.08 * 0.08;
        assert!((area - real).abs() < 0.03 * real, "{area} {real}");
        assert!(of(PATH).len() > 100);
    }
    #[test]
    fn a_bent_outline_is_cut_into_triangles() {
        // An L, both ways round.
        let mut shape =
            [(0., 0.), (4., 0.), (4., 1.), (1., 1.), (1., 3.), (0., 3.)].map(Vec2::from);
        for _ in 0..2 {
            let ids = triangles(&shape);
            assert_eq!(ids.len(), 12);
            let area: f32 = (ids.chunks(3))
                .map(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| shape[i]);
                    (b - a).perp_dot(c - a) * 0.5
                })
                .sum();
            assert!((area - 6.).abs() < 0.001);
            shape.reverse();
        }
    }
    #[test]
    fn a_large_world_only_draws_what_is_in_view() {
        let server = Server::grounds(35);
        let chart = Chart::large(server.snapshot());
        assert_eq!(chart.features.len(), 5000);
        let mut most = 0;
        for i in 0..100 {
            let at = Vec2::new((i % 10) as f32 - 4.5, (i / 10) as f32 - 4.5) * 50.;
            most = most.max(chart.seen(at, 21.).count());
            for f in chart.seen(at, 21.) {
                assert!(f.distance(at) <= 21.);
            }
        }
        assert!(most > 5 && most < 80, "{most}");
    }
}
