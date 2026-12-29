//! Trees, ground and other fixed pieces of the world, each uploaded once. The graphics card bends them.
use super::*;
use bellward_effects::{Air, Rooted};
use bevy::platform::collections::HashMap;

const GROWN: Handle<Shader> = uuid_handle!("5b0f7a52-6a0e-4a83-9a0c-0f6a3c1d7e21");
const BEND: MeshVertexAttribute =
    MeshVertexAttribute::new("Bend", 7719110, VertexFormat::Float32x4);

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Grown {
    #[storage(0, read_only)]
    data: Handle<ShaderBuffer>,
    #[storage(3, read_only)]
    sky: Handle<ShaderBuffer>,
    #[texture(4)]
    moon: Handle<Image>,
    #[texture(5, sample_type = "float", filterable = false)]
    ground: Handle<Image>,
}
impl Material for Grown {
    fn vertex_shader() -> ShaderRef {
        GROWN.into()
    }
    fn fragment_shader() -> ShaderRef {
        GROWN.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        desc: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        desc.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(1),
            STROKE.at_shader_location(2),
            BEND.at_shader_location(3),
        ])?];
        desc.primitive.cull_mode = None;
        Ok(())
    }
}
/// ink.wgsl with a vertex stage that sways. It repeats `Frame::grow` and `Frame::stand`.
fn shader() -> String {
    let text = ink()
        .replace(
            "row: array<vec4f, 28>,",
            "row: array<vec4f, 28>, people: array<vec4f, 8>, air: vec4f, wind: array<vec2f, 16384>,",
        )
        .replace("var<uniform> scene", "var<storage, read> scene");
    let from = text.find("@vertex").expect("vertex in ink.wgsl");
    let to = text.find("fn spill(").expect("spill in ink.wgsl");
    format!(
        "import bevy_pbr::render::mesh_functions::get_world_from_local;\n{}{}{}",
        &text[..from],
        include_str!("kept.wgsl"),
        &text[to..]
    )
}
#[derive(Resource)]
pub struct Pieces {
    material: Handle<Grown>,
    data: Handle<ShaderBuffer>,
    all: HashMap<u64, Entity>,
}
pub fn setup(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<Grown>>,
    sky: Res<sky::Sky>,
) {
    shaders
        .insert(GROWN.id(), Shader::from_wesl(shader(), "kept.wesl"))
        .unwrap();
    let data = buffers.add(ShaderBuffer::from(vec![0u8; 36 * 16 + size_of::<Air>()]));
    let material = materials.add(Grown {
        data: data.clone(),
        sky: sky.data.clone(),
        moon: sky.moon.clone(),
        ground: sky.ground.clone(),
    });
    commands.insert_resource(Pieces {
        material,
        data,
        all: default(),
    });
}
fn upload(corners: &[Rooted]) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    let each = |f: fn(&Rooted) -> [f32; 4]| corners.iter().map(f).collect::<Vec<_>>();
    let position: Vec<_> = corners.iter().map(|c| c.corner.position).collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, position);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, each(|c| c.corner.color));
    mesh.insert_attribute(STROKE, each(|c| c.corner.ink));
    mesh.insert_attribute(BEND, each(|c| c.bend));
    mesh
}
pub fn update(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut pieces: ResMut<Pieces>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut placed: Query<(Entity, &mut Transform, &mut Visibility), With<MeshMaterial3d<Grown>>>,
) {
    let frame = &mut game.0.frame;
    let kept = &mut frame.kept;
    if std::mem::take(&mut kept.reset) {
        for (_, e) in pieces.all.drain() {
            commands.entity(e).despawn();
        }
    }
    let shown: HashMap<u64, Vec3> = kept.shown.iter().copied().collect();
    for (id, corners) in kept.fresh.drain(..) {
        if corners.is_empty() {
            continue;
        }
        let e = commands.spawn((
            Mesh3d(meshes.add(upload(&corners))),
            MeshMaterial3d(pieces.material.clone()),
            NoFrustumCulling,
            Transform::from_translation(shown.get(&id).copied().unwrap_or_default()),
        ));
        let e = e.id();
        pieces.all.insert(id, e);
    }
    for id in kept.gone.drain(..) {
        if let Some(e) = pieces.all.remove(&id) {
            commands.entity(e).despawn();
        }
    }
    let mut out = placed
        .iter()
        .map(|p| p.0)
        .collect::<std::collections::HashSet<_>>();
    for (id, sway) in &shown {
        let Some(&e) = pieces.all.get(id) else {
            continue;
        };
        if let Ok((_, mut place, mut seen)) = placed.get_mut(e) {
            place.set_if_neq(Transform::from_translation(*sway));
            seen.set_if_neq(Visibility::Inherited);
        }
        out.remove(&e);
    }
    for e in out {
        if let Ok((.., mut seen)) = placed.get_mut(e) {
            seen.set_if_neq(Visibility::Hidden);
        }
    }
    let mut data: Vec<u8> = bytemuck::cast_slice(&frame.uniforms).to_vec();
    data.extend_from_slice(bytemuck::cast_slice(&frame.kept.people));
    data.extend_from_slice(bytemuck::bytes_of(&frame.kept.air));
    let _ = buffers.insert(pieces.data.id(), ShaderBuffer::from(data));
}
