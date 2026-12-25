//! Draws characters and items from their own meshes. `dress.rs` and `loose.rs` in the library say
//! what is where. Meshes are uploaded once; each frame only moves matrices.
use super::*;
use bellward_effects::{
    dress::{GHOST, NOBODY, Shape},
    models::{Corner, Mesh as Model, models},
};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType},
    mesh::{Indices, MeshTag, VertexAttributeValues},
    render::storage::ShaderBuffer,
};
use std::collections::HashMap;

const FIGURE: Handle<Shader> = uuid_handle!("72bf5f4e-b870-4ef4-af06-f33a9e40f224");
const SLOTS: MeshVertexAttribute =
    MeshVertexAttribute::new("Slots", 7719103, VertexFormat::Uint16x4);
const WEIGHTS: MeshVertexAttribute =
    MeshVertexAttribute::new("Weights", 7719104, VertexFormat::Float32x4);
/// Cloth dye per human.
const DYES: [[f32; 3]; 6] = [
    [0.045, 0.43, 0.39],
    [0.68, 0.19, 0.074],
    [0.29, 0.40, 0.085],
    [0.16, 0.21, 0.52],
    [0.46, 0.053, 0.088],
    [0.86, 0.42, 0.043],
];
/// Bytes before the first slot: 28 rows and the owners of 4 vectors.
const HEAD: usize = (28 + OWNERS * 4) * 16;
const OWNERS: usize = NOBODY as usize + 1;
/// Six humans in full gear and every item in view take about 1100 slots.
const MOST: usize = 6144;
const MATERIALS: usize = 7;
/// How much of a ghost covers what is behind it.
const VEIL: f32 = 0.74;

/// A ghost is drawn twice, so that nothing inside it shows: first only its depth, then its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    Solid,
    Depth,
    Veil,
}
impl From<&Figure> for Layer {
    fn from(f: &Figure) -> Self {
        f.layer
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(Layer)]
pub struct Figure {
    #[storage(0, read_only)]
    data: Handle<ShaderBuffer>,
    #[texture(1)]
    #[sampler(2)]
    texture: Handle<Image>,
    layer: Layer,
}
impl Material for Figure {
    fn vertex_shader() -> ShaderRef {
        FIGURE.into()
    }
    fn fragment_shader() -> ShaderRef {
        FIGURE.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.layer {
            Layer::Solid => AlphaMode::Opaque,
            _ => AlphaMode::Blend,
        }
    }
    /// Only the order of drawing: after the effects, which are at 0.
    fn depth_bias(&self) -> f32 {
        self.layer as u8 as f32 * 10.
    }
    fn specialize(
        _: &MaterialPipeline,
        d: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        d.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(2),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(3),
            SLOTS.at_shader_location(4),
            WEIGHTS.at_shader_location(5),
        ])?];
        d.primitive.cull_mode = None;
        if key.bind_group_data == Layer::Depth {
            if let Some(depth) = &mut d.depth_stencil {
                depth.depth_write_enabled = true.into();
            }
            let targets = d.fragment.iter_mut().flat_map(|f| &mut f.targets);
            for target in targets.flatten() {
                target.write_mask = bevy::render::render_resource::ColorWrites::empty();
            }
        }
        Ok(())
    }
}

pub fn png(b: &[u8], srgb: bool) -> Image {
    Image::from_buffer(
        b,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        srgb,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .unwrap()
}
fn linear(v: u8) -> f32 {
    let v = f32::from(v) / 255.;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
/// A human's texture with one smaller level, and the median brightness of dyed cloth.
/// Color cells have 2.5 texels of padding, so more levels would let them bleed.
fn paint(data: &[u8]) -> (Image, f32) {
    let mut image = png(data, true);
    let size = image.texture_descriptor.size;
    let (w, h) = (size.width as usize, size.height as usize);
    let texels = image.data.as_mut().unwrap();
    assert_eq!(texels.len(), w * h * 4);
    let mut cloth: Vec<f32> = texels
        .chunks_exact(4)
        .step_by(11)
        .filter(|t| t[3] > 252)
        .map(|t| 0.2126 * linear(t[0]) + 0.7152 * linear(t[1]) + 0.0722 * linear(t[2]))
        .collect();
    let mid = cloth.len() / 2;
    let plain = *cloth.select_nth_unstable_by(mid, f32::total_cmp).1;
    let mut small = Vec::with_capacity(w * h);
    for y in (0..h).step_by(2) {
        let (a, b) = (
            &texels[y * w * 4..][..w * 4],
            &texels[(y + 1) * w * 4..][..w * 4],
        );
        for (a, b) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
            for k in 0..4 {
                let sum = [a[k], a[k + 4], b[k], b[k + 4]]
                    .map(u32::from)
                    .iter()
                    .sum::<u32>();
                small.push(((sum + 2) / 4) as u8);
            }
        }
    }
    texels.extend(small);
    image.texture_descriptor.mip_level_count = 2;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    (image, plain)
}
fn upload(model: &Model) -> Mesh {
    fn all<T>(model: &Model, get: impl Fn(&Corner) -> T) -> Vec<T> {
        model.corners.iter().map(get).collect()
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, all(model, |c| c.position));
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, all(model, |c| c.normal));
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, all(model, |c| c.color));
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, all(model, |c| c.uv));
    mesh.insert_attribute(
        SLOTS,
        VertexAttributeValues::Uint16x4(all(model, |c| c.slots)),
    );
    mesh.insert_attribute(WEIGHTS, all(model, |c| c.weights));
    mesh.insert_indices(Indices::U32(model.indices.clone()));
    mesh
}

#[derive(Resource)]
pub struct Stock {
    meshes: HashMap<Shape, Handle<Mesh>>,
    /// One material per human, then the one all items share. So for each `Layer`.
    materials: Vec<Handle<Figure>>,
    data: Handle<ShaderBuffer>,
    /// Brightness of plain cloth per human.
    plain: [f32; 6],
    /// Entities to draw with. The list grows to the most that one frame has needed.
    pool: Vec<Entity>,
}

pub fn setup(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<Figure>>,
) {
    shaders
        .insert(
            FIGURE.id(),
            Shader::from_wesl(include_str!("figure.wesl"), "figure.wesl"),
        )
        .unwrap();
    let paints = std::thread::spawn(|| {
        std::thread::scope(|s| {
            let jobs: Vec<_> = bellward_effects::models::HUMAN_FILES
                .iter()
                .map(|file| s.spawn(move || paint(bellward_effects::models::texture(file))))
                .collect();
            let done: Vec<_> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
            done
        })
    });
    let all = models();
    let mut stock = HashMap::new();
    for (k, human) in all.humans.iter().enumerate() {
        for ((region, wear), model) in &human.regions {
            let shape = Shape::Body {
                human: k as u8,
                region: *region,
                wear: *wear,
            };
            if !model.indices.is_empty() {
                stock.insert(shape, meshes.add(upload(model)));
            }
        }
    }
    for (i, item) in all.items.iter().enumerate() {
        for (k, model) in item.meshes.iter().enumerate() {
            let shape = Shape::Item {
                item: i as u8,
                human: k as u8,
            };
            stock.insert(shape, meshes.add(upload(model)));
        }
        if !item.under.indices.is_empty() {
            stock.insert(
                Shape::Under { item: i as u8 },
                meshes.add(upload(&item.under)),
            );
        }
    }
    let mut buffer = ShaderBuffer::from(vec![0u8; HEAD]);
    buffer.resize_buffer((HEAD + MOST * 128) as u64);
    let data = buffers.add(buffer);
    let paints = paints.join().unwrap();
    let plain = std::array::from_fn(|i| paints[i].1);
    let white = Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &[255, 255, 255, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    let textures = paints.into_iter().map(|(image, _)| image).chain([white]);
    let textures: Vec<_> = textures.map(|image| images.add(image)).collect();
    let materials = [Layer::Solid, Layer::Depth, Layer::Veil]
        .into_iter()
        .flat_map(|layer| textures.iter().map(move |t| (layer, t)))
        .map(|(layer, texture)| {
            materials.add(Figure {
                data: data.clone(),
                texture: texture.clone(),
                layer,
            })
        })
        .collect();
    commands.insert_resource(Stock {
        meshes: stock,
        materials,
        data,
        plain,
        pool: vec![],
    });
}

pub fn update(
    mut commands: Commands,
    game: Res<Game>,
    mut stock: ResMut<Stock>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut shown: Query<(
        &mut Mesh3d,
        &mut MeshMaterial3d<Figure>,
        &mut MeshTag,
        &mut Visibility,
    )>,
    mut last: Local<Option<(u32, [[f32; 4]; 28])>>,
) {
    let g = &game.0;
    let s = g.server.snapshot();
    let Some(play) = &s.play else { return };
    // Nothing moved while the game is paused.
    let now = (s.tick, g.frame.uniforms);
    if !g.playing && *last == Some(now) {
        return;
    }
    *last = Some(now);
    let figures = &g.frame.figures;
    let mut owners = [[Vec4::ZERO; 4]; OWNERS];
    for (id, (body, a)) in play.fighters.iter().zip(&s.actors).enumerate() {
        let burn = (a.heat / 0.7).min(1.);
        owners[id] = [
            Vec4::new(
                // Flames already show the hit, so a burning character keeps their own colors.
                a.flinch * 5. * (1. - 0.8 * burn),
                body.dampness(),
                body.frost_cover(),
                a.heal * bellward_effects::HEAL_WASH,
            ),
            Vec3::from(DYES[body.human]).extend(stock.plain[body.human]),
            Vec4::from_array(g.frame.character_light[id]),
            Vec4::new(
                burn * bellward_effects::FIRE_TINT,
                f32::from(u8::from(id == 0)),
                1.,
                0.,
            ),
        ];
    }
    for (id, body) in play.fighters.iter().enumerate() {
        let Some(ghost) = &body.ghost else { continue };
        owners[usize::from(GHOST) + id] = [
            Vec4::ZERO,
            Vec3::from(DYES[body.human]).extend(stock.plain[body.human]),
            Vec4::ZERO,
            Vec4::new(
                0.,
                f32::from(u8::from(id == 0)),
                1.,
                VEIL * g.frame.presence(ghost),
            ),
        ];
    }
    owners[usize::from(NOBODY)][1].w = 1.;
    let slots = &figures.mats[..figures.mats.len().min(MOST)];
    let mut data: Vec<u8> = Vec::with_capacity(HEAD + slots.len() * 128);
    data.extend_from_slice(bytemuck::cast_slice(&g.frame.uniforms));
    data.extend_from_slice(bytemuck::cast_slice(owners.as_flattened()));
    for pair in slots {
        data.extend_from_slice(bytemuck::bytes_of(pair));
    }
    let mut buffer = ShaderBuffer::from(data);
    buffer.resize_buffer((HEAD + MOST * 128) as u64);
    let _ = buffers.insert(stock.data.id(), buffer);

    let ghosts = GHOST..NOBODY;
    let layers = |owner| match ghosts.contains(&owner) {
        true => &[Layer::Depth, Layer::Veil][..],
        false => &[Layer::Solid],
    };
    let draws = (figures.draws.iter()).flat_map(|d| layers(d.owner).iter().map(move |l| (d, *l)));
    let mut count = 0;
    for (n, (draw, layer)) in draws.enumerate() {
        count = n + 1;
        let mesh = &stock.meshes[&draw.shape];
        let material = match draw.shape {
            Shape::Body { human, .. } => usize::from(human),
            _ => 6,
        };
        let material = &stock.materials[material + MATERIALS * layer as usize];
        let tag = draw.first | u32::from(draw.owner) << 24;
        if let Some(&entity) = stock.pool.get(n) {
            let Ok((mut m, mut mat, mut t, mut v)) = shown.get_mut(entity) else {
                continue;
            };
            if m.0 != *mesh {
                m.0 = mesh.clone();
            }
            if mat.0 != *material {
                mat.0 = material.clone();
            }
            if t.value != tag {
                *t = MeshTag::new(tag);
            }
            v.set_if_neq(Visibility::Visible);
        } else {
            let entity = commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    MeshTag::new(tag),
                    NoFrustumCulling,
                ))
                .id();
            stock.pool.push(entity);
        }
    }
    for &entity in stock.pool.iter().skip(count) {
        if let Ok((.., mut v)) = shown.get_mut(entity) {
            v.set_if_neq(Visibility::Hidden);
        }
    }
}
