//! The effects pass. It runs after the world is drawn and before the glow of bright things.
//! First hot air bends the picture, then the pieces of `Frame::plumes` go over it from back to front.
//! Both read the depth of the world, so gas ends softly at the ground and behind walls.
use bellward_effects::{Frame, plume::Plume};
use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    core_pipeline::{Core3d, Core3dSystems, FullscreenShader},
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{
                sampler, storage_buffer_read_only_sized, texture_2d, texture_2d_array,
                texture_depth_2d_multisampled,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        texture::{GpuImage, TextureCache},
        view::{ViewDepthStencilTexture, ViewTarget},
    },
};

const SHADER: Handle<Shader> = uuid_handle!("6f0c7d3e-58c1-4b0e-9a3d-0f5d1f2b7c61");
/// Baked by `art/effects/gas.rs`: heat, sky light, firelight and cover of 64 pictures each.
const SHEETS: [&[u8]; 12] = [
    include_bytes!("../../assets/effects/boom-1.png"),
    include_bytes!("../../assets/effects/boom-2.png"),
    include_bytes!("../../assets/effects/gust-1.png"),
    include_bytes!("../../assets/effects/gust-2.png"),
    include_bytes!("../../assets/effects/lick-1.png"),
    include_bytes!("../../assets/effects/flow-1.png"),
    include_bytes!("../../assets/effects/star-1.png"),
    include_bytes!("../../assets/effects/burst-1.png"),
    include_bytes!("../../assets/effects/burst-2.png"),
    include_bytes!("../../assets/effects/shred-1.png"),
    include_bytes!("../../assets/effects/surge-1.png"),
    include_bytes!("../../assets/effects/balm-1.png"),
];
/// The bent air needs no more than a coarse picture.
const COARSE: u32 = 4;

pub struct PlumePlugin;
impl Plugin for PlumePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Plumes>()
            .add_systems(Startup, setup)
            .add_plugins((
                ExtractResourcePlugin::<Plumes>::default(),
                ExtractResourcePlugin::<Sheets>::default(),
                ExtractComponentPlugin::<Smokes>::default(),
            ));
        let Some(app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        app.init_resource::<Pieces>()
            .add_systems(RenderStartup, pipelines)
            .add_systems(Render, prepare.in_set(RenderSystems::PrepareResources))
            .add_systems(Core3d, draw.in_set(Core3dSystems::EarlyPostProcess));
    }
}

/// The camera that shows them.
#[derive(Component, Clone, Copy, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Smokes;

/// What one picture shows, bending pieces first, the rest from back to front.
#[derive(Resource, Clone, Default)]
pub struct Plumes {
    rows: Vec<[f32; 4]>,
    all: Vec<Plume>,
    bending: usize,
    /// The place of each piece, by which they are sorted.
    order: Vec<(bool, f32, u32)>,
}
impl ExtractResource<RenderApp> for Plumes {
    type Source = Self;
    fn extract_resource(source: &Self) -> Self {
        Self {
            rows: source.rows.clone(),
            all: source.all.clone(),
            bending: source.bending,
            order: vec![],
        }
    }
}
impl Plumes {
    pub fn read(&mut self, frame: &Frame) {
        let eye = frame.cam.eye;
        self.rows.clear();
        self.rows.extend(*frame.uniforms);
        self.rows.extend(frame.spared.iter().map(|p| p.to_array()));
        // Pieces are large, so only their places are moved about. Equal ones keep the order they came in.
        let all = frame.plumes.iter().zip(0..);
        self.order.clear();
        self.order
            .extend(all.map(|(p, i)| (!p.bends(), p.at.dot(eye) + p.deep, i)));
        self.order.sort_unstable_by(|a, b| {
            let far = a.1.total_cmp(&b.1);
            a.0.cmp(&b.0).then(far).then(a.2.cmp(&b.2))
        });
        self.all.clear();
        let sorted = self.order.iter().map(|o| frame.plumes[o.2 as usize]);
        self.all.extend(sorted);
        self.bending = self.all.iter().take_while(|p| p.bends()).count();
    }
    /// The part of the picture that the bending pieces can change, as left, top, width and height.
    fn bent(&self, size: Extent3d) -> Option<[u32; 4]> {
        let [right, up] = [0, 1].map(|i| Vec4::from_array(self.rows[i]));
        let wide = Vec2::new(size.width as f32, size.height as f32);
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        for p in &self.all[..self.bending] {
            for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let at = (p.at + p.x * x + p.y * y).extend(1.);
                let at = Vec2::new(0.5 + 0.5 * right.dot(at), 0.5 - 0.5 * up.dot(at)) * wide;
                (low, high) = (low.min(at), high.max(at));
            }
        }
        // The coarse picture is a little wider than its pieces.
        let edge = 2. * COARSE as f32;
        let low = (low - edge).max(Vec2::ZERO).floor();
        let high = (high + edge).min(wide).ceil();
        let size = high - low;
        (size.min_element() >= 1.).then(|| [low.x, low.y, size.x, size.y].map(|x| x as u32))
    }
}

#[derive(Resource, Clone)]
struct Sheets(Handle<Image>);
impl ExtractResource<RenderApp> for Sheets {
    type Source = Self;
    fn extract_resource(source: &Self) -> Self {
        source.clone()
    }
}

/// All sheets as one layered picture, each with smaller copies.
fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut shaders: ResMut<Assets<Shader>>,
) {
    shaders
        .insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("plume.wgsl"), "plume.wgsl"),
        )
        .unwrap();
    const SMALLER: u32 = 5;
    let mut data = vec![];
    let mut size = UVec2::ZERO;
    for sheet in SHEETS {
        let image = crate::figures::png(sheet, false);
        size = image.size();
        let mut level = image.data.unwrap();
        let mut wide = size.x as usize;
        for _ in 1..SMALLER {
            data.extend_from_slice(&level);
            let half = wide / 2;
            level = (0..half * half * 4)
                .map(|i| {
                    let k = (i / 4 / half * 2 * wide + i / 4 % half * 2) * 4 + i % 4;
                    let four = [k, k + 4, k + wide * 4, k + wide * 4 + 4];
                    (four.iter().map(|k| u32::from(level[*k])).sum::<u32>() / 4) as u8
                })
                .collect();
            wide = half;
        }
        data.extend_from_slice(&level);
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: SHEETS.len() as u32,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = SMALLER;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    });
    commands.insert_resource(Sheets(images.add(image)));
}

#[derive(Resource)]
struct Pipelines {
    pieces: BindGroupLayoutDescriptor,
    scene: BindGroupLayoutDescriptor,
    warp: CachedRenderPipelineId,
    bend: CachedRenderPipelineId,
    puff: CachedRenderPipelineId,
    smooth: Sampler,
}
#[derive(Resource)]
struct Pieces {
    rows: RawBufferVec<[f32; 4]>,
    all: RawBufferVec<Plume>,
}
impl Default for Pieces {
    fn default() -> Self {
        Self {
            rows: RawBufferVec::new(BufferUsages::STORAGE),
            all: RawBufferVec::new(BufferUsages::STORAGE),
        }
    }
}

fn pipelines(
    mut commands: Commands,
    device: Res<RenderDevice>,
    cache: Res<PipelineCache>,
    fullscreen: Res<FullscreenShader>,
) {
    let pieces = BindGroupLayoutDescriptor::new(
        "plume pieces",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::VERTEX_FRAGMENT,
            (
                storage_buffer_read_only_sized(false, None),
                storage_buffer_read_only_sized(false, None),
                texture_2d_array(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_depth_2d_multisampled(),
            ),
        ),
    );
    let scene = BindGroupLayoutDescriptor::new(
        "plume scene",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_depth_2d_multisampled(),
                storage_buffer_read_only_sized(false, None),
            ),
        ),
    );
    let add = BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    };
    let target = |format, blend| {
        vec![Some(ColorTargetState {
            format,
            blend,
            write_mask: ColorWrites::ALL,
        })]
    };
    let cards = |label: &'static str, entry: &'static str, targets| RenderPipelineDescriptor {
        label: Some(label.into()),
        layout: vec![pieces.clone()],
        vertex: VertexState {
            shader: SHADER,
            entry_point: Some("vertex".into()),
            ..default()
        },
        fragment: Some(FragmentState {
            shader: SHADER,
            entry_point: Some(entry.into()),
            targets,
            ..default()
        }),
        ..default()
    };
    let warp = cache.queue_render_pipeline(cards(
        "plume warp",
        "warp",
        target(
            TextureFormat::Rgba16Float,
            Some(BlendState {
                color: add,
                alpha: add,
            }),
        ),
    ));
    let puff = cache.queue_render_pipeline(cards(
        "plume puff",
        "puff",
        target(
            TextureFormat::Rgba16Float,
            Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        ),
    ));
    let bend = cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("plume bend".into()),
        layout: vec![scene.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: SHADER,
            entry_point: Some("bend".into()),
            targets: target(TextureFormat::Rgba16Float, None),
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(Pipelines {
        pieces,
        scene,
        warp,
        bend,
        puff,
        smooth: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
    });
}

fn prepare(
    plumes: Option<Res<Plumes>>,
    mut pieces: ResMut<Pieces>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let Some(plumes) = plumes.filter(|p| p.is_changed() && !p.all.is_empty()) else {
        return;
    };
    pieces.rows.clear();
    pieces.rows.extend(plumes.rows.iter().copied());
    pieces.all.clear();
    pieces.all.extend(plumes.all.iter().copied());
    pieces.rows.write_buffer(&device, &queue);
    pieces.all.write_buffer(&device, &queue);
}

fn onto<'a>(
    label: &'static str,
    color: &'a [Option<RenderPassColorAttachment<'a>>],
) -> RenderPassDescriptor<'a> {
    RenderPassDescriptor {
        label: Some(label),
        color_attachments: color,
        ..default()
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture), With<Smokes>>,
    plumes: Option<Res<Plumes>>,
    pieces: Res<Pieces>,
    sheets: Option<Res<Sheets>>,
    images: Res<RenderAssets<GpuImage>>,
    pipelines: Res<Pipelines>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    mut textures: ResMut<TextureCache>,
    mut ctx: RenderContext,
) {
    let (Some(plumes), Some(sheets)) = (plumes, sheets) else {
        return;
    };
    // A world without effects pays nothing.
    if plumes.all.is_empty() {
        return;
    }
    let (Some(buffer), Some(all)) = (pieces.rows.buffer(), pieces.all.binding()) else {
        return;
    };
    // The buffer never shrinks, and the shader reads to its end: hide what older pictures left there.
    let rows = BindingResource::Buffer(BufferBinding {
        buffer,
        offset: 0,
        size: std::num::NonZeroU64::new(16 * pieces.rows.len() as u64),
    });
    let (Some(sheet), Some(warp), Some(bend), Some(puff)) = (
        images.get(&sheets.0),
        cache.get_render_pipeline(pipelines.warp),
        cache.get_render_pipeline(pipelines.bend),
        cache.get_render_pipeline(pipelines.puff),
    ) else {
        return;
    };
    let (target, depth) = view.into_inner();
    let depth = depth.texture().create_view(&TextureViewDescriptor {
        aspect: TextureAspect::DepthOnly,
        ..default()
    });
    let group = device.create_bind_group(
        "plume pieces",
        &cache.get_bind_group_layout(&pipelines.pieces),
        &BindGroupEntries::sequential((
            rows.clone(),
            all,
            &sheet.texture_view,
            &sheet.sampler,
            &depth,
        )),
    );
    let bending = plumes.bending as u32;
    let size = target.main_texture().size();
    if bending > 0
        && let Some([left, top, wide, high]) = plumes.bent(size)
    {
        let coarse = textures.get(
            &device,
            TextureDescriptor {
                label: Some("plume warp"),
                size: Extent3d {
                    width: size.width.div_ceil(COARSE),
                    height: size.height.div_ceil(COARSE),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba16Float,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
        );
        {
            let color = [Some(RenderPassColorAttachment {
                view: &coarse.default_view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Default::default()),
                    store: StoreOp::Store,
                },
            })];
            let encoder = ctx.command_encoder();
            let mut pass = encoder.begin_render_pass(&onto("plume warp", &color));
            pass.set_pipeline(warp);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..6, 0..bending);
        }
        // Only that part is drawn anew, from a copy that also holds what the bent air shifts into it:
        // at most 0.052 of the height for hot air and 0.24 m and its taps for wind.
        let metre = Vec4::from_array(plumes.rows[1]).truncate().length() * 0.5;
        let far = ((0.055 + 0.56 * metre) * size.height as f32) as u32 + 4;
        let origin = Origin3d {
            x: left.saturating_sub(far),
            y: top.saturating_sub(far),
            z: 0,
        };
        let copy = textures.get(
            &device,
            TextureDescriptor {
                label: Some("plume still"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: target.main_texture_format(),
                usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
        );
        let part = |texture| TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin,
            aspect: TextureAspect::All,
        };
        ctx.command_encoder().copy_texture_to_texture(
            part(target.main_texture()),
            part(&copy.texture),
            Extent3d {
                width: (left + wide + far).min(size.width) - origin.x,
                height: (top + high + far).min(size.height) - origin.y,
                depth_or_array_layers: 1,
            },
        );
        let scene = device.create_bind_group(
            "plume scene",
            &cache.get_bind_group_layout(&pipelines.scene),
            &BindGroupEntries::sequential((
                &copy.default_view,
                &coarse.default_view,
                &pipelines.smooth,
                &depth,
                rows,
            )),
        );
        let color = [Some(target.get_unsampled_color_attachment())];
        let encoder = ctx.command_encoder();
        let mut pass = encoder.begin_render_pass(&onto("plume bend", &color));
        pass.set_scissor_rect(left, top, wide, high);
        pass.set_pipeline(bend);
        pass.set_bind_group(0, &scene, &[]);
        pass.draw(0..3, 0..1);
    }
    let color = [Some(target.get_unsampled_color_attachment())];
    let encoder = ctx.command_encoder();
    let mut pass = encoder.begin_render_pass(&onto("plume puff", &color));
    pass.set_pipeline(puff);
    pass.set_bind_group(0, &group, &[]);
    pass.draw(0..6, bending..plumes.all.len() as u32);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Range, grounds::Session};
    use bellward_effects::sim::LIVE;

    /// The order is the one that a stable sort of the whole pieces gives, also among pieces of equal depth.
    #[test]
    fn small_places_sort_like_whole_pieces() {
        for name in [
            "cure/Link/0/0/1",
            "cure/Mend/0/0/1",
            "cure/Revive/0/0/1",
            "cures/fight/3",
            "ward/Guard/Orb",
            "ward/Dome/Orb",
            "Fire",
            "Beam",
            "Orb",
            "Nova",
            "Chain",
            "burst/hold/0/0",
            "cast/Push*1%full",
        ] {
            let (mut g, mut s) = (Range::default(), Session::default());
            s.reset(&mut g);
            let (mut most, mut ties) = (0, 0);
            for t in 0..110 {
                s.study(&mut g, name, t);
                g.frame.cam.update(LIVE, g.server.snapshot());
                g.frame.paint(g.server.snapshot());
                // Every seventh piece once more, told apart by its seed.
                let twins: Vec<Plume> = g.frame.plumes.iter().step_by(7).copied().collect();
                g.frame.plumes.extend(twins.iter().rev().map(|p| Plume {
                    seed: p.seed + 0.5,
                    ..*p
                }));
                let eye = g.frame.cam.eye;
                let near = |p: &Plume| p.at.dot(eye) + p.deep;
                let mut whole = g.frame.plumes.clone();
                whole.sort_by(|a, b| {
                    let far = near(a).total_cmp(&near(b));
                    b.bends().cmp(&a.bends()).then(far)
                });
                let mut plumes = Plumes::default();
                plumes.read(&g.frame);
                let bytes = bytemuck::cast_slice::<Plume, u8>;
                assert!(bytes(&whole) == bytes(&plumes.all), "{name} at {t}");
                most = most.max(whole.len());
                ties += whole
                    .windows(2)
                    .filter(|w| near(&w[0]) == near(&w[1]))
                    .count();
            }
            println!("{name}: up to {most} pieces, {ties} ties, same order");
            assert!(ties > 0, "{name}");
        }
    }
}
