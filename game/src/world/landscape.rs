use crate::{
    draw::*,
    sim::{
        Actor, Play, Snapshot, Sort,
        land::{BREAKUP, CUT_PLANES, Damage, IGNITION, LANDING, POND},
    },
    terrain::Tree,
    world::wild::{Crown, PLANTS, Sway},
};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub(crate) struct Facet {
    pub(crate) points: [Vec3; 3],
    pub(crate) cut: bool,
    pub(crate) seed: usize,
}

pub(crate) fn split_slab(faces: &mut Vec<Facet>, normal: Vec3, offset: f32) {
    let distance = |v: Vec3| normal.dot(v) - offset;
    let mut edges = Vec::new();
    let mut next = Vec::with_capacity(faces.len() + 24);
    for &face in faces.iter() {
        let mut polygon = [Vec3::ZERO; 4];
        let mut count = 0;
        let mut edge = [Vec3::ZERO; 2];
        let mut crossings = 0;
        let mut prev = face.points[2];
        for v in face.points {
            let (a, b) = (distance(prev), distance(v));
            if (a > 0.) != (b > 0.) {
                let p = prev.lerp(v, a / (a - b));
                edge[crossings] = p;
                crossings += 1;
                polygon[count] = p;
                count += 1;
            }
            if b <= 0. {
                polygon[count] = v;
                count += 1;
            }
            prev = v;
        }
        if crossings == 2 {
            edges.push(edge);
        }
        for i in 2..count {
            next.push(Facet {
                points: [polygon[0], polygon[i - 1], polygon[i]],
                ..face
            });
        }
    }
    if !edges.is_empty() {
        let center = edges.iter().map(|[a, b]| *a + *b).sum::<Vec3>() / (edges.len() * 2) as f32;
        for (seed, [a, b]) in edges.into_iter().enumerate() {
            next.push(Facet {
                points: [a, center, b],
                cut: true,
                seed,
            });
        }
    }
    *faces = next;
}

#[test]
fn split_preserves_far_vertices_and_seals_the_cut() {
    let [a, b, c, d] = [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X];
    let mut faces = [[a, b, c], [a, c, d], [a, d, b], [d, b, c]]
        .map(|points| Facet {
            points,
            cut: false,
            seed: 0,
        })
        .to_vec();
    split_slab(&mut faces, Vec3::X, 0.5);
    assert!(faces.iter().any(|f| f.points == [d, b, c]));
    assert!(
        faces
            .iter()
            .all(|f| f.points.iter().all(|p| p.x <= 0.50001))
    );
    assert_eq!(faces.iter().filter(|f| f.cut).count(), 3);
    for face in faces.iter().filter(|f| f.cut) {
        assert!(face.points.iter().all(|p| (p.x - 0.5).abs() < 0.00001));
    }
}

impl Frame {
    pub(crate) fn landscape(&mut self, state: &Snapshot) {
        let Some(play) = &state.play else { return };
        let cam = self.cam;
        let reach = cam.width.hypot(cam.width / (cam.ratio * cam.eye.y)) * 0.5;
        if !self.underground && POND.distance(cam.center) < reach + 6. {
            self.pond(state);
        }
        for (i, &a) in state.actors.iter().enumerate() {
            if a.at.distance(cam.center) > reach + 6. || self.covered(a.at, a.lift) {
                continue;
            }
            let damage = play.land.damage.get(i).copied().unwrap_or_default();
            // Fire lights the ground and falling trees reach far, so only resting ones are culled.
            let resting = a.heat <= 0. && damage.heat <= 0. && !(1..BREAKUP).contains(&damage.fall);
            if resting && !self.tree_shows(play, i, &a, 0.) {
                continue;
            }
            if a.kind.rooted() {
                self.stand(i, a, damage, state);
            }
        }
        #[cfg(feature = "native")]
        self.plants(state, play);
        if self.world.stands.len() > 900 {
            let near = self.near(70.);
            let kept = &mut self.kept;
            self.world.stands.retain(|&i, stand| {
                let at = match i.checked_sub(PLANTS) {
                    Some(i) => play.plants.get(i).map(|p| p.at),
                    None => state.actors.get(i).map(|a| a.at),
                };
                let stays = at.is_some_and(&near);
                if !stays {
                    kept.drop(stand.sent.take());
                }
                stays
            });
        }
        for (i, d) in play.land.drops.iter().enumerate() {
            if flat(d.at).distance(cam.center) > reach + 1. {
                continue;
            }
            // Logs and stones know their height. Their shadow falls on the floor below.
            let solid = play.land.solid;
            let low = solid.map_or(0., |s| s.floor(flat(d.at), d.at.y));
            if d.at.y < low - 0.2 || self.covered(flat(d.at), low) {
                continue;
            }
            self.level(low);
            let mut d = d.clone();
            d.at.y -= low;
            if d.wood {
                let axis = pos(circle(d.angle), 0.);
                let a = d.at - axis * 0.38;
                let b = d.at + axis * 0.38;
                let bark = rgb(0x75422d).lerp(rgb(0x251b17), d.heat);
                self.log(a, b, 0.169, 0.126 + rand(i + 30) * 0.027, bark);
                for (end, dir) in [(a, -axis), (b, axis)] {
                    self.log(end, end + dir * 0.008, 0.12, 0.12, rgb(0xf2bd77));
                    self.log(end, end + dir * 0.012, 0.065, 0.065, rgb(0xc47f46));
                }
            } else {
                let first = self.solid.len();
                let tint = rgb(0xb8b5c5).lerp(rgb(0x85342b), d.heat);
                self.look_stone(flat(d.at), 0.24, i, tint * 0.62);
                for face in self.solid[first..].as_chunks_mut::<3>().0 {
                    if face[0].ink[2] == 14. {
                        continue;
                    }
                    let [a, b, c] = [0usize, 1, 2].map(|j| Vec3::from_array(face[j].position));
                    let n = (b - a).cross(c - a).normalize_or_zero();
                    let seam = (0.82 * n.x + 0.68 * n.y).max(0.);
                    let ember = rgb(0xff4711).lerp(rgb(0xffb04c), seam.powi(3).min(1.))
                        * (2.2 * d.heat * seam * crate::spells::blaze::FIRE_ORE);
                    for v in face {
                        let local = flat(Vec3::from_array(v.position)) - flat(d.at);
                        let stone = Vec3::new(v.color[0], v.color[1], v.color[2]);
                        v.color = (stone + ember).extend(1.).to_array();
                        let p = flat(d.at) + circle(d.angle).rotate(local);
                        v.position = pos(p, v.position[1] + d.at.y - 0.18).to_array();
                    }
                }
            }
        }
    }

    /// Whether a tree or boulder can reach the screen, or a screen that is so much larger.
    pub(crate) fn tree_shows(&self, play: &Play, i: usize, a: &Actor, more: f32) -> bool {
        // An ancient tree is twice as tall.
        let big = 1. + f32::from(u8::from(play.land.special.get(&i) == Some(&Sort::Ancient)));
        self.shows(a.at, 3. * big + more, 4.6 * big)
    }

    pub(crate) fn pine(&mut self, a: Actor, key: usize, sway: Sway, damage: Damage) {
        let habit = self.habit(a.at);
        let (tree, g) = (habit.tree, habit.girth);
        let bark = rgb(habit.bark[0])
            .lerp(rgb(habit.bark[1]), rand(key + 9))
            .lerp(rgb(0x211917), damage.charred.sqrt());
        let base = pos(a.at, 0.);
        let collar = pos(a.at, 0.31);
        let cut = pos(a.at, 0.72);
        self.log(base, collar, 0.36 * g, 0.26 * g, bark);
        self.log(collar, cut, 0.261 * g, 0.238 * g, bark);
        self.look_roots(a.at, key, bark, g);
        if a.hp <= 0. {
            let heart = cut + UP * 0.008 + Vec3::X * 0.029;
            let rim = |j: usize| {
                let k = j % 14;
                cut + UP * 0.009
                    + pos(circle(k as f32 * TAU / 14.), 0.) * (0.21 + rand(key + k) * 0.027) * g
            };
            for j in 0..14 {
                let (p, q) = (rim(j), rim(j + 1));
                self.face([p, q, p - UP * 0.012], bark, 1.);
                self.face([p - UP * 0.012, q, q - UP * 0.012], bark, 1.);
                let (u, v) = (heart.lerp(p, 0.64), heart.lerp(q, 0.64));
                let sap =
                    rgb(0xc39060).lerp(rgb(0x3a2419), damage.charred) * (0.8 + rand(key + j) * 0.2);
                let (inner, outer) = (heart.lerp(u, 0.89), heart.lerp(v, 0.89));
                self.face([heart, inner, outer], sap * 0.72, 1.);
                self.face([inner, outer, u], sap * 0.41, 1.);
                self.face([u, v, outer], sap * 0.41, 1.);
                self.face([p, q, u], sap, 1.);
                self.face([u, v, q], sap, 1.);
                if rand(key + j) > 0.65 {
                    let split = p.lerp(q, 0.25);
                    let splinter = p + UP * (0.04 + 0.12 * rand(key + j + 32));
                    self.face([p, split, splinter], bark, 1.);
                    self.face([u, split, splinter], sap, 1.);
                }
            }
            if damage.fall >= LANDING {
                self.pine_debris(a, key, damage.fall - LANDING, damage.charred);
            }
            if damage.fall == 0 || damage.fall >= BREAKUP {
                if damage.heat > 0. {
                    self.pine_fire(cut, cut, key, damage.heat);
                }
                return;
            }
        }
        let (tall, form) = (habit.tall, habit.form);
        let habit = rand(key + 191);
        let scale = (0.86 + rand(key) * 0.28 + 0.18 * habit) * tall;
        let spread = 1.1 + rand(key + 39) * 0.23 - 0.45 * habit;
        let fall = self.ticks(damage.fall.into());
        let t = (fall / LANDING as f32).min(1.);
        let bounce = (fall - LANDING as f32).max(0.);
        let angle = 1.53 * t * t * (0.61 + 0.39 * t)
            - 0.067 * (bounce * 0.43).sin().abs() * (-0.14 * bounce).exp();
        let turn = Quat::from_axis_angle(UP.cross(pos(a.dir, 0.)).normalize_or(Vec3::Z), angle);
        let up = turn * UP;
        let shake = 0.77 * a.flinch * (a.flinch * 39.).sin();
        let lean = circle(key as f32) * (0.08 + rand(key + 64) * 0.21);
        let bend = turn * pos(sway.breeze + a.dir * shake + lean, 0.) * scale;
        let slip = ((t - 0.72) / 0.28).max(0.).powi(2);
        let hinge = cut + pos(a.dir * 0.29, -0.48) * slip;
        let stem = |y: f32| {
            let lift = ((y - 0.71) / 1.39).clamp(0., 1.) * 0.38;
            hinge + up * (0.21 + lift + (y - 0.71) * scale) + bend * (y / 3.).powi(2)
        };
        let notch = stem(0.71);
        self.log(hinge, notch, 0.239 * g, 0.22 * g, bark);
        let middle = stem(2.1);
        let crown = stem(3.68);
        self.log(notch, middle, 0.224 * g, 0.106 * g, bark);
        self.log(middle, crown, 0.11 * g, 0.027 * g, bark);
        let trunk = |y: f32| {
            if y < 2.1 {
                notch.lerp(middle, (y - 0.71) / 1.39)
            } else {
                middle.lerp(crown, (y - 2.1) / 1.58)
            }
        };
        for j in 0..9 {
            let axis = turn * pos(circle(j as f32 * TAU / 9. + key as f32), 0.);
            let w = axis.cross(up) * 0.035 * g;
            let low = hinge + axis * 0.238 * g;
            let mid = notch + axis * 0.225 * g;
            let high = trunk(1.25 + rand(key + j) * 0.59) + axis * 0.132 * g;
            self.face([low, mid - w, mid + w], bark * 0.53, 1.);
            self.face([mid - w, high, mid + w], bark * 0.67, 1.);
        }
        if damage.heat > 0. {
            self.pine_fire(notch, stem(3.22), key, damage.heat);
        }
        let wound = (100. - a.hp - 100. * damage.charred) * 0.0026;
        if wound > 0.001 && damage.fall == 0 {
            let cut_edge = |j: usize| {
                let axis = circle((j as f32 - 4.) * 0.255).rotate(-a.dir);
                let p = cut + pos(axis * 0.258 * g, 0.);
                let lip =
                    cut + pos(axis * 0.243 * g, 0.) + up * wound * 0.25 * (j as f32 - 3.) / 4.;
                let extent = wound * (1. - (j as f32 - 4.).abs() * 0.24);
                (
                    p - up * extent,
                    lip,
                    p + up * extent * (0.81 + 0.44 * rand(key + j)),
                )
            };
            for j in 0..8 {
                let (a, b, c) = cut_edge(j);
                let (d, e, f) = cut_edge(j + 1);
                self.face([a, b, d], rgb(0xa35e32), 1.);
                self.face([d, b, e], rgb(0xa35e32), 1.);
                self.face([b, c, e], rgb(0xf2ba76), 1.);
                self.face([e, c, f], rgb(0xf2ba76), 1.);
            }
            if a.flinch > 0. {
                let age = 0.18 - a.flinch;
                for j in 0..7 {
                    let d = circle(2.7 * (rand(key + j) - 0.5)).rotate(-a.dir);
                    let pt = cut
                        + pos(
                            d * (0.25 + age * (1.5 + rand(key + j))),
                            age * (rand(key + j + 9) * 3. - 5. * age),
                        );
                    let w = pos(d.perp(), 0.) * 0.031;
                    self.face(
                        [pt - w, pt + w, pt + pos(d * 0.09, 0.048)],
                        rgb(0xdc9d5b),
                        1.,
                    );
                }
            }
        }
        if tree == Tree::Gold {
            self.birch_marks(&trunk, base, key, damage.charred);
        }
        let shape = Crown {
            key,
            stem: &stem,
            trunk: &trunk,
            turn,
            scale,
            spread,
            habit,
            bounce,
            charred: damage.charred,
            chill: a.chill,
            bark,
            gust: sway.gust,
        };
        if tree == Tree::Pine {
            self.look_crown(shape);
        } else {
            self.leaf_crown(shape, tree, form);
        }
    }

    fn pine_fire(&mut self, low: Vec3, high: Vec3, key: usize, heat: f32) {
        let flame = ((heat - IGNITION) / (1. - IGNITION)).clamp(0., 1.);
        let peak = low.lerp(high, flame);
        self.fire_glow(
            flat(low),
            flat(peak),
            rgb(0xff6a1b) * heat * 0.78,
            1.1 + heat,
        );
        self.blaze_pine(low, peak, key, heat, flame);
    }

    fn pine_debris(&mut self, a: Actor, key: usize, age: u16, charred: f32) {
        let time = self.ticks(age.into()) / 60.;
        let needles = match self.habit(a.at).tree {
            Tree::Pine => rgb(0x36584c),
            Tree::Gold => rgb(0xa87a30),
            _ => rgb(0x4c5f38),
        };
        let needles = needles.lerp(rgb(0x2e2422), charred);
        for i in 0..8 {
            let k = key + i * 47;
            let side = if i % 2 == 0 { 1. } else { -1. };
            let out = a.dir.perp() * side;
            let t = (time - rand(k) * 0.13).clamp(0., 0.58);
            let spread = 1. - (1. - t / 0.58).powi(3);
            let reach = 1.6 + rand(k + 3) * 2.32;
            let drift = (0.2 + 0.72 * rand(k + 8)) * spread;
            let height = (0.23 + t * (1.13 + rand(k + 9) - t * 5.5)).max(0.046);
            let base = pos(a.at + a.dir * (reach + spread * 0.22) + out * drift, height);
            let axis = circle(side * (rand(k + 4) * 2.2 - 1.1 + spread)).rotate(out);
            let branch = pos(axis * (0.38 + rand(k + 11) * 0.47), height * (1. - spread));
            let w = pos(axis.perp(), 0.) * 0.032;
            self.face([base - w, base + w, base + branch], rgb(0x855032), 1.);
            for j in 0..4 {
                let part = j as f32 * 0.17;
                let root = base + branch * part;
                let tip = root + branch * (0.56 - part * 0.33);
                let fork = root
                    + branch * 0.35
                    + w * if j % 2 == 0 { 5. } else { -5. }
                    + UP * (0.043 + rand(k + j) * 0.09);
                self.face([root, tip, fork], needles * (0.7 + rand(k + j) * 0.47), 1.);
                self.shadow([root, tip, fork]);
            }
        }
        if time >= 0.78 {
            return;
        }
        for i in 0..24 {
            let k = key + i * 19;
            let reach = 0.55 + rand(k + 1) * 3.35;
            let d = circle(TAU * rand(k));
            let height = 0.18 + time * (0.93 + 2.1 * rand(k + 9) - time * 5.);
            if height <= 0. {
                continue;
            }
            let at = pos(a.at + a.dir * reach + d * (0.2 + 1.52 * time), height);
            let axis = pos(d, (time * 10. + k as f32).sin()) * 0.17;
            let w = pos(d.perp(), 0.) * 0.054;
            let c = if i % 3 == 0 { rgb(0xb88750) } else { needles };
            self.face([at - w, at + w, at + axis], c, 1.);
            if i % 5 == 0 {
                let size = 0.28 + time * 0.85;
                self.card(
                    at,
                    self.cam.right * size,
                    self.cam.up * size,
                    color(0x79543a, (0.8 - time).max(0.)),
                    37.,
                    k as f32,
                );
            }
        }
    }

    /// Cut a carved block where it was mined, then draw it.
    pub(crate) fn finish_slab(
        &mut self,
        mut facets: Vec<Facet>,
        size: Vec3,
        tint: Vec3,
        rock: Actor,
        cuts: [Vec2; 3],
    ) {
        for (j, cut) in cuts.into_iter().enumerate() {
            if cut == Vec2::ZERO {
                break;
            }
            let (slope, offset) = CUT_PLANES[j];
            split_slab(&mut facets, pos(cut, slope), cut.dot(rock.at) + offset);
        }
        for Facet {
            points: face,
            cut,
            seed,
        } in facets
        {
            let [p, q, r] = face;
            if cut {
                let heat = rock.heat.clamp(0., 1.);
                let c = rgb(0x969098).lerp(rgb(0xf44717) * 1.34, heat);
                self.solid.extend(face.map(|v| {
                    let grain = (v.x * 11.4 + v.y * 5.3 - v.z * 7.3).cos();
                    let shade = 0.45 + 0.18 * grain + 0.3 * rand(seed);
                    Vertex::new(v, (c * shade).extend(1.), 1., 0., 0., 0.)
                }));
                self.shadow(face);
                if heat > 0. {
                    continue;
                }
                let edge = [p, p.lerp(q, 0.052), r].map(|v| v + self.cam.eye * 0.004);
                self.face(edge, rgb(0x493947), 1.);
                continue;
            }
            let shade = 0.86 * (0.9 + 0.14 * rand(seed));
            self.solid.extend(face.map(|v| {
                let height = (v.y / size.y).clamp(0., 1.);
                let c = tint * shade * (0.52 + 0.55 * height);
                Vertex::new(v, c.extend(1.), 1., 0., 0., 0.)
            }));
            // The lit side already casts the whole outline.
            if self.faces_light(face) {
                self.shadow(face);
            }
        }
    }

    fn shale(&mut self, at: Vec2, size: f32, key: usize, tint: Vec3) {
        self.cobble(pos(at, 0.), size, size * (0.5 + 0.4 * rand(key)), key, tint);
    }

    pub(crate) fn boulder(&mut self, a: Actor, key: usize, damage: Damage) {
        let hot = a.heat.clamp(0., 1.);
        let stone = rgb(0x656977)
            .lerp(rgb(0x827b70), rand(key))
            .lerp(
                rgb(match crate::terrain::TERRAIN.flora(a.at) {
                    crate::terrain::Area::Tundra => 0x8ea3b4,
                    crate::terrain::Area::Swamp => 0x56603f,
                    crate::terrain::Area::Haunted => 0x434a60,
                    crate::terrain::Area::Meadows => 0x8d8368,
                    _ => 0x656977,
                }),
                if self.world.wide { 0.45 } else { 0. },
            )
            .lerp(rgb(0x9ccffe), a.chill.min(1.));
        if a.hp <= 0. {
            for j in 0..7 {
                self.shale(
                    a.at + circle(j as f32 * 2.4) * rand(key + j) * 0.66,
                    0.12 + 0.18 * rand(key + 9 * j),
                    key + j,
                    stone * 0.45 + rgb(0xff681b) * hot,
                );
            }
            return;
        }
        let cuts = damage.cuts;
        let damage = (100. - a.hp) * 0.01;
        for j in 0..5 {
            let d = circle(key as f32 + j as f32 * 0.49);
            self.shale(
                a.at + d * (0.83 + rand(key + j) * 0.32),
                0.09 + rand(key + 22 + j) * 0.23,
                key + j,
                stone * 0.79,
            );
        }
        let first = self.solid.len();
        let mineral = stone.lerp(rgb(0x713733), hot * 0.24);
        self.look_boulder(a, key, mineral, cuts);
        if hot > 0. {
            let face = a.at - a.dir * (0.87 - damage * 0.74);
            self.fire_glow(face, face, rgb(0xff520f) * hot * 0.91, 1.68);
            self.blaze_stone(
                first,
                pos(a.at - a.dir * 0.8, 0.75),
                hot * (0.5 + 0.5 * damage),
            );
        }
        if damage <= 0. || hot >= 1. {
            return;
        }
        // Follow the stone's actual facets so that fracture lines stay on the surface.
        for i in (first..self.solid.len()).step_by(3) {
            if self.solid[i].ink[2] != 1. {
                continue;
            }
            let [u, v, w] = [i, i + 1, i + 2]
                .map(|j| Vec3::from_array(self.solid[j].position) + self.cam.eye * 0.004);
            if (flat((u + v + w) / 3.) - a.at).dot(a.dir) > damage * 0.9 - 0.33 {
                continue;
            }
            let fleck = rand(key + (i - first));
            if fleck > 0.27 + damage * 0.54 {
                continue;
            }
            let c = rgb(0x3c3642);
            let bend = u.lerp(v, 0.36 + fleck * 0.28).lerp(w, 0.12 + 0.18 * fleck);
            let wide = bend.lerp(w, (0.024 + damage * 0.043) * (1. - hot));
            self.face([u, bend, wide], c, 1.);
            self.face([bend, v, wide], c, 1.);
            if fleck < 0.32 {
                self.face([wide, wide.lerp(u, 0.064), bend.lerp(w, 0.45)], c, 1.);
            }
        }
    }
}
