//! The light that buildings change. A camera that looks down from the moon draws them into a map of
//! heights, and every shader of the grounds reads that map and the list of lamps through `sky.wgsl`.
use super::*;
use bellward_effects::{
    Camera as View,
    build::{self, land::LAND},
};
use bevy::{
    camera::{CompositingSpace, Hdr, visibility::RenderLayers},
    render::{
        RenderApp,
        extract_resource::ExtractResource,
        render_resource::{Extent3d, TextureDimension, TextureUsages},
        storage::ShaderBuffer,
    },
};

const TEXT: &str = include_str!("sky.wgsl");
/// The shared light with its switches. `RANGE_LOOK=contact,rim` turns the ones that it does not name
/// off, to compare pictures and times.
pub fn text() -> String {
    let wanted = std::env::var("RANGE_LOOK").ok();
    let on = |name| (wanted.as_ref()).is_none_or(|w| w.split(',').any(|w| w == name));
    format!(
        "const CONTACT={};\nconst SOFT={};\nconst RIM={};\n{}{TEXT}",
        on("contact"),
        on("soft"),
        on("rim"),
        glows::text()
    )
}
/// Lamps that shine at the same time.
pub const MOST: usize = WIDE + 64;
/// How many of them may stand on posts along the roads. They come first and shine further.
pub const WIDE: usize = 24;
pub const SIZE: u32 = 2048;
/// Rows before the lamps.
const HEAD: usize = 5;
const ROWS: usize = HEAD + MOST + glows::ROWS;
/// Layer 1 belongs to the page, see `ui`.
const LAYER: usize = 2;
/// For shaders of things that cast shadows. They are drawn by both cameras.
pub fn native() -> String {
    format!(
        "import bevy_pbr::render::mesh_view_bindings::view;\n{}\
         fn from_moon() -> bool {{ return view.world_position.y>500.; }}\n\
         fn project(v:vec4f, x:vec4f, y:vec4f, z:vec4f) -> vec4f {{\n\
         if from_moon() {{ return vec4f(dot(sky.right,v),dot(sky.up,v),0.5+dot(sky.sun,v)/120.,1.); }}\n\
         return vec4f(dot(x,v),dot(y,v),dot(z,v),1.);\n}}\n",
        text()
    )
}
/// Toward the moon, as SUN in the shaders.
const SUN: Vec3 = Vec3::new(0.420, 0.840, 0.344);

/// What a material needs to read the light.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Sky {
    pub data: Handle<ShaderBuffer>,
    pub moon: Handle<Image>,
    /// What stands near each place of the moon map, and room to work it out.
    pub nearby: Handle<Image>,
    pub halfway: Handle<Image>,
    pub ground: Handle<Image>,
}
#[derive(Component)]
pub struct Moon;

/// For everything that casts a shadow: seen by the player and by the moon.
pub fn casts() -> RenderLayers {
    RenderLayers::from_layers(&[0, LAYER])
}
pub fn shadow_only() -> RenderLayers {
    RenderLayers::layer(LAYER)
}
pub fn setup(
    mut commands: Commands,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut images: ResMut<Assets<Image>>,
) {
    let moon = images.add(Image::new_target_texture(
        SIZE,
        SIZE,
        TextureFormat::Rgba16Float,
        None,
    ));
    let data = buffers.add(ShaderBuffer::from(vec![0u8; ROWS * 16]));
    commands.spawn((
        Moon,
        Camera3d::default(),
        Camera {
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::linear_rgba(-1000., 0., 0., 1.)),
            ..default()
        },
        Hdr,
        CompositingSpace::Linear,
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
        RenderTarget::Image(moon.clone().into()),
        RenderLayers::layer(LAYER),
        // The shaders tell the two cameras apart by this height.
        Transform::from_xyz(0., 1000., 0.).looking_at(Vec3::ZERO, Vec3::X),
    ));
    let [nearby, halfway] = std::array::from_fn(|_| {
        let size = nearby::SIZE;
        let format = TextureFormat::Rgba16Float;
        let mut image = Image::new_target_texture(size, size, format, None);
        image.texture_descriptor.usage =
            TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
        images.add(image)
    });
    let land = &*LAND;
    let ground = images.add(Image::new(
        Extent3d {
            width: land.size.0 as u32,
            height: land.size.1 as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytemuck::cast_slice(&land.data).to_vec(),
        TextureFormat::Rgba32Float,
        RenderAssetUsages::RENDER_WORLD,
    ));
    commands.insert_resource(Sky {
        data,
        moon,
        nearby,
        halfway,
        ground,
    });
}
impl Sky {
    /// Lays the map over the buildings and characters in the picture. `glows` is from `glows::rows`.
    #[allow(clippy::too_many_arguments)]
    pub fn write(
        &self,
        buffers: &mut Assets<ShaderBuffer>,
        cam: &View,
        on: bool,
        time: f32,
        lamps: &[Vec4],
        wide: usize,
        glows: &[Vec4],
    ) {
        let sun = SUN.normalize();
        let right = Vec3::Y.cross(sun).normalize();
        let up = sun.cross(right);
        let half = cam.width * 0.6 + 5.;
        // Whole texels only, or edges would crawl while the view moves.
        let texel = 2. * half / SIZE as f32;
        let middle = Vec3::new(cam.center.x, 0., cam.center.y);
        let place =
            |axis: Vec3| (axis / half).extend(-(middle.dot(axis) / texel).round() * texel / half);
        let mut data = vec![
            place(right),
            place(up),
            sun.extend(-middle.dot(sun)),
            Vec4::new(
                lamps.len() as f32,
                f32::from(u8::from(on)),
                SIZE as f32,
                time,
            ),
            LAND.low.extend(build::land::FINE).extend(wide as f32),
        ];
        data.extend(lamps.iter().take(MOST));
        data.resize(HEAD + MOST, Vec4::ZERO);
        data.extend(glows);
        let bytes: Vec<u8> = bytemuck::cast_slice(&data).to_vec();
        let _ = buffers.insert(self.data.id(), ShaderBuffer::from(bytes));
    }
}
