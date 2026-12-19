mod bind;
mod motion;
mod ragdoll;

use super::*;
use crate::{
    app::Screen,
    game::{Effect, Fallen, Hero, KeeperId, MAX_PLAYERS, SWING_TIME, Stroke, VAULT_TIME, roof},
    gear::{Item, Kit, Slot},
    siege::Enemy,
    valley::ground,
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
};
use bind::*;
use motion::Motion;
use ragdoll::Ragdoll;
use silhouette::Silhouette;

#[cfg(test)]
fn test_rig(name: &str) -> Skeleton {
    let path = format!("{}/assets/actors/{name}.glb", env!("CARGO_MANIFEST_DIR"));
    let glb = gltf::Gltf::open(path).unwrap();
    let nodes = glb
        .nodes()
        .map(|n| (n.name().unwrap(), Vec3::from(n.transform().decomposed().0)))
        .collect();
    Skeleton::build(name, &nodes)
}

#[derive(Default, Resource)]
pub(super) struct Outfits {
    rigs: HashMap<&'static str, (Skeleton, Handle<SkinnedMeshInverseBindposes>)>,
    bodies: HashMap<&'static str, Handle<Mesh>>,
    wings: HashMap<&'static str, Handle<Mesh>>,
    silhouettes: [Handle<Silhouette>; MAX_PLAYERS],
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut silhouettes: ResMut<Assets<Silhouette>>,
) {
    let mut wardrobe = Outfits {
        silhouettes: [
            LinearRgba::rgb(1.5, 0.68, 0.19),
            LinearRgba::rgb(0.19, 1.16, 1.38),
            LinearRgba::rgb(1.05, 0.45, 1.5),
        ]
        .map(|color| silhouettes.add(Silhouette { color })),
        ..default()
    };
    macro_rules! actor {
        ($name:literal,$file:literal) => {
            bind::load(
                $name,
                include_bytes!(concat!("../../assets/actors/", $file, ".glb")),
                &mut wardrobe,
                &mut meshes,
                &mut binds,
            )
        };
    }
    macro_rules! actors {
        ($($name:literal),+) => {$(actor!($name,$name);)+};
    }
    actors!(
        "keeper",
        "scholar",
        "apothecary",
        "coat",
        "jack",
        "mail",
        "steel",
        "shield",
        "pilgrim",
        "sword",
        "greatsword",
        "tidefork",
        "moonspool",
        "cinderheart",
        "flask",
        "wand",
        "hammer",
        "censer",
        "goblin",
        "skeleton",
        "zombie",
        "demon",
        "vampire",
        "ghost",
        "dragon",
        "spider",
        "troll",
        "scorpion",
        "serpent",
        "wyvern",
        "sapper",
        "plague",
        "pikeman",
        "cinder",
        "frost",
        "countess",
        "thief",
        "stoneback",
        "adder",
        "brood",
        "sandstalker",
        "barbtail"
    );
    actor!("keeper_guest", "keeper");
    actor!("scholar_guest", "scholar");
    actor!("apothecary_guest", "apothecary");
    actor!("keeper_violet", "keeper");
    actor!("scholar_violet", "scholar");
    actor!("apothecary_violet", "apothecary");
    commands.insert_resource(wardrobe);
}

enum Actor<'a> {
    Keeper {
        h: &'a Hero,
        kit: &'a Kit,
        at: Vec2,
        yaw: f32,
        player: KeeperId,
        display: bool,
        preview: Option<Item>,
    },
    Mob(&'a Enemy),
    Body(&'a Fallen),
}

impl Actor<'_> {
    fn id(&self) -> u64 {
        match self {
            Self::Keeper { player, .. } => *player as u64,
            Self::Mob(e) => MAX_PLAYERS as u64 + u64::from(e.id),
            Self::Body(b) => MAX_PLAYERS as u64 + u64::from(b.id),
        }
    }
    fn outfit(&self) -> [Option<&'static str>; 4] {
        let mut models = [None; 4];
        models[0] = Some(match self {
            Self::Keeper {
                kit,
                player,
                preview,
                ..
            } => {
                let outfit = |slot, current| {
                    preview
                        .filter(|i| i.slot() == Some(slot))
                        .or(current)
                        .map(Item::model)
                };
                models[1] = outfit(Slot::Suit, Some(kit.armour));
                models[2] = outfit(Slot::Weapon, Some(kit.weapon));
                models[3] = outfit(Slot::Guard, kit.shield);
                match player {
                    1 => {
                        ["keeper_guest", "apothecary_guest", "scholar_guest"][kit.calling as usize]
                    }
                    2 => ["keeper_violet", "apothecary_violet", "scholar_violet"]
                        [kit.calling as usize],
                    _ => kit.calling.model(),
                }
            }
            Self::Mob(e) => e.family.model(e.alt),
            Self::Body(e) => e.family.model(e.alt),
        });
        models
    }
    fn parts<'a>(&self, lib: &'a Library, hero: Vec2) -> [&'a Handle<StandardMaterial>; 2] {
        let bright = match self {
            Self::Keeper { h, display, .. } => !*display && !h.down && h.recoil() > 0.12,
            Self::Mob(e) => (Enemy::REACTION - 0.05..=Enemy::REACTION).contains(&e.flash),
            Self::Body(_) => false,
        };
        let hidden = match self {
            Self::Mob(e) => {
                let d = e.p - hero;
                d.y > -e.radius() && d.y < 2.6 * e.scale() && d.x.abs() < 2.8 * e.scale()
            }
            Self::Body(b) => b.p.distance(hero) < 2.6 * b.scale,
            _ => false,
        };
        let solid = if bright {
            &lib.flash
        } else if matches!(self, Self::Keeper { display: false, .. }) {
            &lib.keeper
        } else {
            &lib.actor
        };
        [solid, if hidden { &lib.cutaway } else { solid }]
    }
    fn fall(&self) -> Option<(Vec2, Option<Vec2>, f32)> {
        match self {
            Self::Body(b) => Some((b.impulse, None, ((b.age - 5.5) / 1.5).clamp(0., 1.))),
            Self::Keeper {
                h, display: false, ..
            } if h.collapsed() => Some((-h.face * 1.65, Some(h.p), 0.)),
            _ => None,
        }
    }
}

struct Puppet {
    models: [Option<&'static str>; 4],
    joints: Vec<Entity>,
    surface: Vec<(Entity, usize)>,
    pose: Vec<Transform>,
    motion: Motion,
    ragdoll: Option<Ragdoll>,
    rising: f32,
    visible: bool,
    flash: Vec<Handle<StandardMaterial>>,
}

impl Puppet {
    fn sockets(&self, rig: &Skeleton, actor: &Actor, out: &mut ordnance::Sockets) {
        if rig.dragon()
            && let Actor::Mob(e) = actor
        {
            let scale = rig.unit / 1.48;
            let upper = self.pose[HEAD].transform_point(vec3(0., -0.04, 1.27) * scale);
            let lower = self.pose[JAW].transform_point(vec3(0., -0.15, 1.05) * scale);
            out.jaws.insert(e.id, upper.lerp(lower, 0.38));
        }
        let Some(j) = rig.arms[RIGHT] else { return };
        let wrist = self.pose[j + 2];
        let human = rig.family.is_none();
        let mut grip = wrist;
        if human {
            for hip in rig.legs.into_iter().flatten() {
                out.feet
                    .push(self.pose[hip + 2].transform_point(vec3(0., -0.1, 0.059)));
            }
            grip.translation = wrist.transform_point(vec3(-0.004, -0.03, 0.09));
            out.grips[actor.id() as usize] = Some(grip);
        }
        if self.models[2] == Some("moonspool") || self.models[0] == Some("skeleton") {
            out.bows.push(ordnance::Bow {
                grip,
                hostile: !human,
                draw: if self.ragdoll.is_none() {
                    self.motion.draw
                } else {
                    0.
                },
                nocked: self.motion.nocked && self.ragdoll.is_none(),
            });
        }
    }
    fn shield(&self, rig: &Skeleton, hand: Transform) -> Transform {
        let Some(left) = rig.arms[LEFT] else {
            return hand;
        };
        let palm = vec3(0.358, 1.056, 0.326) - rig.p(left + 3);
        let pack =
            self.pose[CHEST].mul_transform(Transform::from_xyz(0., -0.159, -0.194).with_rotation(
                Quat::from_euler(EulerRot::YXZ, std::f32::consts::PI - 0.36, 0.26, 0.13),
            ));
        let t = self.motion.blocking;
        let mut tr = pack;
        tr.rotation = pack.rotation.slerp(hand.rotation, t);
        let offset =
            self.pose[CHEST].rotation * Vec3::X * (0.62 * (std::f32::consts::PI * t).sin());
        tr.translation = pack.translation.lerp(hand.transform_point(palm), t) + offset
            - tr.rotation * (palm * tr.scale);
        tr
    }
    fn new(name: &'static str, skeleton: &Skeleton, cmds: &mut Commands) -> Self {
        let joints = (0..skeleton.size())
            .map(|_| cmds.spawn((JointPose, Transform::IDENTITY)).id())
            .collect();
        Self {
            joints,
            models: [Some(name), None, None, None],
            surface: Vec::new(),
            pose: vec![],
            motion: Motion::default(),
            ragdoll: None,
            rising: 0.,
            visible: true,
            flash: Vec::new(),
        }
    }
    fn clear(&mut self, cmds: &mut Commands) {
        for (id, _) in self.surface.drain(..) {
            cmds.entity(id).despawn();
        }
        for id in self.joints.drain(..) {
            cmds.entity(id).despawn();
        }
    }
    fn dress(
        &mut self,
        models: [Option<&'static str>; 4],
        wardrobe: &Outfits,
        materials: [&Handle<StandardMaterial>; 2],
        silhouette: Option<&Handle<Silhouette>>,
        cmds: &mut Commands,
    ) {
        let name = models[0].unwrap();
        if self.models != models || self.surface.is_empty() {
            for (e, _) in self.surface.drain(..) {
                cmds.entity(e).despawn();
            }
            self.models = models;
            let shapes = models
                .into_iter()
                .flatten()
                .map(|n| (&wardrobe.bodies[n], 0))
                .chain(wardrobe.wings.get(name).map(|mesh| (mesh, 1)));
            for (layer, (mesh, i)) in shapes.enumerate() {
                let skin = SkinnedMesh {
                    inverse_bindposes: wardrobe.rigs[name].1.clone(),
                    joints: self.joints.clone(),
                };
                let id = cmds
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(materials[i].clone()),
                        skin.clone(),
                        NoFrustumCulling,
                    ))
                    .id();
                if layer < 2
                    && let Some(mat) = silhouette
                {
                    cmds.entity(id).with_child((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        skin,
                        NoFrustumCulling,
                    ));
                }
                self.surface.push((id, i));
            }
        } else {
            for &(id, i) in &self.surface {
                if self.flash[i] != *materials[i] {
                    cmds.entity(id).insert(MeshMaterial3d(materials[i].clone()));
                }
            }
        }
        self.flash.clear();
        self.flash.extend(materials.into_iter().cloned());
    }
    fn animate(&mut self, rig: &Skeleton, actor: &Actor, g: &Game, t: f32, dt: f32) {
        if let Some((force, anchor, sink)) = actor.fall() {
            if self.pose.is_empty() {
                self.pose = self.motion.animate(rig, actor, g, t, dt);
            }
            if let Actor::Body(b) = actor
                && b.age < 0.
            {
                return;
            }
            let lag = if self.ragdoll.is_none()
                && let Actor::Body(b) = actor
            {
                (b.age - dt).clamp(0., 2.)
            } else {
                0.
            };
            let fall = self.ragdoll.get_or_insert_with(|| {
                Ragdoll::drop(rig, &self.pose, force, anchor, actor.id() as u32)
            });
            if lag > 0. {
                fall.advance(lag, rig, g, &mut self.pose, 0.);
            }
            for f in g.effects() {
                if matches!(
                    f.effect,
                    Effect::Shatter | Effect::Explosion | Effect::Crater
                ) && g.phase != Phase::Fallen
                    && f.age < dt
                {
                    fall.shock(g.valley.at(f.p), f.radius * 1.35);
                }
            }
            fall.advance(dt, rig, g, &mut self.pose, sink);
            if let Actor::Keeper { kit, .. } = actor {
                let wrist = &mut self.pose[rig.arms[RIGHT].unwrap() + 2];
                let axis = if kit.weapon == Item::Moonspool {
                    Vec3::Y
                } else {
                    vec3(-0.45, 0.59, 0.67).normalize()
                };
                let tip = wrist.rotation * axis;
                let target = ground(tip.xz().normalize_or(Vec2::X), -0.04).normalize();
                let height = wrist.translation.y - g.valley.floor(wrist.translation.xz());
                let settle = (1. - (height - 0.12) * 2.2).clamp(0., 1.);
                wrist.rotation =
                    Quat::IDENTITY.slerp(motion::arc(tip, target), settle) * wrist.rotation;
            }
        } else {
            if self.ragdoll.take().is_some() {
                self.rising = 0.33;
            }
            let mut next = self.motion.animate(rig, actor, g, t, dt);
            if self.rising > 0. {
                let w = (dt / self.rising).min(1.);
                for (joint, prev) in next.iter_mut().zip(&self.pose) {
                    joint.translation = prev.translation.lerp(joint.translation, w);
                    joint.rotation = prev.rotation.slerp(joint.rotation, w);
                }
                self.rising -= dt;
            }
            self.pose = next;
        }
    }
}

#[derive(Component)]
pub(super) struct JointPose;
#[derive(Default)]
pub(super) struct Cast {
    puppets: HashMap<u64, Puppet>,
    last: f32,
    seed: u64,
    title: bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut cmds: Commands,
    mut cast: Local<Cast>,
    mut sockets: ResMut<ordnance::Sockets>,
    mut joints: Query<&mut Transform, With<JointPose>>,
    wardrobe: Res<Outfits>,
    lib: Res<Library>,
    g: Res<Game>,
    s: Res<Session>,
    view: Res<View>,
    time: Res<Time>,
) {
    let preview = matches!(s.screen, Screen::Shop | Screen::Gear);
    let title = s.title();
    let t = if title || preview || g.phase == Phase::Fallen {
        s.clock
    } else {
        g.time
    };
    let dt = if title || preview || g.phase == Phase::Fallen {
        time.delta_secs().min(0.08)
    } else {
        (g.time - cast.last).clamp(0., 0.2)
    };
    if cast.seed != g.valley.seed || cast.title != title || g.time < cast.last {
        for (_, mut old) in cast.puppets.drain() {
            old.clear(&mut cmds);
        }
    }
    cast.seed = g.valley.seed;
    cast.last = g.time;
    cast.title = title;
    for old in cast.puppets.values_mut() {
        old.visible = false;
    }
    let facing = |h: &Hero| h.face.x.atan2(h.face.y);
    let mut actors = vec![Actor::Keeper {
        h: &g.hero,
        kit: &g.kit,
        at: s.keeper_position(&g),
        player: g.player,
        display: preview || title,
        preview: s.preview,
        yaw: if preview {
            s.turntable
        } else if title {
            0.15
        } else {
            facing(&g.hero)
        },
    }];
    if !preview {
        for a in g
            .partners
            .iter()
            .filter(|a| view.visible(a.hero.p) || a.hero.down)
        {
            actors.push(Actor::Keeper {
                h: &a.hero,
                kit: &a.kit,
                at: a.hero.p,
                player: a.id,
                display: false,
                preview: None,
                yaw: facing(&a.hero),
            });
        }
        actors.extend(
            g.enemies
                .iter()
                .filter(|e| view.visible(e.p))
                .map(Actor::Mob),
        );
        actors.extend(
            g.fallen
                .iter()
                .filter(|b| view.visible(b.p) || cast.puppets.contains_key(&Actor::Body(b).id()))
                .map(Actor::Body),
        );
    }
    sockets.bows.clear();
    sockets.feet.clear();
    sockets.jaws.clear();
    sockets.grips = [None; MAX_PLAYERS];
    for actor in actors {
        let models = actor.outfit();
        let name = models[0].unwrap();
        let rig = &wardrobe.rigs[name].0;
        let puppet = cast
            .puppets
            .entry(if preview { u64::MAX } else { actor.id() })
            .or_insert_with(|| Puppet::new(name, rig, &mut cmds));
        if puppet.models[0] != Some(name) {
            puppet.clear(&mut cmds);
            *puppet = Puppet::new(name, rig, &mut cmds);
        }
        puppet.visible = true;
        let shadow = match actor {
            Actor::Keeper {
                display: false,
                player,
                ..
            } => Some(&wardrobe.silhouettes[player]),
            _ => None,
        };
        puppet.dress(
            models,
            &wardrobe,
            actor.parts(&lib, g.hero.p),
            shadow,
            &mut cmds,
        );
        puppet.animate(rig, &actor, &g, t, dt);
        puppet.sockets(rig, &actor, &mut sockets);
        let bow = models[2] == Some("moonspool");
        for (i, (&entity, &joint)) in puppet.joints.iter().zip(&puppet.pose).enumerate() {
            let joint = if bow && rig.arms[LEFT].is_some_and(|j| i == j + 3) {
                puppet.shield(rig, joint)
            } else {
                joint
            };
            if let Ok(mut tr) = joints.get_mut(entity) {
                tr.set_if_neq(joint);
            } else {
                cmds.entity(entity).insert(joint);
            }
        }
    }
    cast.puppets.retain(|_, p| {
        if !p.visible {
            if preview {
                for (entity, _) in p.surface.drain(..) {
                    cmds.entity(entity).despawn();
                }
                return true;
            }
            p.clear(&mut cmds);
        }
        p.visible
    });
}
