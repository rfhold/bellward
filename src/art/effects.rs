use super::*;
use crate::{game::*, gear::Item, siege::Strike, valley::*};
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster};
use std::f32::consts::{PI, TAU};
mod action;
mod impact;
mod river;
mod sky;
use action::Trail;

pub(super) fn lights(
    mut commands: Commands,
    mut lamps: Query<(&mut PointLight, &mut Transform)>,
    g: Res<Game>,
    s: Res<Session>,
    view: Res<View>,
    sockets: Res<ordnance::Sockets>,
) {
    const CAP: usize = 16;
    let mut points = Vec::new();
    let mut offer = |p: Vec3, tint: Tint, energy: f32| {
        if energy > 0.01 && view.visible(p.xz()) {
            let score = energy / (p.distance_squared(view.focus) + 6.);
            points.push((score, p, tint, energy));
        }
    };
    if !s.title()
        && !matches!(
            s.screen,
            crate::app::Screen::Shop | crate::app::Screen::Gear
        )
    {
        let light = Sky::over(&g);
        sky::lanterns(&g, &view, &light, |p, k| offer(p, Tint::Gold, k));
        for (h, guest) in
            std::iter::once((&g.hero, g.guest)).chain(g.ally.iter().map(|a| (&a.hero, !g.guest)))
        {
            if light.moon + light.rain > 0. {
                let p = ground(h.p, h.foot_y(&g.valley) + 2.08);
                offer(
                    p + vec3(-0.63, 0., 0.81),
                    Tint::Gold,
                    0.32 * light.moon + 0.09 * light.rain,
                );
            }
            if h.diving {
                let energy = (1. - h.vault / VAULT_TIME).powi(2);
                offer(
                    floor(&g.valley, h.landing) + Vec3::Y * 1.05,
                    if h.second_jump {
                        Tint::Frost
                    } else {
                        Tint::Gold
                    },
                    2.4 * energy,
                );
            }
            if let Some(grip) = sockets.grips[usize::from(guest)] {
                offer(ordnance::point(grip, 0.46), Tint::Gold, h.charge * 0.38);
                if h.beam > 0. {
                    let end = h.beam_end;
                    let strength = 0.68 + h.beam_heat * 0.49;
                    let count = (grip.translation.distance(end) / 4.).ceil().clamp(1., 7.) as u32;
                    for i in 0..=count {
                        let p = grip.translation.lerp(end, i as f32 / count as f32);
                        offer(
                            p,
                            Tint::Frost,
                            strength * if i == count { 1.53 } else { 0.44 },
                        );
                    }
                }
            }
        }
        for m in &g.missiles {
            let tint = match m.shot {
                Shot::Bolt(Item::Wand, _) | Shot::Enemy(Strike::Hex, ..) => Tint::Magic,
                Shot::Bolt(Item::Censer, _) | Shot::Bomb(_) | Shot::Fireball(_) => Tint::Flame,
                Shot::Bolt(..) | Shot::Storm | Shot::Arrow(_, true) => Tint::Frost,
                Shot::Enemy(Strike::Venom, ..) => Tint::Toxic,
                _ => continue,
            };
            offer(
                sockets.shot(*m, m.t),
                tint,
                if matches!(m.shot, Shot::Fireball(_)) {
                    2.4
                } else {
                    0.7
                },
            );
        }
        for f in g.effects() {
            let k = match f.effect {
                Effect::Breath(id) => {
                    if let Some(&at) = sockets.jaws.get(&id) {
                        offer(at, f.tint, 3.3 * (1. - f.age / f.life));
                    }
                    5.1
                }
                Effect::Shatter => 6.,
                Effect::Explosion => 12.,
                Effect::Crater => 6.2,
                Effect::Splash => 1.74,
                Effect::Contact(_) => f.radius * 1.34,
                Effect::Cut(_) | Effect::Launch => 0.76,
                Effect::Arc | Effect::Chain => 2.5,
                Effect::Nova => 0.87,
                Effect::Revive | Effect::Blink => 1.35,
                Effect::FlameJet => 0.36,
                _ => continue,
            };
            let t = f.age / f.life;
            let pos = match f.effect {
                Effect::FlameJet => f.p.lerp(f.end, t),
                Effect::Chain | Effect::Blink | Effect::Cut(_) => f.end,
                _ => f.p,
            };
            offer(
                g.valley.at(pos) + Vec3::Y * (1.15 + f.height * 0.63),
                f.tint,
                k * (1. - t).powi(3),
            );
        }
        for f in &g.fields {
            let tint = match f.zone {
                Zone::Fire => Tint::Flame,
                Zone::Shock => Tint::Frost,
                Zone::Rune => Tint::Life,
                Zone::Silence => Tint::Magic,
                _ => continue,
            };
            offer(
                g.valley.at(f.p) + Vec3::Y * 1.24,
                tint,
                (0.91 + 0.13 * (g.time * 19. + f.p.x).sin()) * f.left.min(1.),
            );
        }
        for tree in &g.valley.trees {
            if tree.fire > 0. {
                offer(
                    g.valley.at(tree.p) + Vec3::Y * 1.95,
                    Tint::Flame,
                    2. + 0.31 * (g.time * 17. + tree.p.x).sin(),
                );
            }
        }
    }
    points.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let mut lamps = lamps.iter_mut();
    for (_, p, tint, k) in points.into_iter().take(CAP) {
        let [r, g, b, _] = rgb(match tint {
            Tint::Flame => 0xff5916,
            Tint::Gold => 0xffb33c,
            _ => color(tint),
        });
        let l = PointLight {
            color: Color::linear_rgb(r, g, b),
            intensity: 29200. * k,
            range: 3.5 + k.sqrt() * 2.1,
            radius: 0.32,
            ..default()
        };
        let t = Transform::from_translation(p);
        if let Some((mut light, mut transform)) = lamps.next() {
            *light = l;
            *transform = t;
        } else {
            commands.spawn((l, t));
        }
    }
    for (mut light, _) in lamps {
        if light.intensity != 0. {
            light.intensity = 0.;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut handle: Local<Option<Handle<Mesh>>>,
    mut trails: Local<[Trail; 2]>,
    lib: Res<Library>,
    g: Res<Game>,
    s: Res<Session>,
    view: Res<View>,
    sockets: Res<ordnance::Sockets>,
) {
    let mut fx = Canvas {
        g: &g,
        v: &g.valley,
        t: if s.title() { s.clock } else { g.time },
        view: &view,
        mesh: Geometry::default(),
    };
    fx.ambient();
    fx.ward();
    for foot in &sockets.feet {
        let contact = (1. - (foot.y - fx.v.floor(foot.xz())) * 3.).clamp(0., 1.);
        fx.shadow(foot.xz(), 0.279, 0.74 * contact);
    }
    if matches!(
        s.screen,
        crate::app::Screen::Gear | crate::app::Screen::Shop
    ) {
        fx.shadow(s.keeper_position(&g), 0.81, 0.44);
    }
    if !s.title()
        && !matches!(
            s.screen,
            crate::app::Screen::Shop | crate::app::Screen::Gear
        )
    {
        fx.weather();
        fx.combat(&sockets, &mut trails);
        fx.hazards();
        fx.shots(&sockets);
        fx.particles(&sockets);
    } else {
        *trails = default();
    }
    if let Some(h) = &*handle {
        meshes.insert(h.id(), fx.mesh.finish()).unwrap();
    } else {
        let h = meshes.add(fx.mesh.finish());
        commands.spawn((
            Mesh3d(h.clone()),
            MeshMaterial3d(lib.effects.clone()),
            NotShadowCaster,
            NoFrustumCulling,
        ));
        *handle = Some(h);
    }
}

pub fn color(tint: Tint) -> u32 {
    match tint {
        Tint::Flame => 0xff872e,
        Tint::Gold => 0xffdb68,
        Tint::White => 0xfffce8,
        Tint::Blood => 0xff463c,
        Tint::Magic => 0xbd92ff,
        Tint::Toxic => 0xcef452,
        Tint::Life => 0x60ff9c,
        Tint::Frost => 0x76f9ff,
        Tint::Dark => 0x3c3449,
    }
}
fn circle(f: f32) -> Vec2 {
    Vec2::from_angle(f * TAU)
}
fn floor(v: &Valley, p: Vec2) -> Vec3 {
    ground(p, if v.water(p) { -0.048 } else { v.floor(p) } + 0.061)
}

struct Canvas<'a> {
    g: &'a Game,
    v: &'a Valley,
    t: f32,
    view: &'a View,
    mesh: Geometry,
}

impl Canvas<'_> {
    fn soft(&mut self, pos: Vec3, u: Vec3, v: Vec3, paint: Paint) {
        if paint[3] <= 0.002 {
            return;
        }
        let start = self.mesh.points.len() as u32;
        self.mesh.points.push(pos.to_array());
        self.mesh.colors.push(paint);
        self.mesh.normals.push([0., 1., 0.]);
        for (i, (radius, a)) in [(0.39, 0.46), (1., 0.)].into_iter().enumerate() {
            for j in 0..16 {
                let xy = circle(j as f32 / 16.) * radius;
                self.mesh
                    .points
                    .push((pos + u * xy.x + v * xy.y).to_array());
                self.mesh.normals.push([0., 1., 0.]);
                self.mesh.colors.push(translucent(paint, paint[3] * a));
                let b = start + 1 + i as u32 * 16;
                let n = b + j;
                let k = b + (j + 1) % 16;
                if i == 0 {
                    self.mesh.indices.extend([start, n, k]);
                } else {
                    self.mesh.indices.extend([n - 16, n, k, k, k - 16, n - 16]);
                }
            }
        }
    }
    fn glint(&mut self, p: Vec3, r: f32, color: Paint) {
        let up = vec3(0., self.view.angle.cos(), -self.view.angle.sin());
        self.soft(p, Vec3::X * r, up * r, color);
    }
    fn shadow(&mut self, p: Vec2, r: f32, opacity: f32) {
        self.soft(
            floor(self.v, p) - Vec3::Y * 0.011,
            Vec3::X * r,
            Vec3::Z * r * 0.84,
            translucent(rgb(0x25172a), opacity),
        );
    }
    fn ambient(&mut self) {
        let v = self.v;
        for (i, &hp) in self.g.fort.walls.iter().enumerate() {
            if hp < WALL_HP * 0.6 {
                self.smoulder(wall(i), if hp > 0. { 3.2 } else { 0.6 });
            }
        }
        for (i, a) in v.plots.iter().enumerate() {
            if a.house() && self.view.visible(a.p) && self.g.fort.houses[i] < HOUSE_HP * 0.71 {
                self.smoulder(a.p, if v.wrecked[i] { 0.4 } else { 4.85 });
            }
        }
        for i in -135..135 {
            let z = i as f32 * 0.83;
            if !self.view.visible(Vec2::new(v.river(z), z)) {
                continue;
            }
            let mut rng = Dice(2744_u64.wrapping_add_signed(i));
            for _ in 0..2 {
                let x = v.river(z) + rng.range(-4.58, 4.58);
                let u = (self.t * 0.53 + rng.range(0., 1.)).fract();
                let p = ground(v.downstream(vec2(x, z), u / 0.53), -0.023);
                let size = Vec3::new(rng.range(0.09, 0.49), 0., 0.045) * (u * PI).sin();
                self.mesh.quad(
                    p - Vec3::X * size.x,
                    p + Vec3::Z * size.z,
                    p + Vec3::X * size.x,
                    p - Vec3::Z * size.z,
                    translucent(rgb(0xd3ffff), 0.75),
                );
            }
        }
        for chest in &self.v.chests {
            if !chest.full || !self.view.visible(chest.p) {
                continue;
            }
            for i in 0..3 {
                let t = (self.t * 0.69 + i as f32 * 0.33).fract();
                let p = self.v.at(chest.p)
                    + Vec3::new(0.45 * (i as f32 * 2.53).cos(), 0.93 + 0.88 * t, 0.);
                let size = (t * PI).sin() * 0.084;
                self.mesh
                    .stone(p, Vec3::new(size, size * 1.7, size), 4, rgb(0xffe579));
            }
        }
    }

    fn smoulder(&mut self, p: Vec2, y: f32) {
        let at = self.v.at(p) + Vec3::Y * y;
        for i in 0..9 {
            let t = (self.t * 0.45 + p.x * 1.18 + i as f32 / 9.).rem_euclid(1.);
            let pos = at
                + Vec3::new(
                    1.4 * t * t + (i as f32 * 2.4).sin() * 0.5,
                    t * 2.55,
                    (i as f32).cos() * 0.52,
                );
            self.glint(
                pos,
                0.27 + t * 0.98,
                translucent(rgb(0x382738), 0.67 * (1. - t)),
            );
            self.mesh.stone(
                pos + Vec3::X * 0.21,
                Vec3::splat(0.055 * (1. - t)),
                3,
                rgb(0xffac53),
            );
        }
    }
    fn ward(&mut self) {
        let g = self.g;
        let strength = match g.phase {
            Phase::Prepare => 1.,
            Phase::Omen => 1. - (g.elapsed / g.voice().2).powi(2),
            Phase::Restore => (g.elapsed * 0.59).min(1.),
            _ => 0.,
        };
        let pearl = rgb(0xaaefff);
        let sea = rgb(0x3bfeed);
        if strength > 0. {
            for d in [Vec2::X, -Vec2::Y, -Vec2::X, Vec2::Y] {
                let face = (self.view.focus.xz().dot(d.perp()) * 0.5).round() as i32;
                for j in (face - 32).max(-56)..(face + 32).min(56) {
                    let p = d * (EDGE - 0.54) + d.perp() * (j * 2) as f32;
                    if !self.view.visible(p) {
                        continue;
                    }
                    let a = floor(self.v, p);
                    let b = floor(self.v, p + d.perp() * 2.);
                    let z = 3.8 * strength;
                    let h = |i: i32| Vec3::Y * (z + 0.12 * (i as f32 * 1.55 + self.t * 1.65).sin());
                    let u = a + h(j);
                    let w = b + h(j + 1);
                    self.mesh.tri(a, b, u, translucent(sea, 0.27));
                    self.mesh.tri(u, w, b, translucent(pearl, 0.18));
                    self.mesh.taper(u, w, [0.047; 2], 4, pearl);
                    self.mesh.taper(a, b, [0.088; 2], 4, sea);
                    self.mesh
                        .taper(a, u, [0.024; 2], 3, translucent(pearl, 0.55));
                    let mid = a.lerp(w, 0.54);
                    let x = ground(d.perp(), 0.) * 0.22;
                    let y = Vec3::Y * 0.4;
                    self.mesh
                        .quad(mid - x, mid + y, mid + x, mid - y, translucent(sea, 0.85));
                }
            }
            if self.view.visible(GATE) {
                let p = self.v.at(GATE) + Vec3::Z * 0.22;
                for j in 0..17 {
                    let at = |i: i32| {
                        let angle = i as f32 * PI / 17.;
                        let low = p + Vec3::X * (angle.cos() * 1.68);
                        let high = low + Vec3::Y * ((2.28 + angle.sin() * 0.72) * strength);
                        (low, high)
                    };
                    let (a, c) = at(j);
                    let (b, d) = at(j + 1);
                    let crack = (j as f32 * 2.86 + self.t * 2.).sin();
                    self.mesh
                        .quad(a, b, d, c, translucent(sea, 0.17 + crack * 0.05));
                    self.mesh.taper(c, d, [0.035; 2], 4, pearl);
                    if j == 0 || j == 16 {
                        let z = if j == 0 { a } else { b };
                        self.mesh
                            .taper(z, if j == 0 { c } else { d }, [0.034; 2], 4, pearl);
                    }
                }
                for i in 0..15 {
                    let t = (i as f32 * 0.71 + self.t * 0.45).fract();
                    let pos =
                        p + Vec3::new((i as f32 * 12.711).sin() * 1.54, t * 2.95 * strength, 0.06);
                    self.mesh
                        .stone(pos, Vec3::splat((t * PI).sin() * 0.045), 4, pearl);
                }
            }
        }
        let risen = match g.phase {
            Phase::Omen => (g.elapsed / g.voice().2).powi(2),
            Phase::Siege if g.elapsed < 1.5 => 1. + g.elapsed / 1.5,
            Phase::Restore if g.elapsed < 2.45 => 2. - g.elapsed * (2. / 2.45),
            _ => return,
        };
        let mut rng = Dice(g.valley.seed);
        let center = self.v.at(g.hero.p);
        for i in 0..82 {
            let dir = ground(circle(i as f32 * 0.618), 0.);
            let fall = (risen - 1.).max(0.);
            let d = rng.range(3.2, 14.);
            let h = rng.range(0.3, 6.4);
            let p = center + dir * (d + fall * 1.9) + Vec3::Y * (h - fall * fall * 5.);
            let size = rng.range(0.09, 0.57) * (1. - fall);
            let turn = Quat::from_axis_angle(dir, rng.range(-1., 1.) + fall * rng.range(-8., 8.));
            let x = turn * dir.cross(Vec3::Y) * size;
            let up = turn * Vec3::Y * (size * rng.range(1.2, 2.2));
            let a = p + up;
            let b = p + x;
            let c = p - x - up * 0.43;
            let opacity = risen.min(1.) * (1. - fall) * (d / 7.).min(1.);
            self.glint(
                a,
                size * 0.69,
                translucent(shade(pearl, 1.84), opacity * 0.74),
            );
            self.mesh.tri(a, b, c, translucent(sea, 0.21 * opacity));
            self.mesh.taper(
                a,
                b,
                [0.032 * opacity, 0.008],
                3,
                translucent(pearl, opacity),
            );
            self.mesh.taper(
                c,
                a,
                [0.015 * opacity, 0.035 * opacity],
                3,
                translucent(pearl, opacity),
            );
        }
    }

    fn forecast(&mut self, h: &Hero, weapon: crate::gear::Item, col: Paint) {
        let reach = weapon.reach(h.charge);
        if weapon == crate::gear::Item::Retort {
            self.danger(h.charge_end, 2.35, col, h.charge);
        } else if weapon.attack().2 < 5. {
            for i in -6..=6 {
                let d = h.face.rotate(Vec2::from_angle(i as f32 * 0.215));
                let p = floor(self.v, h.p + d * reach * 0.68);
                self.soft(
                    p,
                    ground(d * reach * 0.45, 0.),
                    ground(d.perp() * reach * 0.29, 0.),
                    translucent(col, col[3] * 0.29),
                );
            }
        } else {
            let n = h.p.distance(h.charge_end).ceil().clamp(1., 35.) as usize;
            for i in 0..n {
                let u = (i as f32 + (self.t * 4.).fract()) / n as f32;
                let p = floor(self.v, h.p.lerp(h.charge_end, u));
                self.soft(
                    p,
                    ground(h.face * 1.42, 0.),
                    ground(h.face.perp() * 0.37, 0.),
                    translucent(col, col[3] * 0.58),
                );
            }
        }
    }

    fn combat(&mut self, sockets: &ordnance::Sockets, trails: &mut [Trail; 2]) {
        use Strike::*;
        let h = &self.g.hero;
        let yellow = rgb(0xffeb9b);
        let pale = rgb(0xedffff);
        let mint = rgb(0x4efff1);
        let warning = rgb(0xff3d21);
        for (keeper, kit, other) in std::iter::once((h, &self.g.kit, false))
            .chain(self.g.ally.iter().map(|a| (&a.hero, &a.kit, true)))
        {
            let weapon = kit.weapon;
            let slot = usize::from(self.g.guest ^ other);
            let grip = sockets.grips[slot];
            trails[slot].draw(self, keeper, kit, grip, other);
            let pos = keeper.p;
            self.shadow(pos, 0.78, if keeper.vault > 0. { 0.24 } else { 0.55 });
            if keeper.collapsed() {
                let glow = 0.49 + 0.21 * (self.t * 5.).sin();
                self.soft(
                    floor(self.v, pos),
                    Vec3::X * 1.65,
                    Vec3::Z * 1.65,
                    translucent(warning, glow),
                );
                continue;
            }
            if keeper.beam > 0.
                && let Some(grip) = grip
            {
                self.laser(keeper, grip, weapon, other);
            }
            if keeper.charge > 0. {
                let c = keeper.charge;
                let path = if other {
                    warning
                } else if c >= 0.95 {
                    pale
                } else {
                    yellow
                };
                if other || weapon == Item::Retort {
                    self.forecast(
                        keeper,
                        weapon,
                        translucent(path, if other { 0.94 } else { 0.49 }),
                    );
                }
                if let Some(grip) = grip {
                    let focus = match weapon {
                        Item::Moonspool => grip.transform_point(vec3(0.035, 0.031, 0.37)),
                        Item::Retort => grip.translation + Vec3::Y * 0.129,
                        _ => ordnance::point(
                            grip,
                            match weapon {
                                Item::Tidefork => 1.1,
                                Item::Sword => 0.91,
                                Item::Greatsword => 1.21,
                                Item::Hammer | Item::Cinderheart => 0.62,
                                _ => 0.85,
                            },
                        ),
                    };
                    let aura = shade(path, 2.8);
                    self.glint(focus, c * 0.44, translucent(aura, 0.42));
                    self.glint(focus, c * 0.13, shade(pale, 6.));
                    for i in 0..17 {
                        let u = (self.t * 1.48 + i as f32 * 0.618).fract();
                        let phi = self.t * 0.4 + i as f32 * 0.29;
                        let height = (i as f32 * 6.37 + phi * 3.23).sin();
                        let at = |u: f32| {
                            focus
                                + ground(circle(phi + u * 0.64), height) * (0.86 * (1. - u) + 0.04)
                        };
                        let v = (PI * u).sin() * c;
                        self.glint(at(u), 0.058 * v, shade(aura, 1.35));
                        self.mesh.taper(
                            at(u - 0.069),
                            at(u),
                            [0., 0.013 * v],
                            4,
                            translucent(aura, v),
                        );
                    }
                }
            }
            if keeper.vault > 0. {
                self.aerial(keeper, other);
            }
            if keeper.revive > 0. || keeper.work > 0. {
                let fraction = (keeper.revive / REVIVE_TIME).max(keeper.work / MEND_TIME);
                for j in 0..11 {
                    let u = (j as f32 * 0.618 + self.t * 1.83).fract();
                    let at = self.v.at(pos)
                        + ground(
                            circle(0.41 * j as f32 + self.t * 0.31) * (0.7 - 0.4 * fraction),
                            1.7 * u,
                        );
                    self.glint(at, 0.125 * (u * PI).sin(), shade(mint, 2.4));
                }
            }
            if keeper.guard {
                let q = self.v.at(pos) + ground(keeper.face * 0.78, 1.19);
                let k = (keeper.perfect / 0.28).clamp(0., 1.);
                let x = ground(keeper.face.perp(), 0.);
                self.soft(
                    q,
                    x * 0.9,
                    Vec3::Y * 1.15,
                    translucent(shade(mint, 2.1), 0.14 + 0.43 * k),
                );
                if k > 0. {
                    self.star(q + Vec3::Y * 0.28, k * 0.87, mint);
                }
            }
        }
        for e in &self.g.enemies {
            if !self.view.visible(e.p) {
                continue;
            }
            self.shadow(
                e.p,
                e.radius() * 1.66,
                if e.family.flies() || e.climb > 0. {
                    0.28
                } else {
                    0.51
                },
            );
            if e.root > 0. || e.slow > 0. {
                for j in 0..9 {
                    let q = circle(j as f32 * 0.618);
                    let p = floor(self.v, e.p + q * e.radius() * 0.76);
                    let u = (self.t * 0.84 + j as f32 * 0.41).fract();
                    if e.root > 0. {
                        self.mesh.taper(
                            p,
                            p + ground(-q * 0.24, 0.52 + 0.27 * u),
                            [0.043, 0.015],
                            4,
                            translucent(mint, 0.64),
                        );
                    }
                    self.glint(p + Vec3::Y * u, 0.16 * (1. - u), shade(mint, 1.36));
                }
            }
            if e.stun > 0. {
                let p = self.v.at(e.p) + Vec3::Y * (2.2 * e.scale() + e.elevation(self.v));
                for i in 0..3 {
                    let o = p + ground(circle(self.t * 1.3 + i as f32 / 3.) * 0.48, 0.);
                    self.glint(o, 0.14, shade(yellow, 3.1));
                    self.soft(o, Vec3::X * 0.18, Vec3::Y * 0.032, shade(pale, 2.3));
                }
            }
            let Some(w) = e.windup else { continue };
            let r = w.strike.radius();
            let f = (1. - w.left / w.strike.windup()).clamp(0., 1.);
            let q = w.target;
            let x = e.face.perp();
            let mark = translucent(warning, 0.19 + 0.31 * f);
            if matches!(w.strike, Burn | Frost)
                && let Some(&mouth) = sockets.jaws.get(&e.id)
            {
                let heat = shade(rgb(if w.strike == Burn { 0xff6e14 } else { 0x71dbff }), 4.);
                self.glint(mouth, 0.56 * f, translucent(heat, f));
                for i in 0..14 {
                    let phase = (f * 2.9 + 0.618 * i as f32).fract();
                    let dir = circle(i as f32 * 0.2 + self.t * 0.55);
                    let pos = mouth + ground(dir, (i as f32 * 3.47).sin()) * (1. - phase);
                    self.glint(pos, 0.06 * f, heat);
                }
            }
            match w.strike {
                Rush | Burn | Frost | Arrow | Thorns => {
                    let start = if matches!(w.strike, Burn | Frost) {
                        0.09
                    } else {
                        r
                    };
                    let v = self.v;
                    let edge =
                        |sign: f32, t: f32| floor(v, e.p.lerp(q, t) + x * sign * start.lerp(r, t));
                    for j in 0..12 {
                        let a = j as f32 / 12.;
                        let b = a + 1. / 12.;
                        for s in [-1., 1.] {
                            let clear = translucent(warning, 0.);
                            self.gradient(
                                [edge(0., a), edge(0., b), edge(s, b), edge(s, a)],
                                [mark, mark, clear, clear],
                            );
                            let u = (a + self.t * 0.74).fract();
                            self.streak(
                                edge(0.83 * s, u),
                                edge(0.83 * s, (u + 0.175).min(1.)),
                                0.071,
                                mark,
                            );
                        }
                    }
                    self.glint(edge(0., f), 0.52, translucent(shade(warning, 2.7), f));
                }
                _ => {
                    self.danger(q, r, warning, f);
                }
            }
        }
    }

    fn bolt(&mut self, a: Vec3, b: Vec3, size: f32, paint: Paint) {
        let mut rng = Dice(
            (self.t * 24.) as u64 ^ u64::from(a.x.to_bits()) ^ (u64::from(a.z.to_bits()) << 32),
        );
        let mut p = a;
        let n = (a.distance(b) * 3.4).clamp(5., 56.) as u32;
        let size = size * 0.46;
        for i in 1..=n {
            let mut q = a.lerp(b, i as f32 / n as f32);
            if i < n {
                q += ground(rng.offset(0.24), rng.range(-0.151, 0.151));
            }
            self.mesh
                .taper(p, q, [size * 1.93; 2], 4, translucent(paint, 0.36));
            self.mesh.taper(p, q, [size; 2], 5, shade(paint, 2.5));
            self.mesh
                .taper(p, q, [size * 0.43; 2], 4, shade(rgb(0xfffdf1), 4.));
            self.glint(q, size * 5.6, translucent(shade(paint, 2.1), 0.31));
            p = q;
        }
    }
    fn flame(&mut self, p: Vec3, phase: f32, height: f32) {
        let clock = self.t * (11.8 + 2.5 * phase.cos()) + phase * TAU;
        let gust = self.t * 3.1 - p.x * 1.6 + p.z * 0.77;
        let s = height * (0.73 + 0.2 * clock.sin() + 0.18 * gust.cos());
        let up = vec3(0., 1., -0.24);
        let wind = Vec3::X * (0.19 + 0.24 * gust.sin() + 0.14 * phase.sin());
        let fire = shade(rgb(0xff3006), 2.5);
        let gold = shade(rgb(0xffb11a), 3.3);
        let width = height * (0.33 + 0.12 * (phase * 7.).sin());
        self.soft(
            p + up * s * 0.55,
            Vec3::X * width * 1.43,
            (wind + up) * s * 0.58,
            translucent(fire, 0.36),
        );
        for (layer, len, span, heat) in [
            (0, 1., 1., shade(rgb(0xff5012), 2.9)),
            (1, 0.69 + 0.22 * (phase * 13.).sin(), 0.67, gold),
            (
                2,
                0.46 + 0.18 * (clock * 0.69).cos(),
                0.52,
                shade(rgb(0xffec93), 3.6),
            ),
        ] {
            let offset = (phase * 17. + layer as f32 * 2.1).cos();
            let at = |u: f32| {
                let flicker = clock + offset * 1.4 - u * (6.4 + 1.67 * phase.sin());
                let pos = p
                    + up * (s * len * u)
                    + wind * (s * u * u)
                    + Vec3::X * width * (offset * (0.27 + u * 0.47) + u * flicker.cos() * 0.57);
                let taper = (1. - u).powf(0.73) * (0.83 + 0.31 * flicker.sin());
                let w = Vec3::X * width * span * taper;
                let col = Vec4::from(heat).lerp(Vec4::from(fire), u * u);
                let c = translucent(col.to_array(), (1. - u.powi(3)) * (u * 6.8).min(1.) * 0.92);
                (pos, w, c, translucent(fire, 0.))
            };
            let mut a = at(0.);
            for i in 1..=7 {
                let b = at(i as f32 / 7.);
                for side in [-1., 1.] {
                    self.gradient(
                        [a.0, b.0, b.0 + b.1 * side, a.0 + a.1 * side],
                        [a.2, b.2, b.3, a.3],
                    );
                }
                a = b;
            }
        }
        let t = (self.t * (1.35 + 0.26 * phase.cos()) + phase).rem_euclid(1.);
        let ember =
            p + (up + wind) * height * (0.35 + 1.46 * t) + Vec3::X * (phase + 3. * t).cos() * 0.39;
        self.streak(
            ember - (up + wind) * 0.16,
            ember,
            0.021 * (t * PI).sin(),
            gold,
        );
    }
    fn wildfire(&mut self, f: &Field, fade: f32) {
        let r = f.radius;
        let mut rng = Dice((u64::from(f.p.x.to_bits()) << 32) | u64::from(f.p.y.to_bits()));
        let n = (r * r * 5.9).clamp(5., 112.) as u32;
        for i in 0..n {
            let t = ((i as f32 + rng.range(0., 1.)) / n as f32).sqrt();
            let q = f.p + circle(i as f32 * 0.618 + rng.range(-0.04, 0.04)) * r * t;
            let phase = rng.range(0., 21.);
            let height = rng.range(0.48, 2.08) * fade * (1.12 - 0.51 * t * t);
            if !f.contains(self.v, q) {
                continue;
            }
            let base = floor(self.v, q);
            let axis = ground(circle(phase), 0.);
            self.soft(
                base,
                axis * 0.83,
                axis.cross(Vec3::Y) * 0.59,
                translucent(rgb(0x421824), 0.7 * fade),
            );
            self.soft(
                base + Vec3::Y * 0.015,
                axis * 0.57,
                axis.cross(Vec3::Y) * 0.41,
                translucent(shade(rgb(0xff5908), 2.8), 0.85 * fade),
            );
            self.flame(base, phase, height);
            if i % 3 == 0 {
                let u = (self.t * 0.65 + phase).fract();
                let p = base + vec3(u * 1.4, height * (0.48 + 1.5 * u), 0.);
                self.glint(
                    p,
                    0.3 + u * 0.84,
                    translucent(rgb(0x382933), 0.34 * (u * PI).sin() * fade),
                );
            }
        }
    }
    fn discharge(&mut self, f: &Field, opacity: f32) {
        let ready = f.delay <= 0.;
        let seed = u64::from(f.p.x.to_bits()) + (u64::from(f.p.y.to_bits()) << 32);
        for i in 0..11 {
            let cycle = self.t * 6. + i as f32 * 0.618;
            let mut rng = Dice(seed ^ (cycle as u64) ^ (i << 42));
            let mut p = f.p + rng.offset(0.56 * f.radius);
            if !f.contains(self.v, p) {
                continue;
            }
            let energy = (cycle.fract() * PI).sin() * opacity;
            let dir = Vec2::from_angle(rng.range(0., TAU));
            let col = rgb(0x39dbff);
            let mut a = floor(self.v, p) + Vec3::Y * 0.072;
            self.glint(a, energy * 0.31, shade(col, 2.4));
            for j in 0..6 {
                p += dir * rng.range(0.34, 0.84) + rng.offset(0.45);
                if !f.contains(self.v, p) {
                    break;
                }
                let b = floor(self.v, p) + Vec3::Y * rng.range(0.028, 0.16);
                let width = (1. - j as f32 / 7.) * energy;
                self.soft(
                    b,
                    Vec3::X * 0.62,
                    Vec3::Z * 0.62,
                    translucent(col, 0.32 * width),
                );
                if ready {
                    self.bolt(a, b, 0.038 * width, col);
                    if j == 2 {
                        let tip = p + dir.perp() * rng.range(-1.1, 1.1);
                        if f.contains(self.v, tip) {
                            self.bolt(b, floor(self.v, tip) + Vec3::Y * 0.09, 0.019 * width, col);
                        }
                    }
                } else {
                    self.glint(b, width * 0.14, shade(col, 2.));
                }
                a = b;
            }
        }
    }
    fn hazards(&mut self) {
        for tree in &self.v.trees {
            if tree.fire <= 0. || !self.view.visible(tree.p) {
                continue;
            }
            for i in 0..15 {
                let u = i as f32 / 15.;
                let dir = circle(u * 5.38);
                let p =
                    self.v.at(tree.p) + ground(dir * (1.18 - u * 0.58), 0.22 + u * 3.6) * tree.size;
                self.flame(p, i as f32 * 0.386, 2.1 * tree.size);
                let t = (self.t * 0.84 + u).fract();
                let plume =
                    self.v.at(tree.p) + ground(dir * 0.63 + Vec2::X * t, tree.size * 3.8 + t * 2.5);
                self.glint(
                    plume,
                    0.53 + 0.97 * t,
                    translucent(rgb(0x4f3940), 0.53 * (1. - t)),
                );
            }
        }
        for f in &self.g.fields {
            if !self.view.visible(f.p) {
                continue;
            }
            let r = f.radius;
            let p = f.p;
            let tint = match f.zone {
                Zone::Rune | Zone::Pitch if f.hostile_to(self.g.guest) => 0xff563a,
                Zone::Fire => 0xff5c18,
                Zone::Silk => 0xffeee9,
                Zone::Shock => 0x61fbff,
                Zone::Poison => 0x97e235,
                Zone::Ice => 0x83baff,
                Zone::Silence => 0x902bd4,
                Zone::Rune => 0x62ffe2,
                Zone::Shelter => 0xffda62,
                Zone::Pitch => 0x4b3f5e,
            };
            let paint = rgb(tint);
            let late = f.left.min(0.4) * 2.5;
            let alpha = (0.25 + 0.08 * (self.t * 6.).sin()) * late;
            if f.zone == Zone::Fire {
                self.wildfire(f, late);
                continue;
            }
            if f.zone == Zone::Shock {
                self.discharge(f, late);
            } else if matches!(
                f.zone,
                Zone::Ice | Zone::Poison | Zone::Silence | Zone::Pitch
            ) {
                self.danger(p, r, translucent(paint, 0.48 * late), 0.37);
            }
            let k = r.ceil() as i32;
            for i in -k..=k {
                for j in -k..=k {
                    let phase = (i * 17 + j * 61) as f32 * 0.317;
                    let q = p + Vec2::new(i as f32, j as f32) + circle(phase * 0.91) * 0.24;
                    if !f.contains(self.v, q) {
                        continue;
                    }
                    let point = floor(self.v, q);
                    self.soft(
                        point,
                        Vec3::X * 0.945,
                        Vec3::Z * 0.945,
                        translucent(paint, alpha * 1.12),
                    );
                    if f.zone != Zone::Shock && (i + j) % 3 == 0 {
                        let t = (self.t * 0.77 + phase).rem_euclid(1.);
                        self.glint(
                            point + Vec3::Y * t * 1.34,
                            0.16 * late,
                            translucent(shade(paint, 2.), 1. - t),
                        );
                    }
                }
            }
            if matches!(f.zone, Zone::Silk | Zone::Rune | Zone::Shelter) {
                for i in 0..8 {
                    let a = floor(self.v, p + circle(i as f32 / 8.) * r);
                    let b = if f.zone == Zone::Silk {
                        floor(self.v, p)
                    } else if f.zone == Zone::Shelter {
                        a + Vec3::Y * 1.9
                    } else {
                        floor(self.v, p + circle((i + 3) as f32 / 8.) * r)
                    };
                    self.mesh
                        .taper(a, b, [0.035; 2], 3, translucent(paint, 0.73 * late));
                }
            }
        }
    }
    fn shots(&mut self, sockets: &ordnance::Sockets) {
        for &m in &self.g.missiles {
            if !self.view.visible(m.p()) {
                continue;
            }
            if let Shot::Echo(_) = m.shot {
                self.danger(
                    m.p(),
                    4.7,
                    rgb(if m.guest != self.g.guest {
                        0xff431c
                    } else {
                        0xffcc5a
                    }),
                    m.t,
                );
                continue;
            }
            if let Shot::Fireball(_) = m.shot {
                self.fireball(m, sockets);
                if m.guest != self.g.guest {
                    self.danger(self.g.predicted(m).xz(), 3.86, rgb(0xff4419), m.t);
                }
                continue;
            }
            let tint = match m.shot {
                Shot::Bolt(Item::Tidefork, _) => Tint::Frost,
                Shot::Bolt(Item::Wand, _) => Tint::Magic,
                Shot::Enemy(Strike::Hex, ..) => Tint::Magic,
                Shot::Enemy(Strike::Venom, ..) => Tint::Toxic,
                Shot::Enemy(Strike::Web, ..) => Tint::White,
                Shot::Storm | Shot::Arrow(_, true) => Tint::Frost,
                Shot::Enemy(..) | Shot::Bomb(_) => Tint::Blood,
                Shot::Glass(..) | Shot::Pitch(_) => Tint::Toxic,
                Shot::Oil => Tint::Flame,
                _ => Tint::Gold,
            };
            let paint = rgb(color(tint));
            let q = sockets.shot(m, m.t);
            let path = |u: f32| sockets.shot(m, (m.t - u * 0.123 / m.duration).max(0.));
            let magic = matches!(
                m.shot,
                Shot::Bolt(Item::Wand | Item::Censer, _)
                    | Shot::Enemy(Strike::Web | Strike::Venom | Strike::Hex, ..)
            );
            let arrow = matches!(m.shot, Shot::Arrow(..) | Shot::Enemy(Strike::Arrow, ..));
            let w = if magic {
                0.14
            } else if arrow {
                0.023
            } else {
                0.053
            };
            for i in 0..13 {
                let t = i as f32 / 13.;
                let a = 1. - t;
                let start = path(t);
                let end = path(t + 1. / 13.);
                if start == end {
                    break;
                }
                self.mesh.taper(
                    start,
                    end,
                    [w * a, w * (a - 1. / 13.).max(0.)],
                    6,
                    translucent(shade(paint, 2.4), a * if magic { 0.87 } else { 0.46 }),
                );
                if magic {
                    self.glint(start, 0.43 * a, translucent(shade(paint, 2.7), 0.42 * a));
                    let radius = (q - end).normalize_or_zero().any_orthonormal_pair();
                    let phase = vec2((t * 9. + self.t * 13.).cos(), (t * 9. + self.t * 13.).sin());
                    let d = (radius.0 * phase.x + radius.1 * phase.y) * (0.31 - 0.14 * a);
                    self.mesh.taper(
                        start + d,
                        end + d * 0.9,
                        [0.022 * a, 0.004 * a],
                        4,
                        shade(rgb(0xfff7d8), 3.5),
                    );
                }
            }
            if magic {
                self.glint(q, 0.65, shade(paint, 2.7));
                self.glint(q, 0.27, shade(rgb(0xfffff4), 6.));
            }
            if matches!(m.shot, Shot::Bomb(_)) {
                let fuse = q + ordnance::tumble(m) * Vec3::Z * 0.57;
                self.glint(fuse, 0.29, shade(rgb(0xffb526), 5.2));
                for i in 0..7 {
                    let phase = self.t * 12. + i as f32 * 2.4;
                    let d = ground(circle(phase * 0.186), phase.sin());
                    self.mesh.taper(
                        fuse + d * 0.06,
                        fuse + d * 0.22,
                        [0.022, 0.],
                        4,
                        shade(rgb(0xffda38), 4.),
                    );
                }
            }
            if matches!(m.shot, Shot::Enemy(Strike::Thorns, ..)) {
                self.mesh
                    .taper(path(0.58), q, [0.125, 0.], 7, rgb(0xb53234));
                self.glint(q, 0.25, shade(paint, 2.8));
            }
            if m.lob() {
                let r = match m.shot {
                    Shot::Enemy(strike, ..) => strike.radius(),
                    Shot::Glass(_) => 2.35,
                    Shot::Storm => 2.9,
                    Shot::Pitch(3) => 6.4,
                    Shot::Pitch(_) => 3.2,
                    Shot::Oil => 3.5,
                    Shot::Bomb(_) => 4.6,
                    _ => 1.,
                };
                let impact = self.g.predicted(m).xz();
                if m.guest != self.g.guest
                    || matches!(
                        m.shot,
                        Shot::Enemy(..) | Shot::Bomb(_) | Shot::Storm | Shot::Oil
                    )
                {
                    self.danger(impact, r, rgb(0xff5126), m.t / m.stop);
                }
                self.shadow(m.p(), 0.36, 0.54);
            }
        }
    }
    fn particles(&mut self, sockets: &ordnance::Sockets) {
        for f in self.g.effects() {
            if !self.view.visible(f.p) && !self.view.visible(f.end) {
                continue;
            }
            let t = f.age / f.life;
            let a = 1. - t;
            let r = f.radius;
            let p = floor(self.v, f.p);
            let end = floor(self.v, f.end);
            let paint = rgb(color(f.tint));
            let shade = translucent(paint, a);
            let mut rng =
                Dice(93527 ^ f.p.x.to_bits() as u64 ^ (f.p.y.to_bits() as u64).rotate_left(17));
            match f.effect {
                Effect::Explosion => self.detonate(f, &mut rng),
                Effect::Spray => self.spray(f, &mut rng),
                Effect::Contact(stroke) => self.contact(f, stroke, &mut rng),
                Effect::Launch
                | Effect::Skid
                | Effect::Crater
                | Effect::Splash
                | Effect::Timber
                | Effect::Fracture => self.scatter(f, &mut rng),
                Effect::Cut(step) => self.blade(f, step),
                Effect::Breath(id) => self.breath(
                    f,
                    sockets.jaws.get(&id).copied().unwrap_or(p + Vec3::Y * 2.2),
                    &mut rng,
                ),
                Effect::Gore => self.gore(f, &mut rng),
                Effect::FlameJet => {
                    for i in 0..12 {
                        let u = (t * 1.48 - rng.range(0., 0.58)).clamp(0., 1.);
                        let q = p.lerp(end, u)
                            + ground(rng.offset(0.42) * u, 1.2 - u * 0.8 + 0.28 * (PI * u).sin());
                        let w = r * (0.12 + 0.58 * u) * a.sqrt();
                        let col = if u < 0.42 {
                            0xfff3a3
                        } else if u < 0.76 {
                            0xffae27
                        } else {
                            0xff5026
                        };
                        self.glint(
                            q,
                            w * 1.55,
                            translucent(super::shade(rgb(col), 3.2), a.sqrt()),
                        );
                        self.glint(
                            q + Vec3::Y * w * 0.25,
                            w * 0.83,
                            translucent(rgb(0xfff5b0), a.sqrt()),
                        );
                        if u > 0.23 && i % 2 == 0 {
                            let phase = i as f32 * 1.82 + f.end.x;
                            self.flame(q, phase, w * 3.1);
                        }
                    }
                }
                Effect::Chain => {
                    let from = p + Vec3::Y * 1.26;
                    let to = end + Vec3::Y;
                    self.bolt(from, to, 0.18 * a, translucent(rgb(0x448fff), 0.6 * a));
                    self.bolt(from, to, 0.067 * a, rgb(0xf0ffff));
                    for i in 0..3 {
                        let o = from.lerp(to, (i as f32 + t) / 3.);
                        self.bolt(
                            o,
                            o + ground(rng.offset(1.23), rng.range(-0.48, 1.)),
                            0.043 * a,
                            shade,
                        );
                    }
                    self.star(to, 1.5 * a * a, paint);
                }
                Effect::Nova | Effect::Shatter => self.impact(f, &mut rng),
                Effect::Blink => {
                    for q in [f.p, f.end] {
                        self.glint(floor(self.v, q) + Vec3::Y, 1.42 * a, shade);
                        for i in 0..12 {
                            let d = circle(i as f32 / 12. + t * 0.27);
                            let o = floor(self.v, q + d * (1. - t * 0.82));
                            self.mesh.taper(
                                o,
                                o + Vec3::Y * rng.range(1.7, 3.2),
                                [0.029 * a, 0.003],
                                4,
                                shade,
                            );
                        }
                    }
                    for _ in 0..27 {
                        let u = rng.range(0., 1.);
                        let v = p.lerp(end, u) + ground(rng.offset(0.45), rng.range(0.3, 1.6));
                        self.mesh
                            .taper(v, v + (end - p) * 0.1, [0.024 * a, 0.07 * a], 4, shade);
                    }
                }
                Effect::Splinters => {
                    for i in 0..(r * 10.) as usize {
                        let q = rng.offset(r);
                        let start = p + Vec3::Y * rng.range(0.36, r * 0.95);
                        let stop = floor(self.v, f.p + q);
                        let center = start.lerp(stop, t.sqrt())
                            + Vec3::Y * (PI * t).sin() * rng.range(0.58, 2.6);
                        let dir = Quat::from_rotation_x(t * rng.range(5., 13.))
                            * ground(circle(i as f32 * 0.618), 0.17);
                        let width = rng.range(0.037, 0.21) * a.sqrt();
                        let paint = rgb([0x684236, 0xc29158, 0xae9982, 0xe1cfad, 0x534e52][i % 5]);
                        self.mesh.taper(
                            center - dir * width,
                            center + dir * width * 1.83,
                            [width, width * 0.6],
                            4,
                            paint,
                        );
                    }
                }
                Effect::Revive | Effect::Mason => {
                    self.soft(p, Vec3::X * r, Vec3::Z * r, translucent(paint, a * 0.51));
                    for i in 0..22 {
                        let d = circle(i as f32 / 22. + t * 0.36);
                        let y = t * rng.range(2.1, 4.3);
                        let q = p + ground(d * (r * 0.52 * a), y);
                        self.mesh
                            .taper(q, q + Vec3::Y * 0.65, [0.065 * a, 0.019], 4, shade);
                    }
                    let center = p + Vec3::Y * (1.85 + t * 1.28);
                    for dir in [Vec3::X, Vec3::Y] {
                        self.mesh.taper(
                            center - dir * 0.39,
                            center + dir * 0.39,
                            [0.108; 2],
                            4,
                            shade,
                        );
                    }
                }
                Effect::Sweep => self.sweep(f),
                Effect::Arc => self.bolt(p + Vec3::Y * 13., p, 0.22 * a, paint),
                Effect::Pulse | Effect::Ring => self.impact(f, &mut rng),
                Effect::Dash => self.dash(f, &mut rng),
                Effect::Damage(..) | Effect::Parry => (),
                kind => {
                    let smoke = matches!(kind, Effect::Smoke);
                    let shatter = matches!(kind, Effect::Break);
                    let count = if smoke {
                        3
                    } else if shatter {
                        14
                    } else {
                        8
                    };
                    for _ in 0..count {
                        let dist = if matches!(kind, Effect::Heal) {
                            1.
                        } else {
                            1. - a * a
                        };
                        let up = if matches!(kind, Effect::Heal) {
                            2.6 * t
                        } else if smoke {
                            t * 0.39
                        } else {
                            (t * PI).sin() * rng.range(0.4, 1.84) + 0.62 * a
                        };
                        let pos = p + ground(rng.offset(r) * dist, up + f.height * a);
                        let size = if shatter {
                            0.23
                        } else if smoke {
                            0.17
                        } else {
                            0.089
                        };
                        let s = size * (1. - t * t) * rng.range(0.5, 1.2);
                        if smoke || shatter {
                            self.glint(
                                pos,
                                s * 2.46,
                                translucent(if smoke { rgb(0xe2bb8e) } else { paint }, a * 0.275),
                            );
                        } else {
                            self.glint(pos, s * 1.62, translucent(super::shade(paint, 3.), a));
                            self.mesh.taper(
                                pos,
                                pos + Vec3::Y * s * 1.09,
                                [s * 0.39, 0.],
                                5,
                                shade,
                            );
                        }
                    }
                }
            }
        }
    }
    fn gore(&mut self, f: &Fx, rng: &mut Dice) {
        let d = (f.end - f.p).normalize_or_zero();
        let r = f.radius;
        let fade = ((f.life - f.age) * 1.1).min(1.);
        let colors = match f.tint {
            Tint::White => [0xb6a38b, 0xede1c6, 0xffefdd],
            Tint::Magic => [0x624483, 0x9277ee, 0xc4a5fc],
            Tint::Toxic => [0x344522, 0x738c27, 0xc2df46],
            _ => [0x611425, 0x9c1b2a, 0xe53433],
        };
        let n = if r < 1.2 { 9 } else { 32 };
        for i in 0..n {
            let flight = rng.range(0.21, 0.62);
            let t = (f.age / flight).min(1.);
            let reach = (rng.offset(1.) + d * 0.39) * r;
            let target = floor(self.v, f.p + reach * t.sqrt());
            let height = (1. - t) * (0.88 + f.height) + (PI * t).sin() * rng.range(0.35, 1.47);
            let spot = target + Vec3::Y * height;
            let size = rng.range(0.028, 0.119) * r.min(1.8) * fade;
            let col = translucent(rgb(colors[i % 3]), fade);
            if t < 1. {
                let streak = ground(reach * 0.085, 0.061 - t * 0.18);
                self.mesh
                    .taper(spot, spot + streak, [size * 0.45, size * 0.14], 8, col);
                self.mesh.taper(
                    spot,
                    spot - streak * 0.31,
                    [size * 0.45, size * 0.11],
                    8,
                    col,
                );
                self.glint(
                    spot + Vec3::Y * size * 0.21,
                    size * 0.23,
                    translucent(rgb(colors[2]), 0.83),
                );
            } else if self.v.water(target.xz()) {
                self.dilute(target.xz(), size, col, f.age - flight);
            } else if i % 6 == 0 && n > 10 {
                let along = ground(reach.normalize_or(Vec2::X), 0.) * size;
                let across = along.cross(Vec3::Y);
                let lobe = |j| {
                    let xy = circle(j as f32 / 16.);
                    spot + (along * xy.x + across * xy.y * 0.68)
                        * (0.91 + 0.10 * (j as f32 * 1.7).sin())
                };
                let peak = spot + Vec3::Y * size * 0.47 + along * 0.17;
                for j in 0..16 {
                    let edge = lobe(j);
                    let next = lobe(j + 1);
                    self.mesh.tri(
                        edge,
                        next,
                        peak,
                        shade(col, 0.75 + 0.28 * (j as f32 * 0.4).sin()),
                    );
                }
                self.mesh.taper(
                    peak,
                    peak + along * 0.78 + Vec3::Y * size * 0.15,
                    [size * 0.19, size * 0.09],
                    7,
                    translucent(rgb(0xe0c7a0), fade),
                );
            } else {
                let along = ground(reach.normalize_or(Vec2::X), 0.);
                let across = along.cross(Vec3::Y);
                let outline = |k: usize| {
                    let v = circle(k as f32 / 12.);
                    let lobe = (v.x * 6. + v.y * 4. + i as f32).sin();
                    spot + (along * v.x * (1.11 + reach.length() * 0.21) + across * v.y * 0.66)
                        * size
                        * (0.87 + 0.17 * lobe)
                };
                for k in 0..12 {
                    self.mesh.tri(
                        spot,
                        outline(k),
                        outline(k + 1),
                        translucent(rgb(colors[i % 2]), fade * 0.91),
                    );
                }
                self.soft(
                    spot + along * size * 1.92,
                    along * size * 0.41,
                    across * size * 0.29,
                    col,
                );
            }
        }
        if r > 1.25 {
            let size = r * 0.41 * (f.age * 2.5).min(1.);
            if self.v.water(f.p) {
                self.dilute(f.p, size, rgb(colors[0]), f.age);
                return;
            }
            for i in 0..49 {
                let q = |j: usize| {
                    floor(
                        self.v,
                        f.p + circle(j as f32 / 49.)
                            * size
                            * (0.79
                                + 0.16 * (j as f32 * 0.64).sin()
                                + 0.045 * (j as f32 * 3.9).cos()),
                    )
                };
                let a = q(i);
                let b = q((i + 1) % 49);
                if !self.v.water(a.xz()) && !self.v.water(b.xz()) {
                    self.mesh.tri(
                        floor(self.v, f.p),
                        a,
                        b,
                        translucent(rgb(colors[0]), fade * 0.88),
                    );
                }
            }
        }
    }
}
