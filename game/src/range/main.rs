use bellward_effects::{LIVE, Range, Vertex};
use bevy::{
    app::ScheduleRunnerPlugin,
    asset::{RenderAssetUsages, uuid_handle},
    camera::{RenderTarget, visibility::NoFrustumCulling},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    input::mouse::AccumulatedMouseScroll,
    mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureFormat,
            TextureUsages, VertexFormat,
        },
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    shader::ShaderRef,
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::time::Duration;
mod bouts;
mod casts;
mod company;
mod course;
mod deaths;
mod figures;
mod grounds;
mod lineup;
mod rules_demo;
mod ui;
mod worlds;

const INK: Handle<Shader> = uuid_handle!("02e9ecd1-bc03-4e26-802c-828f21963f37");
const STROKE: MeshVertexAttribute =
    MeshVertexAttribute::new("Ink", 7719102, VertexFormat::Float32x4);

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Ink {
    #[uniform(0)]
    rows: [Vec4; 28],
    transparent: bool,
}
impl Material for Ink {
    fn vertex_shader() -> ShaderRef {
        INK.into()
    }
    fn fragment_shader() -> ShaderRef {
        INK.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.transparent {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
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
        ])?];
        desc.primitive.cull_mode = None;
        Ok(())
    }
}
#[derive(Resource, Default)]
struct Game(Range);
#[derive(Component)]
struct Layer(bool);
#[derive(Resource)]
struct Capture {
    path: String,
    frame: usize,
    target: Handle<Image>,
    size: UVec2,
    /// Save only the last frame of each scene.
    last: bool,
    series: Vec<(String, u32, f32, f32, grounds::Overlay)>,
    completed: usize,
}
fn main() {
    let mut app = App::new();
    let capture = std::env::var("RANGE_CAPTURE").ok();
    if let Some(path) = capture {
        let series = std::env::var("GROUNDS_SEQUENCE")
            .ok()
            .map(|spec| {
                spec.split(';')
                    .map(|entry| {
                        let mut fields = entry.split(',');
                        (
                            fields.next().unwrap().to_owned(),
                            fields.next().unwrap().parse().unwrap(),
                            fields.next().unwrap_or("1").parse().unwrap(),
                            fields.next().unwrap_or("0").parse().unwrap(),
                            grounds::Overlay::parse(fields.next()),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f32(
            1. / 30.,
        )))
        .insert_resource(Capture {
            path,
            frame: 0,
            target: default(),
            size: capture_size(),
            last: std::env::var_os("GROUNDS_LAST").is_some(),
            series,
            completed: 0,
        })
        .add_systems(Update, capture_frame.before(render));
    } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bellward  /  The training grounds".into(),
                resolution: (1280, 780).into(),
                ..default()
            }),
            ..default()
        }));
    }
    let over = worlds::Over::default();
    let mut game = Game::default();
    let mut session = grounds::Session::default();
    session.sides = bouts::wish();
    session.world = worlds::wish(&mut game.0, &over);
    app.add_plugins((
        MaterialPlugin::<Ink>::default(),
        MaterialPlugin::<figures::Figure>::default(),
        MaterialPlugin::<ui::Paint>::default(),
    ))
    .insert_resource(game)
    .insert_resource(session)
    .insert_resource(over)
    .add_systems(Last, (worlds::end, worlds::leave).chain())
    .add_systems(
        Startup,
        (
            setup,
            figures::setup,
            ui::setup.after(setup),
            grounds::start.after(setup),
        ),
    )
    .add_systems(
        Update,
        (
            grounds::input
                .before(render)
                .run_if(not(resource_exists::<Capture>)),
            render,
            (figures::update, ui::update).after(render),
        ),
    )
    .run();
}
/// `GROUNDS_SIZE=2560x1440`, or the size of the default window.
fn capture_size() -> UVec2 {
    std::env::var("GROUNDS_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or(UVec2::new(1280, 780))
}
fn setup(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    mut materials: ResMut<Assets<Ink>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    capture: Option<ResMut<Capture>>,
) {
    shaders
        .insert(
            INK.id(),
            Shader::from_wgsl(include_str!("../../web/ink.wgsl"), "ink.wgsl"),
        )
        .unwrap();
    let mut camera = commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Sample4,
        Transform::from_xyz(0., 14., 9.).looking_at(Vec3::ZERO, Vec3::Y),
        Bloom {
            intensity: 0.16,
            composite_mode: BloomCompositeMode::Additive,
            prefilter: BloomPrefilter {
                threshold: 0.72,
                threshold_softness: 0.2,
            },
            ..Bloom::NATURAL
        },
    ));
    if let Some(mut capture) = capture {
        let mut image = Image::new_target_texture(
            capture.size.x,
            capture.size.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        );
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        capture.target = images.add(image);
        camera.insert(RenderTarget::Image(capture.target.clone().into()));
    }
    for transparent in [false, true] {
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        commands.spawn((
            Layer(transparent),
            Mesh3d(meshes.add(mesh)),
            NoFrustumCulling,
            MeshMaterial3d(materials.add(Ink {
                rows: [Vec4::ZERO; 28],
                transparent,
            })),
        ));
    }
}
fn capture_frame(
    mut c: ResMut<Capture>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut session: ResMut<grounds::Session>,
) {
    c.frame += 1;
    if !c.series.is_empty() {
        if c.frame < 48 {
            return;
        }
        let g = &mut game.0;
        let frame = c.frame - 48;
        let mut offset = 0;
        for (name, count, zoom, yaw, overlay) in &c.series {
            if frame < offset + *count as usize {
                let t = (frame - offset) as u32;
                if t == 0 {
                    session.reset(g);
                    session.overlay(*overlay);
                    g.frame.cam.zoom = *zoom;
                    g.frame.cam.yaw = *yaw;
                }
                session.study(g, name, t);
                if c.last && t + 1 < *count {
                    break;
                }
                let file = format!("{}-{frame:04}.png", c.path);
                commands
                    .spawn(Screenshot::image(c.target.clone()))
                    .observe(save_to_disk(file))
                    .observe(
                        |_: On<ScreenshotCaptured>,
                         mut capture: ResMut<Capture>,
                         mut exit: MessageWriter<AppExit>| {
                            capture.completed += 1;
                            let last = capture.last;
                            if capture.completed
                                == capture
                                    .series
                                    .iter()
                                    .map(|(_, n, ..)| if last { 1 } else { *n as usize })
                                    .sum::<usize>()
                            {
                                exit.write(AppExit::Success);
                            }
                        },
                    );
                break;
            }
            offset += *count as usize;
        }
        return;
    }
    if c.frame == 48 {
        commands
            .spawn(Screenshot::image(c.target.clone()))
            .observe(save_to_disk(c.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
fn write_vertices(mesh: &mut Mesh, vertices: &[Vertex]) {
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vertices.iter().map(|v| v.position).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vertices.iter().map(|v| v.color).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(STROKE, vertices.iter().map(|v| v.ink).collect::<Vec<_>>());
}
type RenderKey = (u32, f32, f32, f32, u32, usize);
fn render(
    mut state: ResMut<Game>,
    (time, window): (Res<Time>, Option<Single<&Window>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Ink>>,
    mut layers: Query<(&Layer, &Mesh3d, &MeshMaterial3d<Ink>, &mut Visibility)>,
    mut previous: Local<Option<RenderKey>>,
    mut session: ResMut<grounds::Session>,
    capture: Option<Res<Capture>>,
) {
    let still = capture.map_or(1280. / 780., |c| c.size.x as f32 / c.size.y as f32);
    let aspect = window.map_or(still, |w| w.width() / w.height().max(1.));
    let g = &mut state.0;
    let key = (
        g.server.snapshot().tick,
        g.frame.cam.yaw,
        g.frame.cam.zoom,
        aspect,
        session.seed,
        session.human,
    );
    if !g.playing && *previous == Some(key) {
        return;
    }
    *previous = Some(key);
    session.draw(g, time.delta_secs(), aspect);
    for (layer, mesh, mat, mut visible) in layers.iter_mut() {
        let v = if layer.0 { &g.frame.fx } else { &g.frame.solid };
        *visible = if v.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if !v.is_empty() {
            write_vertices(&mut meshes.get_mut(&mesh.0).unwrap(), v);
            materials.get_mut(&mat.0).unwrap().rows = g.frame.uniforms.map(Vec4::from_array);
        }
    }
}
