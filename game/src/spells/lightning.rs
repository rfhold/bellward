use crate::{
    draw::*,
    sim::{
        DT, Discharge, Effect,
        Kind::{Ward, Wave},
        Snapshot,
        Spell::Burst,
        ward_hit,
    },
    spells::beam::smooth,
};
use glam::{Vec3, vec3, vec4};
use std::f32::consts::TAU;

const BLUE: Vec3 = vec3(0.003, 0.38, 1.45);
const ICE: Vec3 = vec3(0.33, 1.74, 3.75);

// Displace progressively shorter spans. The bends survive a restrike, the fine forks do not.
fn path<const N: usize>(a: Vec3, b: Vec3, side: Vec3, spread: f32, seed: usize) -> [Vec3; N] {
    debug_assert!((N - 1).is_power_of_two());
    let mut points = [a; N];
    points[N - 1] = b;
    let mut step = N - 1;
    let mut scale = spread;
    let forward = (b - a).normalize_or_zero();
    while step > 1 {
        for i in (step / 2..N).step_by(step) {
            let n = seed + i * 127;
            let bend = rand(n) - 0.5;
            let shift = side * (bend.signum() * 0.23 + 1.54 * bend)
                + forward * ((rand(n + 11) - 0.5) * 0.82);
            points[i] = (points[i - step / 2] + points[i + step / 2]) * 0.5 + shift * scale;
        }
        scale *= 0.53;
        step /= 2;
    }
    points
}

/// What is left of a path from joint `at` on, with the way between two joints cut as well.
fn trimmed(points: &[Vec3], at: f32) -> Vec<Vec3> {
    let i = at as usize;
    let mut rest = points[i..].to_vec();
    if rest.len() > 1 {
        rest[0] = points[i].lerp(points[i + 1], at.fract());
    }
    rest
}

impl Frame {
    /// Chest height of a character, or just above the water for a swimmer.
    pub(crate) fn chest(&self, at: glam::Vec2, height: f32) -> f32 {
        if self.grounds {
            (height - self.depth(at)).max(0.34)
        } else {
            height
        }
    }

    fn channel(&mut self, points: &[Vec3], widths: [f32; 2], alpha: f32, seed: usize) {
        if alpha < 0.005 || widths[0] <= 0. {
            return;
        }
        let eye = self.cam.eye;
        let normal = |a: Vec3, b: Vec3| eye.cross(b - a).normalize_or_zero();
        let mut prev = Vec3::ZERO;
        let last = points.len() - 1;
        for (i, &p) in points.iter().enumerate() {
            let left = normal(points[i.saturating_sub(1)], p);
            let right = normal(p, points[(i + 1).min(last)]);
            let miter = (left + right).normalize_or_zero();
            let u = i as f32 / last as f32;
            let w = (widths[0] * (1. - u) + widths[1] * u) * (1.22 + 0.39 * rand(seed + i * 71));
            // The shader keeps the core in proportion to the unscaled width.
            let thin = w;
            let w = w * self.bulk;
            let edge = miter * w / miter.dot(left).max(miter.dot(right)).max(0.47);
            if i > 0 {
                let q = points[i - 1];
                let key = rand(seed + i);
                // Break long straight edges into finer bends, preserving the original joints.
                let pieces = (q.distance(p) * 9.).ceil().clamp(1., 13.) as usize;
                let mut start = q;
                let mut span = prev;
                for j in 1..=pieces {
                    let t = j as f32 / pieces as f32;
                    let rough = rand(seed + i * 157 + j * 23) - 0.5;
                    let end = if j == pieces {
                        p
                    } else {
                        q.lerp(p, t) + left * rough * (0.017 + w.min(0.28) * 0.15)
                    };
                    let next = prev.lerp(edge, t);
                    self.panel(
                        [start - span, start + span, end + next, end - next],
                        vec4(thin, 1., 1., alpha),
                        6.,
                        key,
                    );
                    start = end;
                    span = next;
                }
            }
            prev = edge;
        }
    }

    pub(crate) fn filament(&mut self, a: Vec3, b: Vec3, width: f32, seed: usize, alpha: f32) {
        let side = self.cam.eye.cross(b - a).normalize_or_zero();
        let points = path::<9>(a, b, side, a.distance(b) * 0.2, seed);
        self.channel(&points, [width, width * 0.09], alpha, seed);
    }

    fn forks(&mut self, points: &[Vec3], scale: f32, seed: usize, alpha: f32) {
        let forward = (*points.last().unwrap() - points[0]).normalize_or_zero();
        let side = self.cam.eye.cross(forward);
        for i in 0..3 {
            let n = seed + i * 83;
            let j =
                ((i as f32 + 0.33 + 0.57 * rand(n)) * 0.24 * (points.len() - 1) as f32) as usize;
            let d = side * if rand(n + 31) > 0.5 { 1. } else { -1. };
            let start = points[j];
            let length = scale * (0.38 + rand(n + 1) * 0.74);
            let tip = start + (forward * 0.71 + d * (0.38 + rand(n + 32) * 0.52)) * length;
            let twig = path::<9>(start, tip, d, length * 0.23, n);
            self.channel(&twig, [0.049 * scale.min(1.6), 0.004], alpha, n);
            self.filament(
                twig[4],
                twig[4] + forward * length * 0.47,
                0.026,
                n + 45,
                alpha * 0.84,
            );
        }
    }

    fn contact(&mut self, point: Vec3, size: f32, power: f32, seed: usize) {
        if power < 0.005 {
            return;
        }
        let cam = self.cam;
        let size = size * self.bulk;
        let p = point + cam.eye * 0.04;
        let haze = BLUE.extend(power * 0.48);
        if self.bulk > 1. {
            self.clear_halo(p, 2.5 * size, haze);
        } else {
            self.halo(p, 2.5 * size, haze);
        }
        self.halo(p, 0.95 * size, ICE.extend(power));
        for i in 0..4 {
            let n = seed + i * 71;
            let a = rand(n) * TAU;
            let d = cam.right * a.cos() + cam.up * a.sin();
            let span = size * (0.21 + rand(n + 98) * 0.65);
            self.flare(p, d * span, 0.019 * size, vec4(2., 2.65, 3.9, power));
        }
    }

    pub(crate) fn lightning_strike(&mut self, v: Effect) {
        let seed = v.born as usize % 3203 * 17;
        let p = pos(v.a, v.height.max(0.045));
        let tick = (v.age / DT).round() as usize;
        let guarded = v.struck.is_some();
        let s = v.size();
        // Water leaves nothing to scorch.
        if !guarded && !(self.grounds && self.depth(v.a) > 0.) {
            let fade = smooth(v.age / 0.13) * (1. - smooth((v.progress() - 0.57) / 0.43));
            self.card(
                pos(v.a, 0.012),
                Vec3::X * 1.42 * s.sqrt(),
                Vec3::Z * 1.42 * s.sqrt(),
                vec4(0.008, 0.005, 0.006, fade),
                36.,
                rand(seed) * 43.,
            );
            // More scorch, not a stretched one, so its grain stays fine.
            let patches = [0, 5, 10][usize::from(v.stack.clamp(1, 3)) - 1];
            for i in 0..patches {
                let turn = (i as f32 + rand(seed + i)) * TAU / patches as f32;
                let spread = (0.55 + 0.45 * rand(seed + i + 31)) * 1.42 * (s - 0.75);
                let size = 1.05 + 0.5 * rand(seed + i + 57);
                self.card(
                    pos(v.a + circle(turn) * spread, 0.012 + 0.001 * i as f32),
                    pos(circle(turn), 0.) * size,
                    pos(circle(turn + TAU / 4.), 0.) * size,
                    vec4(0.008, 0.005, 0.006, fade * 0.85),
                    36.,
                    rand(seed + i + 5) * 43.,
                );
            }
        }
        if tick >= 16 {
            return;
        }
        let hot = (-v.age * 19.).exp();
        let scale = if guarded { 0.61 } else { 1. };
        self.glow(v.a, v.a, vec3(0.005, 0.66, 0.86) * hot * scale, 4.7 * s);
        self.glow(v.a, v.a, ICE * hot * scale, 1.55 * s);
        self.bulk = s;
        // One heavy downstroke and a hairline return through the same air.
        let power = [1., 1., 0.94, 0.45, 0.19, 0.69, 0.47, 0.22, 0.085]
            .get(tick)
            .copied()
            .unwrap_or(0.);
        if power > 0. {
            let right = self.cam.right * if rand(seed + 13) > 0.5 { 1. } else { -1. };
            let spine = [
                (0., 0.),
                (0.24, 0.97),
                (1.14, 2.49),
                (-0.23, 3.13),
                (0.54, 4.57),
                (1.81, 5.92),
                (1.54, 7.08),
                (3.37, 12.),
            ];
            let joints = spine.map(|(x, h): (f32, f32)| {
                let variation = rand(seed + (h * 91.) as usize) - 0.5;
                p + right * (x + variation * 0.59 * h.min(1.)) + UP * h
            });
            let mut bolt = [p; 29];
            for (i, pair) in joints.windows(2).enumerate() {
                let key = seed + i * 37 + if tick >= 5 { 501 } else { 0 };
                let segment = path::<5>(pair[0], pair[1], right, 0.104, key);
                bolt[i * 4..=i * 4 + 4].copy_from_slice(&segment);
            }
            let width = if tick < 3 { 0.292 } else { 0.109 };
            for (j, x, drop) in [(12, -2.43, 2.19), (8, 1.67, 1.48), (19, 1.94, 2.53)] {
                let root = bolt[j];
                let end = root + right * x - UP * drop;
                let fork = path::<17>(root, end, right, 0.57, seed + j);
                self.channel(&fork, [0.074, 0.009], power, seed + j);
                for k in [5, 10] {
                    self.filament(
                        fork[k],
                        fork[k] - UP * 0.93 + right * x * 0.14,
                        0.034,
                        seed + j + k,
                        hot,
                    );
                }
            }
            self.channel(&bolt, [width * 0.49, width * 1.23], power, seed);
            for j in [8, 12, 19] {
                self.halo(bolt[j], 1.37 * s.sqrt(), BLUE.extend(0.34 * hot));
            }
        }
        self.bulk = 1.;
        let scale = scale * s;
        let flash = p + self.cam.eye * if guarded { 0.13 } else { 1.29 };
        self.clear_halo(flash, 1.51 * scale, BLUE.extend(hot * 0.67));
        self.clear_halo(flash, 0.84 * scale / s.sqrt(), vec4(2.6, 3., 3.9, hot));
        for i in 0..12 {
            let n = seed + i * 79;
            let d = pos(circle(rand(n) * TAU), 0.22 + rand(n + 1) * 1.23);
            let tip = p + d * (0.29 + (1. - hot) * (0.29 + rand(n + 2) * 1.1)) * scale;
            self.flare(
                tip,
                -d * hot * 0.29 * s,
                0.024 * s * hot.sqrt(),
                ICE.extend(hot.sqrt()),
            );
        }
    }

    pub(crate) fn lightning_chain(&mut self, arc: Discharge, state: &Snapshot) {
        let v = arc.ray;
        self.bulk = v.size();
        let root = v.hop == 0;
        let a = if root && state.play.is_some() && state.tick == arc.last && self.posed(v.owner) {
            self.hands[v.owner][v.hand]
        } else {
            pos(v.a, self.chest(v.a, if root { 1.34 } else { 1.28 }))
        };
        let b = pos(v.b, self.chest(v.b, 1.28));
        let length = a.distance(b);
        if length < 0.001 {
            return;
        }
        let seed = 317 + v.owner * 541 + v.hop * 83 + arc.start as usize % 3203 * 157;
        let age = (arc.last - arc.start) as usize;
        let phase = self.ticks(age as u32) / arc.duration as f32;
        let side = (UP.cross(b - a).normalize_or_zero() + UP * (rand(seed + 13) - 0.5) * 1.16)
            .normalize_or_zero();
        let strength = 1. - smooth(phase) * 0.86;
        let extent = length.min(6.3);
        let end = if v.power < 1. {
            a.lerp(b, 0.48 + rand(seed + 39) * 0.52) + side * (rand(seed + 71) - 0.5) * 1.7
        } else {
            b
        };
        let mut bolt = path::<17>(a, end, side, extent * (0.15 + rand(seed + 7) * 0.105), seed);
        for (i, p) in bolt.iter_mut().enumerate().take(16).skip(1) {
            p.y = (p.y + (rand(seed + i * 119) - 0.5) * extent * 0.064).max(0.065);
        }
        let retired = (state.tick - arc.last) as usize;
        if retired > 0 {
            let fade = (1. - self.ticks(retired as u32) / 7.).powi(2);
            let cut = 7 + (rand(seed + 17) * 4.) as usize;
            let lo = 1 + retired;
            let at = 1. + self.ticks(retired as u32);
            if lo < cut {
                self.channel(
                    &trimmed(&bolt[..=cut], at),
                    [0.049, 0.013],
                    0.59 * fade,
                    seed + lo,
                );
            }
            let hi = 17 - retired / 2;
            let from = cut + retired.div_ceil(2);
            if from + 1 < hi {
                self.channel(&bolt[from..hi], [0.018, 0.046], 0.63 * fade, seed + from);
            }
            return;
        }
        let width = if root { 0.108 } else { 0.099 };
        let charge = width * (0.49 + 0.64 * strength);
        self.forks(&bolt, extent * 0.32, seed + age / 2 * 31, strength * 0.93);
        if v.power < 1. {
            self.channel(&bolt, [charge, 0.005], strength.sqrt(), seed);
            self.filament(bolt[11], bolt[15] + side * 1.2, 0.054, seed + 76, strength);
        } else if age + 1 == arc.duration as usize {
            self.channel(&bolt[..7], [charge, 0.008], 0.78, seed);
            self.channel(&bolt[10..], [0.008, charge], 0.78, seed + 10);
        } else {
            self.channel(&bolt, [charge, charge * 0.89], strength.sqrt(), seed);
        }
        // Each extra rune adds a strand that parts from the bolt and rejoins it.
        for i in 1..usize::from(v.stack) {
            let k = seed + i * 977 + age / 3 * 53;
            let bow = side * if i == 1 { -1. } else { 1. };
            let bend = extent * (0.1 + 0.07 * rand(k));
            let strand = path::<17>(bolt[0], bolt[16], bow, bend, k);
            self.channel(
                &strand,
                [charge * 0.62, charge * 0.5],
                strength.sqrt() * 0.8,
                k,
            );
        }
        let mid = flat(bolt[8]);
        self.glow(mid, mid, BLUE * (0.081 + 0.033 * strength), 1.73);
        if root && self.posed(v.owner) {
            self.contact(
                self.hands[v.owner][v.hand],
                0.33,
                0.76 + 0.21 * strength,
                seed,
            );
        }
        if v.power >= 1. {
            self.glow(
                v.b,
                v.b,
                vec3(0.013, 0.46, 1.05) * (0.72 + 0.28 * strength),
                1.46,
            );
            let q = b + self.cam.eye * if v.struck.is_some() { 0.05 } else { 0.41 };
            self.contact(q, 0.42, 0.73 + 0.26 * strength, seed + 13);
            for i in 0..3 {
                let n = seed + 103 * i;
                let d = pos(circle(rand(n) * TAU), rand(n + 11) - 0.61);
                self.filament(q, q + d * (0.3 + rand(n + 1) * 0.56), 0.055, n, strength);
            }
        }
    }

    fn burst_origin(wave: Effect, dir: glam::Vec2) -> Vec3 {
        let axis = wave.b.perp();
        let side = if axis.dot(dir) > 0. { 1. } else { -1. };
        pos(wave.a + wave.b * 0.46 + axis * side * 0.76, 0.97)
    }

    pub(crate) fn lightning_burst(&mut self, v: Effect, state: &Snapshot) {
        let t = v.age;
        let seed = v.born as usize % 3203 * 37;
        if self.posed(v.owner) {
            for (i, p) in self.hands[v.owner].into_iter().enumerate() {
                self.contact(p, 0.38, 1. - smooth((t - 0.08) / 0.27), seed + i * 51);
            }
        }
        let radius = v.radius();
        if radius <= 0. || t >= 0.29 {
            return;
        }
        let force = 1. - smooth((t - 0.083) / 0.17);
        let haze = if v.stack > 1 { 0.2 } else { 0.39 };
        self.glow(v.a, v.a, BLUE * haze * force, radius * 1.3);
        self.bulk = v.size();
        // Isolated ground streamers seek different contacts without tracing a perimeter.
        for i in 0..8 {
            let n = seed + i * 217;
            let dir = circle((i as f32 + rand(n) * 0.74) * TAU / 8.);
            let reach = state
                .effects
                .iter()
                .filter(|w| matches!(w.kind, Ward(_)) && w.owner != v.owner)
                .filter_map(|w| ward_hit(v.a, dir, v.lift, *w))
                .map(|(d, _)| d)
                .fold(radius * (0.67 + rand(n + 18) * 0.33), f32::min);
            let source = Self::burst_origin(v, dir);
            let end = pos(v.a + dir * reach, 0.056);
            let tangent = pos(dir.perp(), 0.);
            let key = n + ((t / DT).round() as usize + i % 3) / 3 * 71;
            let mut arc = path::<17>(source, end, tangent, reach * 0.127, key);
            for (j, p) in arc.iter_mut().enumerate().skip(1).take(15) {
                let u = j as f32 / 16.;
                p.y = 0.056 + (source.y - 0.056) * (1. - u).powi(3) + rand(n + j) * 0.29 * (1. - u);
            }
            let dim = 1. - smooth((t - 0.063) / (0.08 + rand(n + 54) * 0.13));
            let skip = (16. * smooth((t - 0.083) / 0.114)) as usize;
            if skip >= 15 || dim <= 0. {
                continue;
            }
            let width = 0.053 + rand(n + 3) * 0.061;
            // Strong streamers leave the hands thin and swell outward, clear of the caster.
            let widths = if v.stack > 1 {
                [width * 0.3, width]
            } else {
                [width, 0.018]
            };
            self.channel(&arc[skip..], widths, dim * 0.82, n);
            for j in [7, 11] {
                if j < skip {
                    continue;
                }
                let d = dir * 0.24 + dir.perp() * if j == 7 { 0.23 } else { -0.21 };
                let tip = pos(flat(arc[j]) + d * reach, 0.049);
                self.filament(arc[j], tip, 0.045, n + j, dim * 0.78);
            }
        }
        self.bulk = 1.;
    }
    pub(crate) fn burst_target(&mut self, v: Effect, state: &Snapshot) {
        let tip = pos(v.a, self.chest(v.a, 1.21));
        let p = tip + self.cam.eye * 0.39;
        let power = (1. - smooth(v.age / 0.186)) * (1. - 0.4 * v.wane);
        if power <= 0. {
            return;
        }
        let seed = (v.a.x.abs() * 113. + v.a.y.abs() * 71.) as usize;
        self.glow(v.a, v.a, ICE * power * 0.53, 1.6);
        let Some(&wave) = state
            .effects
            .iter()
            .find(|e| matches!(e.kind, Wave(Burst)) && e.owner == v.owner && e.born == v.born)
        else {
            return;
        };
        let palm = Self::burst_origin(wave, v.a - wave.a);
        let side = UP.cross(tip - palm).normalize_or_zero();
        let discharge = |key| path::<17>(palm, tip, side, tip.distance(palm) * 0.168, key);
        let tick = (v.age / DT).round() as usize;
        let seed = seed + wave.born as usize % 997 * 19;
        let key = seed + tick / 3 * 137;
        if tick >= 3 {
            self.channel(
                &discharge(key - 137)[4..],
                [0.054, 0.019],
                power * 0.41,
                key - 137 + 4,
            );
        }
        let bolt = discharge(key);
        let skip = (2. * (v.age / DT - 2.)).max(0.);
        if skip < 14.99 {
            let rest = trimmed(&bolt, skip);
            let skip = skip.round() as usize;
            self.forks(&rest, 0.98 * power, key, power * 0.69);
            let widths = if v.stack > 1 {
                [0.05, 0.15]
            } else {
                [0.173, 0.122]
            };
            self.bulk = v.size();
            self.channel(&rest, widths, power, key + skip);
        }
        self.bulk = v.size().sqrt();
        self.contact(p, 0.55, power, seed);
        self.bulk = 1.;
    }
}
