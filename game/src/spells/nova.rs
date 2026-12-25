use crate::{
    draw::*,
    sim::{Effect, Kind::Ward, NOVA_RADIUS, NOVA_TRAVEL, NovaCut, Snapshot, level},
    spells::beam::{PINK, smooth},
};
use glam::{Vec3, vec4};
use std::f32::consts::TAU;

const SLICES: usize = 288;
const ROWS: usize = 10;

struct Blast<'a> {
    origin: Vec3,
    radius: f32,
    lift: f32,
    age: f32,
    energy: f32,
    size: f32,
    /// How far the middle has opened around the caster, 0 to 1. Strong blasts only.
    open: f32,
    cover: &'a [NovaCut],
}

impl Blast<'_> {
    fn limit(&self, axis: Vec3) -> f32 {
        self.cover
            .iter()
            .filter_map(|cut| cut.distance(flat(axis)))
            .fold(f32::INFINITY, f32::min)
    }
    fn clip(&self, point: Vec3) -> Vec3 {
        if self.cover.is_empty() {
            return point;
        }
        let delta = flat(point - self.origin);
        let axis = delta.normalize_or_zero();
        let limit = self.limit(pos(axis, 0.));
        let h = point.y;
        let gap = limit - delta.length();
        if gap > 0.94 {
            return point;
        }
        let pressure = smooth((0.94 - gap) / 0.94);
        let length = delta.length().min((limit - pressure * 0.14).max(0.));
        self.origin + pos(axis * length, (h - self.origin.y) * (1. - 0.69 * pressure))
    }
    fn column(&self, i: usize) -> [Vertex; ROWS + 1] {
        let angle = i as f32 * TAU / SLICES as f32;
        let axis = pos(circle(angle), 0.);
        let swirl = (angle * 5. + 0.42).sin();
        let ridge = (angle * 9. + 1.73 * swirl + self.age * 1.68).cos();
        let flare = (0.5 + 0.5 * ridge).powi(2);
        let fold = (angle * 7. + 0.7).sin();
        let scale = 0.32 + 0.11 * fold + 0.093 * swirl + flare * (0.58 + 0.26 * fold);
        let tint = vec4(flare, swirl, fold, self.energy);
        let limit = self.limit(axis);
        std::array::from_fn(|j| {
            let u = j as f32 / ROWS as f32;
            let spread = 0.048 + (0.92 + 0.23 * flare + 0.12 * fold) * u;
            let lift = self.lift * u.powi(2);
            let run = self.radius * spread;
            let crush = smooth((run - limit + 0.25) * 2.);
            let place = self.origin
                + axis * run.min(limit)
                + axis.cross(UP) * ((swirl * 0.16 + 0.11) * lift * (1. - crush))
                + UP * (scale * lift + 0.66 * (1. - u) + crush * 0.31 * u);
            let mut tint = tint;
            tint.w *= 1. - self.open * (1. - smooth((u - 0.3) / 0.36));
            Vertex::new(self.clip(place), tint, 28., angle, u, self.age)
        })
    }
}

impl Frame {
    pub(crate) fn nova(&mut self, v: Effect, state: &Snapshot) {
        let mut cover: Vec<_> = state
            .cover
            .iter()
            .copied()
            .filter(|cut| cut.matches(v))
            .collect();
        // The longest painted tips lead the damaging radius. Clip those against live wards too.
        for &ward in &state.effects {
            if matches!(ward.kind, Ward(_)) && ward.owner != v.owner && level(ward.lift, v.lift) {
                cover.push(NovaCut {
                    wave: v,
                    ward,
                    near: v.radius(),
                    far: 7. * v.size(),
                });
            }
        }
        let t = v.age;
        let origin = pos(v.a, 0.04);
        let r = v.radius();
        let flash = (1. - smooth(t / 0.16)).powi(2);
        let strong = v.stack > 1;
        let energy = 1. - smooth((t - 0.11) / if strong { 0.19 } else { 0.235 });
        if energy > 0. {
            self.glow(
                v.a,
                v.a,
                PINK * (1.38 * flash + 0.31 * energy),
                r * 0.95 + 0.98,
            );
            if cover.is_empty() {
                self.wave_light(v.a, r, PINK * energy * 0.37);
            }
        }
        if flash > 0. {
            // High enough that the ground does not slice it.
            self.halo(origin + UP * 0.85, 1.45, (PINK * 2.2).extend(flash * 0.67));
            self.halo(origin + UP * 0.28, 0.74, vec4(3., 1.46, 2., flash));
        }
        if r <= 0. {
            return;
        }
        let blast = Blast {
            origin,
            radius: r,
            lift: v.size() * smooth(t / 0.085) * (1. - smooth((t - 0.179) / 0.24)),
            age: t,
            energy,
            size: v.size(),
            open: if strong { smooth((r - 0.8) / 2.6) } else { 0. },
            cover: &cover,
        };
        let ground = 1. - smooth((t - 0.12) / 0.21);
        if ground > 0. {
            let extent = r * 1.44;
            let tint = PINK.extend(ground * 0.52);
            if cover.is_empty() {
                self.card(origin, Vec3::X * extent, Vec3::Z * extent, tint, 29., t);
            } else {
                let center = Vertex::new(origin, tint, 29., 0.5, 0., t);
                let rim = |i: usize| {
                    let d = pos(circle(TAU * i as f32 / SLICES as f32), 0.);
                    let edge = d * extent.min(blast.limit(d));
                    Vertex::new(
                        origin + edge,
                        tint,
                        29.,
                        0.5 + edge.x / (extent * 2.),
                        edge.z / extent,
                        t,
                    )
                };
                let mut prev = rim(0);
                for i in 1..=SLICES {
                    let next = rim(i);
                    self.fx.extend([center, prev, next]);
                    prev = next;
                }
            }
        }
        if energy > 0. {
            let mut prev = blast.column(0);
            for i in 1..=SLICES {
                let next = blast.column(i);
                for j in 0..ROWS {
                    self.fx.extend([
                        prev[j],
                        next[j],
                        next[j + 1],
                        prev[j],
                        next[j + 1],
                        prev[j + 1],
                    ]);
                }
                prev = next;
            }
        }
        self.nova_streaks(&blast);
    }

    fn nova_streaks(&mut self, wave: &Blast) {
        let t = wave.age;
        for i in 0..92 {
            // Each ember stays where the expanding front shed it.
            let shed = (0.12 + 0.88 * rand(i + 71)) * NOVA_TRAVEL;
            let axis = pos(circle(TAU * rand(i + 61)), 0.);
            let h = rand(i + 38).powi(2) * 1.19 + 0.17;
            let dist = wave.size * crate::sim::nova_radius(shed) * (0.67 + 0.51 * rand(i + 433));
            if dist > wave.limit(axis) {
                continue;
            }
            self.ember(
                wave.origin + axis * dist + UP * h,
                PINK,
                i + 279,
                t - shed,
                0.43,
            );
        }
        for i in 0..17 {
            let start = rand(i + 52).powi(2) * 0.099;
            let u = (t - start) / (0.21 + 0.12 * rand(i + 92));
            if !(0.0..0.84).contains(&u) || t >= NOVA_TRAVEL {
                continue;
            }
            let a = i as f32 * 2.4 + (rand(i + 442) - 0.5) * 0.23;
            let axis = pos(circle(a), 0.);
            let side = axis.cross(UP);
            let propel = 1. - (1. - u).powi(3);
            let length = (propel * NOVA_RADIUS * wave.size * (0.7 + rand(i + 86) * 0.83))
                .min(wave.limit(axis));
            let height = propel * (0.21 + rand(i + 414).powi(3) * 1.78);
            let width = (0.14 + rand(i + 84) * 0.41) * smooth(u * 5.) * wave.size;
            let alpha = smooth(u * 9.)
                * (1. - smooth((u - 0.42) / 0.42))
                * (1. - smooth((t - 0.161) / (NOVA_TRAVEL - 0.161)));
            let tint = vec4(3.1, 0., 0., alpha);
            self.strip(9, tint, 30., t + rand(i) * 2., |q| {
                let f = 1. - (1. - q) * (1. - 0.51 * u * u) * (1. - 0.42 * wave.open);
                let p = wave.origin
                    + axis * length * f
                    + UP * (height * f + 0.72 * (1. - f))
                    + side * (0.13 * (q * 6. + a + u * 3.).sin() * propel);
                let delta = side * width * (1. - 0.84 * q * q);
                let left = wave.clip(p - delta);
                let right = wave.clip(p + delta);
                ((right + left) * 0.5, (right - left) * 0.5)
            });
        }
    }
}
