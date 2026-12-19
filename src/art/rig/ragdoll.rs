use super::*;
use crate::valley::castle_side;

const STEP: f32 = 1. / 90.;

struct Link {
    a: usize,
    b: usize,
    near: f32,
    far: f32,
}

struct Obstacle {
    center: Vec2,
    half: Vec2,
    top: f32,
    source: Collider,
}

enum Collider {
    Plot(usize),
    Chest(usize),
}

impl Obstacle {
    fn resolve(&self, p: &mut Vec3, radius: f32) {
        let depth = self.top + radius - p.y;
        if depth <= 0. {
            return;
        }
        let q = p.xz() - self.center;
        let d = self.half + Vec2::splat(radius) - q.abs();
        if d.min_element() <= 0. {
            return;
        }
        if depth < d.min_element() {
            p.y += depth;
        } else if d.x < d.y {
            p.x += d.x.copysign(q.x);
        } else {
            p.z += d.y.copysign(q.y);
        }
    }
}

pub(super) struct Ragdoll {
    at: Vec<Vec3>,
    old: Vec<Vec3>,
    floor: Vec<f32>,
    links: Vec<Link>,
    axis: Vec<Option<usize>>,
    original: Vec<Transform>,
    elapsed: f32,
    accumulated: f32,
    anchor: Option<Vec2>,
    nearby: Option<Vec2>,
    obstacles: Vec<Obstacle>,
}

impl Ragdoll {
    pub fn drop(
        rig: &Skeleton,
        bones: &[Transform],
        impulse: Vec2,
        anchor: Option<Vec2>,
        seed: u32,
    ) -> Self {
        let mut dice = crate::valley::Dice(0x7e8d64 ^ u64::from(seed));
        let push = ground(impulse, 0.);
        let at = bones.iter().map(|b| b.translation).collect::<Vec<_>>();
        let mut old = at.clone();
        let scale = bones[0].scale.x;
        let mut links = Vec::new();
        let mut axis = vec![None; bones.len()];
        let floor = rig.joints.iter().map(|b| b.radius * scale).collect();
        let mut connect = |a: usize, b: usize, lo: f32, hi: f32| {
            let length = rig.p(a).distance(rig.p(b)) * scale;
            links.push(Link {
                a,
                b,
                near: length * lo,
                far: length * hi,
            });
        };
        for (i, joint) in rig.joints.iter().enumerate() {
            let height = ((at[i].y - at[PELVIS].y) / rig.unit).clamp(-1., 1.);
            let velocity = push * (0.64 + height * 0.65)
                + Vec3::Y * (0.95 + push.length() * 0.27)
                + vec3(
                    dice.range(-0.72, 0.72),
                    dice.range(-0.8, 0.8),
                    dice.range(-0.93, 0.93),
                );
            old[i] -= velocity * STEP;
            if i == 0 {
                continue;
            }
            let parent = joint.parent;
            axis[parent].get_or_insert(i);
            connect(parent, i, 1., 1.);
            let grandparent = rig.joints[parent].parent;
            if grandparent != parent {
                if i <= HEAD {
                    connect(grandparent, i, 0.96, 1.015);
                } else {
                    connect(grandparent, i, 0.49, 1.18);
                }
            }
        }
        // Cross braces keep the thorax and pelvic girdle from collapsing to a line.
        for [left, right] in [rig.arms, rig.legs, rig.wings] {
            if let (Some(a), Some(b)) = (left, right) {
                connect(a, b, 0.99, 1.01);
                for i in [a, b] {
                    connect(i, SPINE, 0.96, 1.04);
                }
            }
        }
        for i in [LEFT, RIGHT] {
            if let (Some(a), Some(b)) = (rig.arms[i], rig.legs[i]) {
                connect(a, b, 0.93, 1.08);
                connect(a, rig.legs[1 - i].unwrap(), 0.94, 1.06);
            }
        }
        Self {
            at,
            old,
            floor,
            links,
            axis,
            original: bones.to_vec(),
            elapsed: 0.,
            accumulated: 0.,
            anchor,
            nearby: None,
            obstacles: vec![],
        }
    }
    pub fn shock(&mut self, origin: Vec3, radius: f32) {
        let delta = self.at[0] - origin;
        let amount = (1. - delta.length() / radius).max(0.);
        if amount <= 0. || self.anchor.is_some() {
            return;
        }
        self.elapsed = 0.;
        for p in &mut self.old {
            *p -= (delta.normalize_or(Vec3::X) * 5. + Vec3::Y * 3.) * amount * STEP;
        }
    }
    fn integrate(&mut self, g: &Game) {
        let v = &g.valley;
        let center = self.at[PELVIS].xz();
        if self.nearby.is_none_or(|p| p.distance_squared(center) > 4.) {
            self.nearby = Some(center);
            self.obstacles.clear();
            for (i, plot) in v.plots.iter().enumerate() {
                if plot.distance(center) > 9. {
                    continue;
                }
                let height = match plot.model {
                    "castle" => 4.8,
                    "ruin" => 1.2,
                    "stall" | "shrine" => 2.6,
                    _ => 4.2,
                };
                self.obstacles.push(Obstacle {
                    center: plot.p,
                    half: plot.half * 0.94,
                    top: v.floor(plot.p) + height,
                    source: Collider::Plot(i),
                });
            }
            for (i, c) in v.chests.iter().enumerate() {
                if c.p.distance_squared(center) < 81. {
                    self.obstacles.push(Obstacle {
                        center: c.p,
                        half: vec2(0.74, 0.43),
                        top: v.floor(c.p) + 0.99,
                        source: Collider::Chest(i),
                    });
                }
            }
        }
        for i in 0..self.at.len() {
            let p = self.at[i];
            let mut d = (p - self.old[i]).clamp_length_max(0.21) * 0.991;
            let floor = v.floor(p.xz()) + self.floor[i];
            if p.y <= floor + 0.004 {
                d.x *= 0.73;
                d.z *= 0.73;
                if d.y < 0. {
                    d.y *= -0.17;
                }
            }
            self.old[i] = p;
            self.at[i] = p + d - Vec3::Y * (14.7 * STEP * STEP);
        }
        for pass in 0..7 {
            for link in &self.links {
                let diff = self.at[link.b] - self.at[link.a];
                let length = diff.length();
                if length < 0.00001 {
                    continue;
                }
                let adjust = diff * (0.5 - 0.5 * length.clamp(link.near, link.far) / length);
                self.at[link.a] += adjust;
                self.at[link.b] -= adjust;
            }
            if let Some(anchor) = self.anchor {
                let to = self.at[0].xz() - anchor;
                self.at[0] -= ground(to - to.clamp_length_max(0.49), 0.);
            }
            for (i, p) in self.at.iter_mut().enumerate() {
                if pass % 2 == 0 {
                    for o in &self.obstacles {
                        let present = match o.source {
                            Collider::Chest(k) => !g.fort.smashed[k],
                            Collider::Plot(0) => {
                                !castle_side(p.xz()).is_some_and(|k| v.openings[k])
                            }
                            Collider::Plot(k) => !v.wrecked[k],
                        };
                        if present {
                            o.resolve(p, self.floor[i] * 0.78);
                        }
                    }
                }
                p.y = p.y.max(v.floor(p.xz()) + self.floor[i]);
            }
        }
    }
    pub fn advance(
        &mut self,
        dt: f32,
        rig: &Skeleton,
        g: &Game,
        pose: &mut [Transform],
        sink: f32,
    ) {
        self.accumulated += dt;
        while self.accumulated >= STEP && self.elapsed < 3.2 {
            self.integrate(g);
            self.accumulated -= STEP;
            self.elapsed += STEP;
        }
        self.accumulated = self.accumulated.min(STEP);
        let fade = 1. - sink;
        let center = self.at[PELVIS];
        for (i, joint) in pose.iter_mut().enumerate() {
            let next = self.axis[i].unwrap_or(rig.joints[i].parent);
            let bind = self.original[next].translation - self.original[i].translation;
            let rot = motion::arc(bind, self.at[next] - self.at[i]) * self.original[i].rotation;
            let pos = center + (self.at[i] - center) * fade - Vec3::Y * sink * rig.unit;
            *joint = Transform::from_translation(pos)
                .with_rotation(rot)
                .with_scale(self.original[i].scale * fade.max(0.001));
        }
    }
}

#[cfg(test)]
#[test]
fn gravity_constraints_sleep_and_wake() {
    let rig = super::test_rig("keeper");
    let g = Game::new(8, default(), default());
    let v = &g.valley;
    let mut bones = motion::rest(
        &rig,
        Transform::from_translation(v.at(crate::valley::START) + Vec3::Y * 2.),
    );
    let mut doll = Ragdoll::drop(&rig, &bones, vec2(3., 1.), None, 44);
    for _ in 0..240 {
        doll.advance(1. / 60., &rig, &g, &mut bones, 0.);
    }
    let hip = bones[0].translation;
    assert!(hip.y < v.floor(hip.xz()) + 0.65);
    for b in &bones {
        assert!(b.translation.is_finite() && b.rotation.is_normalized());
        assert!(b.translation.y >= v.floor(b.translation.xz()));
    }
    for c in &doll.links {
        assert!(doll.at[c.a].distance(doll.at[c.b]) < c.far + 0.04);
    }
    doll.shock(hip - Vec3::Y, 5.);
    doll.advance(0.15, &rig, &g, &mut bones, 0.);
    assert!(bones[0].translation.y > hip.y + 0.2);
}

#[cfg(test)]
#[test]
fn chests_deflect_falling_limbs() {
    let rig = super::test_rig("goblin");
    let g = Game::new(1813, default(), default());
    let v = &g.valley;
    let chest = v.at(v.chests[0].p);
    let mut pose = motion::rest(&rig, Transform::from_translation(chest + Vec3::Y * 2.));
    let mut doll = Ragdoll::drop(&rig, &pose, Vec2::ZERO, None, 5);
    doll.advance(0.8, &rig, &g, &mut pose, 0.);
    for joint in &pose {
        let p = (joint.translation - chest).abs();
        assert!(p.y >= 0.989 || p.x >= 0.739 || p.z >= 0.429);
    }
}
