use super::*;
use crate::{
    game::{Effect, MAX_GATE, WALL_HP},
    valley::{Dice, KEEP, SIDES, Valley, ground},
};
use std::collections::BTreeMap;

pub(super) struct Piece {
    mesh: Handle<Mesh>,
    center: Vec3,
    half: Vec3,
}

// Weld across duplicated normals so individual shingles, beams and stones stay whole.
fn components(input: &Geometry) -> Vec<usize> {
    let mut owner = Vec::with_capacity(input.points.len());
    let mut welded = HashMap::new();
    for (i, p) in input.points.iter().enumerate() {
        let key = p.map(|v| (v * 10000.).round() as i32);
        owner.push(*welded.entry(key).or_insert(i));
    }
    fn root(ids: &mut [usize], mut i: usize) -> usize {
        while ids[i] != i {
            ids[i] = ids[ids[i]];
            i = ids[i];
        }
        i
    }
    for tri in input.indices.as_chunks::<3>().0 {
        let a = root(&mut owner, tri[0] as usize);
        for &i in &tri[1..] {
            let b = root(&mut owner, i as usize);
            owner[b] = a;
        }
    }
    for i in 0..owner.len() {
        owner[i] = root(&mut owner, i);
    }
    owner
}

fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    let (lo, hi) = points.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
    ((hi + lo) * 0.5, (hi - lo) * 0.5)
}

pub(super) fn fracture(name: &str, input: &Geometry, meshes: &mut Assets<Mesh>) -> Vec<Piece> {
    let unit = match name {
        "pot" => 0.25,
        "fence" | "cart" | "barrel" | "crate" | "lamp" | "chest" | "banner" | "bridge" => 0.43,
        "stall" | "shrine" | "ruin" => 0.79,
        "mill" | "smithy" | "cottage" | "inn" => 1.23,
        "castle" | "castle_hit" => 1.54,
        _ => return vec![],
    };
    let pot = name == "pot";
    let ids = components(input);
    let point = |i: u32| Vec3::from(input.points[i as usize]);
    let mut islands = BTreeMap::<usize, Vec<u32>>::new();
    for (i, tri) in input.indices.as_chunks::<3>().0.iter().enumerate() {
        islands
            .entry(if pot { i } else { ids[tri[0] as usize] })
            .or_default()
            .extend(tri);
    }
    let mut buckets = BTreeMap::<[i32; 3], Vec<u32>>::new();
    for indices in islands.into_values() {
        let (c, half) = bounds(indices.iter().copied().map(point));
        // Discard internal plaster cores, footings and long backing plates.
        if !pot && (half.max_element() > 2.25 || unit > 0.5 && c.y < 0.27) {
            continue;
        }
        let key = if pot {
            [
                (c.x.atan2(c.z) * 1.55 + c.y * 2.).floor() as i32,
                (c.y * 2.9) as i32,
                0,
            ]
        } else {
            (c / unit).floor().as_ivec3().to_array()
        };
        buckets.entry(key).or_default().extend(indices);
    }
    buckets
        .into_values()
        .map(|indices| {
            let (center, half) = bounds(indices.iter().copied().map(point));
            let mut out = Geometry::default();
            let mut table = HashMap::new();
            for index in indices {
                let i = index as usize;
                let next = *table.entry(i).or_insert_with(|| {
                    out.points.push((point(index) - center).to_array());
                    out.normals.push(input.normals[i]);
                    out.colors.push(input.colors[i]);
                    out.points.len() as u32 - 1
                });
                out.indices.push(next);
            }
            if pot {
                let len = out.points.len() as u32;
                out.points.extend_from_within(..);
                out.normals.extend_from_within(..);
                for n in &mut out.normals[len as usize..] {
                    *n = (-Vec3::from(*n)).to_array()
                }
                out.colors.resize(len as usize * 2, rgb(0xa34528));
                let back = out
                    .indices
                    .iter()
                    .rev()
                    .map(|i| i + len)
                    .collect::<Vec<_>>();
                out.indices.extend(back);
            }
            Piece {
                center,
                half,
                mesh: meshes.add(out.finish()),
            }
        })
        .collect()
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Source {
    Pot(usize),
    Prop(usize),
    Chest(usize),
    House(usize),
    Castle(usize),
    Bridge(usize),
}

struct Body {
    source: Source,
    mesh: Handle<Mesh>,
    pose: Transform,
    half: Vec3,
    spin: Vec3,
    speed: Vec3,
    age: f32,
    life: f32,
    sleep: bool,
}
impl Body {
    fn fall(&mut self, dt: f32, v: &Valley) {
        self.age += dt;
        if self.age < 0. || self.sleep {
            return;
        }
        let q = &mut self.pose;
        if matches!(self.source, Source::Bridge(_))
            && q.translation.y < 0.13
            && v.water(q.translation.xz())
        {
            let drag = (-dt * 6.).exp();
            let p = q.translation.xz();
            let flow = v.downstream(p, 1.) - p;
            self.speed = self.speed.lerp(ground(flow, 0.), 1. - drag);
            self.speed.y -= 75. * (q.translation.y - 0.035) * dt;
            self.spin = self.spin * drag + (q.rotation * Vec3::Y).cross(Vec3::Y) * (dt * 32.);
            q.translation += self.speed * dt;
            q.rotation = (Quat::from_scaled_axis(self.spin * dt) * q.rotation).normalize();
            return;
        }
        self.speed.y -= 22. * dt;
        q.translation += self.speed * dt;
        q.rotation = (Quat::from_scaled_axis(self.spin * dt) * q.rotation).normalize();
        let up = q.rotation.inverse() * Vec3::Y;
        let corner = -up.signum() * self.half;
        let lever = q.rotation * corner;
        let y = v.floor(q.translation.xz()) - lever.y;
        if q.translation.y < y {
            q.translation.y = y;
            let contact = self.speed + self.spin.cross(lever);
            let impulse = (-contact.y).max(0.) * 1.24
                / (1. + lever.xz().length_squared() / self.half.length_squared().max(0.004));
            self.speed.y += impulse;
            self.spin += lever.cross(Vec3::Y * impulse) / self.half.length_squared().max(0.004);
            self.spin *= 0.82;
            self.speed *= vec3(0.81, 0.89, 0.81);
            if self.speed.length_squared() < 0.08 && self.spin.length_squared() < 0.48
                || self.age > 2.35
            {
                self.sleep = true;
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Ruins {
    pots: Vec<bool>,
    props: Vec<bool>,
    chests: Vec<bool>,
    houses: Vec<bool>,
    castle: [u8; 5],
    bridges: [bool; 3],
    bodies: Vec<Body>,
}
impl Ruins {
    fn burst(&mut self, source: Source, at: Transform, part: &Part, chip: bool) {
        let small = matches!(source, Source::Pot(_) | Source::Prop(_) | Source::Chest(_));
        let castle = matches!(source, Source::Castle(_));
        let bridge = matches!(source, Source::Bridge(_));
        let mut dice = Dice(at.translation.x.to_bits() as u64 ^ 22937);
        for piece in &part.fracture {
            let p = at.transform_point(piece.center);
            if chip && (piece.center.y < 2.48 || dice.pick(3) != 0) {
                continue;
            }
            let radial = if castle {
                p.xz() - KEEP
            } else {
                p.xz() - at.translation.xz()
            };
            let out = radial.normalize_or_zero() * dice.range(0.38, 2.25) + dice.offset(1.32);
            let kick = if bridge {
                dice.range(1.2, 5.4)
            } else if small {
                dice.range(1., 4.8)
            } else {
                dice.range(-1.1, 2.45)
            };
            let spin =
                ground(dice.offset(1.), dice.range(-0.75, 0.75)) * if small { 14. } else { 5. };
            self.bodies.push(Body {
                source,
                mesh: piece.mesh.clone(),
                pose: Transform {
                    translation: p,
                    ..at
                },
                half: piece.half * at.scale,
                spin,
                speed: ground(out, kick),
                age: if bridge {
                    -0.034 * radial.x.abs()
                } else if small {
                    0.
                } else {
                    -0.028 * piece.center.y.max(0.) - dice.range(0., 0.12)
                },
                life: dice.range(3.4, 6.4),
                sleep: false,
            });
        }
    }
    pub fn advance(&mut self, g: &Game, view: &View, lib: &Library, dt: f32) {
        let v = &g.valley;
        let ready = self.pots.len() == v.pots.len() && self.houses.len() == v.plots.len();
        self.pots.resize(v.pots.len(), true);
        self.houses.resize(v.plots.len(), false);
        self.chests.resize(v.chests.len(), false);
        self.props.resize(v.props.len(), false);
        for (i, &z) in v.bridges.iter().enumerate() {
            let center = vec2(v.river(z), z);
            if ready && !self.bridges[i] && v.bridges_down[i] && view.visible(center) {
                self.burst(
                    Source::Bridge(i),
                    Transform::from_translation(ground(center, 0.)),
                    &lib.models["bridge"][0],
                    false,
                );
            }
        }
        self.bridges = v.bridges_down;
        for (i, prop) in v.props.iter().enumerate() {
            let broken = g.fort.broken[i];
            if ready && !self.props[i] && broken && view.visible(prop.p) {
                let tr = props::root(v.at(prop.p), prop.yaw, prop.scale);
                for part in &lib.models[prop.model] {
                    self.burst(Source::Prop(i), tr.mul_transform(part.pivot), part, false);
                }
            }
            self.props[i] = broken;
        }
        for (i, c) in v.chests.iter().enumerate() {
            let smashed = g.fort.smashed[i];
            if ready && !self.chests[i] && smashed && view.visible(c.p) {
                let tr = props::root(v.at(c.p), -0.31, 1.09);
                for part in &lib.models["chest"] {
                    self.burst(Source::Chest(i), tr.mul_transform(part.pivot), part, false);
                }
            }
            self.chests[i] = smashed;
        }
        for (i, pot) in v.pots.iter().enumerate() {
            if ready && self.pots[i] && !pot.full && view.visible(pot.p) {
                let part = &lib.models["pot"][0];
                self.burst(
                    Source::Pot(i),
                    props::root(v.at(pot.p), pot.p.x * 0.2, 1.).mul_transform(part.pivot),
                    part,
                    false,
                );
            }
            self.pots[i] = pot.full;
        }
        for (i, plot) in v.plots.iter().enumerate() {
            let base = props::root(v.at(plot.p), plot.yaw, 1.);
            if plot.model == "castle" {
                for (j, name) in SIDES.into_iter().chain(["keep"]).enumerate() {
                    let hp = if j == 4 {
                        g.gate / MAX_GATE
                    } else {
                        g.fort.walls[j] / WALL_HP
                    };
                    let stage = (hp <= 0.6) as u8 + (hp <= 0.) as u8;
                    let was = self.castle[j];
                    if ready && stage > was && view.visible(plot.p) {
                        let model = if was == 1 { "castle_hit" } else { "castle" };
                        let part = lib.models[model].iter().find(|p| p.name == name).unwrap();
                        self.burst(
                            Source::Castle(j),
                            base.mul_transform(part.pivot),
                            part,
                            stage == 1,
                        );
                    }
                    self.castle[j] = stage;
                }
            } else if ready && !self.houses[i] && v.wrecked[i] && view.visible(plot.p) {
                for part in &lib.models[plot.model] {
                    let mut pose = part.pivot;
                    if part.name == "sails" {
                        pose.rotate_z(g.time * 0.74)
                    }
                    self.burst(Source::House(i), base.mul_transform(pose), part, false);
                }
            }
            self.houses[i] = v.wrecked[i];
        }
        if self.bodies.len() > 384 {
            self.bodies.drain(..self.bodies.len() - 384);
        }
        let steps = (dt * 90.).ceil() as usize;
        self.bodies.retain_mut(|b| {
            let intact = match b.source {
                Source::Castle(i) => self.castle[i] == 0,
                Source::House(i) => !self.houses[i],
                Source::Pot(i) => self.pots[i],
                Source::Prop(i) => !self.props[i],
                Source::Chest(i) => !self.chests[i],
                Source::Bridge(i) => !self.bridges[i],
            };
            if intact || b.age >= b.life {
                return false;
            }
            for fx in g.effects() {
                if matches!(
                    fx.effect,
                    Effect::Shatter | Effect::Explosion | Effect::Crater
                ) && g.phase != Phase::Fallen
                    && fx.age < dt
                {
                    let d = b.pose.translation.xz() - fx.p;
                    let kick = (1. - d.length() / (fx.radius * 1.24)).max(0.);
                    if kick > 0. {
                        b.age = b.age.clamp(0., 1.6);
                        b.speed = (b.speed + ground(d.normalize_or_zero() * 8., 8.) * kick.sqrt())
                            .clamp_length_max(14.);
                        b.spin += vec3(2., 4., 1.);
                        b.sleep = false;
                    }
                }
            }
            for _ in 0..steps {
                b.fall(dt / steps as f32, v)
            }
            true
        });
    }
    pub fn draw(&self, mut submit: impl FnMut(Handle<Mesh>, Transform)) {
        for body in &self.bodies {
            let s = ((body.life - body.age) * 1.4).clamp(0.001, 1.);
            let mut pose = body.pose;
            pose.translation.y -= (1. - s) * body.half.length();
            pose.scale *= s;
            submit(body.mesh.clone(), pose);
        }
    }
}

#[test]
fn a_rolling_beam_settles_on_its_lowest_corner() {
    let v = Valley::new(81);
    let mut b = Body {
        source: Source::House(0),
        mesh: default(),
        pose: Transform::from_xyz(0., 6., 3.),
        half: vec3(1.3, 0.1, 0.15),
        spin: vec3(1.3, -1.9, 2.3),
        speed: Vec3::X * 1.7,
        age: -0.08,
        life: 5.,
        sleep: false,
    };
    b.fall(0.02, &v);
    assert_eq!(b.pose.translation.y, 6.);
    for _ in 0..300 {
        b.fall(1. / 90., &v);
        let up = b.pose.rotation.inverse() * Vec3::Y;
        let clearance =
            b.pose.translation.y - up.abs().dot(b.half) - v.floor(b.pose.translation.xz());
        assert!(clearance >= -0.001);
    }
    assert!(b.sleep && b.pose.rotation.is_normalized());
    assert!(b.pose.translation.y < 1.6);
    let pose = b.pose;
    b.fall(0.1, &v);
    assert_eq!(pose, b.pose);
}
