use crate::{
    draw::*,
    sim::{Beast, Play, beasts::Coming},
    terrain::{CRATER, cave},
};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

impl Frame {
    pub(super) fn returns(&mut self, play: &Play) {
        for b in play.fighters.iter().filter_map(|f| f.beast.as_deref()) {
            let Some(c) = b.coming else { continue };
            if c.age >= 240 {
                continue;
            }
            if c.wait > 0 && c.wait < 1800 {
                self.warning(b.kind, c);
            }
            if self.covered(c.at, c.lift) {
                continue;
            }
            self.level(c.lift);
            if self.shows(c.at, 4., 4.) {
                self.entrance(b.kind, c);
            }
        }
        self.level(0.);
    }

    fn warning(&mut self, kind: Beast, c: Coming) {
        let t = 1. - c.wait as f32 / 1800.;
        match kind {
            Beast::SpiderQueen if self.underground => {
                self.level(cave::FLOOR);
                for (leg, (a, b, wide, _)) in cave::legs().enumerate() {
                    let way = (b - a).normalize();
                    let count = (a.distance(b) / 6.).ceil() as usize;
                    for i in 0..count {
                        let salt = leg * 7 + i;
                        let at = a.lerp(b, (i as f32 + 0.5) / count as f32);
                        let p = at + way.perp() * (rand(salt + count) - 0.5) * wide * 1.1;
                        if self.shows(p, 3., 2.) {
                            let size = 0.28 + t * (1.45 + rand(salt));
                            self.egg_web(p, size * 0.6, way, size, 0.3 + t * 0.65);
                        }
                    }
                }
            }
            Beast::Dracula => {
                self.level(0.);
                for i in 0..7 {
                    let p = c.at
                        + circle(i as f32 * 2.4 + t * 4.) * (12. + 74. * rand(17 + i)) * (1. - t);
                    if !self.covered(p, 0.) && self.shows(p, 5., 8.) {
                        self.swarm(p, 5., 5., 4);
                    }
                }
            }
            Beast::Dragon => {
                let dir = Vec2::new(-0.85, 0.53).normalize();
                let p = CRATER + dir * ((t - 0.68) * 350.);
                self.level(0.);
                if self.covered(p, 0.) || !self.shows(p, 13., 0.) {
                    return;
                }
                let wing = 7.8 + (self.time * 2.9).cos();
                let at = |x: f32, z: f32| pos(p + dir * z + dir.perp() * x, 0.01);
                for side in [-1., 1.] {
                    let points = [
                        (0., 5.7),
                        (0.72, 4.8),
                        (0.42, 3.3),
                        (1.3, 1.7),
                        (wing, 4.),
                        (wing * 0.9, -1.5),
                        (4.9, -0.6),
                        (4., -2.1),
                        (2.6, -1.52),
                        (0.85, -2.7),
                        (0., -8.7),
                    ];
                    for edge in points.windows(2) {
                        let [(x, z), (u, v)] = [edge[0], edge[1]];
                        self.shadow([at(0., 0.), at(side * x, z), at(side * u, v)]);
                    }
                }
            }
            _ => {}
        }
    }

    fn entrance(&mut self, kind: Beast, c: Coming) {
        use Beast::*;
        let at = c.at;
        let soon = (1. - c.wait as f32 / 150.).max(0.);
        let born = (c.age as f32 / 90.).min(1.);
        let fade = 1. - (c.age as f32 - 130.).max(0.) / 110.;
        let open = (soon * 0.65 + born * 0.35).min(1.);
        let seed = (at.x * 37. + at.y * 163.).abs() as usize;
        match kind {
            Spider | SpiderQueen => {
                let r = if kind == SpiderQueen { 2.35 } else { 0.85 };
                self.egg(at, c.age > 0 || c.delayed && c.wait > 150, r * fade);
                self.egg_web(at, r * 0.48, c.way, r * 1.24, fade);
                if kind == SpiderQueen {
                    for i in 0..6 {
                        let d = circle(i as f32 * 2.4);
                        self.egg(
                            at + d * (1.1 + rand(i)),
                            c.age > 0,
                            (0.51 + rand(i + 3) * 0.4) * fade,
                        );
                    }
                }
            }
            Zombie => {
                self.grave(at, fade);
                if c.delayed {
                    self.cracked(
                        at,
                        1.05,
                        0.4 + 0.6 * open,
                        color(0x1c100b, fade * 0.85),
                        seed,
                    );
                    self.trembles(at, 0.8, fade * (0.35 + 0.65 * soon), true, seed + 90);
                }
            }
            Vampire | Dracula => {
                self.coffin(at, c.way, open, fade);
                if kind == Dracula && c.wait < 1200 && born < 1. {
                    let r = 0.28 + (c.wait as f32 / 1200.).sqrt() * 3.;
                    self.swarm(at, 1.35 - born, r, 13);
                }
            }
            Troll => {
                // It shivers in short bouts.
                let bout = (self.time * 5.).sin().max(0.).sqrt();
                let pulse = (self.time * 47.).sin() * 0.028 * soon * bout;
                let apart = born * 1.7 + soon * 0.11;
                for side in [-1., 1.] {
                    let q = at + c.way.perp() * (side * (0.39 + apart) + pulse);
                    self.rock(
                        q,
                        (1.45 - born * 0.89) * fade,
                        seed + usize::from(side > 0.),
                        rgb(0x716f75),
                    );
                    if soon > 0. && born < 1. {
                        let on = soon * (1. - born);
                        self.crumbles(q, 1.45 * fade, on, seed + usize::from(side > 0.) * 7777);
                    }
                }
                if c.wait < 1200 {
                    for i in 0..14 {
                        let dir = circle(i as f32 * 2.4);
                        let f = (self.time * 0.53 + rand(i)).fract();
                        let p = at + dir * (0.95 + f * 2.8);
                        self.rock(
                            p,
                            (0.08 + rand(i + 10) * 0.21) * (1. - f) * fade,
                            i,
                            rgb(0x918e88),
                        );
                    }
                }
            }
            Skeleton if c.wait < 480 && born < 1. => {
                for i in 0..14 {
                    let d = circle(2.4 * i as f32 + open * 2.);
                    let p = at + d * (1. - open) * (0.8 + rand(i) * 0.7);
                    let a = pos(p, 0.053 + open * open * rand(i + 41) * 1.6);
                    let b = a + pos(circle(i as f32 * 4.2) * 0.23, open * 0.15);
                    self.stick(a, b, 0.036, 0.022, rgb(0xcdc1a2));
                    self.stick(b, b + UP * 0.05, 0.044, 0.036, rgb(0xe9d9ad));
                }
            }
            Imp | Goblin | Scorpion => {
                if kind == Scorpion && c.wait > 180 {
                    return;
                }
                let r = if kind == Goblin { 0.58 } else { 0.39 };
                let rock = match kind {
                    Scorpion => 0xbb8958,
                    Goblin => 0x655042,
                    _ if c.delayed && c.wait > 150 => 0x9dced4,
                    _ => 0x453433,
                };
                for j in 0..9 {
                    // Unlike stones at unlike places, or they would lie there like a wreath.
                    let d = circle(TAU * (j as f32 + 0.8 * rand(seed + j + 60)) / 9.);
                    let big = 0.14 + rand(seed + j).powi(2) * 0.52;
                    let out = 0.95 + 0.45 * rand(seed + j + 30);
                    self.rock(at + d * (r * out), r * big * fade, seed + j, rgb(rock));
                }
                let hot = kind == Imp && (!c.delayed || soon > 0.);
                let (col, rim) = if hot {
                    (color(0xff7a2c, fade), color(0x7a1c08, 0.9 * fade))
                } else {
                    (color(0x0d0a09, 0.95 * fade), color(0x2a231f, 0.9 * fade))
                };
                self.torn_hole(at, r * 1.05, col, rim, seed);
                if hot {
                    self.glow(at, at, rgb(0xff6323) * fade, 1.15);
                }
            }
            Unicorn if c.wait < 600 => {
                for i in 0..32 {
                    // A patch of flowers as they grow, thicker toward its middle.
                    let q =
                        at + circle(i as f32 * 2.4 + rand(i + 50)) * (1.7 * rand(i + 70).powf(0.6));
                    let tip = pos(q, 0.21 + rand(i + 4) * 0.21);
                    self.stick(pos(q, 0.), tip, 0.015, 0.011, rgb(0x687848));
                    let tint = [0xf2b6bd, 0xece1c3, 0x9da5dd][i % 3];
                    for j in 0..5 {
                        self.crumb(
                            tip + pos(circle(j as f32 * 1.257) * 0.055, 0.02),
                            0.040 * fade,
                            rgb(tint),
                            i * 7 + j,
                        );
                    }
                }
            }
            Crab | Crocodile if c.wait < 120 => {
                self.laps(at, fade, seed);
            }
            _ => {}
        }
        if soon <= 0. || c.age > 109 || kind.arrives_by_air() {
            return;
        }
        self.heralds(kind, at, soon * (1. - born * 0.9), open, seed);
    }

    fn swarm(&mut self, at: Vec2, height: f32, r: f32, count: usize) {
        for i in 0..count {
            let angle = self.time * (1.6 + rand(i) * 1.45) + i as f32 * 2.4;
            let dir = circle(angle);
            let p = pos(
                at + dir * r * (0.67 + rand(i + 21) * 0.42),
                height + dir.y * 0.55,
            );
            self.flying_bat(p, (-dir.y).atan2(dir.x), self.time + i as f32 * 0.19);
        }
    }

    fn egg_web(&mut self, at: Vec2, y: f32, way: Vec2, radius: f32, alpha: f32) {
        let hub = pos(at, y);
        let silk = color(0xdaded2, alpha * 0.69);
        for j in 0..11 {
            let tip = |i: usize| {
                let d = way.rotate(circle(TAU * (i % 11) as f32 / 11.));
                pos(at + d * radius * (0.88 + 0.22 * rand(i % 11)), 0.045)
            };
            self.line(hub, tip(j), 0.012, silk);
            for k in 1..5 {
                let f = k as f32 * 0.19;
                self.line(hub.lerp(tip(j), f), hub.lerp(tip(j + 1), f), 0.009, silk);
            }
        }
    }

    fn coffin(&mut self, p: Vec2, way: Vec2, open: f32, fade: f32) {
        let side = way.perp();
        let outline = [
            (-0.23, -1.),
            (-0.48, -0.59),
            (-0.26, 1.),
            (0.26, 1.),
            (0.48, -0.59),
            (0.23, -1.),
        ];
        let point = |i: usize, height: f32| {
            let (x, z) = outline[i % 6];
            pos(p + side * x + way * z, height - (1. - fade) * 0.86)
        };
        let wood = rgb(0x6d4839);
        let lid = |q: Vec3| q + pos(side * open * 0.86, 0.047 + open * 0.33);
        for j in 0..6 {
            let a = point(j, 0.43);
            let b = point(j + 1, 0.43);
            let tint = wood * (0.73 + rand(j) * 0.3);
            self.face([a, b, point(j, 0.)], tint, 1.);
            self.face([point(j, 0.), b, point(j + 1, 0.)], tint, 1.);
            let center = pos(p, 0.42 - (1. - fade) * 0.86);
            self.face([center, a, b], rgb(0x21151f), 1.);
            self.face([lid(center), lid(a), lid(b)], wood * 1.33, 1.);
            self.log(lid(a), lid(b), 0.045, 0.045, rgb(0x462d25));
            self.log(a, b, 0.022, 0.022, rgb(0xc39a60));
        }
        let q = lid(pos(p - way * 0.29, 0.46 - (1. - fade) * 0.86));
        for axis in [side * 0.22, way * 0.28] {
            self.stick(
                q - pos(axis, 0.),
                q + pos(axis, 0.),
                0.041,
                0.041,
                rgb(0xc6a276),
            );
        }
    }
}
