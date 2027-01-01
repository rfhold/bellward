//! Old slabs of stone on a cave floor: uneven cells with joints between them, worn smooth where
//! somebody walks, tilted and broken toward the walls.
use super::{
    super::super::draw::*,
    PLAIN, STONE,
    ground::{Floor, floor},
    silk,
};
use crate::terrain::cave::{self, FLOOR, PLAN};
use glam::{IVec2, Vec2, Vec3, ivec2, vec2};

/// How the slabs of a floor look.
#[derive(Clone, Copy)]
pub(super) struct Style {
    /// Metres to a slab: along and across.
    wide: Vec2,
    /// Laid in rows by somebody.
    laid: bool,
    /// How dark the joints are, where one walks and at the walls. More than one is pale.
    joint: [f32; 2],
    /// How much one differs from the next, there and there.
    tones: [f32; 2],
    /// How often one has a crack, there and there.
    cracks: [f32; 2],
    /// Lines that a saw left on each.
    lines: usize,
    /// Fire shows in the joints at the walls.
    hot: bool,
    /// Metres over the bare ground, so that no two floors lie in one plane.
    lift: f32,
}
pub(super) fn style(kind: Floor) -> Option<Style> {
    let slabs = Style {
        wide: Vec2::splat(1.55),
        laid: false,
        joint: [0.70, 0.38],
        tones: [0.18, 0.48],
        cracks: [0.10, 0.44],
        lines: 0,
        hot: false,
        lift: 0.,
    };
    Some(match kind {
        Floor::Slabs => slabs,
        Floor::Ice => Style {
            wide: Vec2::splat(2.9),
            joint: [1.34, 1.5],
            tones: [0.16, 0.30],
            cracks: [0.55, 0.8],
            lift: 0.0008,
            ..slabs
        },
        Floor::Flags => Style {
            wide: vec2(1.5, 0.95),
            laid: true,
            joint: [0.58, 0.40],
            tones: [0.22, 0.44],
            cracks: [0.05, 0.25],
            lift: 0.0016,
            ..slabs
        },
        Floor::Sawn => Style {
            wide: vec2(3.3, 2.1),
            laid: true,
            joint: [0.66, 0.45],
            tones: [0.14, 0.30],
            cracks: [0.05, 0.22],
            lines: 5,
            hot: false,
            lift: 0.0024,
        },
        Floor::Crust => Style {
            wide: Vec2::splat(1.9),
            joint: [0.42, 0.30],
            tones: [0.20, 0.55],
            cracks: [0.15, 0.5],
            hot: true,
            lift: 0.0008,
            ..slabs
        },
        Floor::Shore => Style {
            wide: Vec2::splat(2.6),
            joint: [0.80, 0.55],
            tones: [0.10, 0.26],
            cracks: [0.05, 0.2],
            lift: 0.0012,
            ..slabs
        },
        Floor::Bed => Style {
            wide: Vec2::splat(1.3),
            joint: [0.55, 0.45],
            tones: [0.10, 0.26],
            cracks: [0.12, 0.25],
            lift: 0.0020,
            ..slabs
        },
        Floor::Tiles => Style {
            wide: vec2(2.1, 2.1),
            laid: true,
            joint: [0.52, 0.40],
            tones: [0.20, 0.36],
            cracks: [0.08, 0.35],
            lift: 0.0004,
            ..slabs
        },
        _ => return None,
    })
}
/// Metres round a tile that its tints cover.
const MORE: f32 = 4.;

/// The tint of the floor and how rough it is, once for a tile.
pub(super) struct Ground {
    low: Vec2,
    n: usize,
    cells: Vec<(Vec3, f32)>,
}
impl Ground {
    pub(super) fn new(low: Vec2, size: f32) -> Self {
        let low = low - MORE;
        let n = (size + 2. * MORE) as usize + 1;
        let cells = (0..n * n)
            .map(|i| silk::worn(low + vec2((i % n) as f32, (i / n) as f32)))
            .collect();
        Self { low, n, cells }
    }
    pub(super) fn at(&self, p: Vec2) -> (Vec3, f32) {
        let q = (p - self.low).clamp(Vec2::ZERO, Vec2::splat(self.n as f32 - 1.001));
        let (c, t) = (q.floor(), q.fract());
        let i = c.y as usize * self.n + c.x as usize;
        let mix =
            |a: (Vec3, f32), b: (Vec3, f32), t: f32| (a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t);
        let row = |i: usize| mix(self.cells[i], self.cells[i + 1], t.x);
        mix(row(i), row(i + self.n), t.y)
    }
    pub(super) fn tint(&self, p: Vec2) -> Vec3 {
        self.at(p).0
    }
}

fn key(c: IVec2) -> usize {
    ((c.x + 2048) * 4096 + c.y + 2048) as usize * 7
}
/// The middle of a slab, and how much it takes from its neighbours.
fn seat(c: IVec2, s: &Style) -> (Vec2, f32) {
    if s.laid {
        let shift = 0.5 * (c.y & 1) as f32;
        return ((c.as_vec2() + 0.5 + vec2(shift, 0.)) * s.wide, 0.);
    }
    let k = key(c);
    let off = vec2(rand(k), rand(k + 1)) - 0.5;
    (
        (c.as_vec2() + 0.5 + off * 0.8) * s.wide,
        1.1 * rand(k + 2) * (s.wide.x / 1.55).powi(2),
    )
}
/// Its corners, seen from its middle.
fn outline(c: IVec2, s: &Style) -> Vec<Vec2> {
    if s.laid {
        let h = s.wide / 2.;
        return vec![-h, vec2(h.x, -h.y), h, vec2(-h.x, h.y)];
    }
    let (middle, own) = seat(c, s);
    let r = 2.3 * s.wide.x;
    let mut ring = vec![vec2(-r, -r), vec2(r, -r), vec2(r, r), vec2(-r, r)];
    for i in 0..25 {
        let d = ivec2(i % 5 - 2, i / 5 - 2);
        if d == IVec2::ZERO {
            continue;
        }
        let (other, its) = seat(c + d, s);
        let way = other - middle;
        let over = |p: Vec2| p.dot(way) - (way.length_squared() + own - its) / 2.;
        let mut cut = vec![];
        for j in 0..ring.len() {
            let (a, b) = (ring[j], ring[(j + 1) % ring.len()]);
            let (u, v) = (over(a), over(b));
            if u <= 0. {
                cut.push(a);
            }
            if (u < 0.) != (v < 0.) {
                cut.push(a.lerp(b, u / (u - v)));
            }
        }
        ring = cut;
        if ring.len() < 3 {
            return vec![];
        }
    }
    // Corners that lie on each other.
    let last = ring.len();
    let ring: Vec<Vec2> = (0..last)
        .filter(|&i| ring[i].distance(ring[(i + 1) % last]) > 0.12)
        .map(|i| ring[i])
        .collect();
    if ring.len() < 3 { vec![] } else { ring }
}
/// Two floors reach into each other.
fn lies(p: Vec2, k: usize, kind: Floor) -> bool {
    floor(p + circle(rand(k + 6) * 6.3) * 1.7 * rand(k + 7)) == kind
}

impl Frame {
    /// The slabs whose middle lies in this tile.
    pub(super) fn slabs(&mut self, low: Vec2, size: f32, ground: &Ground, kind: Floor) {
        let Some(style) = style(kind) else { return };
        let first = (low / style.wide).floor().as_ivec2() - 1;
        let n = (size / style.wide).ceil().as_ivec2() + 3;
        for i in 0..n.x * n.y {
            let c = first + ivec2(i % n.x, i / n.x);
            let (middle, _) = seat(c, &style);
            let inside = (middle - low).cmpge(Vec2::ZERO).all()
                && (middle - low).cmplt(Vec2::splat(size)).all();
            let k = key(c);
            if !inside || !lies(middle, k, kind) {
                continue;
            }
            let ring = outline(c, &style);
            let at = |d: Vec2| middle + d;
            // On a raised floor only whole slabs, clear of its edge.
            let up = cave::shelf(middle);
            if up > 0. && kind == Floor::Sawn {
                continue;
            }
            let level = |p: Vec2| cave::drop(p) == 0. && cave::shelf(p) == up;
            if ring.len() < 3
                || !level(middle)
                || !ring.iter().all(|d| level(at(*d)))
                || !(PLAN.under(middle) || ring.iter().any(|d| PLAN.under(at(*d))))
            {
                continue;
            }
            let style = Style {
                lift: style.lift + up,
                ..style
            };
            self.flagstone(middle, &ring, ground, k, &style);
        }
    }
    fn flagstone(&mut self, middle: Vec2, ring: &[Vec2], ground: &Ground, k: usize, s: &Style) {
        let mix = |v: [f32; 2], t: f32| v[0] + (v[1] - v[0]) * t;
        let base = FLOOR + s.lift;
        let n = ring.len();
        let (own, rough) = ground.at(middle);
        let rough = (rough + 0.3 * (rand(k + 9) - 0.5)).clamp(0., 1.);
        let in_by = |d: Vec2, far: f32| d * (1. - (far / d.length()).min(0.5));
        let gap = 0.020 + 0.034 * rough + 0.012 * rand(k + 10);
        let rim = gap + 0.07 + 0.09 * rough;
        // Some sank or broke out.
        let sunk = rand(k + 11) < 0.16 * rough;
        // A large dark slab of ice looks like a hole.
        let tone = if sunk {
            if s.joint[0] > 1. { 0.86 } else { 0.62 }
        } else {
            1. + (rand(k + 12) - 0.5) * mix(s.tones, rough)
        };
        let joint = mix(s.joint, rough);
        let far_edge = if s.joint[0] > 1. { 0.86 } else { 1.14 };
        let sun = vec2(-0.79, 0.62) * if sunk { -1.3 } else { 1. };
        let mid = pos(middle, base + 0.0034);
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let ends = [a, b];
            let [ca, cb] = ends.map(|d| ground.tint(middle + d));
            let on = |d: Vec2, h: f32| pos(middle + d, base + h);
            let [p, q] = ends.map(|d| on(d, 0.0012));
            let [e, f] = ends.map(|d| on(in_by(d, gap), 0.0034));
            let [g, h] = ends.map(|d| on(in_by(d, rim), 0.0034));
            let dark = [ca * joint, cb * joint, cb * joint, ca * joint];
            if s.hot && rough > 0.42 && rand(k + i * 3 + 20) < 0.55 {
                let c = rgb(0xff5a1c).lerp(rgb(0xffa040), rand(k + i)) * (0.35 + 0.65 * rough);
                self.plane([p, q, f, e], [c; 4], UP, PLAIN);
            } else {
                self.plane([p, q, f, e], dark, UP, STONE);
            }
            let out = (b - a).perp().normalize_or_zero();
            let out = if out.dot(a + b) > 0. { out } else { -out };
            let lit = tone * (1. + (0.07 + 0.20 * rough) * out.dot(sun));
            self.plane(
                [e, f, h, g],
                [ca * lit, cb * lit, cb * tone, ca * tone],
                UP,
                STONE,
            );
            self.plane(
                [g, h, mid, mid],
                [ca * tone, cb * tone, own * tone, own * tone],
                UP,
                STONE,
            );
        }
        for i in 0..s.lines {
            // Lines along its longer side, none quite straight.
            let half = ring[2] - rim;
            let y = |o: usize| {
                half.y * (2. * (i as f32 + 0.5) / s.lines as f32 - 1. + 0.05 * rand(k + i * 5 + o))
            };
            let on = |x: f32, y: f32| pos(middle + vec2(x * half.x, y), base + 0.0046);
            let q = [
                on(-1., y(1)),
                on(1., y(2)),
                on(1., y(2) + 0.018),
                on(-1., y(1) + 0.018),
            ];
            self.plane(q, [own * tone * 0.80; 4], UP, STONE);
        }
        // A crack from a corner to the far side.
        if rand(k + 13) < mix(s.cracks, rough) {
            let i = k % n;
            let from = in_by(ring[i], gap);
            let j = (i + n / 2) % n;
            let to = in_by(
                ring[j].lerp(ring[(j + 1) % n], 0.2 + 0.6 * rand(k + 14)),
                gap,
            );
            let turn = (to - from).perp() * 0.16 * (rand(k + 15) - 0.5) * 2.;
            let line = [
                from,
                from.lerp(to, 0.32) + turn,
                from.lerp(to, 0.62) - turn * 0.5,
                to,
            ];
            let side = (to - from).perp().normalize_or_zero();
            for s in 0..3 {
                let wide = [0.028, 0.020, 0.013, 0.006];
                for (x, y, t) in [(-1., 1., joint * 0.92), (1., 2.1, far_edge)] {
                    let q = [(s, x), (s + 1, x), (s + 1, y), (s, y)];
                    let q =
                        q.map(|(s, x)| pos(middle + line[s] + side * wide[s] * x, base + 0.0052));
                    self.plane(q, [own * tone * t; 4], UP, STONE);
                }
            }
        }
    }
}
