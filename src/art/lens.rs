use crate::app::{Screen, Session, View};
use crate::game::Game;
use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{
        FullscreenShader,
        core_3d::graph::{Core3d, Node3d},
    },
    ecs::query::QueryItem,
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_graph::{
            NodeRunError, RenderGraphContext, RenderGraphExt, RenderLabel, ViewNode, ViewNodeRunner,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, texture_depth_2d_multisampled, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice},
        view::{ViewDepthTexture, ViewTarget},
    },
};

pub(super) struct Optics;

pub(super) fn camera() -> Camera3d {
    Camera3d {
        depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING)
            .into(),
        ..default()
    }
}

#[derive(Component, Default, Clone, Copy, ExtractComponent, ShaderType)]
pub(super) struct Lens {
    projection: Vec4,
    grading: Vec4,
}

impl Plugin for Optics {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "lens.wgsl");
        app.add_plugins((
            ExtractComponentPlugin::<Lens>::default(),
            UniformComponentPlugin::<Lens>::default(),
        ))
        .add_systems(Update, focus.after(crate::app::camera));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .add_systems(RenderStartup, prepare)
                .add_render_graph_node::<ViewNodeRunner<Pass>>(Core3d, Label)
                .add_render_graph_edges(
                    Core3d,
                    (
                        Node3d::EndMainPass,
                        Label,
                        Node3d::StartMainPassPostProcessing,
                    ),
                );
        }
    }
}

fn focus(
    view: Res<View>,
    s: Res<Session>,
    game: Res<Game>,
    camera: Single<(&Projection, &Transform, &mut Lens)>,
) {
    let (projection, tr, mut lens) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let portrait = match s.screen {
        Screen::Gear => 1.,
        Screen::Shop => 0.28,
        _ => 0.,
    };
    let kick = if s.screen == Screen::Playing && s.opts.shake {
        (game.shake * 3.3).min(1.)
    } else {
        0.
    };
    lens.projection = vec4(
        view.span,
        ortho.far - ortho.near,
        ortho.far - tr.translation.distance(view.focus),
        portrait,
    );
    let sky = super::Sky::over(&game);
    lens.grading = vec4(
        kick,
        f32::from(s.title()),
        sky.rain + 0.63 * sky.moon,
        sky.sunset,
    );
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct Label;

#[derive(Default)]
struct Pass;

#[derive(Resource)]
struct Pipeline {
    layout: BindGroupLayoutDescriptor,
    filter: Sampler,
    id: CachedRenderPipelineId,
}

fn prepare(
    mut commands: Commands,
    device: Res<RenderDevice>,
    server: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
    cache: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "lens_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_depth_2d_multisampled(),
                uniform_buffer::<Lens>(true),
            ),
        ),
    );
    let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("lens".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: load_embedded_asset!(server.as_ref(), "lens.wgsl"),
            targets: vec![Some(ViewTarget::TEXTURE_FORMAT_HDR.into())],
            ..default()
        }),
        ..default()
    });
    commands.insert_resource(Pipeline {
        layout,
        id,
        filter: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
    });
}

impl ViewNode for Pass {
    type ViewQuery = (
        &'static ViewTarget,
        &'static ViewDepthTexture,
        &'static Msaa,
        &'static DynamicUniformIndex<Lens>,
    );
    fn run(
        &self,
        _: &mut RenderGraphContext,
        context: &mut RenderContext,
        (view, depth, msaa, index): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        if !view.is_hdr() || *msaa == Msaa::Off {
            return Ok(());
        }
        let setup = world.resource::<Pipeline>();
        let cache = world.resource::<PipelineCache>();
        let Some(pipeline) = cache.get_render_pipeline(setup.id) else {
            return Ok(());
        };
        let uniforms = world.resource::<ComponentUniforms<Lens>>();
        let Some(binding) = uniforms.uniforms().binding() else {
            return Ok(());
        };
        let post = view.post_process_write();
        let bindings = context.render_device().create_bind_group(
            "lens",
            &cache.get_bind_group_layout(&setup.layout),
            &BindGroupEntries::sequential((post.source, &setup.filter, depth.view(), binding)),
        );
        let mut pass = context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("lens"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            ..default()
        });
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, &bindings, &[index.index()]);
        pass.draw(0..3, 0..1);
        Ok(())
    }
}
