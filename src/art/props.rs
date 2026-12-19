use super::*;
use crate::{
    game::{Effect, MAX_GATE, WALL_HP},
    valley::*,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Component)]
pub(super) struct Instance;
#[derive(Default)]
struct Batch {
    entities: Vec<Entity>,
    poses: Vec<(Transform, Handle<StandardMaterial>)>,
}

#[derive(Default)]
pub(super) struct Pool {
    batches: HashMap<Handle<Mesh>, Batch>,
    lids: Vec<f32>,
    seed: u64,
    last: f32,
    clock: f32,
    lowered: f32,
    ruins: rubble::Ruins,
}
impl Pool {
    fn pose(&mut self, part: &Part, tr: Transform, mat: &Handle<StandardMaterial>) {
        self.batches
            .entry(part.mesh.clone())
            .or_default()
            .poses
            .push((tr, mat.clone()));
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn models(
    mut cmds: Commands,
    mut pool: Local<Pool>,
    library: Res<Library>,
    g: Res<Game>,
    s: Res<Session>,
    view: Res<View>,
    sockets: Res<ordnance::Sockets>,
    mut instances: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<Instance>,
    >,
) {
    if pool.seed != g.valley.seed || g.time < pool.last {
        pool.lids.clear();
        pool.ruins = default();
        pool.lowered = 0.;
        pool.seed = g.valley.seed;
    }
    pool.lids.resize(g.valley.chests.len(), 0.);
    let dt = (g.time - pool.last).clamp(0., 0.25);
    pool.last = g.time;
    let decay = if g.phase == Phase::Fallen {
        (s.clock - pool.clock).clamp(0., 0.08)
    } else {
        dt
    };
    pool.clock = s.clock;
    let wrecked = g
        .valley
        .plots
        .iter()
        .zip(&g.valley.wrecked)
        .any(|(plot, &down)| plot.model == "stall" && down);
    let target = if wrecked { 1. } else { 0. };
    pool.lowered += (target - pool.lowered) * (1. - (-12. * dt).exp());
    pool.ruins.advance(&g, &view, &library, decay);
    let preview = matches!(
        s.screen,
        crate::app::Screen::Shop | crate::app::Screen::Gear
    );
    ordnance::draw(&g, &view, &sockets, preview || s.title(), |name, tr| {
        pool.pose(&library.models[name][0], tr, &library.metal);
    });
    if !preview {
        let Pool { ruins, batches, .. } = &mut *pool;
        ruins.draw(|mesh, pose| {
            batches
                .entry(mesh)
                .or_default()
                .poses
                .push((pose, library.matte.clone()));
        });
    }
    for (lid, c) in pool.lids.iter_mut().zip(&g.valley.chests) {
        *lid = (*lid + dt * if c.full { -2.4 } else { 3.3 }).clamp(0., 1.);
    }
    Scene {
        pool: &mut pool,
        lib: &library,
        g: &g,
        view: &view,
        title: s.title(),
        preview,
        keeper: s.keeper_position(&g),
        t: if s.title() { s.clock } else { g.time },
    }
    .village();
    for (mesh, batch) in &mut pool.batches {
        let active = batch.poses.len();
        for (i, (tr, mat)) in batch.poses.drain(..).enumerate() {
            if let Some(&id) = batch.entities.get(i) {
                let (mut transform, mut vis, mut material) = instances.get_mut(id).unwrap();
                transform.set_if_neq(tr);
                vis.set_if_neq(Visibility::Inherited);
                if material.0 != mat {
                    material.0 = mat;
                }
            } else {
                batch.entities.push(
                    cmds.spawn((Instance, Mesh3d(mesh.clone()), MeshMaterial3d(mat), tr))
                        .id(),
                );
            }
        }
        for &id in &batch.entities[active..] {
            if let Ok((_, mut vis, _)) = instances.get_mut(id) {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

struct Scene<'a> {
    lib: &'a Library,
    pool: &'a mut Pool,
    g: &'a Game,
    view: &'a View,
    t: f32,
    keeper: Vec2,
    title: bool,
    preview: bool,
}
pub(super) fn root(p: Vec3, yaw: f32, scale: f32) -> Transform {
    Transform::from_translation(p)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(Vec3::splat(scale))
}

impl Scene<'_> {
    fn object(&mut self, model: &str, at: Transform, faded: bool) {
        if self.preview && faded {
            return;
        }
        for part in &self.lib.models[model] {
            let mut pose = part.pivot;
            match part.name.as_str() {
                "head" if model == "merchant" => {
                    let d = self.keeper - at.translation.xz();
                    let t = self.pool.clock;
                    let close = (5. - d.length()).clamp(0., 1.);
                    pose.rotate_y(d.x.atan2(d.y).clamp(-0.7, 0.7) * close + 0.06 * (t * 1.3).sin());
                    pose.rotate_x(0.18 * (1. - close) + 0.045 * (t * 2.4).sin());
                }
                "sleeve_l" | "sleeve_r" if model == "merchant" => {
                    let t = self.pool.clock;
                    let left = part.name == "sleeve_l";
                    let bend = if left {
                        1.03 + 0.045 * (t * 1.7).cos()
                    } else {
                        0.77 + 0.16 * (t * 2.1).sin()
                    };
                    pose.rotate_x(bend * self.pool.lowered);
                    pose.rotate_y(if left { 0.12 } else { -0.16 } * self.pool.lowered);
                }
                "sails" => pose.rotate_z(self.t * 0.74),
                "bell" => {
                    let amp = if matches!(self.g.phase, Phase::Omen | Phase::Restore) {
                        0.64
                    } else {
                        0.048
                    };
                    pose.rotate_x((self.t * 5.6).sin() * amp);
                }
                "crown" => {
                    let wind = self.t * 1.63 + at.translation.x * 0.26 + at.translation.z * 0.33;
                    pose.rotate_z(wind.sin() * 0.017 + (wind * 1.71).sin() * 0.009);
                    pose.rotate_x((wind * 1.23).cos() * 0.011);
                }
                _ => (),
            }
            self.pool.pose(
                part,
                at.mul_transform(pose),
                if faded {
                    &self.lib.cutaway
                } else {
                    &self.lib.matte
                },
            );
        }
    }
    fn covers(&self, p: Vec2, half: Vec2, height: f32) -> bool {
        if self.title {
            return false;
        }
        let blocked = |q: Vec2| {
            let d = p - q;
            d.x.abs() < half.x + if self.preview { 1.7 } else { 0.32 }
                && d.y > -half.y + 0.2
                && d.y < half.y + height / self.view.angle.tan()
        };
        blocked(self.keeper)
            || (!self.preview
                && (self.g.ally.as_ref().is_some_and(|a| blocked(a.hero.p))
                    || self.g.enemies.iter().any(|e| blocked(e.p) && e.climb < 1.)))
    }
    fn castle(&mut self, base: Transform, faded: bool) {
        for (i, name) in SIDES.into_iter().chain(["keep"]).enumerate() {
            let (health, flash) = if i == 4 {
                (
                    self.g.gate / MAX_GATE,
                    self.g.gate_flash > 0.94 && self.g.gate < MAX_GATE,
                )
            } else {
                (self.g.fort.walls[i] / WALL_HP, self.g.fort.flash[i] > 0.12)
            };
            let model = if health <= 0. {
                "castle_ruin"
            } else if health <= 0.6 {
                "castle_hit"
            } else {
                "castle"
            };
            let part = self.lib.models[model]
                .iter()
                .find(|part| part.name == name)
                .unwrap();
            let material = if faded {
                &self.lib.cutaway
            } else if flash {
                &self.lib.flash
            } else {
                &self.lib.matte
            };
            let mut tr = base;
            if i < 4 && health <= 0. {
                tr.scale.y = 0.14;
            }
            self.pool.pose(part, tr.mul_transform(part.pivot), material);
        }
    }
    fn village(&mut self) {
        let v = &self.g.valley;
        for (i, &z) in v.bridges.iter().enumerate() {
            if !v.bridges_down[i] {
                self.object("bridge", Transform::from_xyz(v.river(z), 0., z), false);
            }
        }
        for (i, plot) in v.plots.iter().enumerate() {
            if !self.view.visible(plot.p) {
                continue;
            }
            let height = match plot.model {
                "castle" => 10.,
                "stall" | "shrine" | "ruin" => 3.25,
                _ => 6.,
            };
            let faded = self.covers(plot.p, plot.half, height);
            let base = root(v.at(plot.p), plot.yaw, 1.);
            if plot.model == "castle" {
                self.castle(base, faded);
                continue;
            }
            if v.wrecked[i] {
                let s = (plot.half.max_element() / 3.).min(1.);
                self.object("wreck", base.with_scale(vec3(s, 0.27, s)), false);
            } else {
                self.object(plot.model, base, faded);
            }
            if plot.model == "stall" {
                self.object(
                    "merchant",
                    base.mul_transform(Transform::from_xyz(-0.242, 0., 0.199)),
                    faded,
                );
            }
        }
        for (i, prop) in v.props.iter().enumerate() {
            if !self.g.fort.broken[i] && self.view.visible(prop.p) {
                self.object(
                    prop.model,
                    root(v.at(prop.p), prop.yaw, prop.scale),
                    self.covers(prop.p, Vec2::splat(0.55), 2.),
                );
            }
        }
        for (i, tree) in v.trees.iter().enumerate() {
            if !self.view.visible(tree.p) {
                continue;
            }
            let m = ["pine", "spruce", "oak", "pear"][tree.style as usize];
            let yaw = tree.p.x * 3.242 + tree.p.y;
            if tree.fire < 0. {
                let mut tr = root(v.at(tree.p), yaw, tree.size);
                tr.scale.y *= 0.065;
                self.object("char", tr, false);
                if let Some(f) = self
                    .g
                    .fx
                    .iter()
                    .find(|f| matches!(f.effect, Effect::Timber) && f.p == tree.p)
                {
                    let d = (f.end - f.p).normalize_or(Vec2::X);
                    let axis = Vec3::Y.cross(ground(d, 0.));
                    let u = (f.age / 0.68).min(1.);
                    let roll = (f.age - 0.68).max(0.);
                    let rebound = (roll * 14.).sin().abs() * (-roll * 4.).exp();
                    let angle = FRAC_PI_2 * (u * (0.2 + 0.8 * u)) - 0.18 * rebound;
                    let p = v.at(tree.p)
                        + ground(
                            d * (0.32 * u + 0.69 * roll),
                            0.31 * u + rebound * 0.45 - 2.2 * (roll - 0.54).max(0.),
                        );
                    let mut fall = root(p, yaw, tree.size);
                    fall.rotate(Quat::from_axis_angle(axis, angle));
                    self.object(
                        m,
                        fall,
                        self.covers(p.xz() + d * 1.7, Vec2::splat(1.6), 1.9),
                    );
                }
                continue;
            }
            let hidden = self.covers(tree.p, Vec2::splat(1.35 * tree.size), 4.25 * tree.size);
            if hidden && (self.preview || self.view.span < 7.) {
                continue;
            }
            self.object(m, root(v.at(tree.p), yaw, tree.size), hidden);
            if tree.fire != 0. {
                continue;
            }
            let mut rng = Dice((i + 5) as u64 * 77);
            for _ in 0..3 {
                let p = tree.p + Vec2::from_angle(rng.range(0., TAU)) * rng.range(0.61, 1.92);
                if !v.walkable(p) || v.water(p) {
                    continue;
                }
                let shrub = ["bush", "fern", "lupine", "fern"][rng.pick(4)];
                let mut tr = root(
                    v.at(p) - Vec3::Y * 0.04,
                    rng.range(0., TAU),
                    rng.range(0.57, 1.05),
                );
                tr.rotate_z(0.067 * (self.t * 1.8 + p.x * 0.91).sin());
                self.object(shrub, tr, false);
            }
        }
        if self.preview {
            return;
        }
        for pot in &v.pots {
            if self.view.visible(pot.p) {
                self.object(
                    if pot.full { "pot" } else { "broken" },
                    root(v.at(pot.p), pot.p.x * 0.2, 1.),
                    false,
                );
            }
        }
        for (i, c) in v.chests.iter().enumerate() {
            if self.g.fort.smashed[i] || !self.view.visible(c.p) {
                continue;
            }
            let at = root(v.at(c.p), -0.31, 1.09);
            let a = self.pool.lids[i];
            for part in &self.lib.models["chest"] {
                let mut pose = part.pivot;
                if part.name == "lid" {
                    pose.rotate_x(-(1. - (1. - a).powi(3) + 0.115 * (a * PI).sin()) * 1.14);
                }
                self.pool
                    .pose(part, at.mul_transform(pose), &self.lib.matte);
            }
        }
        for l in &self.g.loot {
            if l.age >= 0. && self.view.visible(l.p) {
                let hover = (l.age * 5. + l.id as f32).sin() * 0.073;
                let lift = (l.age * PI * 2.).min(PI).sin() * 0.63;
                self.object(
                    if l.item.is_some() { "sack" } else { "coin" },
                    root(
                        v.at(l.p) + Vec3::Y * (0.16 + hover + lift),
                        l.age * 1.44,
                        1.1,
                    ),
                    false,
                );
            }
        }
        for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            for i in -8..8 {
                let p = dir * (EDGE - 0.8) + dir.perp() * i as f32 * 14.;
                if self.view.visible(p) && v.breaches.iter().all(|q| q.distance(p) > 3.) {
                    self.object("ward", root(v.at(p), 0., 1.), false);
                }
            }
        }
    }
}
