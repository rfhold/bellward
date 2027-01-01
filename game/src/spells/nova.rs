//! Nova: a hot mass tears open round the caster, and a few unequal surges of plasma drive outward to
//! the true radius. Everything moves away from the body, nothing runs along the front.
use crate::{
    draw::*,
    plume::Show,
    sim::{Effect, Kind::Ward, NOVA_RADIUS, NOVA_TRAVEL, NovaCut, Snapshot, level, nova_radius},
    spells::{
        air::Soil,
        beam::{PINK, smooth},
        plasma::{HOT, Jet},
        stream::Path,
        weft::LIP,
    },
};
use glam::{Vec2, Vec3, vec4};
use std::f32::consts::{PI, TAU};

/// Slices of the glow on the ground.
const SLICES: usize = 144;

/// One surge: its direction, half its width in radians, its share of the true radius, its weight.
struct Drive {
    turn: f32,
    wide: f32,
    reach: f32,
    size: f32,
}
/// Five to seven of unlike size with real gaps between them, three or four in a weaker wave.
fn drives(seed: usize, power: f32) -> Vec<Drive> {
    let n = if power > 0.9 { 5 } else { 3 } + (rand(seed + 5) * 2.4) as usize;
    let mut order: Vec<_> = (0..n).collect();
    order.sort_by(|a, b| rand(seed + a * 17 + 9).total_cmp(&rand(seed + b * 17 + 9)));
    let size = |i: usize| [1.85, 1.20, 0.92, 0.62, 0.50, 0.42, 0.36][order[i]];
    let wide = |i: usize| 0.12 + 0.15 * size(i);
    let gap = |i: usize| 0.35 + rand(seed + i * 23 + 3);
    let free = TAU - (0..n).map(|i| 2. * wide(i)).sum::<f32>();
    let gaps: f32 = (0..n).map(gap).sum();
    let mut turn = TAU * rand(seed + 1);
    (0..n)
        .map(|i| {
            let (size, wide) = (size(i), wide(i));
            let middle = turn + wide;
            turn += 2. * wide + free * gap(i) / gaps;
            let short = 0.52 + 0.34 * rand(seed + i * 29 + 7);
            Drive {
                turn: middle,
                wide,
                reach: if size > 0.9 { 1. } else { short },
                size,
            }
        })
        .collect()
}
/// How strongly a direction lies under a surge, 0 to 1.
fn driven(all: &[Drive], turn: f32) -> f32 {
    let under = |d: &Drive| {
        let off = (turn - d.turn + PI).rem_euclid(TAU) - PI;
        (-(off / (1.05 * d.wide)).powi(2)).exp() * d.size.sqrt().min(1.)
    };
    all.iter().map(under).fold(0., f32::max)
}

/// A wave on its way out. Its front lies exactly at `radius`.
pub(super) struct Wall<'a> {
    pub at: Vec2,
    pub radius: f32,
    /// Where it stops, and how far it has come apart since then, 0 to 1.
    pub full: f32,
    pub spent: f32,
    /// Seconds since it set out, and how strong it is.
    pub age: f32,
    pub power: f32,
    pub seed: usize,
    pub cover: &'a [NovaCut],
}
impl Wall<'_> {
    fn limit(&self, axis: Vec2) -> f32 {
        let cuts = self.cover.iter().filter_map(|cut| cut.distance(axis));
        cuts.fold(f32::INFINITY, f32::min)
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
        // Live wards stop the front as well.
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
        let (t, r, s) = (v.age, v.radius(), v.size());
        let flash = (1. - t / 0.10).max(0.).powi(2);
        let light = (1. - smooth(t / 0.50)).powi(2);
        self.plasma_glow(v.a, v.a, 1.0 * flash + 0.30 * light, 0.5 * r + 1.);
        if cover.is_empty() {
            self.wave_light(v.a, r, PINK * 0.16 * light);
        }
        let seed = v.born as usize % 4096 * 41 + v.owner * 17;
        let caster = state.actors.get(v.owner).copied();
        let waist = caster.map_or(0.95, |a| a.waist());
        let heart = pos(v.a, waist);
        let all = drives(seed, 1.);
        self.shock_out(heart, s, t, seed, &all);
        if r <= 0. {
            return;
        }
        let full = NOVA_RADIUS * s;
        self.spare(state, v.a, v.lift, r, |d| {
            t - NOVA_TRAVEL * (1. - (1. - (d / full).min(1.)).sqrt())
        });
        self.scorch(v.a, r, s, t, &cover, seed, &all);
        self.wall(&Wall {
            at: v.a,
            radius: r,
            full,
            spent: ((t - NOVA_TRAVEL) / 0.40).clamp(0., 1.),
            age: t,
            power: 1.,
            seed,
            cover: &cover,
        });
        self.nova_dust(&cover, v.a, s, t, seed);
    }

    /// The wall opens for everybody it has passed, within four ticks. `since` gives the seconds since
    /// the front was at a distance.
    pub(super) fn spare(
        &mut self,
        state: &Snapshot,
        at: Vec2,
        lift: f32,
        r: f32,
        since: impl Fn(f32) -> f32,
    ) {
        for a in &state.actors {
            let d = a.at.distance(at);
            if d > r || (a.lift - lift).abs() > 1. || !a.kind.living() || self.spared.len() > 24 {
                continue;
            }
            if self.covered(a.at, a.lift) {
                continue;
            }
            let past = smooth(since(d) / 0.055);
            let middle = pos(a.at, a.waist() + self.rise(a.at, a.lift));
            self.spared.push(middle.extend(1.05 * a.bulk() * past));
        }
    }

    /// The moment it lets go: one hot mass that rips open where the surges will leave it.
    fn shock_out(&mut self, at: Vec3, s: f32, t: f32, seed: usize, all: &[Drive]) {
        let (eye, bold) = (self.cam.eye, s.sqrt());
        let grow = 1. - (-20. * t).exp();
        let behind = at - pos(crate::draw::flat(eye).normalize_or_zero(), 0.) * 0.55;
        // It stands behind the caster, whose outline stays dark against it.
        for i in 0..3 {
            let k = seed + i * 71;
            let u = t / (0.13 + 0.05 * i as f32);
            if u >= 1. {
                break;
            }
            let lean = pos(circle(all[i].turn), 0.5 * rand(k + 2) - 0.45) * (0.75 * grow * bold);
            let half = [1.35, 1.05, 0.85][i] * (0.55 + 0.75 * grow) * bold;
            let mut m = self.mass(Show::Burst, k, behind + lean, half, 0.03 + 0.60 * u);
            (m.heat, m.cover, m.worn) =
                (1.42 - 0.70 * u, 1. - smooth(1.7 * u - 0.7), 0.25 + 0.6 * u);
            self.gas(m);
        }
        // Rags that fly off it, longest toward the largest surge.
        for (i, d) in all.iter().enumerate() {
            for j in 0..1 + (d.size > 0.9) as usize {
                let k = seed + i * 113 + j * 41 + 600;
                let u = t / (0.09 + 0.08 * rand(k));
                if u >= 1. {
                    continue;
                }
                let turn = d.turn + d.wide * 1.6 * (rand(k + 1) - 0.5);
                let way = pos(circle(turn), 0.9 * rand(k + 2) - 0.45);
                let run = (0.2 + 0.9 * d.size * rand(k + 3)) * (1. - (1. - u).powi(2));
                let half = (0.34 + 0.30 * d.size) * (0.7 + 0.6 * rand(k + 4)) * bold;
                let from = at - UP * 0.25 + way * ((0.10 + run) * bold);
                let mut p = self.shred(k, from, way, half, 1.5, 0.10 + 0.6 * u);
                p.heat = 1.20 - 0.70 * u;
                (p.cover, p.worn) = (1. - smooth(1.8 * u - 0.8), 0.15 + 0.6 * u);
                self.gas(p);
            }
        }
        if t < 0.09 {
            for (i, d) in all.iter().take(3).enumerate() {
                let k = seed + i * 113 + (t * 30.) as usize * 7;
                let way = pos(circle(d.turn), 0.5 * rand(k + 1) - 0.2);
                let long = (0.5 + 0.7 * d.size) * bold;
                let bow = way.cross(eye) * (0.4 * (rand(k + 3) - 0.5));
                self.snap(at + way * 0.35, at + way * long, bow, k, 1. - t / 0.11);
            }
        }
        let flash = (1. - t / 0.07).max(0.);
        self.blush(behind, 0.95 * bold, HOT, 0.75 * flash);
        self.blush(at, 1.6 * bold, PINK, 0.35 * (1. - t / 0.2).max(0.).powi(2));
        let half = NOVA_RADIUS * s * (0.15 + 1.1 * grow);
        let mut ring = self.mass(Show::Shock, seed, at, half, 0.);
        ring.cover = 0.35 * (1. - t / 0.20).max(0.);
        self.gas(ring);
    }

    /// Surges that drive outward from the caster, thin torn gas in the gaps between them, and the
    /// vapor that all of it leaves behind. Nothing goes past the front.
    pub(super) fn wall(&mut self, w: &Wall) {
        let s = w.full / NOVA_RADIUS;
        let part = w.radius / w.full;
        let bold = s.sqrt();
        let all = drives(w.seed, w.power);
        for (i, d) in all.iter().enumerate() {
            self.drive(w, d, w.seed + 211 * (i + 1));
        }
        // Seconds since the front was at a share of its way.
        let since = |share: f32| w.age - NOVA_TRAVEL * (1. - (1. - share.min(1.)).sqrt());
        // The gaps: low rags that run with the front, so its place shows there as well.
        for i in 0..(38. * bold) as usize {
            let k = w.seed + 1900 + i * 43;
            let turn = TAU * (0.618 * i as f32 + 0.35 * rand(k));
            let axis = circle(turn);
            let shed = 0.40 + 0.58 * rand(k + 1).powf(0.4);
            let u = since(shed) / (0.14 + 0.18 * rand(k + 2));
            if driven(&all, turn) > 0.70 || !(0. ..1.).contains(&u) {
                continue;
            }
            let half = (0.17 + 0.20 * rand(k + 4).powi(2)) * bold;
            let run = 0.55 * s * (1. - (1. - u).powi(2));
            let far = (w.full * shed + run)
                .min(w.full - half)
                .min(w.limit(axis) - 0.1);
            let at = pos(w.at + axis * far, 0.13 + 0.16 * u);
            let mut p = self.shred(k, at, pos(axis, 0.12), half, 2.3, 0.22 + 0.7 * u);
            p.heat = (1.12 - 0.60 * u) * (0.7 + 0.3 * w.power);
            (p.cover, p.worn) = (
                0.90 * w.power * (1. - smooth(1.7 * u - 0.7)),
                0.3 + 0.55 * u,
            );
            self.gas(p);
        }
        // Vapor over the whole area, thicker where a surge ran. It drifts on outward and slows.
        for i in 0..(26. * s * w.power.powi(2)) as usize {
            let k = w.seed + 700 + i * 37;
            let turn = if i % 3 == 0 {
                TAU * rand(k)
            } else {
                let d = &all[i % all.len()];
                d.turn + d.wide * 1.7 * (rand(k) - 0.5)
            };
            let axis = circle(turn);
            let shed = 0.14 + 0.66 * rand(k + 1);
            let t = since(shed) - 0.05;
            let u = t / (0.30 + 0.17 * rand(k + 2));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let half = (0.40 + 0.42 * rand(k + 3)) * bold * (0.8 + 0.5 * u);
            let d = w.full * shed + 0.75 * s * (1. - (-4. * t).exp());
            let d = d.min(w.full - 0.4 * half).min(w.limit(axis) - 0.5 * half);
            let at = pos(w.at + axis * d, 0.24 + 0.35 * rand(k + 4) * u);
            let mut m = self.shred(k, at, pos(axis, 0.), half, 1.6, 0.30 + 0.6 * u);
            m.show = Show::Burst as u8 as f32 + (k % 2) as f32;
            m.heat = 0.98 - 0.42 * u;
            m.cover = 0.80 * w.power * smooth(4. * u) * (1. - smooth(1.5 * u - 0.5));
            (m.worn, m.deep) = (0.30 + 0.60 * u, 0.30);
            (m.hollow, m.open) = (pos(w.at, 0.9), 0.9);
            self.gas(m);
        }
        for i in 0..(30. * s * w.power) as usize {
            let k = w.seed + 3100 + i * 29;
            let d = &all[i % all.len()];
            let axis = circle(d.turn + d.wide * 1.8 * (rand(k) - 0.5));
            let shed = d.reach * (0.10 + 0.82 * rand(k + 1));
            let (age, far) = (since(shed), w.full * shed);
            if age < 0. || far > w.limit(axis) - 0.3 {
                continue;
            }
            let push = pos(
                axis * ((2.5 + 5.5 * rand(k + 2)) * (1. - 0.6 * shed)),
                1.0 + 2.4 * rand(k + 3),
            );
            let size = 0.017 + 0.030 * rand(k + 4).powi(3);
            let from = pos(w.at + axis * far, 0.2 + 0.4 * rand(k + 5));
            self.droplet(from, push * bold, age, 0.24 + 0.24 * rand(k + 6), size);
        }
        // Light under the heaviest heads, not all round.
        let light = 0.42 * w.power * smooth(5. * part) * (1. - smooth(1.6 * w.spent));
        for d in all.iter().filter(|d| d.size > 0.9) {
            let p = w.at + circle(d.turn) * (0.85 * w.radius * d.reach);
            self.plasma_glow(p, p, light, 1.1 * bold);
        }
    }

    /// One surge. Its head is hot and closed, its body trails back to the caster and comes apart.
    fn drive(&mut self, w: &Wall, d: &Drive, seed: usize) {
        let eye = self.cam.eye;
        let seen = |v: Vec3| v - eye * v.dot(eye);
        let s = w.full / NOVA_RADIUS;
        let (bold, part) = (s.sqrt(), w.radius / w.full);
        let heavy = d.size.sqrt();
        let glow = 0.70 + 0.30 * w.power;
        let main = circle(d.turn);
        let head = w.radius * d.reach;
        // Gas under pressure ties it to the caster while it leaves.
        let tied = smooth((w.age - 0.035) / 0.03) * (1. - smooth((w.age - 0.10) / 0.07));
        let far = head.min(w.limit(main) - 0.1) * 0.86 - 0.25;
        if tied > 0. && far > 0.7 {
            let bend = pos(main.perp(), 0.) * (0.5 * (rand(seed + 1) - 0.5) * heavy);
            let path = Path::new(vec![
                pos(w.at + main * 0.25, 0.80),
                pos(w.at + main * (0.55 * far), 0.55) + bend,
                pos(w.at + main * far, 0.40),
            ]);
            self.ribbon(&Jet {
                path: &path,
                size: (0.55 + 0.45 * rand(seed + 2)) * heavy * bold,
                whole: tied * w.power,
                loose: 0.30 + 0.50 * smooth((w.age - 0.04) / 0.11),
                root: true,
                stopped: false,
                core: 0.45,
                seed,
            });
        }
        let u = w.spent / (0.24 + 0.48 * heavy.min(1.2));
        for (j, (off, scale)) in [(0., 1.), (-0.55, 0.74), (0.6, 0.62)].iter().enumerate() {
            let k = seed + j * 31;
            let axis = circle(d.turn + d.wide * (off + 0.2 * (rand(k) - 0.5)));
            let limit = w.limit(axis);
            // The middle leads, the flanks hang back unevenly.
            let late = if j == 0 {
                0.
            } else {
                0.10 + 0.16 * rand(k + 1)
            };
            let front = (head * (1. - late)).min(limit - 0.05);
            if u >= 1. || front < 0.3 {
                continue;
            }
            let (out, along) = (pos(axis, 0.), pos(axis.perp(), 0.));
            let deep = (0.55 + 1.15 * part) * heavy * scale * bold;
            let deep = deep.min(0.8 * front);
            let x = seen(out);
            // Longer on its way out than across it.
            let chord = (front * d.wide * 0.95 * scale).min(0.46 * deep) + 0.14 * bold;
            let across = chord * seen(along).length() + 0.12 * bold;
            let flip = if rand(k + 5) < 0.5 { 1. } else { -1. };
            let y = eye.cross(x).normalize_or(self.cam.up) * (across * flip);
            let high = (0.36 + 0.16 * heavy) * bold;
            let at = pos(w.at + axis * (front - 0.62 * deep), high);
            let mut p = self.shred(k, at, out, 1., 1., 0.05 + 0.34 * part + 0.52 * u);
            p.show = Show::Surge as u8 as f32;
            (p.x, p.y, p.deep) = (x * deep, y, 0.40 * bold);
            p.heat = (1.62 - 0.36 * part - 0.62 * smooth(1.3 * u)) * glow * (0.9 + 0.15 * heavy);
            p.cover = w.power * smooth(9. * part) * (1. - smooth(1.8 * u - 0.8));
            if head > limit {
                p.cover *= 1. - smooth((head - limit) / (0.5 * s));
            }
            p.worn = 0.05 + 0.10 * part + 0.75 * u;
            (p.hollow, p.open) = (pos(w.at, 0.9), 0.75);
            self.gas(p);
        }
        // Its body: masses shed on the way, the hottest nearest to the head.
        for i in 0..(4. + 5. * d.size) as usize {
            let k = seed + 400 + i * 37;
            let shed = d.reach * (0.10 + 0.72 * (i as f32 + rand(k)) / (4. + 5. * d.size));
            let since = w.age - NOVA_TRAVEL * (1. - (1. - shed).sqrt());
            let u = since / (0.24 + 0.20 * rand(k + 2));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let axis = circle(d.turn + d.wide * 1.1 * (rand(k + 1) - 0.5));
            let half = (0.32 + 0.30 * rand(k + 3)) * heavy * bold * (0.75 + 0.45 * u);
            let long = 1. + 0.9 * seen(pos(axis, 0.)).length();
            let far = w.full * shed + 0.7 * s * (1. - (-6. * since).exp());
            let far = far
                .min(head.max(0.3) - 0.45 * half * long)
                .min(w.limit(axis) - 0.6 * half * long)
                .max(0.1);
            let at = pos(w.at + axis * far, (0.26 + 0.22 * rand(k + 4)) * bold);
            let mut m = self.shred(k, at, pos(axis, 0.), half, long, 0.10 + 0.66 * u);
            m.show = Show::Burst as u8 as f32 + (k % 2) as f32;
            m.heat = (1.36 - 0.92 * u) * glow;
            m.cover = 0.92 * w.power * smooth(7. * u) * (1. - smooth(1.7 * u - 0.7));
            (m.worn, m.deep) = (0.12 + 0.75 * u, 0.30);
            (m.hollow, m.open) = (pos(w.at, 0.9), 0.95);
            self.gas(m);
        }
        // Rags that its flanks tear off, drawn out along the way.
        for i in 0..(3. + 4. * d.size) as usize {
            let k = seed + 900 + i * 43;
            let shed = d.reach * (0.22 + 0.72 * rand(k + 1));
            let since = w.age - NOVA_TRAVEL * (1. - (1. - shed).sqrt());
            let u = since / (0.12 + 0.22 * rand(k + 2).powi(2));
            if !(0. ..1.).contains(&u) {
                continue;
            }
            let side = if i % 2 == 0 { 1. } else { -1. };
            let axis = circle(d.turn + side * d.wide * (0.7 + 0.6 * rand(k + 3)));
            let half = (0.20 + 0.22 * rand(k + 4)) * heavy * bold;
            let run = 1. - (1. - u).powi(2);
            let far = w.full * shed + (0.4 + 0.9 * rand(k + 5)) * s * run;
            let far = far.min(w.full - half).min(w.limit(axis) - 0.1);
            let at = pos(w.at + axis * far, 0.18 + (0.2 + 0.5 * rand(k + 6)) * run);
            let mut p = self.shred(k, at, pos(axis, 0.25), half, 2.4, 0.12 + 0.8 * u);
            p.heat = (1.22 - 0.80 * u.sqrt()) * glow;
            (p.cover, p.worn) = (0.9 * w.power * (1. - smooth(2. * u - 1.)), 0.18 + 0.6 * u);
            self.gas(p);
        }
        // A spark that jumps along it while it is under pressure.
        if w.spent < 0.2
            && head > 1.2
            && d.size > 0.9
            && let Some((k, a)) = self.flicker(0, seed + 77)
        {
            let spot = |q: f32, turn: f32| pos(w.at + circle(d.turn + turn) * (head * q), 0.5);
            let (from, to) = (0.45 + 0.2 * rand(k), 0.75 + 0.2 * rand(k + 1));
            let bow = UP * (0.35 * rand(k + 2));
            let lean = 0.3 * d.wide * (rand(k + 3) - 0.5);
            self.snap(spot(from, 0.), spot(to, lean), bow, k, a * w.power);
        }
    }

    /// The ground glows under the surges, and in torn patches wherever else the front runs.
    #[expect(clippy::too_many_arguments)]
    fn scorch(
        &mut self,
        at: Vec2,
        r: f32,
        s: f32,
        t: f32,
        cover: &[NovaCut],
        seed: usize,
        all: &[Drive],
    ) {
        let a = 1. - smooth((t - 0.24) / 0.36);
        if a <= 0. {
            return;
        }
        let phase = rand(seed) * 40.;
        let cooled = smooth((t - 0.16) / 0.35);
        let slice = |i: usize| {
            let angle = TAU * i as f32 / SLICES as f32;
            let axis = circle(angle);
            let under = driven(all, angle);
            let deep = (0.75 + 1.9 * under) * s.sqrt();
            let cuts = cover.iter().filter_map(|cut| cut.distance(axis));
            let limit = cuts.fold(f32::INFINITY, f32::min);
            let far = (r + 0.03 * deep).min(limit);
            let near = (r - deep).max(0.).min(far);
            let shown = if r > limit { 0.35 * a } else { a };
            let c = vec4(cooled, under, r, shown);
            [(near, -1.), (far, 1.)]
                .map(|(q, y)| Vertex::new(pos(at + axis * q, 0.03), c, LIP, angle, y, phase))
        };
        let mut prev = slice(0);
        for i in 1..=SLICES {
            let next = slice(i);
            self.fx
                .extend([prev[0], prev[1], next[0], prev[1], next[1], next[0]]);
            prev = next;
        }
    }

    /// Dust that the front lifts and leaves behind.
    fn nova_dust(&mut self, cover: &[NovaCut], at: Vec2, s: f32, t: f32, seed: usize) {
        for i in 0..(30. * s) as usize {
            let k = seed + 5200 + i * 47;
            let axis = circle(TAU * rand(k));
            let shed = 0.50 + 0.48 * rand(k + 1).sqrt();
            let since = t - NOVA_TRAVEL * (1. - (1. - shed).sqrt());
            let u = since / (0.34 + 0.20 * rand(k + 2));
            let d = nova_radius(NOVA_TRAVEL) * s * shed;
            let cuts = cover.iter().filter_map(|cut| cut.distance(axis));
            if !(0. ..1.).contains(&u) || d > cuts.fold(f32::INFINITY, f32::min) {
                continue;
            }
            let p = at + axis * (d + 0.6 * smooth(u));
            let soil = Soil::at(self.base, p);
            // It takes some of the light that lifted it.
            let tint = soil
                .tint()
                .lerp(Vec3::new(0.72, 0.25, 0.62), 0.55 * (1. - u));
            let r = (0.20 + 0.22 * rand(k + 3)) * (1. + 0.9 * u) * s.sqrt();
            let show = 0.26 * smooth(6. * u) * (1. - smooth(u));
            self.dust(pos(p, 0.12 + 0.35 * u), pos(axis, 0.), r, tint, show, k);
        }
    }
}
