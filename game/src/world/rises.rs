//! What the world shows where a creature is about to come out of ground, water or air, and where one lies
//! buried. Nothing here is thrown up: soil trickles, cracks open and close, water laps, mist creeps.
use crate::{draw::*, sim::beasts::Beast, spells::beam::smooth};
use glam::{Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::TAU;

impl Frame {
    /// A hole or a dark patch of loose soil with a torn edge. `heart` lies in its middle, `edge` outside.
    pub(super) fn torn_hole(&mut self, at: Vec2, r: f32, heart: Vec4, edge: Vec4, seed: usize) {
        const N: usize = 19;
        let rim = |i: usize, far: f32| {
            let k = seed + i % N * 13;
            let a = TAU * (i as f32 + 0.5 * (rand(k) - 0.5)) / N as f32;
            let wide = 0.72 + 0.20 * (2. * a + seed as f32).sin() + 0.34 * rand(k + 5);
            pos(at + circle(a) * (r * wide * far), 0.026)
        };
        let v = |p: Vec3, c: Vec4| Vertex::new(p, c, 2., 0., 0., 0.);
        for i in 0..N {
            let (a, b) = (rim(i, 0.62), rim(i + 1, 0.62));
            let (c, d) = (rim(i, 1.), rim(i + 1, 1.));
            let inner = heart.lerp(edge, 0.35);
            let out = edge.truncate().extend(0.);
            self.fx
                .extend([v(pos(at, 0.026), heart), v(a, inner), v(b, inner)]);
            self.fx.extend([v(a, inner), v(c, out), v(d, out)]);
            self.fx.extend([v(a, inner), v(d, out), v(b, inner)]);
        }
    }
    /// Soil or sand that trembles and trickles round a place, low and flat. `inward` lets it run into a hole.
    pub(super) fn trembles(&mut self, at: Vec2, r: f32, on: f32, inward: bool, seed: usize) {
        if on <= 0.02 {
            return;
        }
        let tint = self.ground_tint(at);
        // Light sand takes the light as the ground beside it does.
        let sandy = matches!(
            crate::terrain::TERRAIN.area(at),
            crate::terrain::Area::Desert | crate::terrain::Area::Beach
        );
        let lies = if self.world.wide && sandy {
            vec3(1.72, 0.86, 0.47)
        } else {
            tint
        };
        for i in 0..26 {
            let k = seed + i * 59;
            let beat = self.time / (0.5 + 0.4 * rand(k)) + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 1471, beat.fract());
            let d = circle(TAU * rand(k + 2));
            let run = if inward {
                1. - 0.7 * u
            } else {
                0.35 + 0.65 * (1. - (1. - u).powi(2))
            };
            let p = at + d * (r * (0.5 + 0.7 * rand(k + 3)) * run);
            let hump = (4. * u * (1. - u)).max(0.);
            if i % 3 == 0 {
                let high = 0.02 + 0.09 * hump * rand(k + 4);
                self.crumb(
                    pos(p, high),
                    (0.016 + 0.018 * rand(k + 5)) * on.sqrt(),
                    tint * (0.7 + 0.4 * rand(k + 6)),
                    k,
                );
            } else {
                let half = (0.14 + 0.16 * rand(k + 5)) * (0.7 + 0.5 * u) * r.sqrt();
                let along = d.rotate(circle(1.2 * (rand(k + 6) - 0.5)));
                self.card(
                    pos(p, 0.04 + 0.03 * hump),
                    pos(along * (1.5 * half), 0.),
                    pos(along.perp() * half, 0.05 * half),
                    (lies * (0.9 + 0.4 * rand(k + 7))).extend(0.50 * on * hump),
                    114.,
                    rand(k + 8) * 60.,
                );
            }
        }
    }
    /// Cracks that run out from a place on crooked ways, each with its own length. `c` is their color.
    pub(super) fn cracked(&mut self, at: Vec2, r: f32, open: f32, c: Vec4, seed: usize) {
        for i in 0..7 {
            let k = seed + i * 89;
            let turn = TAU * (i as f32 + 0.75 * rand(k)) / 7.;
            let long = r * (0.45 + 0.75 * rand(k + 1)) * open.clamp(0., 1.);
            let wide = r * (0.030 + 0.035 * rand(k + 2)) * open.min(1.);
            let from = 0.12 * r * rand(k + 3);
            let steps = 9;
            let bend = |n: usize| 0.55 * (rand(k + 10 + n) - 0.5);
            self.weave(steps, 2., 0., |u| {
                let n = (u * steps as f32).round() as usize;
                let d = circle(turn + bend(n) * (0.4 + 0.6 * u));
                let w = wide * (1. - u).powf(0.7) * (0.45 + 0.8 * rand(k + 30 + n));
                (
                    pos(at + d * (from + long * u), 0.022),
                    pos(d.perp() * w, 0.),
                    c * vec4(1., 1., 1., 1. - 0.6 * u * u),
                    u,
                )
            });
            // A side branch from somewhere on its way.
            if rand(k + 4) < 0.75 {
                let n = 3 + (3. * rand(k + 5)) as usize;
                let u0 = n as f32 / steps as f32;
                let root = at + circle(turn + bend(n) * (0.4 + 0.6 * u0)) * (from + long * u0);
                let way = circle(turn + if rand(k + 6) < 0.5 { 0.9 } else { -0.9 });
                self.weave(4, 2., 0., |u| {
                    let m = (u * 4.).round() as usize;
                    let w = wide * 0.55 * (1. - u) * (0.5 + 0.7 * rand(k + 50 + m));
                    let p = root
                        + way * (0.38 * long * u)
                        + way.perp() * (0.05 * r * (rand(k + 60 + m) - 0.5) * u);
                    (pos(p, 0.022), pos(way.perp() * w, 0.), c, u)
                });
            }
        }
    }
    /// The one who carries the owl sees where something lies in wait: the ground trembles over it and a warm
    /// gleam comes through the cracks.
    pub(super) fn lies_in_wait(&mut self, at: Vec2, r: f32, seed: usize) {
        // It breathes: a slow beat with a short shiver on it.
        let beat = (self.time * 1.15 + rand(seed)).fract();
        let breath = smooth(beat * 4.) * smooth((1. - beat) * 1.6);
        let warm = vec3(1.30, 0.86, 0.34);
        let r = 1.5 * r;
        self.glow(at, at, warm * (0.10 + 0.22 * breath), 1.3 * r);
        self.torn_hole(
            at,
            0.95 * r,
            color(0x0c0a09, 0.42),
            color(0x15110e, 0.30),
            seed,
        );
        self.cracked(
            at,
            1.15 * r,
            0.86 + 0.14 * breath,
            color(0x0a0807, 0.85),
            seed,
        );
        // The same cracks once more, narrower: the light in them.
        self.cracked(
            at,
            1.02 * r,
            0.62 + 0.10 * breath,
            warm.extend(0.45 + 0.55 * breath),
            seed,
        );
        self.trembles(at, 1.25 * r, 0.55 + 0.45 * breath, false, seed + 700);
    }
    /// Water that moves over a place: a few short broken ripples, each with a middle of its own.
    pub(super) fn laps(&mut self, at: Vec2, on: f32, seed: usize) {
        for i in 0..6 {
            let k = seed + i * 47;
            let beat = self.time * (0.45 + 0.35 * rand(k)) + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 977, beat.fract());
            // They lie like small waves before a wind, here and there, so together they make no ring.
            let bow = 0.9 + 1.5 * rand(k + 4);
            let long = 0.16 + 0.62 * rand(k + 3).powi(2);
            let lies = 1.05 + 0.9 * (rand(k + 7) - 0.5);
            let place = circle(TAU * rand(k + 2)) * (0.45 + 0.95 * rand(k + 8));
            let middle = at + place + circle(lies) * (0.30 * u - bow);
            let wide = 0.034 * (1. - u) * (0.5 + 0.8 * rand(k + 5));
            let c = color(0xd4e6d8, on * (1. - u) * smooth(u * 5.) * 0.70);
            self.weave(10, 2., 0., |v| {
                let d = circle(lies + long / bow * (v - 0.5));
                let n = (v * 10.) as usize;
                let w = wide * (4. * v * (1. - v)).max(0.).sqrt() * (0.6 + 0.5 * rand(k + 20 + n));
                let r = bow + 0.008 * (v * 6. + k as f32).sin();
                (pos(middle + d * r, 0.039), pos(d * w, 0.), c, v)
            });
        }
    }
    /// A dark spot where water wells up: bubbles swell in it and burst.
    fn bubbles(&mut self, at: Vec2, on: f32, seed: usize) {
        let (heart, edge) = (color(0x071318, 0.80 * on), color(0x0d2228, 0.55 * on));
        self.torn_hole(at, 0.62, heart, edge, seed);
        for i in 0..15 {
            let k = seed + 400 + i * 61;
            let beat = self.time * (1.1 + 0.9 * rand(k)) + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 1013, beat.fract());
            let p = at + circle(TAU * rand(k + 2)) * (0.42 * rand(k + 3).sqrt());
            let r = (0.028 + 0.050 * rand(k + 4).powi(2)) * smooth(u * 1.6) * on.sqrt();
            if u > 0.86 || r < 0.004 {
                continue;
            }
            // A low dome with one bright spot.
            let dome = |j: usize, row: usize| {
                let (s, c) = (0.5 * std::f32::consts::PI * row as f32 / 3.).sin_cos();
                pos(
                    p + circle(TAU * (j % 7) as f32 / 7.) * (r * c),
                    0.03 + 0.8 * r * s,
                )
            };
            for j in 0..7 {
                for row in 0..3 {
                    let (a, b) = (dome(j, row), dome(j + 1, row));
                    let (c, d) = (dome(j, row + 1), dome(j + 1, row + 1));
                    let light = [0.35, 0.62, 1.0][row];
                    let tone = vec3(0.17, 0.27, 0.29) * light;
                    self.face([a, b, c], tone, 2.);
                    self.face([b, d, c], tone, 2.);
                }
            }
            self.card(
                pos(p, 0.03 + 0.8 * r) + self.cam.eye * 0.02,
                self.cam.right * (0.28 * r),
                self.cam.up * (0.22 * r),
                vec4(0.75, 0.88, 0.88, 0.8 * on),
                12.,
                0.,
            );
        }
    }
    /// Dust and small stones trickle down the face of a rock that something moves in.
    pub(super) fn crumbles(&mut self, at: Vec2, r: f32, on: f32, seed: usize) {
        let front = flat(self.cam.eye).normalize_or(Vec2::Y);
        // How far out the face lies at a height.
        let out = |y: f32| r * (1.0 - 0.46 * (y / (1.1 * r)).clamp(0., 1.).powf(1.4));
        for i in 0..36 {
            let k = seed + i * 73;
            let life = 0.55 + 0.45 * rand(k);
            let beat = self.time / life + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 1129, beat.fract());
            // They run in a few trickles and not everywhere.
            let run = i % 5;
            let turn = [-0.95, -0.42, 0.06, 0.50, 1.05][run] + 0.18 * (rand(k + 2) - 0.5);
            let d = circle(turn).rotate(front);
            let top = r * (0.55 + 0.45 * rand(seed + run * 7));
            let y = (top * (1. - u.powf(1.6))).max(0.);
            let p = pos(at + d * (out(y) + 0.09), y + 0.04);
            if i % 3 != 0 {
                let size =
                    (0.026 + 0.044 * rand(k + 3).powi(2)) * on.sqrt() * smooth((1. - u) * 8.);
                self.crumb(p, size, rgb(0x8d8c92) * (0.7 + 0.5 * rand(k + 4)), k);
            } else {
                let half = (0.09 + 0.10 * rand(k + 3)) * (0.7 + 0.9 * u);
                let show = 0.32 * on * smooth(u * 5.) * smooth((1. - u) * 3.);
                let p = p + pos(d, 0.) * 0.10;
                self.dust(p, -UP, half, vec3(0.62, 0.62, 0.66), show, k);
            }
        }
    }
    /// Cold mist that wells up in a grave and creeps over its edge.
    fn seeps(&mut self, at: Vec2, on: f32, seed: usize) {
        for i in 0..22 {
            let k = seed + i * 67;
            let beat = self.time * (0.26 + 0.14 * rand(k)) + rand(k + 1);
            let (k, u) = (k + beat as usize % 64 * 1213, beat.fract());
            let d = circle(TAU * rand(k + 2));
            let edge = vec2(d.x * 0.40, d.y * 0.80);
            let p = at + edge * (0.75 + 0.35 * u) + d * (0.38 * u);
            // Over the edge, then down on the ground.
            let y = 0.10 + 0.14 * (4. * u * (1. - u)).max(0.);
            let half = (0.17 + 0.13 * rand(k + 5)) * (0.75 + 0.7 * u);
            let along = d.rotate(circle(1.1 * (rand(k + 4) - 0.5)));
            let cover = 0.38 * on * smooth(u * 4.) * (1. - u * u);
            let tint = vec3(0.46, 0.62, 0.70);
            self.wafts(
                k,
                pos(p, y),
                [along.perp() * (1.9 * half), along * half],
                0.45 * half,
                tint,
                cover,
                pos(at, 99.),
            );
        }
    }
    /// What gathers over the place in the last moments, in the stuff the creature comes from.
    pub(super) fn heralds(&mut self, kind: Beast, at: Vec2, on: f32, open: f32, seed: usize) {
        use Beast::*;
        if on <= 0.02 {
            return;
        }
        match kind {
            // It is in the rock itself, see `crumbles`.
            Troll => {}
            Zombie => {
                self.trembles(at, 0.62, on, true, seed + 200);
                self.seeps(at, on.max(0.5 * on.sqrt()), seed + 500);
            }
            Ghost | Vampire | Dracula => {
                let pale = kind == Ghost;
                let tint = if pale {
                    vec3(0.80, 0.94, 1.08)
                } else {
                    vec3(0.13, 0.10, 0.18)
                };
                for i in 0..20 {
                    let k = seed + i * 67;
                    let beat = self.time * (0.55 + 0.3 * rand(k)) + rand(k + 1);
                    let (k, u) = (k + beat as usize % 64 * 1213, beat.fract());
                    // A ghost draws together out of it, the others push it away.
                    let far = if kind == Ghost {
                        1.25 * (1. - 0.9 * open)
                    } else {
                        0.3 + 0.8 * u
                    };
                    let d = circle(TAU * rand(k + 2)) * (far * (0.3 + 0.7 * rand(k + 3)));
                    let way = UP + pos(d.perp() * 0.5, 0.);
                    let p = pos(at + d, 0.12 + 1.35 * u * (0.5 + 0.5 * rand(k + 4)));
                    let mut p = self.rag(
                        k,
                        p,
                        way,
                        [(0.25 + 0.20 * rand(k + 5)) * (0.7 + 0.6 * u), 1.6],
                        u,
                        tint,
                    );
                    (p.cover, p.worn) =
                        (0.88 * on * smooth(u * 5.) * (1. - u * u), 0.15 + 0.55 * u);
                    self.gas(p);
                }
            }
            Imp => {
                for i in 0..9 {
                    let k = seed + i * 41;
                    let p = at + circle(TAU * rand(k)) * (0.30 * rand(k + 1).sqrt());
                    let half = (0.10 + 0.16 * rand(k + 2)) * (0.5 + 0.5 * on);
                    self.lick(pos(p, 0.02), half, 0.95 * on, 0.1, k);
                }
                for i in 0..6 {
                    let k = seed + 500 + i * 37;
                    let beat = self.time * (1.3 + 0.5 * rand(k)) + rand(k + 1);
                    let (k, u) = (k + beat as usize % 64 * 881, beat.fract());
                    let v = pos(
                        circle(TAU * rand(k + 2)) * (0.9 * rand(k + 3)),
                        1.6 + 1.4 * rand(k + 4),
                    );
                    if rand(k + 5) < on {
                        self.spark(pos(at, 0.1), v, u * 0.6, 0.6, 0.013);
                    }
                }
            }
            Crab | Crocodile => {
                self.bubbles(at, smooth(on * 2.), seed + 600);
                self.laps(at, on, seed + 300);
            }
            Unicorn => {
                for i in 0..12 {
                    let k = seed + i * 53;
                    let beat = self.time * (0.35 + 0.2 * rand(k)) + rand(k + 1);
                    let (k, u) = (k + beat as usize % 64 * 769, beat.fract());
                    let d = circle(TAU * rand(k + 2)) * (1.3 * rand(k + 3).sqrt());
                    self.grain(
                        pos(at + d, 0.1 + 0.9 * u),
                        0.013 + 0.012 * rand(k + 4),
                        0.45,
                        on * (4. * u * (1. - u)),
                    );
                }
            }
            Spider | SpiderQueen => {}
            _ => self.trembles(at, 0.62, on, true, seed + 200),
        }
    }
}
