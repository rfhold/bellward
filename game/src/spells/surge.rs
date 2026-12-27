//! What a stack of runes adds on top of the larger effect: ribbons, sparks and rims.
use crate::{
    draw::*,
    sim::{Effect, Kind::*, Snapshot, Spell, Spell::*},
    spells::beam::{GOLD, PINK, smooth},
    spells::magic::FROST,
    spells::stream::{Path, airway},
};
use glam::{Vec3, Vec4, vec3};
use std::f32::consts::{PI, TAU};

/// Fire and healing have none: they build their own layers.
fn tint(s: Spell) -> Option<Vec3> {
    Some(match s {
        Beam | Orb | Nova => PINK * 1.7 + vec3(0., 0.12, 0.2),
        Fire | Breath | Spark | Inferno | Link | Revive | Mend => return None,
        Chain | Strike | Burst => vec3(0.25, 1.05, 2.4),
        Shield | Wall | Dome => GOLD * 1.5,
        Push | Vortex | Gust => vec3(0.72, 0.95, 0.8),
        Ice | Lance | Flash => FROST * 1.35,
    })
}
fn spell(v: Effect) -> Option<Spell> {
    match v.kind {
        Ray(s) | Hit(s) | Shot(s) | Wave(s) | Ward(s) => Some(s),
        _ => None,
    }
}
fn height(v: Effect) -> f32 {
    if v.height > 0. {
        v.height
    } else {
        match v.kind {
            Ray(Push) => 0.4,
            Hit(Strike) => 0.045,
            _ => 1.25,
        }
    }
}

impl Frame {
    /// Draw a ray or shot, then widen it around its own path.
    pub(crate) fn along(&mut self, v: Effect, draw: impl FnOnce(&mut Self)) {
        let mark = self.mark();
        draw(self);
        let end = pos(if matches!(v.kind, Ray(_)) { v.b } else { v.a }, height(v));
        let start = match v.kind {
            Ray(Push) => pos(v.a, 0.4),
            Ray(_) => pos(v.a, 1.31),
            _ => end - pos(v.b, 0.) * v.flight,
        };
        self.swell(mark, start, end, v.size());
    }
    /// Draw a burst, then grow it evenly around its centre.
    pub(crate) fn around(&mut self, v: Effect, draw: impl FnOnce(&mut Self)) {
        let mark = self.mark();
        draw(self);
        let at = pos(v.a, height(v));
        self.swell(mark, at, at, v.size());
    }

    pub(crate) fn surges(&mut self, state: &Snapshot) {
        for &v in state.effects.iter().filter(|v| v.stack > 1) {
            let Some(c) = spell(v).and_then(tint) else {
                continue;
            };
            // The lance and Frost grow by themselves.
            if matches!(v.kind, Shot(Lance) | Hit(Lance) | Wave(Flash)) {
                continue;
            }
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            let extra = usize::from(v.stack) - 1;
            match v.kind {
                // Lightning adds its own strands.
                Ray(Chain | Push) => {}
                // These clear fast; nothing may linger in the middle.
                Wave(Nova | Burst) => {}
                // Wind carries more dust instead.
                Wave(Gust | Vortex) if state.play.is_some() => {}
                Ward(Dome) => self.rims(v, c, 1),
                Ray(Beam | Ice) | Tail(_) if state.play.is_some() => {}
                Ray(_) => {
                    let ends = vec![pos(v.a, 1.31), pos(v.b, height(v))];
                    self.coil(&Path::new(ends), v.size(), c.extend(1.), extra);
                }
                Shot(_) if v.flight > 1.8 => self.escort(v, c, extra),
                Hit(_) if v.power > 0. => self.shards(v, c, extra),
                Wave(_) => self.halos(v, c, extra),
                Ward(_) => self.rims(v, c, extra),
                _ => {}
            }
        }
        for f in state
            .flows
            .iter()
            .filter(|f| f.stack > 1 && f.spell == Beam)
        {
            let Some(c) = tint(f.spell) else { continue };
            if !self.show_cast(f.ray.a, f.ray.lift) {
                continue;
            }
            let left = if f.held {
                1.
            } else {
                smooth(1. - f.loose / 9.)
            };
            let end = pos(f.ray.b, height(f.ray));
            let path = airway(self, f, end);
            self.coil(
                &path,
                f.ray.size(),
                c.extend(left),
                usize::from(f.stack) - 1,
            );
        }
    }

    /// Ribbons wound around a channel, two for each extra rune.
    fn coil(&mut self, path: &Path, size: f32, tint: Vec4, extra: usize) {
        let run = path.length();
        if run < 0.6 || tint.w <= 0. {
            return;
        }
        let c = tint.truncate();
        let t = self.time;
        let r = 0.23 * size;
        let turn = |d: f32, phase: f32| {
            let dir = path.dir(d);
            let side = dir.cross(UP).normalize_or(self.cam.right);
            let over = side.cross(dir);
            let q = d * 1.9 - t * 13. + phase;
            (side * q.cos() + over * q.sin()) * r * smooth(d * 1.4) * smooth((run - d) * 1.6)
        };
        let mut ribbons = vec![];
        let n = (run * 9.).clamp(16., 90.) as usize;
        for i in 0..extra * 2 {
            let phase = i as f32 * TAU / (extra * 2) as f32;
            let line: Vec<_> = (0..=n)
                .map(|j| {
                    let d = j as f32 / n as f32 * run;
                    let ribbon = self.cam.eye.cross(path.dir(d)).normalize_or(self.cam.up);
                    (path.at(d) + turn(d, phase), ribbon * 0.1)
                })
                .collect();
            ribbons.push((phase, line));
        }
        let sparks: Vec<_> = (0..extra * 7)
            .map(|i| {
                let u = (t * (1.5 + rand(i)) + rand(i + 9)).fract();
                let d = u * run;
                (path.at(d) + turn(d, i as f32) * 1.5, path.dir(d), u)
            })
            .collect();
        for (phase, line) in ribbons {
            self.strip(n, c.extend(0.62 * tint.w), 40., phase, |u| {
                line[(u * n as f32).round() as usize]
            });
        }
        for (q, dir, u) in sparks {
            self.flare(
                q,
                -dir * 0.32,
                0.022,
                (c * 1.5).extend((u * PI).sin() * tint.w),
            );
        }
    }

    /// Sparks that orbit a shot in flight.
    fn escort(&mut self, v: Effect, c: Vec3, extra: usize) {
        let p = pos(v.a, 1.27);
        let dir = pos(v.b, 0.);
        let side = dir.cross(UP);
        let r = (0.36 + 0.3 * v.charge) * v.size();
        let n = extra * 3;
        for i in 0..n {
            let at = |back: f32| {
                let q = v.flight * 2.6 - back * 3. + TAU * i as f32 / n as f32;
                p - dir * back.min(v.flight) + (side * q.cos() + UP * q.sin()) * r
            };
            let eye = self.cam.eye;
            self.strip(10, c.extend(0.8), 40., i as f32, |u| {
                let d = at(u * 1.1 + 0.02) - at(u * 1.1);
                (at(u * 1.1), eye.cross(d).normalize_or(UP) * 0.05 * (1. - u))
            });
            self.halo(at(0.), 0.13, (c * 1.5 + Vec3::splat(0.4)).extend(0.9));
        }
    }

    /// Long splinters thrown from a hit.
    fn shards(&mut self, v: Effect, c: Vec3, extra: usize) {
        let t = v.age / 0.3;
        if t >= 1. {
            return;
        }
        let p = pos(v.a, self.chest(v.a, height(v).max(0.3)));
        let reach = v.radius().max(0.8) * (1. - (1. - t).powi(3));
        let seed = v.born as usize % 4096 * 37;
        for i in 0..extra * 9 {
            let k = seed + i * 13;
            let lift = rand(k + 1) * 0.9 - 0.1;
            let d = pos(circle(rand(k) * TAU), lift).normalize();
            let q = p + d * reach * (0.55 + 0.45 * rand(k + 2));
            self.flare(
                q,
                -d * reach * 0.4 * (1. - t),
                0.036,
                (c * 1.4).extend(1. - t),
            );
        }
        self.clear_halo(p, reach * 0.8, c.extend(0.3 * (1. - t)));
    }

    /// Trailing rings inside an expanding wave.
    fn halos(&mut self, v: Effect, c: Vec3, extra: usize) {
        let r = v.radius();
        let fade = smooth((v.life - v.age) / 0.4) * smooth((1.1 - v.age) / 0.5) * smooth(r);
        if fade <= 0. {
            return;
        }
        let swirl = if v.kind == Wave(Vortex) { 5. } else { 1.2 };
        let heft = v.size();
        for i in 0..extra {
            let q = r * (0.8 - 0.24 * i as f32);
            for j in 0..5 {
                let start = j as f32 * TAU / 5. + v.age * swirl + i as f32;
                self.strip(20, c.extend(0.55 * fade), 40., start, |u| {
                    let d = circle(start + u * 0.95);
                    let w = pos(d * 0.12, 0.08) * (u * PI).sin() * heft;
                    (pos(v.a + d * q, 0.12 + 0.14 * (u * PI).sin()), w)
                });
            }
        }
        for i in 0..extra * 10 {
            let u = (v.age * 1.1 + rand(i + 5)).fract();
            let d = circle(rand(i) * TAU + v.age * swirl * 0.4);
            let p = pos(v.a + d * r * (0.35 + 0.6 * rand(i + 31)), 0.1 + 1.3 * u);
            self.mote(p, 0.035, c, fade * (u * PI).sin());
        }
    }

    /// Bright bands climbing a ward.
    fn rims(&mut self, v: Effect, c: Vec3, extra: usize) {
        let fade = smooth(v.age / 0.25) * smooth((v.life - v.age) / 0.24);
        let r = v.radius();
        let eye = self.cam.eye;
        for i in 0..extra * 2 {
            let climb = (self.time * 0.35 + i as f32 / (extra * 2) as f32).fract();
            let a = fade * (climb * PI).sin() * 0.7;
            let point = |u: f32| match v.kind {
                Ward(Wall) => pos(
                    v.a + v.b.perp() * r * (u * 2. - 1.),
                    climb * 2.2 * v.size().sqrt(),
                ),
                _ => {
                    let dome = v.kind == Ward(Dome);
                    let spread = if dome { PI } else { crate::sim::GUARD_ANGLE };
                    let d = circle(v.b.to_angle() + (u * 2. - 1.) * spread);
                    let base = if dome {
                        r
                    } else {
                        crate::sim::GUARD_BASE * v.size()
                    };
                    let run = base * (climb * PI * 0.5).cos();
                    let at = v.a + d * run;
                    pos(at, v.roof(v.a + d * run * 0.999).unwrap_or(0.1))
                }
            };
            self.strip(64, c.extend(a), 40., i as f32, |u| {
                let d = point((u + 0.01).min(1.)) - point((u - 0.01).max(0.));
                (point(u), eye.cross(d).normalize_or(UP) * 0.055)
            });
        }
    }
}
