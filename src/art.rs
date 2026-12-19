use crate::{
    app::{Session, View},
    game::{Game, Phase},
    siege::Family,
};
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
    render::view::Hdr,
};
use std::collections::HashMap;

mod effects;
mod geometry;
mod land;
mod lens;
mod ordnance;
mod props;
mod rig;
mod rubble;
mod silhouette;
mod weather;
use geometry::*;
pub(crate) use weather::Sky;

pub struct Art;

impl Plugin for Art {
    fn build(&self, app: &mut App) {
        app.add_plugins((lens::Optics, silhouette::Backlight))
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .init_resource::<ordnance::Sockets>()
            .insert_resource(ClearColor(Color::srgb_u8(99, 135, 154)))
            .add_systems(Startup, (setup, rig::setup))
            .add_systems(
                Update,
                (
                    land::landscape,
                    props::models.after(rig::draw),
                    rig::draw,
                    effects::draw.after(rig::draw),
                    effects::lights.after(rig::draw),
                    weather::daylight,
                )
                    .after(crate::app::camera),
            );
    }
}

struct Part {
    name: String,
    pivot: Transform,
    mesh: Handle<Mesh>,
    fracture: Vec<rubble::Piece>,
}
#[derive(Resource)]
struct Library {
    models: HashMap<&'static str, Vec<Part>>,
    matte: Handle<StandardMaterial>,
    terrain: Handle<StandardMaterial>,
    actor: Handle<StandardMaterial>,
    keeper: Handle<StandardMaterial>,
    cutaway: Handle<StandardMaterial>,
    flash: Handle<StandardMaterial>,
    effects: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
}

fn load_model(name: &str, bytes: &[u8], meshes: &mut Assets<Mesh>) -> Vec<Part> {
    let glb = gltf::Gltf::from_slice(bytes).unwrap();
    let data = glb.blob.as_deref().unwrap();
    glb.nodes()
        .map(|node| {
            let (pos, rot, scale) = node.transform().decomposed();
            let pivot = Transform {
                translation: pos.into(),
                rotation: Quat::from_array(rot),
                scale: scale.into(),
            };
            let geometry = Geometry::gltf(node.mesh().unwrap(), data, false);
            Part {
                name: node.name().unwrap().to_string(),
                pivot,
                fracture: rubble::fracture(name, &geometry, meshes),
                mesh: meshes.add(geometry.finish()),
            }
        })
        .collect()
}

fn setup(
    mut cmds: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut models = HashMap::new();
    macro_rules! add {
        ($dir:literal, $($name:literal),+) => {
            $(models.insert($name,load_model($name,include_bytes!(concat!("../assets/", $dir, "/", $name, ".glb")),
                &mut meshes));)+
        };
    }
    add!("actors", "merchant");
    add!(
        "flora", "pine", "spruce", "oak", "pear", "char", "lupine", "bush", "fern"
    );
    add!(
        "village",
        "castle",
        "shrine",
        "stall",
        "cottage",
        "inn",
        "smithy",
        "ruin",
        "mill",
        "banner",
        "ward",
        "pot",
        "broken",
        "chest",
        "open",
        "sack",
        "coin",
        "fence",
        "cart",
        "barrel",
        "crate",
        "lamp",
        "castle_hit",
        "castle_ruin",
        "wreck"
    );
    let matte = StandardMaterial {
        perceptual_roughness: 0.95,
        reflectance: 0.14,
        ..default()
    };
    let bridge = land::bridge();
    models.insert(
        "bridge",
        vec![Part {
            name: "deck".into(),
            pivot: Transform::IDENTITY,
            fracture: rubble::fracture("bridge", &bridge, &mut meshes),
            mesh: meshes.add(bridge.finish()),
        }],
    );
    ordnance::load(&mut models, &mut meshes);
    cmds.insert_resource(Library {
        models,
        metal: materials.add(StandardMaterial {
            perceptual_roughness: 0.34,
            metallic: 0.23,
            reflectance: 0.57,
            cull_mode: None,
            ..default()
        }),
        actor: materials.add(StandardMaterial {
            perceptual_roughness: 0.56,
            reflectance: 0.4,
            ..default()
        }),
        keeper: materials.add(StandardMaterial {
            base_color: Color::linear_rgb(1.27, 1.24, 1.19),
            emissive: LinearRgba::rgb(0.008, 0.006, 0.004),
            perceptual_roughness: 0.51,
            reflectance: 0.46,
            ..default()
        }),
        matte: materials.add(matte.clone()),
        terrain: materials.add(StandardMaterial {
            base_color_texture: Some(images.add(land::grain())),
            ..matte.clone()
        }),
        cutaway: materials.add(StandardMaterial {
            base_color: Color::srgba(1., 1., 1., 0.14),
            alpha_mode: AlphaMode::Blend,
            ..matte.clone()
        }),
        flash: materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(0.22, 0.043, 0.019),
            ..matte
        }),
        effects: materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            unlit: true,
            ..default()
        }),
    });
    cmds.spawn((
        lens::camera(),
        lens::Lens::default(),
        Projection::Orthographic(OrthographicProjection::default_3d()),
        Hdr,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.135,
            prefilter: BloomPrefilter {
                threshold: 1.19,
                threshold_softness: 0.38,
            },
            ..Bloom::NATURAL
        },
        Msaa::Sample4,
        Transform::from_xyz(0., 35., 27.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    cmds.insert_resource(GlobalAmbientLight {
        color: Color::srgb_u8(214, 225, 255),
        brightness: 1260.,
        ..default()
    });
    cmds.spawn((
        DirectionalLight {
            color: Color::srgb_u8(255, 233, 205),
            illuminance: 3650.,
            shadows_enabled: true,
            soft_shadow_size: Some(1.7),
            shadow_depth_bias: 0.018,
            shadow_normal_bias: 1.08,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 24.,
            maximum_distance: 78.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-5.4, 6.1, 2.2).looking_at(Vec3::ZERO, Vec3::Y),
        Sun,
    ));
    cmds.spawn((
        DirectionalLight {
            color: Color::srgb_u8(170, 209, 255),
            illuminance: 1580.,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.8, 1.4, -6.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[derive(Component)]
struct Sun;
