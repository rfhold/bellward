//! The floor of the queen's ways: how worn it is, her silk and marks on it, and what is left of others.
use super::{
    super::super::draw::*,
    STONE, blend,
    crag::{LAIR, to_rock, to_stump, to_wall},
    ground::{Floor, floor},
    slabs::Ground,
    weave::silky,
};
use crate::terrain::{
    TERRAIN,
    cave::{self, FLOOR, Look, PLAN},
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

pub(super) const SILK: Vec3 = Vec3::new(0.52, 0.48, 0.52);
/// The middle of the troll's hall.
const TROLL: Vec2 = vec2(-250., -372.);
/// The free middle of her hall.
pub(super) const HEART: Vec2 = vec2(-320.5, -194.5);

/// Lines she feels steps with. They lie on the floor from every mouth to her place.
const LINES: &[(&[Vec2], f32)] = &[
    (
        &[
            vec2(-271., -199.),
            vec2(-278., -207.),
            vec2(-291., -208.5),
            vec2(-303., -202.5),
            vec2(-318., -204.),
            vec2(-333., -205.5),
        ],
        0.10,
    ),
    (
        &[
            vec2(-283., -209.5),
            vec2(-292., -206.5),
            vec2(-301., -199.),
            vec2(-317., -199.),
            vec2(-333., -204.),
        ],
        0.07,
    ),
    (
        &[vec2(-303., -190.), vec2(-316., -194.5), vec2(-333., -203.)],
        0.06,
    ),
    (
        &[vec2(-309., -180.), vec2(-320., -190.), vec2(-334., -202.5)],
        0.07,
    ),
    (
        &[vec2(-323., -173.), vec2(-328., -186.), vec2(-336., -202.)],
        0.06,
    ),
    (
        &[
            vec2(-354., -168.),
            vec2(-346., -175.),
            vec2(-339., -183.),
            vec2(-338., -202.),
        ],
        0.10,
    ),
    (
        &[
            vec2(-314.5, -231.),
            vec2(-317., -219.),
            vec2(-321., -209.),
            vec2(-332., -206.5),
        ],
        0.10,
    ),
];

fn near(p: Vec2) -> f32 {
    (1. - (p.distance(LAIR[0]) - 3.) / 27.).clamp(0., 1.)
}
/// Broad soft patches, about from -1 to 1.
fn cloud(p: Vec2) -> f32 {
    ((p.x * 0.9 + p.y * 0.4).sin() + (p.y * 1.1 - p.x * 0.5 + 2.).sin() + (p.x * 0.33 + 1.).sin())
        / 3.
}
/// Things that stand on the floor darken it round them.
#[cfg(feature = "native")]
fn under_things(p: Vec2) -> f32 {
    let shade = TERRAIN.buried.iter().map(|m| {
        let wide = m.radius();
        if !(0.6..5.5).contains(&wide) {
            return 1.;
        }
        let t = ((p.distance(m.at) / wide - 0.4) / 0.75).clamp(0., 1.);
        0.48 + 0.52 * t * t * (3. - 2. * t)
    });
    shade.fold(1., f32::min)
}
#[cfg(not(feature = "native"))]
fn under_things(_: Vec2) -> f32 {
    1.
}
/// Worn pale where she walks, dark and rough at the walls: the tint, and how rough.
pub(super) fn worn(p: Vec2) -> (Vec3, f32) {
    let worn = ((to_wall(p, 5.5) - 0.6) / 4.6).clamp(0., 1.);
    let worn = worn * worn * (3. - 2. * worn);
    let hall = ((25. - p.distance(HEART)) / 6.).clamp(0., 1.);
    let edge = blend(p).0 * 0.62;
    // Away from her light the hall sinks into the dark.
    let far = hall * (0.62 + 0.38 * near(p));
    let own = blend(p).1 * vec3(1.05, 1., 0.92);
    let pale = own.lerp(vec3(0.390, 0.350, 0.345), far);
    // Ice is blue where it is clear, and trodden snow is white.
    let looks = cave::looks(p);
    let ice: f32 = looks
        .map(|(l, share)| if l == Look::Ice { share } else { 0. })
        .sum();
    let pale = pale * Vec3::ONE.lerp(vec3(0.62, 0.98, 1.22), ice * (1. - hall));
    // The troll is blue and grey. His floor has less color, and gets darker toward the middle.
    let far = p.distance(TROLL);
    let cold = ice * ((27. - far) / 6.).clamp(0., 1.);
    let trod = ((21. - far) / 17.).clamp(0., 1.);
    let own = vec3(0.330, 0.375, 0.410).lerp(vec3(0.165, 0.168, 0.176), trod.sqrt());
    let pale = pale.lerp(own, cold);
    let c = edge.lerp(pale, worn) * (1. + 0.14 * cloud(p));
    let c = c.lerp(
        SILK * 0.8,
        near(p).powi(2) * 0.55 * (0.7 + 0.3 * cloud(p * 1.7)),
    );
    let rough = (1. - worn * (0.55 + 0.45 * hall) + 0.16 * cloud(p * 1.3 + 7.)).clamp(0.06, 1.);
    // A rock that stands alone has only a narrow shade.
    let alone = 0.55 + 0.45 * ((to_stump(p) - 0.1) / 0.9).clamp(0., 1.);
    (c * under_things(p) * alone, rough)
}
pub(super) fn stone(p: Vec2) -> Vec3 {
    worn(p).0
}

impl Frame {
    /// Two metres of floor with bare stone.
    pub(super) fn bare_floor(&mut self, low: Vec2) {
        let at = |i: usize| low + vec2((i % 3) as f32, (i / 3) as f32);
        let tints: Vec<Vec3> = (0..9).map(|i| stone(at(i))).collect();
        for i in [0, 1, 3, 4] {
            let q = [i, i + 1, i + 4, i + 3];
            self.plane(q.map(|i| pos(at(i), FLOOR)), q.map(|i| tints[i]), UP, STONE);
        }
    }
    /// A rope of silk along these points.
    pub(super) fn rope(&mut self, line: &[Vec3], r: f32, c: Vec3) {
        self.tube(line, |i| r * if i % 2 == 0 { 1.12 } else { 0.86 }, c);
    }
    /// The same with a thickness of its own at each point.
    pub(super) fn tube(&mut self, line: &[Vec3], thick: impl Fn(usize) -> f32, c: Vec3) {
        const N: usize = 5;
        let ring = |i: usize| {
            let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
            let way = (b - a).normalize_or(Vec3::X);
            let side = way.cross(UP).normalize_or(Vec3::Z);
            let up = side.cross(way);
            let r = thick(i);
            std::array::from_fn::<Vec3, N, _>(|k| {
                let d = circle(k as f32 * TAU / N as f32 + 0.3);
                line[i] + (side * d.x + up * d.y) * r
            })
        };
        for i in 1..line.len() {
            let (a, b) = (ring(i - 1), ring(i));
            let middle = (line[i - 1] + line[i]) / 2.;
            for k in 0..N {
                let j = (k + 1) % N;
                let out = (a[k] + b[j]) / 2. - middle;
                self.plane([a[k], a[j], b[j], b[k]], [c; 4], out, STONE);
            }
        }
    }
    /// What lies on the bare floor of this tile.
    pub(super) fn spun(&mut self, low: Vec2, ground: &Ground) {
        let inside = |p: Vec2| super::rock::tile(p) == super::rock::tile(low + 1.);
        let stone = |p: Vec2| ground.tint(p);
        let free = |p: Vec2| floor(p) == Floor::Slabs && PLAN.under(p);
        for (n, &(line, r)) in LINES.iter().enumerate() {
            let whole: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
            let mut run = 0.;
            let mut last: Option<Vec3> = None;
            for w in line.windows(2) {
                let long = w[0].distance(w[1]);
                let steps = (long / 0.8).ceil() as usize;
                for s in 0..steps {
                    let t = s as f32 / steps as f32;
                    let p = w[0].lerp(w[1], t);
                    let along = run + long * t;
                    let bend =
                        ((along * 0.55 + n as f32).sin() + 0.6 * (along * 1.27).sin()) * 0.32;
                    let p = p + (w[1] - w[0]).perp() / long * bend;
                    let next = pos(p, FLOOR + 0.02);
                    if let Some(from) = last
                        && inside(p)
                        && free(p)
                    {
                        // A thin line that gets thick only close to her.
                        let thick = r * (0.22 + 0.9 * near(p).powi(2)) + 0.004 * along / whole;
                        let c = stone(p).lerp(SILK * 1.05, 0.42 + 0.58 * near(p));
                        self.rope(&[from, next], thick, c);
                    }
                    last = Some(next);
                }
                run += long;
            }
        }
        // Silk that was trodden into the stone: at the walls where it hangs, and before her place.
        const WIDE: f32 = 1.35;
        const N: usize = 13;
        for i in 0..N * N {
            let k = super::seed(low) + i * 41;
            let own = vec2(rand(k), rand(k + 1));
            let p = low + (vec2((i % N) as f32, (i / N) as f32) + own) * WIDE;
            let much = silky(p);
            let wall = (1.25 - to_rock(p, 3.6) / 2.6).clamp(0., 1.);
            let share = much * much * (0.75 * wall + near(p).powi(2) * 0.9);
            if !inside(p) || !free(p) || rand(k + 2) > share {
                continue;
            }
            let size = (0.45 + 0.75 * rand(k + 3)) * (0.6 + 0.6 * much);
            let h = FLOOR + 0.0072 + 0.0004 * (i % 9) as f32;
            let c = stone(p).lerp(SILK, 0.22 + 0.34 * much);
            // Longer than wide, with an uneven edge, pulled toward her place.
            let long = (LAIR[0] - p).normalize_or(Vec2::X);
            let long = long.rotate(circle(1.8 * (rand(k + 4) - 0.5)));
            let ring: Vec<Vec2> = (0..11)
                .map(|j| {
                    let d = circle((j as f32 + 0.6 * rand(k + j + 5)) * TAU / 11.);
                    let far = size * (0.45 + 0.75 * rand(k + j + 17));
                    p + (long * d.x * 1.5 + long.perp() * d.y * 0.7) * far
                })
                .collect();
            for j in 0..ring.len() {
                let (a, b) = (ring[j], ring[(j + 1) % ring.len()]);
                if free(a) && free(b) {
                    // It runs out into the stone.
                    let rim = |p: Vec2| stone(p).lerp(c, 0.45);
                    let c = [c, rim(a), rim(b), rim(b)];
                    self.plane([p, a, b, b].map(|p| pos(p, h)), c, UP, STONE);
                }
            }
        }
        // Bones of those she ate, small heaps close to the walls.
        for i in 0..N * N / 4 {
            let k = super::seed(low) + i * 59 + 7001;
            let p = low + vec2(rand(k), rand(k + 1)) * super::TILE;
            let wall = to_rock(p, 3.6);
            if !inside(p) || !free(p) || !(0.6..2.8).contains(&wall) || rand(k + 2) > 0.5 * silky(p)
            {
                continue;
            }
            for j in 0..3 + k % 4 {
                let k = k + j * 19;
                let at = p + circle(rand(k + 3) * TAU) * 0.55 * rand(k + 4);
                let way = circle(rand(k + 5) * TAU) * (0.10 + 0.17 * rand(k + 6));
                let r = 0.022 + 0.022 * rand(k + 7);
                let c = vec3(0.50, 0.43, 0.34) * (0.7 + 0.4 * rand(k + 8));
                let line = [at - way, at + way * 0.2 + way.perp() * 0.12, at + way];
                self.rope(&line.map(|p| pos(p, FLOOR + r)), r, c);
                if j == 0 {
                    let at = p + way * 2.;
                    self.broken(at, 0.13, (c, c * 1.1), k);
                }
            }
        }
        // Where her legs scratched the stone: few places, with long strokes beside each other.
        for i in 0..15 {
            let turn = i as f32 * 2.4 + 0.8 * rand(i + 41);
            let p = HEART + circle(turn) * (4. + 13. * rand(i + 57));
            if !inside(p) || !free(p) {
                continue;
            }
            let way = circle(turn + 1.2 + 0.8 * rand(i + 71));
            let side = way.perp();
            for j in 0..3 {
                let (own, j) = (rand(i * 5 + j + 91), j as f32 - 1.);
                let long = 1.7 + 1.5 * own;
                let at = |t: f32| {
                    let bend = 0.5 * t * (1. - t) + 0.16 * j * t;
                    p + way * (long * (t - 0.5) + 0.7 * own) + side * (j * 0.62 + bend)
                };
                let wide = |t: f32| 0.10 * (1. - (2. * t - 0.7).powi(2)).max(0.03);
                for s in 0..7 {
                    let (t, u) = (s as f32 / 7., (s + 1) as f32 / 7.);
                    // The ditch, and its far edge that catches light.
                    for (from, to, tone) in [(-1., 1., 0.60), (1., 1.6, 1.18)] {
                        let q = [(t, from), (u, from), (u, to), (t, to)];
                        let q = q.map(|(t, k)| pos(at(t) + side * wide(t) * k, FLOOR + 0.0125));
                        self.plane(q, [stone(p) * tone; 4], UP, STONE);
                    }
                }
            }
        }
        // Flat stones that stick out of the floor toward the walls.
        for n in 0..64 {
            let i = super::seed(low) + n * 71 + 9001;
            let p = low + vec2(rand(i * 7 + 3), rand(i * 7 + 4)) * super::TILE;
            if !inside(p) || !free(p) || to_rock(p, 3.6) > 0.7 + 2.6 * rand(i + 333) {
                continue;
            }
            let r = 0.16 + 0.42 * rand(i + 401).powi(2);
            let n = 5 + i % 3;
            let h = FLOOR + 0.025 + 0.05 * rand(i + 431);
            let c = stone(p) * (1.15 + 0.4 * rand(i + 443));
            let ring = |k: usize, size: f32, y: f32| {
                let turn = (k % n) as f32 + 0.5 * rand(i * 13 + k % n);
                pos(
                    p + circle(turn * TAU / n as f32) * vec2(1., 0.75) * r * size,
                    y,
                )
            };
            for k in 0..n {
                let (a, b) = (ring(k, 1., FLOOR), ring(k + 1, 1., FLOOR));
                let (d, e) = (ring(k + 1, 0.84, h), ring(k, 0.84, h));
                self.plane(
                    [a, b, d, e],
                    [c * 0.8; 4],
                    (a + b) / 2. - pos(p, FLOOR - 0.1),
                    STONE,
                );
                self.plane([e, d, pos(p, h), pos(p, h)], [c; 4], UP, STONE);
            }
        }
    }
}
