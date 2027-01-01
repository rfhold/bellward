use bellward_effects::{LIVE, Range};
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
            AsBindGroup, ColorWrites, RenderPipelineDescriptor, SpecializedMeshPipelineError,
            TextureFormat, TextureUsages, VertexFormat,
        },
        storage::ShaderBuffer,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    shader::ShaderRef,
    window::{ExitCondition, PresentMode},
    winit::{UpdateMode, WinitPlugin, WinitSettings},
};
use std::time::Duration;
mod beasts;
mod bouts;
mod casts;
mod chat;
mod company;
mod course;
mod crafts;
mod deaths;
mod duels;
mod figures;
mod gather;
mod glows;
mod grounds;
mod houses;
mod kept;
mod keys;
mod launcher;
mod lineup;
mod looks;
mod nearby;
mod plumes;
mod rebalance;
mod roar;
mod rules_demo;
mod sky;
mod strokes;
mod ui;
mod worlds;

const INK: Handle<Shader> = uuid_handle!("02e9ecd1-bc03-4e26-802c-828f21963f37");
/// Drawn by `kept`; what is painted anew with every frame lies in `strokes`.
const STROKE: MeshVertexAttribute =
    MeshVertexAttribute::new("Ink", 7719102, VertexFormat::Float32x4);

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Ink {
    #[uniform(0)]
    rows: [Vec4; bellward_effects::ROWS],
    #[storage(3, read_only)]
    sky: Handle<ShaderBuffer>,
    #[texture(4)]
    #[sampler(6)]
    moon: Handle<Image>,
    #[texture(7)]
    nearby: Handle<Image>,
    #[texture(5, sample_type = "float", filterable = false)]
    ground: Handle<Image>,
    #[storage(8, read_only)]
    strokes: Handle<ShaderBuffer>,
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
        let number = strokes::NUMBER.at_shader_location(0);
        desc.vertex.buffers = vec![layout.0.get_layout(&[number])?];
        desc.primitive.cull_mode = None;
        // What is painted over the ground leaves its mark, see `bend` in plume.wgsl.
        let targets = desc.fragment.iter_mut().flat_map(|f| &mut f.targets);
        for target in targets.flatten().filter(|t| t.blend.is_some()) {
            target.write_mask = ColorWrites::COLOR;
        }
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
    lineup::invite();
    worlds::check_scene();
    rebalance::first();
    let mut app = App::new();
    let mut session = grounds::Session::default();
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
    } else if let Some(bench) = Bench::read() {
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .insert_resource(Capture {
            path: String::new(),
            frame: 0,
            target: default(),
            size: capture_size(),
            last: false,
            series: vec![],
            completed: 0,
        })
        .insert_resource(bench)
        .add_systems(Update, bench_frame.before(render));
        if std::env::var_os("RANGE_PASSES").is_some() {
            app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
        }
    } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bellward".into(),
                resolution: (1280, 780).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(WinitSettings {
            unfocused_mode: UpdateMode::reactive_low_power(BEHIND),
            ..WinitSettings::game()
        });
        // Captures keep the defaults.
        session.load();
        app.add_systems(Startup, grounds::find_ways.after(grounds::start));
    }
    let over = worlds::Over::default();
    let mut game = Game::default();
    session.sides = bouts::wish();
    session.animal = beasts::wish();
    session.launcher = launcher::wish();
    session.world = worlds::wish(&mut game.0, &over);
    session.remote = worlds::remote(&mut game.0, &mut session.bots.bonds, &over);
    app.add_plugins((
        MaterialPlugin::<Ink>::default(),
        MaterialPlugin::<figures::Figure>::default(),
        MaterialPlugin::<houses::Masonry>::default(),
        MaterialPlugin::<kept::Grown>::default(),
        MaterialPlugin::<ui::Paint>::default(),
        nearby::NearbyPlugin,
        strokes::StrokesPlugin,
        plumes::PlumePlugin,
    ))
    .insert_resource(game)
    .insert_resource(session)
    .insert_resource(over)
    .add_systems(Last, (worlds::end, worlds::leave).chain())
    .add_systems(
        Startup,
        (
            sky::setup,
            setup.after(sky::setup),
            figures::setup.after(sky::setup),
            houses::setup.after(sky::setup),
            kept::setup.after(sky::setup),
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
            launcher::doors.before(render).after(grounds::input),
            pace,
            render,
            (figures::update, houses::update, kept::update, ui::update).after(render),
        ),
    )
    .run();
}
/// `RANGE_BENCH="9,-1,0.4;44,6,0.8"` plays at these places and zooms without a window and prints how
/// long the frames take. A fourth number runs east at that pace. `station/anvil,0.8` begins with that
/// scene in place of `x,z`. `RANGE_SHOTS=path` saves a picture of live play now and then.
/// `RANGE_PASSES=1` adds how long each pass takes on the graphics card, which slows the frame a little.
#[derive(Resource)]
struct Bench {
    places: Vec<([f32; 4], Option<String>)>,
    shots: Option<String>,
    frame: usize,
    last: std::time::Instant,
    times: Vec<f32>,
}
impl Bench {
    const WARM: usize = 240;
    const COUNT: usize = 900;
    fn read() -> Option<Self> {
        let spec = std::env::var("RANGE_BENCH").ok()?;
        let places = spec.split(';').map(|place| {
            let (scene, zoom) = place.split_once(',').expect("a place and a zoom");
            if scene.contains('/') {
                return ([0., 0., zoom.parse().unwrap(), 0.], Some(scene.into()));
            }
            let mut n = place.split(',').map(|v| v.parse().unwrap());
            (std::array::from_fn(|_| n.next().unwrap_or(0.)), None)
        });
        Some(Self {
            places: places.collect(),
            shots: std::env::var("RANGE_SHOTS").ok(),
            frame: 0,
            last: std::time::Instant::now(),
            times: vec![],
        })
    }
}
/// `again:90/Fire` starts the scene anew every 90 frames. In `chains/` people cast for as long as it runs.
fn again(scene: &str) -> (&str, Option<u32>) {
    if let Some((every, name)) = scene.strip_prefix("again:").and_then(|s| s.split_once('/')) {
        return (name, every.parse().ok());
    }
    (scene, scene.starts_with("chains/").then_some(u32::MAX))
}
fn bench_frame(
    mut b: ResMut<Bench>,
    mut game: ResMut<Game>,
    mut session: ResMut<grounds::Session>,
    mut commands: Commands,
    capture: Res<Capture>,
    passes: Res<bevy::diagnostic::DiagnosticsStore>,
    strokes: Res<strokes::Strokes>,
    mut exit: MessageWriter<AppExit>,
) {
    let took = b.last.elapsed().as_secs_f32() * 1000.;
    b.last = std::time::Instant::now();
    let length = Bench::WARM + Bench::COUNT;
    let (place, k) = (b.frame / length, b.frame % length);
    let Some(([x, z, zoom, pace], scene)) = b.places.get(place).cloned() else {
        exit.write(AppExit::Success);
        return;
    };
    let g = &mut game.0;
    if k == 0 {
        if let Some(name) = &scene {
            session.field = false;
            session.reset(g);
            session.study(g, again(name).0, 0);
        } else {
            g.server.stage().0[0].at = Vec2::new(x, z);
        }
        g.frame.cam.zoom = zoom;
        g.playing = true;
        b.times.clear();
    } else if k > Bench::WARM {
        b.times.push(took);
    }
    if let Some((name, Some(every))) = scene.as_deref().map(again) {
        session.study(g, name, k as u32 % every);
    }
    if pace > 0. && k > Bench::WARM {
        g.server.stage().0[0].at.x += pace * took / 1000.;
    }
    if let Some(path) = b.shots.as_ref().filter(|_| k > Bench::WARM && k % 37 == 0) {
        commands
            .spawn(Screenshot::image(capture.target.clone()))
            .observe(save_to_disk(format!("{path}-{place}-{k:04}.png")));
    }
    if k + 1 == length {
        b.times.sort_by(f32::total_cmp);
        let at = |share: f32| b.times[(share * (b.times.len() - 1) as f32) as usize];
        println!(
            "BENCH {} zoom {zoom} pace {pace}: median {:.2} ms, 99% {:.2} ms, worst {:.2} ms, {} vertices, {} bodies, {} meshes",
            scene.unwrap_or(format!("{x},{z}")),
            at(0.5),
            at(0.99),
            at(1.),
            strokes.used(0),
            g.frame.figures.owners.len(),
            g.frame.figures.draws.len()
        );
        // The moon's camera and the player's share the names of their passes, in this order.
        let mut all = vec![];
        for d in (passes.iter()).filter(|d| d.path().as_str().ends_with("/elapsed_gpu")) {
            let (mut parts, mut frames, mut last, mut i) = (vec![], 0., None, 0);
            for m in d.measurements() {
                if last != Some(m.time) {
                    (last, i) = (Some(m.time), 0);
                    frames += 1.;
                }
                if parts.len() == i {
                    parts.push(0.);
                }
                parts[i] += m.value;
                i += 1;
            }
            parts.iter_mut().for_each(|p| *p /= frames);
            all.push((parts.iter().sum::<f64>(), d.path().as_str(), parts));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (ms, name, parts) in all {
            println!("PASS {ms:.3} ms {name} {parts:.3?}");
        }
    }
    b.frame += 1;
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
    (sky, mut strokes): (Res<sky::Sky>, ResMut<strokes::Strokes>),
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    capture: Option<ResMut<Capture>>,
) {
    shaders
        .insert(INK.id(), Shader::from_wgsl(ink(), "ink.wgsl"))
        .unwrap();
    let mut camera = commands.spawn((
        Camera3d {
            // The effects pass reads how far away things are.
            depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING)
                .into(),
            ..default()
        },
        nearby::Reads,
        plumes::Smokes,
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
        let (mesh, data) = strokes.add(&mut meshes, &mut buffers);
        commands.spawn((
            Layer(transparent),
            Mesh3d(mesh),
            NoFrustumCulling,
            MeshMaterial3d(materials.add(Ink {
                rows: [Vec4::ZERO; bellward_effects::ROWS],
                sky: sky.data.clone(),
                moon: sky.moon.clone(),
                nearby: sky.nearby.clone(),
                ground: sky.ground.clone(),
                strokes: data,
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
                    session.field = ![
                        "town/", "world/", "walk/", "goal/", "work/", "herd/", "slope/", "fight/",
                        "duel/", "station/", "launcher",
                    ]
                    .iter()
                    .any(|scene| name.starts_with(scene));
                    session.launcher = None;
                    session.reset(g);
                    session.overlay(*overlay);
                    session.roofless = name.ends_with("/off");
                    let map = std::env::var("GROUNDS_MAP").ok();
                    if let Some(step) = map.and_then(|v| v.parse().ok()) {
                        session.zoom = step;
                    }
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
/// The main shader with the light of buildings in its place.
fn ink() -> String {
    let (start, rest) = include_str!("ink.wgsl")
        .split_once("// SKY")
        .expect("SKY in ink.wgsl");
    format!("{start}{}\n//{rest}", sky::text())
}
type RenderKey = (u32, f32, f32, f32, usize, usize);
/// From one picture to the next without the focus. The world catches up on every tick.
const BEHIND: Duration = Duration::from_millis(50);
/// Waiting for the screen would hold up the world while another window covers this one.
fn pace(mut window: Single<&mut Window>) {
    let mode = if window.focused {
        PresentMode::default()
    } else {
        PresentMode::Mailbox
    };
    if window.present_mode != mode {
        window.present_mode = mode;
    }
}
fn render(
    mut state: ResMut<Game>,
    (time, window): (Res<Time<Real>>, Option<Single<&Window>>),
    (mut meshes, mut buffers): (ResMut<Assets<Mesh>>, ResMut<Assets<ShaderBuffer>>),
    mut strokes: ResMut<strokes::Strokes>,
    mut materials: ResMut<Assets<Ink>>,
    mut layers: Query<(&Layer, &MeshMaterial3d<Ink>, &mut Visibility)>,
    mut previous: Local<Option<RenderKey>>,
    mut session: ResMut<grounds::Session>,
    capture: Option<Res<Capture>>,
    mut plain: Local<Option<bool>>,
    mut sea: Local<roar::Sea>,
    mut plumes: ResMut<plumes::Plumes>,
) {
    let audible = window.is_some() && capture.is_none() && state.0.playing;
    sea.listen(audible, state.0.server.snapshot());
    let still = capture.map_or(1280. / 780., |c| c.size.x as f32 / c.size.y as f32);
    let aspect = window.map_or(still, |w| w.width() / w.height().max(1.));
    let g = &mut state.0;
    let key = (
        g.server.snapshot().tick,
        g.frame.cam.yaw,
        g.frame.cam.zoom,
        aspect,
        session.human,
        session.launcher.as_ref().map_or(0, |l| l.drawn),
    );
    if !g.playing && session.remote.is_none() && *previous == Some(key) {
        return;
    }
    *previous = Some(key);
    // RANGE_PLAIN sends everything with every frame, to compare.
    g.frame.kept.on = !*plain.get_or_insert_with(|| std::env::var_os("RANGE_PLAIN").is_some());
    session.draw(g, time.delta_secs(), aspect);
    plumes.read(&g.frame);
    let painted = [&mut g.frame.solid, &mut g.frame.fx];
    strokes.hand_over(painted, &mut meshes, &mut buffers);
    for (layer, mat, mut visible) in layers.iter_mut() {
        let empty = strokes.used(layer.0 as usize) == 0;
        *visible = if empty {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if !empty {
            materials.get_mut(&mat.0).unwrap().rows = g.frame.uniforms.map(Vec4::from_array);
        }
    }
}
