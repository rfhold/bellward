//! Boils the moon map down to `Sky::nearby` before the world is drawn, see `nearby.wgsl`.
use super::{sky, sky::Sky};
use bevy::{
    core_pipeline::{Core3d, Core3dSystems},
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        diagnostic::RecordDiagnostics,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        extract_resource::ExtractResourcePlugin,
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{storage_buffer_read_only_sized, texture_2d, texture_storage_2d},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        storage::GpuShaderBuffer,
        texture::GpuImage,
    },
};

/// Texels of the moon map along one side of a square.
const SQUARE: u32 = 8;
pub const SIZE: u32 = sky::SIZE / SQUARE;

pub struct NearbyPlugin;
impl Plugin for NearbyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractResourcePlugin::<Sky>::default(),
            ExtractComponentPlugin::<Reads>::default(),
        ));
        if let Some(app) = app.get_sub_app_mut(RenderApp) {
            app.add_systems(RenderStartup, pipelines)
                .add_systems(Core3d, fill.in_set(Core3dSystems::Prepass));
        }
    }
}

/// The camera whose shaders read the map.
#[derive(Component, Clone, Copy, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Reads;

#[derive(Resource)]
struct Pipelines {
    layout: BindGroupLayoutDescriptor,
    steps: [CachedComputePipelineId; 3],
}
fn pipelines(mut commands: Commands, cache: Res<PipelineCache>, assets: Res<AssetServer>) {
    let layout = BindGroupLayoutDescriptor::new(
        "nearby",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                storage_buffer_read_only_sized(false, None),
                texture_2d(TextureSampleType::Float { filterable: true }),
                texture_storage_2d(TextureFormat::Rgba16Float, StorageTextureAccess::WriteOnly),
            ),
        ),
    );
    let shader = assets.add(Shader::from_wgsl(
        include_str!("nearby.wgsl"),
        "nearby.wgsl",
    ));
    let steps = ["gather", "across", "down"].map(|entry| {
        cache.queue_compute_pipeline(ComputePipelineDescriptor {
            label: Some(entry.into()),
            layout: vec![layout.clone()],
            shader: shader.clone(),
            entry_point: Some(entry.into()),
            ..default()
        })
    });
    commands.insert_resource(Pipelines { layout, steps });
}
fn fill(
    _view: ViewQuery<(), With<Reads>>,
    sky: Option<Res<Sky>>,
    images: Res<RenderAssets<GpuImage>>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    pipelines: Res<Pipelines>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let Some(sky) = sky else { return };
    let image = |handle| images.get(handle).map(|i| &i.texture_view);
    let (Some(data), Some(moon), Some(half), Some(done)) = (
        buffers.get(&sky.data),
        image(&sky.moon),
        image(&sky.halfway),
        image(&sky.nearby),
    ) else {
        return;
    };
    let layout = cache.get_bind_group_layout(&pipelines.layout);
    let recorder = ctx.diagnostic_recorder();
    let recorder = recorder.as_deref();
    let span = recorder.time_span(ctx.command_encoder(), "nearby");
    for (step, (from, to)) in
        (pipelines.steps.iter()).zip([(moon, done), (done, half), (half, done)])
    {
        let Some(pipeline) = cache.get_compute_pipeline(*step) else {
            continue;
        };
        let group = device.create_bind_group(
            "nearby",
            &layout,
            &BindGroupEntries::sequential((data.buffer.as_entire_binding(), from, to)),
        );
        let mut pass =
            (ctx.command_encoder()).begin_compute_pass(&ComputePassDescriptor::default());
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(SIZE.div_ceil(8), SIZE.div_ceil(8), 1);
    }
    span.end(ctx.command_encoder());
}
