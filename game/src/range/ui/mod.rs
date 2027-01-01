//! The game UI: one mesh, drawn by its own camera over the finished world.
//!
//! `layout` says where things are, `facts` what items do, `hud`, `map` and
//! `panel` draw, and `demo` sets up scenes for captures. The simulation is only read.
use super::*;
use crate::grounds::Session;
use bevy::{
    camera::{CameraOutputMode, visibility::RenderLayers},
    render::render_resource::BlendState,
};
pub mod atlas;
pub mod chest;
pub mod demo;
mod facts;
pub mod hud;
mod invite;
pub mod launcher;
pub mod layout;
mod map;
pub mod page;
mod panel;
pub mod shop;
mod skills;
pub mod stake;
pub mod station;
mod talk;
pub mod trade;
mod work;
pub use facts::{LOG_TIME, RING_KEYS, chips};
pub use map::{Lie, REACH};
use page::{Dot, Page};

/// The state the whole UI shows and its clicks go by.
pub fn state(g: &Range) -> &bellward_effects::sim::Snapshot {
    g.view()
}

const SHADER: Handle<Shader> = uuid_handle!("84c91f29-660b-4071-ad0c-a7a649c84154");
const SHAPE: MeshVertexAttribute =
    MeshVertexAttribute::new("Shape", 7719103, VertexFormat::Float32x4);
const LAYER: RenderLayers = RenderLayers::layer(1);

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Paint {
    #[texture(0)]
    #[sampler(1)]
    letters: Handle<Image>,
    #[texture(2)]
    #[sampler(3)]
    icons: Handle<Image>,
}
impl Material for Paint {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn specialize(
        _: &MaterialPipeline,
        d: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        d.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(1),
            STROKE.at_shader_location(2),
            SHAPE.at_shader_location(3),
        ])?];
        d.primitive.cull_mode = None;
        Ok(())
    }
}
/// Run after the main camera exists, because captures share its target.
pub fn setup(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    meshes: Res<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
    capture: Option<Res<Capture>>,
) {
    shaders
        .insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("ui.wgsl"), "ui.wgsl"),
        )
        .unwrap();
    let letters = figures::png(include_bytes!("../../../assets/ui/letters.png"), false);
    let paint = Paint {
        letters: images.add(letters),
        icons: images.add(atlas::sheet()),
    };
    commands.spawn((
        Mesh3d(meshes.reserve_handle()),
        Visibility::Hidden,
        NoFrustumCulling,
        LAYER,
        MeshMaterial3d(paints.add(paint)),
    ));
    // A second camera keeps bloom and antialiasing of the world off the UI.
    let mut camera = commands.spawn((
        Camera3d::default(),
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            ..default()
        },
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
        LAYER,
    ));
    if let Some(capture) = capture {
        camera.insert(RenderTarget::Image(capture.target.clone().into()));
    }
}

/// Short movements. Each value is seconds since something happened.
pub struct Motion {
    body: usize,
    queued: Option<usize>,
    stack: u8,
    rune: f32,
    /// Health the bar still shows as just lost.
    trail: f32,
    hp: f32,
    hit: f32,
    cooling: [bool; 3],
    /// Second wind came back, and each ring became ready.
    ready: [f32; 3],
    /// Metres from the middle of the map to its rim.
    reach: f32,
    /// The land on the map.
    chart: Option<map::Chart>,
    /// Angle on the screen away from the aim, for the runes.
    behind: f32,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            body: 0,
            queued: None,
            stack: 1,
            rune: 9.,
            trail: 100.,
            hp: 100.,
            hit: 9.,
            cooling: [false; 3],
            ready: [9.; 3],
            reach: map::REACH[1],
            chart: None,
            behind: 2.4,
        }
    }
}
impl Motion {
    fn step(&mut self, dt: f32, p: &Session, g: &Range) {
        let s = state(g);
        let f = s.controlled();
        for t in [&mut self.rune, &mut self.hit] {
            *t += dt;
        }
        if (self.queued, self.stack) != (p.queued, p.stack) {
            (self.queued, self.stack, self.rune) = (p.queued, p.stack, 0.);
        }
        let hp = s.own_health();
        if self.body != s.you() {
            self.body = s.you();
            (self.hp, self.trail, self.hit) = (hp, hp, 9.);
            self.cooling = [false; 3];
            self.ready = [9.; 3];
        }
        if hp < self.hp - 0.5 {
            self.hit = 0.;
        }
        self.hp = hp;
        self.trail = self.trail.min(f.most_health(&s.balance()));
        self.trail = if hp >= self.trail {
            hp
        } else if self.hit > 0.25 {
            (self.trail - dt * 70.).max(hp)
        } else {
            self.trail
        };
        let ring = |n| f.ring_cooldown(n).map_or(0, |c| c.0);
        for (i, cd) in [u32::from(f.broken || f.tired), ring(0), ring(1)]
            .into_iter()
            .enumerate()
        {
            self.ready[i] += dt;
            if self.cooling[i] && cd == 0 {
                self.ready[i] = 0.;
            }
            self.cooling[i] = cd > 0;
        }
        let ease = 1. - (-dt * 12.).exp();
        if !self
            .chart
            .as_ref()
            .is_some_and(|c| c.large == p.large && c.fits(s))
        {
            let new = if p.large {
                map::Chart::large
            } else {
                map::Chart::new
            };
            self.chart = Some(new(s));
        }
        self.reach += (map::REACH[p.zoom] - self.reach) * ease;
        // The player stands in the middle of the screen.
        let away = -g.cursor * Vec2::new(g.frame.cam.ratio, 1.);
        if away.length() > 0.08 {
            let turn = away.to_angle() - self.behind;
            self.behind += turn.sin().atan2(turn.cos()) * ease;
        }
    }
}
/// 1 at the start of a movement, 0 after `length` seconds.
fn fading(t: f32, length: f32) -> f32 {
    (1. - t / length).clamp(0., 1.).powi(2)
}

pub fn update(
    session: Res<Session>,
    (game, time): (Res<Game>, Res<Time>),
    capture: Option<Res<Capture>>,
    window: Option<Single<&Window>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut layer: Single<(&Mesh3d, &mut Visibility), With<MeshMaterial3d<Paint>>>,
    mut motion: Local<Motion>,
    mut spent: Local<Vec<f32>>,
) {
    let begun = std::time::Instant::now();
    let dt = if session.scripted {
        1. / 60.
    } else {
        time.delta_secs()
    };
    motion.step(dt, &session, &game.0);
    let size = Page::size(game.0.frame.cam.ratio);
    let tall = capture.map_or_else(
        || window.map_or(720., |w| w.physical_height() as f32),
        |c| c.size.y as f32,
    );
    let mut page = Page {
        w: size.x,
        h: size.y,
        scale: tall / size.y,
        dots: vec![],
    };
    if session.hud {
        hud::paint(&mut page, &session, &game.0, &motion);
    }
    if page.dots.is_empty() {
        *layer.1 = Visibility::Hidden;
        return;
    }
    *layer.1 = Visibility::Visible;
    let mut mesh = meshes
        .get_or_insert_with(layer.0.0.id(), || {
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
        })
        .unwrap();
    write(&mut mesh, &page.dots);
    if session.scripted && std::env::var_os("UI_TIMING").is_some() {
        spent.push(begun.elapsed().as_secs_f32() * 1000.);
        if spent.len() == 200 {
            spent.sort_by(f32::total_cmp);
            info!(
                "UI build: median {:.3} ms, worst {:.3} ms, {} vertices",
                spent[100],
                spent[199],
                page.dots.len()
            );
            spent.clear();
        }
    }
}
fn write(mesh: &mut Mesh, dots: &[Dot]) {
    let all = |f: fn(&Dot) -> [f32; 4]| dots.iter().map(f).collect::<Vec<_>>();
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        dots.iter().map(|d| d.position).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, all(|d| d.color));
    mesh.insert_attribute(STROKE, all(|d| d.uv));
    mesh.insert_attribute(SHAPE, all(|d| d.shape));
}
