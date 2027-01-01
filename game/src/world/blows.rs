//! Blows that reach all round: the fire an imp throws off, and the slam of an ogre, a troll or the
//! ogre's maul.
//! Both end where the rule ends, and neither is a closed ring.
use super::breath::{LUMP, bulge};
use crate::{
    draw::*,
    sim::{
        Actor,
        beasts::{Animal, Beast, Clip},
    },
    spells::{air::Soil, beam::smooth},
    terrain::TERRAIN,
};
use glam::{Quat, Vec2, Vec3, vec3, vec4};
use std::f32::consts::TAU;

/// Seconds that a burst can be seen. The clip of an imp is over then.
const GUST: f32 = 0.6;
/// Seconds until the ground is calm again after a slam.
const QUAKE: f32 = 1.55;
/// The rolling mass and the long tongue in the shader.
const MASS: f32 = 101.;

const ASH: Vec3 = vec3(0.060, 0.040, 0.050);
const SOOT: Vec3 = vec3(0.15, 0.12, 0.13);
/// Colors of dust and of the dark in a crack. Evening light takes the red out of the first, and
/// nothing lights the second.
const SAND: [Vec3; 2] = [vec3(1.60, 0.82, 0.46), vec3(0.045, 0.022, 0.016)];
const LOAM: [Vec3; 2] = [vec3(0.66, 0.50, 0.36), vec3(0.005, 0.006, 0.009)];
const CLAY: [Vec3; 2] = [vec3(0.98, 0.66, 0.46), vec3(0.020, 0.013, 0.011)];

/// Color of the dust that lies here, and of the dark below it.
pub(super) fn ground(base: f32, at: Vec2) -> [Vec3; 2] {
    match Soil::at(base, at) {
        soil @ Soil::Water => [soil.tint(); 2],
        _ if TERRAIN.soil(at).sand > 0.5 => SAND,
        Soil::Grass => LOAM,
        Soil::Path => CLAY,
    }
}
/// Share of the way that something thrown has gone, fast at first.
fn flies(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powf(2.6)
}
/// Metres from `from` to the edge of a circle round 0, this way.
fn to_edge(from: Vec2, way: Vec2, reach: f32) -> f32 {
    let along = from.dot(way);
    (along * along + reach * reach - from.length_squared())
        .max(0.)
        .sqrt()
        - along
}

impl Frame {
    /// A flat diamond of cold ash.
    fn flake(&mut self, p: Vec3, dir: Vec3, size: f32) {
        if size < 0.003 {
            return;
        }
        let d = (dir - self.cam.eye * dir.dot(self.cam.eye)).normalize_or(self.cam.up);
        let n = self.cam.eye.cross(d) * size;
        let c = ASH.extend(1.);
        self.tri([p - d * size * 1.7, p + n, p + d * size * 1.7], c);
        self.tri([p - d * size * 1.7, p - n, p + d * size * 1.7], c);
    }
    /// One ragged gust of fire that shoots out low, farthest toward the foe, and licks back at once.
    /// A few embers and dark ash come after it. `age` is in seconds.
    pub(crate) fn fire_gust(&mut self, a: &Actor, reach: f32, age: f32, seed: usize) {
        if !(0. ..GUST).contains(&age) {
            return;
        }
        let sign = if rand(seed + 3) < 0.5 { -1. } else { 1. };
        // Which way each tongue goes, and its share of the reach. The first one shows it.
        let tongues = [
            (0.24 * (rand(seed) - 0.5), 1.),
            (sign * (0.75 + 0.25 * rand(seed + 1)), 0.7),
            (-sign * (1.15 + 0.4 * rand(seed + 2)), 0.48),
        ];
        let light = smooth(age / 0.03) * (1. - smooth((age - 0.1) / 0.28));
        // It starts as one small hot tear at the mouth. From 0.05 seconds on all of it is out.
        let out = smooth((age - 0.012) / 0.036);
        let mouth = pos(a.at + a.dir * (a.radius() - 0.17), 0.46);
        for k in 0..3 {
            let s = seed * 67 + k * 31;
            let u = (age + 0.012) / 0.085;
            if u < 1. {
                let long = 2.2 + 0.5 * k as f32;
                let at = mouth + pos(a.dir, 0.) * (0.10 * k as f32 + 2.2 * age);
                let mut p = self.jet(
                    s,
                    at,
                    pos(a.dir, 0.06),
                    0.13 + 0.9 * age,
                    long,
                    0.05 + 0.3 * u,
                );
                (p.heat, p.cover) = (1.75 - 0.3 * u, smooth(u * 9.) * (1. - u * u));
                (p.worn, p.deep) = (0.12 + 0.4 * u, 0.12);
                self.gas(p);
            }
        }
        let ahead = a.at + a.dir * (reach * 0.3);
        self.fire_glow(a.at, ahead, Vec3::X * light, reach * 0.55);
        for (n, (turn, share)) in tongues.into_iter().enumerate() {
            let s = seed * 41 + n * 211;
            let way = Vec2::from_angle(turn).rotate(a.dir);
            let far = reach * share;
            // Many torn pieces of fire, each with its own start and pace. The first go as far as the rule.
            let n = [38, 24, 17][n];
            for k in 0..n {
                let s = s + 13 * k;
                // Close together at the mouth, farther apart toward the end.
                let part = ((k as f32 + rand(s + 2)) / n as f32).powf(1.25);
                let late = 0.04 * rand(s) + 0.02 * part;
                let u = (age - late) / (0.20 + 0.13 * rand(s + 1)) / (1.25 - 0.45 * part);
                if !(0. ..1.).contains(&u) {
                    continue;
                }
                let run = flies((age - late) / 0.15);
                let near = 1. - smooth(part / 0.45);
                let own = Vec2::from_angle((rand(s + 3) - 0.5) * (0.30 + 0.34 * part)).rotate(way);
                let aside = own.perp() * (0.20 * (rand(s + 4) - 0.5));
                let half = (0.17 + 0.15 * rand(s + 5)) * (0.8 + 0.3 * share) * (1.12 - 0.55 * part);
                let long = 1.9 + 0.8 * rand(s + 6) + 0.7 * part;
                // Its own length stays within the reach.
                let d = ((0.16 + 0.84 * part) * far - 0.8 * half * long * part).max(0.24) * run;
                let high = 0.22 + 0.20 * rand(s + 7) + (0.10 + 0.35 * rand(s + 8)) * u * u;
                let rise = pos(own, 0.10 + 0.55 * u * rand(s + 9));
                let at = mouth.lerp(pos(a.at + aside + own * d, high), out);
                let mut p = self.jet(
                    s,
                    at,
                    rise,
                    half,
                    long,
                    0.06 + 0.46 * part.powf(0.8) + 0.42 * u,
                );
                // Some of it burns badly, so dark gas rolls between the bright, and the ends are ragged.
                let dark = 0.55 * smooth((rand(s + 10) - 0.5) / 0.3) * smooth((part - 0.15) / 0.3);
                p.heat = (1.18 + 0.42 * near - dark - 0.22 * part) * (1. - 0.55 * smooth(u * 1.3));
                p.cover = 0.94 * out * out * smooth(run * 4.) * (1. - smooth((u - 0.4) / 0.6));
                (p.worn, p.deep) = (0.14 + 0.34 * part + 0.55 * u, 0.22);
                // One still sees who breathes it.
                (p.hollow, p.open) = (pos(a.at, 0.42), 0.34);
                self.gas(p);
            }
            // A few embers fly on where the fire was.
            for k in 0..3 {
                let s = s + 101 + 7 * k;
                let life = 0.26 + 0.2 * rand(s);
                let drag = (1. - (-2.6 * life).exp()) / 2.6;
                let v = Vec2::from_angle((rand(s + 1) - 0.5) * 0.7).rotate(way);
                let v = v * (far * (0.5 + 0.42 * rand(s + 2)) / drag);
                let late = 0.05 + 0.08 * rand(s + 3);
                if age > late {
                    let size = 0.011 + 0.012 * rand(s + 4);
                    let v = pos(v, 0.4 + 1.3 * rand(s + 5));
                    self.spark(pos(a.at, 0.35), v, age - late, life, size);
                }
            }
            // Ash hangs along the way for a moment and sinks.
            let hangs = smooth((age - 0.16) / 0.1) * (1. - smooth((age - 0.3) / (GUST - 0.3)));
            for k in 0..3 {
                let s = s + 151 + 7 * k;
                let at = a.at + way * (far * (0.25 + 0.22 * k as f32 + 0.12 * rand(s)));
                let r = 0.15 + 0.12 * rand(s + 1) + 0.25 * age;
                let at = pos(
                    at + way.perp() * (0.4 * (rand(s + 2) - 0.5)),
                    0.2 + 0.6 * age,
                );
                self.dust(at, pos(way, 0.4), r, SOOT, 0.4 * hangs, s);
            }
            for k in 0..4 {
                let s = s + 181 + 7 * k;
                let t = (age - 0.2 - 0.1 * rand(s)) / (GUST - 0.31);
                if !(0. ..1.).contains(&t) {
                    continue;
                }
                let at = a.at + way * (far * (0.2 + 0.7 * rand(s + 1)));
                let at = at + way.perp() * (0.6 * (rand(s + 2) - 0.5)) + way * (0.12 * t);
                let size = (0.012 + 0.014 * rand(s + 3)) * smooth(t * 6.) * smooth((1. - t) * 4.);
                let y = 0.6 * (1. - t) * (0.4 + 0.6 * rand(s + 4)) + 0.04;
                self.flake(pos(at, y), pos(circle(9. * t + s as f32), 0.5), size);
            }
        }
        // The mass at his feet that all of them come out of.
        let live = smooth(age / 0.04) * (1. - smooth((age - 0.12) / 0.16));
        for k in 0..3 {
            let s = seed * 47 + 1500 + k * 31;
            let way = Vec2::from_angle((k as f32 - 1.) * 0.9 * sign).rotate(a.dir);
            let at = pos(a.at + way * (0.3 + 0.12 * rand(s)), 0.3);
            let (x, y) = (pos(way, 0.1), self.cam.eye.cross(pos(way, 0.1)));
            let r = (0.3 + 0.1 * rand(s + 1)) * live;
            if r > 0.03 {
                let c = vec4(3.4 - 1.4 * age / 0.28, r, 0.1 + 0.6 * (1. - live), 0.8);
                self.card(at, x * (r * 1.4), y * (r * 1.4), c, MASS, rand(s + 2) * 60.);
            }
        }
    }
    /// Sand that a scorpion pushes aside as it runs or digs. It flows low along its way and lies down
    /// again. Nothing is thrown up.
    pub(super) fn sand_runs(&mut self, a: &Actor, b: &Animal, seed: usize) {
        let Some(act) = b.act else { return };
        let length = b.model().length(act.clip);
        let (on, digs) = match act.clip {
            Clip::Dig => (
                smooth(act.time / 0.1) * smooth((length - act.time) / 0.2),
                -1.,
            ),
            Clip::Emerge => (
                smooth(act.time / 0.1) * smooth((length - act.time) / 0.2),
                1.,
            ),
            Clip::Dash if b.kind == Beast::Scorpion => {
                let Some(&hit) = b.model().hits(act.clip).first() else {
                    return;
                };
                (
                    smooth(act.time / 0.1) * smooth((hit + 0.15 - act.time) / 0.15),
                    0.,
                )
            }
            _ => return,
        };
        if on <= 0.02 {
            return;
        }
        // Loose grains are a little paler than the ground they lie on.
        let tint = self.ground_tint(a.at);
        // Light sand takes the light as the ground beside it does, or it lies there grey.
        let sandy = matches!(
            crate::terrain::TERRAIN.area(a.at),
            crate::terrain::Area::Desert | crate::terrain::Area::Beach
        );
        let lies = if self.world.wide && sandy {
            vec3(1.72, 0.86, 0.47)
        } else {
            tint
        };
        let r = a.radius().max(0.35);
        let pace = a.locomotion + a.velocity;
        let n = if digs == 0. { 60 } else { 34 };
        for i in 0..n {
            let k = seed * 613 + i * 59;
            let life = 0.34 + 0.34 * rand(k);
            let beat = act.time / life + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 1471, beat.fract());
            // What lay there before the run began was not pushed.
            if act.time < u * life {
                continue;
            }
            let run = 1. - (1. - u).powi(2);
            let (at, way) = if digs == 0. {
                // It leaves the flanks all along the body, stays behind and slides outward.
                let side = if i % 2 == 0 { 1. } else { -1. };
                let side = a.dir.perp() * side;
                let from = a.at - pace * (u * life) + a.dir * (r * (1.3 - 2.4 * rand(k + 2)));
                let out = r * (0.10 + 0.55 * rand(k + 3)) + (0.10 + 0.34 * rand(k + 4)) * run;
                let back = a.dir * (0.22 * run);
                (
                    from + side * out - back,
                    side * (0.25 + 0.4 * rand(k + 9)) - a.dir,
                )
            } else {
                let turn = circle(TAU * (0.382 * i as f32 + 0.35 * rand(k + 2)));
                let far = r * (0.5 + 0.9 * rand(k + 3));
                let slide = if digs < 0. {
                    1. - 0.75 * run
                } else {
                    0.3 + 0.8 * run
                };
                (a.at + turn * (far * slide), turn * digs + turn.perp() * 0.5)
            };
            let hump = (4. * u * (1. - u)).sqrt();
            let high = 0.03 + 0.04 * hump * rand(k + 5);
            let half = (0.13 + 0.12 * rand(k + 6)) * (0.65 + 0.6 * run) * on.sqrt();
            let shade = 0.72 + 0.45 * rand(k + 7);
            let tone = lies * shade;
            let show = 0.52 * on * smooth(u * 7.) * (1. - u * u);
            // It lies along its way, nearly flat.
            let along = pos(way.normalize_or(a.dir), 0.);
            let across = along.cross(UP) * (0.95 * half) + UP * (0.25 * half);
            let c = tone.extend(show);
            self.card(
                pos(at, high),
                along * (1.8 * half),
                across,
                c,
                LUMP,
                rand(k + 10) * 60.,
            );
            // Some of it stays together as grains that roll along.
            if i % 2 == 0 {
                let size = (0.012 + 0.014 * rand(k + 8)) * on * smooth((1. - u) * 4.);
                self.crumb(
                    pos(at + way * (0.10 * run), 0.02),
                    size,
                    tint * (0.9 * shade),
                    k,
                );
            }
        }
    }

    /// The ridge that a scorpion pushes up as it runs under the sand, and the turned track behind it. The ridge
    /// has a side in the light and one in the shade; it sinks, and the track lies down slowly.
    pub(super) fn furrow(&mut self, a: &Actor, b: &Animal, who: usize, tick: u32) {
        const STAYS: f32 = 190.;
        let r = a.radius().max(0.35);
        let runs = b.kind == Beast::Scorpion && a.hp > 0.;
        let act = (b.act).filter(|act| runs && act.clip == Clip::Dash);
        if let Some(act) = act
            && let Some(&hit) = b.model().hits(act.clip).first()
            && act.time > 0.22
            && act.time < hit + 0.05
        {
            let at = a.at + a.dir * (1.1 * r);
            let last = (self.furrows.iter().rev()).find(|f| f.0 == who).copied();
            match last.filter(|l| tick - l.1.min(tick) < 45 && l.2.distance(at) < 1.2) {
                Some(l) if l.1 < tick && l.2.distance(at) > 0.11 => {
                    self.furrows.push((who, tick, at, 1.));
                }
                Some(_) => {}
                // As the body sinks the sand closes over all of it, from the tail to the claws.
                None => {
                    let n = (3.2 * r / 0.13).ceil() as usize;
                    for i in 0..=n {
                        let back = 3.2 * r * (1. - i as f32 / n as f32);
                        self.furrows.push((who, tick, at - a.dir * back, 1.));
                    }
                }
            }
        }
        self.furrows
            .retain(|f| f.1 <= tick && ((tick - f.1) as f32) < STAYS);
        let line: Vec<_> = (self.furrows.iter())
            .filter(|f| f.0 == who)
            .copied()
            .collect();
        if line.len() < 3 {
            return;
        }
        let sandy = self.world.wide
            && matches!(
                crate::terrain::TERRAIN.area(a.at),
                crate::terrain::Area::Desert | crate::terrain::Area::Beach
            );
        // In the colors of the ground as it lies there in this light.
        let (crest, shade, turned) = if sandy {
            (rgb(0xf0c49f), rgb(0x3a2018), rgb(0x5c382a))
        } else {
            let t = self.ground_tint(a.at);
            (t * 0.42, rgb(0x0b0c0e), rgb(0x12110f))
        };
        // Which side of the way the light falls on.
        let sun = flat(Self::cast(UP)).normalize_or(Vec2::X) * -1.;
        let mut rows: Vec<[Vertex; 5]> = vec![];
        for (n, &(_, born, at, strong)) in line.iter().enumerate() {
            let (p, q) = (line[n.saturating_sub(1)], line[(n + 1).min(line.len() - 1)]);
            // Two runs are two furrows.
            let way = (q.2 - p.2).normalize_or(a.dir);
            // It swells up out of the ground and does not stand there at once.
            let strong = strong * smooth(self.ticks(tick - born) / 13.);
            let k = who * 733 + born as usize * 17;
            let age = self.ticks(tick - born) / STAYS;
            let ends = smooth((line.len() - 1 - n) as f32 / 6.) * smooth(n as f32 / 6.);
            let breaks = q.2.distance(p.2) > 1.2;
            let on = if breaks { 0. } else { strong * ends };
            let high = 0.115 * on * (1. - smooth(age * 2.2)) * (0.75 + 0.5 * rand(k));
            let stays = on * (1. - smooth((age - 0.25) / 0.75));
            let wide =
                r * (0.50 + 0.24 * rand(k + 1)) * (0.30 + 0.70 * ends) + 0.10 * smooth(age * 2.);
            let side = way.perp();
            let light = side.dot(sun);
            let mid = at + side * (0.16 * r * (rand(k + 2) - 0.5));
            let ridge = smooth(high / 0.07);
            let v = |x: f32, y: f32, c: Vec3, alpha: f32| {
                Vertex::new(
                    pos(mid + side * (x * wide), 0.024 + y),
                    c.extend(alpha * stays),
                    2.,
                    0.,
                    0.,
                    0.,
                )
            };
            let flank = |to: f32| {
                let lit = light * to;
                let c = turned.lerp(
                    if lit > 0. { crest } else { shade },
                    ridge * lit.abs().max(0.70),
                );
                (c, if lit > 0. { 0.42 } else { 0.62 + 0.24 * ridge })
            };
            let ((l, la), (m, ma)) = (flank(-1.), flank(1.));
            let edge = |x: f32, k: usize| x * (0.9 + 1.1 * rand(k));
            rows.push([
                v(edge(-1., k + 3), 0., l, 0.),
                v(-0.55, 0.35 * high, l, la),
                v(
                    0.10 * (rand(k + 5) - 0.5),
                    high,
                    turned.lerp(crest, ridge),
                    0.52 + 0.20 * ridge,
                ),
                v(0.55, 0.35 * high, m, ma),
                v(edge(1., k + 4), 0., m, 0.),
            ]);
        }
        for w in rows.windows(2) {
            for i in 0..4 {
                let (p, q, s, t) = (w[0][i], w[0][i + 1], w[1][i], w[1][i + 1]);
                self.fx.extend([p, q, s, q, t, s]);
            }
        }
    }

    /// A blow into the ground: cracks from where it lands, and a low breath of dust. Nothing
    /// flies. It reaches as far round the body as the rule does.
    pub(crate) fn quake(&mut self, a: &Actor, b: &Animal, reach: f32, seed: usize) {
        let Some(act) = b.act else { return };
        let m = b.model();
        let hit = m.hits(act.clip)[0];
        let age = act.time - hit;
        if !(0. ..QUAKE).contains(&age) {
            return;
        }
        // Where the club was as it came down, not where it is by now.
        let yaw = Quat::from_rotation_y(a.dir.x.atan2(a.dir.y));
        let (joint, local) = m.by(act.clip);
        let limbs = m.limbs(&m.sample(act.clip, hit), Vec3::ZERO, yaw);
        let from = flat(limbs[joint].point(local)).clamp_length_max(reach * 0.75);
        self.slam(a.at, from, reach, age, seed);
    }
    /// The same from the ogre's maul in the hands of a person: smaller, and over sooner.
    pub(crate) fn maul(&mut self, at: Vec2, from: Vec2, reach: f32, age: f32, seed: usize) {
        self.slam(at, from, reach, age / 0.6, seed);
    }
    /// `from` leads from the body at `at` to the point of the blow. The reach counts from the body.
    fn slam(&mut self, at: Vec2, from: Vec2, reach: f32, age: f32, seed: usize) {
        if !(0. ..QUAKE).contains(&age) {
            return;
        }
        let point = at + from;
        let [tint, dark] = ground(self.base, point);
        if !matches!(Soil::at(self.base, point), Soil::Water) {
            self.splits(point, from, reach, age, dark, seed);
        }
        // Dust slides out flat over the ground, in soft heaps with gaps between them.
        let gone = flies(age / 0.5);
        // Less of it where the blow is small, or it would hide the cracks.
        for k in 0..(34. * (reach / 3.8).min(1.)) as usize {
            let s = seed * 59 + k * 17;
            let angle = k as f32 * 2.4 + rand(s) * 0.8;
            let strong = bulge(angle, seed + 5);
            let way = circle(angle);
            let long = (0.55 + 0.5 * rand(s + 1)) * (0.4 + 0.6 * gone) * (reach / 3.8).sqrt();
            let share = if k % 3 == 0 {
                0.15 + 0.5 * rand(s + 2)
            } else {
                0.7 + 0.3 * rand(s + 2)
            };
            let far = (to_edge(from, way, reach) - long * 0.8).max(0.1) * strong * share;
            let ends = 0.5 + 0.45 * rand(s + 3);
            let thins = 1. - smooth((age - 0.12) / (ends - 0.12));
            let alpha = (0.2 + 0.26 * rand(s + 4)) * smooth(age / 0.06) * thins;
            if alpha < 0.012 {
                continue;
            }
            let x = Vec2::from_angle((rand(s + 5) - 0.5) * 1.6).rotate(way.perp()) * long;
            let y = x.perp() * (0.5 + 0.25 * rand(s + 6));
            self.card(
                pos(point + way * (far * gone), 0.08 + 0.12 * rand(s + 7)),
                pos(x, 0.),
                pos(y, 0.06),
                (tint * (0.76 + 0.3 * rand(s + 8))).extend(alpha),
                LUMP,
                rand(s + 9) * 60.,
            );
        }
    }

    /// Bent splits in the ground that run out from a blow and close again.
    fn splits(&mut self, point: Vec2, from: Vec2, reach: f32, age: f32, dark: Vec3, seed: usize) {
        const STEPS: usize = 9;
        const CRACKS: usize = 6;
        let fade = 1. - smooth((age - 0.75) / (QUAKE - 0.8));
        let turn = rand(seed + 11) * TAU;
        for k in 0..CRACKS {
            let s = seed * 67 + k * 101;
            let way = circle(turn + (k as f32 + rand(s) - 0.5) * TAU / CRACKS as f32);
            // Two run to the very edge, the rest end anywhere before it.
            let share = if k % 3 == 0 {
                0.98
            } else {
                0.32 + 0.5 * rand(s + 1)
            };
            let long = to_edge(from, way, reach) * share;
            let runs = flies(age / (0.1 + 0.05 * long));
            let bend = |j: usize| {
                let u = j as f32 / STEPS as f32;
                let off = (rand(s + 10 + j) - 0.5) * 0.34 * (u * 6.).min(1.) * (1. - 0.5 * u);
                point + way * (long * u) + way.perp() * off
            };
            let wide = (0.075 + 0.05 * rand(s + 2)) * (reach / 3.8);
            let half = |u: f32| wide * (1. - u).powf(0.7) * (0.55 + 0.45 * fade);
            for j in 0..STEPS {
                let (u, v) = (j as f32 / STEPS as f32, (j + 1) as f32 / STEPS as f32);
                if u >= runs {
                    break;
                }
                let part = ((runs - u) * STEPS as f32).min(1.);
                let (p, q) = (bend(j), bend(j).lerp(bend(j + 1), part));
                let side = way.perp();
                let (w, x) = (side * half(u), side * half(u + (v - u) * part));
                // The ground sinks a little on both sides of the split.
                let dark = dark.extend(0.9 * fade);
                for (grow, y, thin) in [(2.1, 0.02, 0.28), (1., 0.026, 1.)] {
                    let c = dark * vec4(1., 1., 1., thin);
                    let (w, x) = (w * grow, x * grow);
                    self.tri([pos(p - w, y), pos(p + w, y), pos(q + x, y)], c);
                    self.tri([pos(p - w, y), pos(q + x, y), pos(q - x, y)], c);
                }
                // One small branch in the middle.
                if j == 3 + k % 3 && runs > 0.8 {
                    let turn = if rand(s + 3) < 0.5 { -0.8 } else { 0.8 };
                    let out = Vec2::from_angle(turn).rotate(way) * long * (0.12 + 0.1 * rand(s));
                    let n = out.perp().normalize_or_zero() * half(u) * 0.6;
                    self.tri(
                        [pos(p - n, 0.026), pos(p + n, 0.026), pos(p + out, 0.026)],
                        dark,
                    );
                }
            }
        }
    }
}
