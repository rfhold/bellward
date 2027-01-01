use crate::{
    build::TOWN,
    draw::*,
    sim::{Actor, Snapshot},
    terrain::{Area, Site, TERRAIN},
};
use glam::{Vec2, vec2, vec3};
use std::{collections::VecDeque, sync::LazyLock};

const SPRING: Vec2 = vec2(-96., -365.);
const RAPIDS: Vec2 = vec2(-74., -202.);
/// The fog keeps away from the mansion and its garden: how much of it is left there, and the metres
/// from the middle at which it begins to thicken and is whole again.
const CLEARING: (f32, f32, f32) = (0.22, 26., 48.);
/// The middle of that clearing, before the front of the house.
static MANOR: LazyLock<Option<Vec2>> = LazyLock::new(|| {
    let place = TOWN.iter().find(|p| p.label == "mansion")?;
    Some(place.middle() + place.site.to_world(Vec2::Y * 12.) - place.site.to_world(Vec2::ZERO))
});
/// The part of the forest fog that is left here.
fn thinned(p: Vec2) -> f32 {
    let (least, near, far) = CLEARING;
    MANOR.map_or(1., |at| {
        let t = ((at.distance(p) - near) / (far - near)).clamp(0., 1.);
        least + (1. - least) * t * t * (3. - 2. * t)
    })
}
const LASTS: u32 = 90 * 60;
const LIMIT: usize = 2048;

struct Print {
    tick: u32,
    at: Vec2,
    along: Vec2,
}

#[derive(Default)]
pub(crate) struct Snow {
    marks: VecDeque<Print>,
    last: Vec<Option<(Vec2, f32)>>,
}

impl Snow {
    fn step(&mut self, tick: u32, id: usize, a: &Actor) {
        let prev = &mut self.last[id];
        if !a.kind.living()
            || a.lift.abs() > 0.01
            || a.hp <= 0.
            || a.fall != 0.
            || TERRAIN.area(a.at) != Area::Tundra
            || TERRAIN.shore(a.at) > -0.1
        {
            *prev = None;
            return;
        }
        let Some((old, side)) = *prev else {
            *prev = Some((a.at, 1.));
            return;
        };
        let distance = old.distance(a.at);
        if distance < 0.58 {
            return;
        }
        *prev = Some((a.at, -side));
        if distance > 2. {
            return;
        }
        let along = (a.at - old) / distance;
        if self.marks.len() >= LIMIT {
            self.marks.pop_front();
        }
        self.marks.push_back(Print {
            tick,
            at: old + along.perp() * 0.115 * side,
            along,
        });
    }
    fn fade(&mut self, tick: u32) {
        while self
            .marks
            .front()
            .is_some_and(|p| tick.wrapping_sub(p.tick) > LASTS)
        {
            self.marks.pop_front();
        }
    }
}

static VENTS: LazyLock<Vec<(Vec2, f32)>> = LazyLock::new(|| {
    TERRAIN
        .landmarks
        .iter()
        .filter_map(|m| {
            let Site::Local(id, _) = m.site else {
                return None;
            };
            (TERRAIN.models[id].name == "waste-vent").then_some((m.at, m.size))
        })
        .collect()
});
/// Where sand falls through the roof of a tomb.
pub(super) static SANDS: LazyLock<Vec<(Vec2, f32)>> = LazyLock::new(|| {
    let fall = |m: &crate::terrain::Landmark| {
        let crate::terrain::Site::Local(id, _) = m.site else {
            return None;
        };
        (TERRAIN.models[id].name == "cave-sand").then_some((m.at, m.size))
    };
    TERRAIN.buried.iter().filter_map(fall).collect()
});
impl Frame {
    pub(crate) fn weather(&mut self, s: &Snapshot) {
        let center = self.cam.center;
        let near = self.cam.width * 1.15;
        let area = TERRAIN.area(center);
        let snow = &mut self.world.snow;
        snow.fade(s.tick);
        if area == Area::Tundra || center.y < -232. {
            let n = s.play.as_ref().unwrap().fighters.len();
            snow.last.resize(n, None);
            for (id, a) in s.actors[..n].iter().enumerate() {
                if a.at.distance_squared(center) < near * near {
                    snow.step(s.tick, id, a);
                } else {
                    snow.last[id] = None;
                }
            }
            for print in &snow.marks {
                if print.at.distance_squared(center) > near * near {
                    continue;
                }
                let d = print.along;
                let alpha = (LASTS - s.tick.wrapping_sub(print.tick)) as f32 / LASTS as f32;
                let edge = [
                    (-0.046, -0.14),
                    (0.046, -0.14),
                    (0.077, 0.087),
                    (0.04, 0.14),
                    (-0.057, 0.14),
                    (-0.074, 0.062),
                ];
                for i in 0..edge.len() {
                    let p = pos(print.at, 0.009);
                    let corner = |j: usize| {
                        let (x, z) = edge[j % edge.len()];
                        pos(print.at + d * z + d.perp() * x, 0.009)
                    };
                    let c = if i < 3 { rgb(0x43517f) } else { rgb(0x809ac5) };
                    self.fx.extend(
                        [p, corner(i), corner(i + 1)]
                            .map(|v| Vertex::new(v, c.extend(0.72 * alpha), 2., 0., 0., 0.)),
                    );
                }
            }
        } else {
            snow.last.clear();
        }
        let sea = TERRAIN.ocean(center);
        if matches!(area, Area::Swamp | Area::Haunted) || sea + near > 25. {
            let r = near;
            let add = |d: Vec2, layer: f32| {
                let at = center + d * r;
                let p = pos(at, 0.32 + layer * 0.34);
                Vertex::new(p, glam::Vec4::ONE, 177., layer, 0., 0.)
            };
            let count = (r / 3.).ceil().max(3.) as i32;
            for layer in [0., 1.] {
                for z in -count..count {
                    for x in -count..count {
                        let at = vec2(x as f32, z as f32);
                        let [a, b, c, d] = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| {
                            let mut v = add((at + d) / count as f32, layer);
                            let p = vec2(v.position[0], v.position[2]);
                            let edge = ((TERRAIN.ocean(p) - 23.) / 25.).clamp(0., 1.);
                            let mist = match TERRAIN.area(p) {
                                Area::Swamp => vec3(0.13, 0.19, 0.19),
                                Area::Haunted => vec3(0.14, 0.18, 0.28),
                                _ => glam::Vec3::ZERO,
                            };
                            let density = if mist == glam::Vec3::ZERO {
                                0f32
                            } else {
                                0.30 * thinned(p)
                            };
                            v.color = mist
                                .lerp(vec3(0.34, 0.46, 0.63), edge)
                                .extend(density.max(edge * 0.68))
                                .to_array();
                            v
                        });
                        if [a, b, c, d].iter().any(|v| v.color[3] > 0.) {
                            self.fx.extend([a, b, c, a, c, d]);
                        }
                    }
                }
            }
        }
        for &(at, size) in VENTS.iter() {
            if self.shows(at, 3., 7.) {
                self.glow(at, at, vec3(1.38, 0.22, 0.018), 2.3 * size);
                self.plume(at, size, 0.25, 0x655960, 0.41);
            }
        }
        if self.shows(SPRING, 8., 4.) {
            for i in 0..8 {
                self.plume(
                    SPRING + circle(i as f32 * 2.4) * rand(i + 4) * 4.,
                    0.72,
                    0.,
                    0xd2e6ef,
                    0.22,
                );
            }
        }
        if self.shows(RAPIDS, 8., 4.) {
            for i in -3..=3 {
                self.plume(
                    RAPIDS + vec2(1.1, -0.39) * i as f32,
                    0.55,
                    0.,
                    0xd1e3ff,
                    0.19,
                );
            }
        }
    }
    /// Sand that runs in from the roof as a wide soft veil, with dust where it strikes.
    pub(super) fn sand(&mut self, at: Vec2, size: f32) {
        let floor = crate::terrain::cave::FLOOR;
        const HIGH: f32 = 7.;
        for i in 0..44 {
            let strand = i % 11;
            let age = (self.time * (0.62 + 0.1 * rand(strand + 3)) + i as f32 / 44. * 4. + rand(i))
                .rem_euclid(1.);
            // It falls faster and spreads.
            let y = HIGH * (1. - age * age) + 1.7;
            let side = (strand as f32 / 10. - 0.5) * (1.05 + 0.75 * age);
            let sway = 0.06 * (self.time * 1.3 + strand as f32).sin();
            let p = pos(at, floor + y * size) + self.cam.right * (side + sway) * size;
            let thin = 1. - (side.abs() / 0.95).powi(2);
            let alpha = 0.30 * thin * (age * 7.).min(1.) * ((HIGH - y + 1.7) * 0.5).min(1.);
            self.card(
                p,
                self.cam.right * 0.30 * size,
                self.cam.up * (0.55 + 0.9 * age) * size,
                rgb(0xf0b878).extend(alpha),
                178.,
                rand(i + 5) + strand as f32,
            );
        }
        for i in 0..14 {
            let age = (self.time * 0.34 + i as f32 / 14.).rem_euclid(1.);
            let way = circle(i as f32 * 2.4 + rand(i) * 2.);
            let p = pos(
                at + way * (0.35 + 2.1 * age.sqrt()) * size,
                floor + (1.75 - 1.1 * age.sqrt() + 0.5 * age) * size,
            );
            let r = (0.35 + 1.0 * age) * size;
            self.card(
                p,
                self.cam.right * r,
                self.cam.up * r * 0.7,
                rgb(0xe0b27c).extend(0.42 * (1. - age) * (age * 8.).min(1.)),
                178.,
                rand(i + 90) + age * 0.3,
            );
        }
    }
    fn plume(&mut self, at: Vec2, size: f32, base: f32, tint: u32, opacity: f32) {
        for j in 0..8 {
            let seed = rand(j + 9) + at.x * 0.7 + at.y * 0.15;
            let age = (self.time * 0.22 + j as f32 * 0.125 + at.x).rem_euclid(1.);
            let breeze = vec2(
                1.4 * age + 0.22 * (seed + age * 7.).sin(),
                0.33 * seed.sin(),
            ) * age;
            let radius = (0.35 + 1.6 * age) * size;
            let p = pos(at + breeze * size, (base + age * 4.) * size);
            self.card(
                p,
                self.cam.right * radius,
                self.cam.up * radius * 1.33,
                rgb(tint).extend(opacity * (1. - age * age)),
                178.,
                seed + age * 0.37,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Body;

    #[test]
    fn prints_alternate_stay_and_fade() {
        let mut snow = Snow::default();
        snow.last.resize(1, None);
        let mut a = Actor::new(vec2(-20., -339.), Vec2::X, Body::Person);
        for tick in 0..4 {
            snow.step(tick, 0, &a);
            snow.step(tick, 0, &a);
            a.at.x += 0.6;
        }
        assert_eq!(snow.marks.len(), 3);
        assert!(snow.marks[0].at.y > a.at.y && snow.marks[1].at.y < a.at.y);
        a.at += Vec2::X * 10.;
        snow.step(4, 0, &a);
        snow.fade(1800);
        assert_eq!(snow.marks.len(), 3);
        snow.fade(LASTS + 4);
        assert!(snow.marks.is_empty());
    }
}
