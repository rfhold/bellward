//! Draws characters and items from their own meshes. `dress.rs` and `loose.rs` in the library say
//! what is where. Meshes are uploaded once; each frame only moves matrices.
use super::*;
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::{
    DYES, Frame,
    dress::{GHOST, NOBODY, Shape},
    models::{Corner, Mesh as Model, models},
    sim::{BODIES, Beast, Snapshot},
};
use bevy::{
    camera::visibility::RenderLayers,
    image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType},
    mesh::{Indices, MeshTag, VertexAttributeValues},
    render::{render_resource::CompareFunction, storage::ShaderBuffer},
};
use std::collections::HashMap;

const FIGURE: Handle<Shader> = uuid_handle!("72bf5f4e-b870-4ef4-af06-f33a9e40f224");
const SLOTS: MeshVertexAttribute =
    MeshVertexAttribute::new("Slots", 7719103, VertexFormat::Uint16x4);
const WEIGHTS: MeshVertexAttribute =
    MeshVertexAttribute::new("Weights", 7719104, VertexFormat::Float32x4);
/// Bytes before the first slot: the rows of the frame and the owners of 6 vectors.
const HEAD: usize = (bellward_effects::ROWS + OWNERS * 6) * 16;
/// Bodies, their ghosts and loose items. `figure.wesl` has the same number.
const OWNERS: usize = NOBODY as usize + 1;
const _: () = assert!(OWNERS == 203);
type Owners = [[Vec4; 6]; OWNERS];
/// The height of water that is nowhere near.
const DRY: Vec4 = Vec4::new(-1000., 0., 0., 0.);
const MATERIALS: usize = BODIES + 1;
/// How much of a ghost covers what is behind it.
const VEIL: f32 = 0.74;

/// A ghost is drawn twice, so that nothing inside it shows: first only its depth, then its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    Solid,
    Depth,
    Veil,
    /// Shows only what is hidden.
    Behind,
    /// What one sees of oneself, once more over `Behind`, or a limb shows through one's own cape.
    Own,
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
    #[storage(3, read_only)]
    sky: Handle<ShaderBuffer>,
    #[texture(4)]
    #[sampler(6)]
    moon: Handle<Image>,
    #[texture(7)]
    nearby: Handle<Image>,
    #[texture(5, sample_type = "float", filterable = false)]
    ground: Handle<Image>,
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
        // Blended things come after all solid ones.
        match self.layer {
            Layer::Solid => AlphaMode::Opaque,
            _ => AlphaMode::Blend,
        }
    }
    /// Only the order of drawing. The effects are at 0.
    fn depth_bias(&self) -> f32 {
        match self.layer {
            Layer::Solid => 0.,
            Layer::Behind => -20.,
            Layer::Own => -10.,
            Layer::Depth => 10.,
            Layer::Veil => 20.,
        }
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
        let behind = key.bind_group_data == Layer::Behind;
        let (vertex, fragment) = if behind {
            ("behind", "silhouette")
        } else {
            ("vertex", "fragment")
        };
        d.vertex.entry_point = Some(vertex.into());
        if let Some(f) = &mut d.fragment {
            f.entry_point = Some(fragment.into());
        }
        if behind {
            let depth = d.depth_stencil.as_mut().unwrap();
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(CompareFunction::Less);
        }
        if key.bind_group_data == Layer::Own {
            if let Some(depth) = &mut d.depth_stencil {
                depth.depth_write_enabled = Some(false);
                depth.depth_compare = Some(CompareFunction::Equal);
            }
            let targets = d.fragment.iter_mut().flat_map(|f| &mut f.targets);
            for target in targets.flatten() {
                target.blend = None;
            }
        }
        if key.bind_group_data == Layer::Depth {
            if let Some(depth) = &mut d.depth_stencil {
                depth.depth_write_enabled = Some(true);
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
    /// One material per human, then the one all items share. So for `Solid`, `Depth` and `Veil`.
    /// Then the one for what is hidden.
    materials: Vec<Handle<Figure>>,
    data: Handle<ShaderBuffer>,
    /// Brightness of plain cloth per human.
    plain: [f32; BODIES],
    /// Entities to draw with, those for ghosts and those for the hidden player. The lists grow to the
    /// most that one frame has needed.
    pools: [Vec<Entity>; 4],
}

pub fn setup(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut figures: ResMut<Assets<Figure>>,
    sky: Res<sky::Sky>,
) {
    shaders
        .insert(
            FIGURE.id(),
            Shader::from_wesl(
                include_str!("figure.wesl").replacen('\n', &format!("\n{}", sky::native()), 1),
                "figure.wesl",
            ),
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
                item: i as ItemIndex,
                human: k as u8,
            };
            stock.insert(shape, meshes.add(upload(model)));
        }
        if !item.under.indices.is_empty() {
            stock.insert(
                Shape::Under {
                    item: i as ItemIndex,
                },
                meshes.add(upload(&item.under)),
            );
        }
    }
    for &kind in Beast::ALL {
        let mesh = upload(&kind.look().mesh);
        stock.insert(Shape::Beast(kind), meshes.add(mesh));
        if let Some(tack) = kind.tack() {
            stock.insert(Shape::Tack(kind), meshes.add(upload(tack)));
        }
    }
    stock.insert(Shape::Bat, meshes.add(upload(&Beast::bat_look().mesh)));
    stock.insert(
        Shape::Spiderling,
        meshes.add(upload(&Beast::spiderling_look().mesh)),
    );
    for broken in [false, true] {
        stock.insert(
            Shape::Egg { broken },
            meshes.add(upload(&Beast::egg_look(broken).mesh)),
        );
    }
    stock.insert(
        Shape::BareGoblin,
        meshes.add(upload(&Beast::bare_goblin().mesh)),
    );
    stock.insert(Shape::Bowman, meshes.add(upload(&Beast::bowman().mesh)));
    for ((kind, bow, which), look) in Beast::kin() {
        stock.insert(Shape::Kin(kind, bow, which), meshes.add(upload(&look.mesh)));
    }
    let mut buffer = ShaderBuffer::from(vec![0u8; HEAD]);
    buffer.resize_buffer((HEAD + 128) as u64);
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
    let figure = |texture: &Handle<Image>, layer| Figure {
        data: data.clone(),
        texture: texture.clone(),
        sky: sky.data.clone(),
        moon: sky.moon.clone(),
        nearby: sky.nearby.clone(),
        ground: sky.ground.clone(),
        layer,
    };
    let mut materials: Vec<_> = [Layer::Solid, Layer::Depth, Layer::Veil]
        .into_iter()
        .flat_map(|layer| textures.iter().map(move |t| (layer, t)))
        .map(|(layer, texture)| figures.add(figure(texture, layer)))
        .collect();
    materials.push(figures.add(figure(&textures[BODIES], Layer::Behind)));
    materials.extend(textures.iter().map(|t| figures.add(figure(t, Layer::Own))));
    commands.insert_resource(Stock {
        meshes: stock,
        materials,
        data,
        plain,
        pools: default(),
    });
}

fn appearance(
    frame: &Frame,
    s: &Snapshot,
    plain: &[f32; BODIES],
    view: usize,
) -> (Owners, Option<u8>) {
    let play = s.play.as_ref().unwrap();
    let mut owners = [[
        Vec4::ZERO,
        Vec4::ZERO,
        Vec4::ZERO,
        Vec4::ZERO,
        DRY,
        Vec4::ZERO,
    ]; OWNERS];
    let mut me = None;
    for (slot, &index) in frame.figures.owners.iter().enumerate() {
        let id = index & !GHOST;
        let body = &play.fighters[id];
        let mine = id == view;
        let ghost = index & GHOST != 0;
        if mine && ghost == body.ghost.is_some() {
            me = Some(slot as u8);
        }
        let key = f32::from(u8::from(mine));
        let dye = || Vec3::from(DYES[body.human]).extend(plain[body.human]);
        if ghost {
            let g = body.ghost.as_ref().unwrap();
            owners[slot] = [
                Vec4::ZERO,
                dye(),
                Vec4::ZERO,
                Vec4::new(-(VEIL * frame.presence(g)).max(0.001), key, 1., g.me.lift),
                DRY,
                Vec4::ZERO,
            ];
            continue;
        }
        let a = &s.actors[id];
        let burn = (a.heat / 0.7).min(1.);
        let (cloth, share, tall) = match body
            .beast
            .as_deref()
            .filter(|b| !b.human_shape() || body.doll.is_some())
        {
            Some(b) => (
                Vec4::new(
                    -1.,
                    if b.bat() {
                        bellward_effects::sim::beasts::BAT.span
                    } else {
                        b.model().span
                    },
                    0.,
                    1.,
                ),
                (b.left < 1.).then_some(-b.left.max(0.001)),
                (b.model().height / 1.8).min(1.),
            ),
            None => (dye(), None, 1.),
        };
        owners[slot] = [
            Vec4::new(
                a.flinch * 5. * (1. - 0.8 * burn) + frame.flash[id],
                body.dampness(),
                body.frost_cover(),
                match frame.soothed[id] {
                    [m, _] if m < 0. => a.heal * bellward_effects::HEAL_WASH,
                    // Whole numbers say what soothes them: 2 is green, 4 is gold.
                    [m, gold] => 2. + 2. * gold + m.min(0.99),
                },
            ),
            cloth,
            Vec4::from_array(frame.character_light[id]),
            Vec4::new(
                share.unwrap_or(burn * bellward_effects::FIRE_TINT),
                key,
                tall,
                a.lift,
            ),
            {
                let [x, y] = frame.whirls[id];
                let level = if body.depth > 0. { a.lift } else { DRY.x };
                Vec4::new(level, x, y, 0.)
            },
            Vec4::from_array(frame.gusts[id]),
        ];
    }
    owners[usize::from(NOBODY)][1].w = 1.;
    (owners, me)
}

/// Whether a mesh is cloth that a wind can take hold of, see `blown` in `figure.wesl`.
fn hangs(shape: Shape) -> u32 {
    use bellward_effects::{
        models::Region,
        sim::items::{ITEMS, Kind},
    };
    match shape {
        Shape::Item { item, .. } if ITEMS[usize::from(item)].kind == Kind::Cape => 1,
        Shape::Body { region, .. } => match region {
            Region::Skirt => 2,
            Region::Hair => 3,
            _ => 0,
        },
        _ => 0,
    }
}

fn upload_frame(frame: &Frame, owners: &Owners, capacity: u64) -> ShaderBuffer {
    let slots = bytemuck::cast_slice(&frame.figures.mats);
    let mut data: Vec<u8> = Vec::with_capacity(HEAD + slots.len());
    data.extend_from_slice(bytemuck::cast_slice(&frame.uniforms[..]));
    data.extend_from_slice(bytemuck::cast_slice(owners.as_flattened()));
    data.extend_from_slice(slots);
    let size = capacity.max(data.len().next_power_of_two() as u64);
    let mut buffer = ShaderBuffer::from(data);
    buffer.resize_buffer(size);
    buffer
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
        Option<&mut RenderLayers>,
        &mut Visibility,
    )>,
    mut last: Local<Option<(u32, bellward_effects::Rows)>>,
) {
    let g = &game.0;
    let s = g.view();
    if s.play.is_none() {
        return;
    }
    // Nothing moved while the game is paused.
    let now = (s.tick, g.frame.uniforms);
    if !g.playing && *last == Some(now) {
        return;
    }
    *last = Some(now);
    let figures = &g.frame.figures;
    let (owners, me) = appearance(&g.frame, s, &stock.plain, s.you());
    let capacity = buffers.get(&stock.data).unwrap().buffer_size();
    let buffer = upload_frame(&g.frame, &owners, capacity);
    let _ = buffers.insert(stock.data.id(), buffer);

    // Stretched out in the air or on the ground, a body lies far behind the shield on its own back.
    let own = s.play.as_ref().and_then(|p| p.fighters.get(s.you()));
    let lands = own.is_some_and(|f| f.leap.is_some_and(|l| l.below() && l.busy()));
    // Ghosts, and animals that go away.
    let thin = |owner: u8| owners[usize::from(owner)][3].x < 0.;
    let stock = &mut *stock;
    for (kind, pool) in stock.pools.iter_mut().enumerate() {
        let layers = [
            &[Layer::Solid][..],
            &[Layer::Depth, Layer::Veil],
            &[Layer::Behind],
            &[Layer::Own],
        ][kind];
        let mine = figures.draws.iter().filter(|d| match kind {
            0 => !thin(d.owner),
            1 => thin(d.owner),
            2 => Some(d.owner) == me && d.shape != Shape::WolfShadow && !lands,
            _ => Some(d.owner) == me && d.shape != Shape::WolfShadow && !lands && !thin(d.owner),
        });
        let mut n = 0;
        for (draw, &layer) in mine.flat_map(|d| layers.iter().map(move |l| (d, l))) {
            let shadow = draw.shape == Shape::WolfShadow;
            let mesh = &stock.meshes[&if shadow {
                Shape::Beast(Beast::Wolf)
            } else {
                draw.shape
            }];
            let visibility = || {
                if shadow {
                    sky::shadow_only()
                } else if figures
                    .owners
                    .get(draw.owner as usize)
                    .and_then(|&id| s.play.as_ref()?.fighters.get(id))
                    .is_some_and(|f| {
                        // Whoever falls from the sky has a shadow of its own on the ground.
                        f.leap.is_some_and(|l| l.down == 0)
                            || f.doll.is_none() && f.beast.as_ref().is_some_and(|b| b.human_shape())
                    })
                {
                    RenderLayers::default()
                } else {
                    sky::casts()
                }
            };
            let texture = match draw.shape {
                Shape::Body { human, .. } => usize::from(human),
                _ => BODIES,
            };
            let material = match layer {
                Layer::Behind => 3 * MATERIALS,
                Layer::Own => 3 * MATERIALS + 1 + texture,
                _ => texture + MATERIALS * layer as usize,
            };
            let material = &stock.materials[material];
            debug_assert!(draw.first < 1 << 20);
            let tag = draw.first | hangs(draw.shape) << 20 | u32::from(draw.owner) << 24;
            n += 1;
            let Some(&entity) = pool.get(n - 1) else {
                let mut one = commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    MeshTag::new(tag),
                    NoFrustumCulling,
                ));
                if layer == Layer::Solid {
                    one.insert(visibility());
                }
                pool.push(one.id());
                continue;
            };
            let Ok((mut m, mut mat, mut t, layers, mut v)) = shown.get_mut(entity) else {
                continue;
            };
            if let Some(mut layers) = layers {
                layers.set_if_neq(visibility());
            }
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
        }
        for &entity in pool.iter().skip(n) {
            if let Ok((.., mut v)) = shown.get_mut(entity) {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::{
        dress::VISIBLE,
        sim::{Pad, Server, items},
    };
    use std::{hint::black_box, time::Instant};

    fn crowd(dead: bool) -> Server {
        let mut s = Server::world();
        let (actors, play) = s.stage();
        let person = &mut play.fighters[0];
        for item in [
            "A01", "H01", "D01", "J01", "K01", "L01", "M01", "N01", "O01", "P01", "P02", "Q01",
        ] {
            person.gear.equip(items::index(item).unwrap());
        }
        assert!(person.gear.worn.iter().all(Option::is_some));
        if dead {
            actors[0].hp = 0.;
            person.led = true;
            s.play_step([Pad::default()]);
        }
        let (actors, play) = s.stage();
        let person = play.fighters[0].clone();
        let actor = actors[0].clone();
        let herd = play.fighters.iter().filter(|f| f.beast.is_some()).count();
        assert_eq!(person.ghost.is_some(), dead);
        s.become_beast(Beast::Stag);
        let (actors, play) = s.stage();
        let stag = play.fighters[0].clone();
        let animal = actors[0].clone();
        // Keep the world's tree indices in place while replacing all its fighters.
        let mut s = Server::open_to(&[], 1600 - herd);
        let (actors, play) = s.stage();
        assert_eq!(play.fighters.len(), 1600);
        for i in 0..1600 {
            let (mut a, mut f) = if i < 1000 {
                (actor.clone(), person.clone())
            } else {
                (animal.clone(), stag.clone())
            };
            if (1..900).contains(&i) || i >= 1000 {
                a.at.x += 120.;
                if let Some(g) = &mut f.ghost {
                    g.me.at = a.at;
                }
            }
            actors[i] = a;
            play.fighters[i] = f;
        }
        s
    }

    fn paint(frame: &mut Frame, state: &Snapshot) {
        frame.kept.on = true;
        frame.lamplit = true;
        frame.moon_shadows = true;
        frame.cam.update(LIVE, state);
        frame.figures.select(state, 0, 0);
        frame.paint(state);
    }

    #[test]
    fn a_hundred_others_with_gear_and_ghosts() {
        let mut frame = Frame::default();
        for dead in [false, true] {
            let mut s = crowd(dead);
            paint(&mut frame, s.snapshot());
            let figs = &frame.figures;
            let expected: Vec<_> = std::iter::once(0).chain(900..1000).collect();
            assert_eq!(figs.owners[..VISIBLE], expected);
            assert_eq!(figs.owners.len(), VISIBLE * if dead { 2 } else { 1 });
            let (owners, me) = appearance(&frame, s.snapshot(), &[1.; BODIES], 999);
            assert_eq!(me, Some((figs.owners.len() - 1) as u8));
            for (slot, &id) in figs.owners.iter().enumerate() {
                assert_eq!(owners[slot][3].x < 0., id & GHOST != 0);
                assert_eq!(owners[slot][3].y == 1., id & !GHOST == 999);
                assert_eq!(owners[slot][1].truncate(), Vec3::from(DYES[0]));
                let items = figs.draws.iter().filter(|d| {
                    usize::from(d.owner) == slot && matches!(d.shape, Shape::Item { .. })
                });
                assert!(items.count() >= if id & GHOST == 0 { 12 } else { 10 });
            }
            if dead {
                let ghosts: Vec<_> = expected.iter().map(|i| GHOST | i).collect();
                assert_eq!(figs.owners[VISIBLE..], ghosts);
                assert!(figs.mats.len() > 6144);
            }
            let buffer = upload_frame(&frame, &owners, 0);
            assert!(buffer.buffer_size() as usize >= HEAD + figs.mats.len() * 128);
            if !dead {
                let (actors, play) = s.stage();
                actors[1599].at = actors[0].at;
                actors[900].at.x += 1.;
                play.fighters[999].human = 5;
                paint(&mut frame, s.snapshot());
                let (owners, me) = appearance(&frame, s.snapshot(), &[1.; BODIES], 1599);
                assert_eq!(frame.figures.owners.last(), Some(&1599));
                assert_eq!(me, Some(100));
                assert_eq!(owners[100][1].y, Beast::Stag.model().span);
                assert_eq!(owners[99][1].truncate(), Vec3::from(DYES[5]));
                assert!(!frame.figures.selected(900));

                // The camera follows the last animal in a tie. The player is far away.
                s.stage().0[900].at = s.snapshot().actors[0].at;
                frame.figures.select(s.snapshot(), 899, 1599);
                assert!(frame.figures.selected(899));
                assert!(frame.figures.selected(1599));
                assert!(frame.figures.selected(0));
                assert!(!frame.figures.selected(999));
            }
        }
    }

    #[test]
    #[ignore = "a measurement"]
    fn what_a_crowd_costs() {
        let mut frame = Frame::default();
        for dead in [false, true] {
            let s = crowd(dead);
            let state = s.snapshot();
            paint(&mut frame, state);
            let start = Instant::now();
            for _ in 0..1000 {
                frame.figures.select(black_box(state), 0, 0);
            }
            let select = start.elapsed().as_secs_f64() * 1e3;
            let start = Instant::now();
            for _ in 0..100 {
                paint(&mut frame, state);
            }
            let picture = start.elapsed().as_secs_f64() * 1e4;
            let start = Instant::now();
            for _ in 0..100 {
                let (owners, _) = appearance(&frame, state, &[1.; BODIES], 0);
                black_box(upload_frame(&frame, &owners, 0));
            }
            let buffer = start.elapsed().as_secs_f64() * 1e4;
            println!(
                "ghosts {dead}: select {select:.1} us, picture incl. select {picture:.0} us, prepare buffer {buffer:.0} us, {} draws, {} slots",
                frame.figures.draws.len(),
                frame.figures.mats.len()
            );
        }
    }
}
