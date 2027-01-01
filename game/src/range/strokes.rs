//! The triangles painted anew with every frame, lines and spells above all: one lasting buffer for each
//! layer, of which only the used part is written. The vertex shader picks its corner out of it by number.
use bellward_effects::Vertex;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{MeshVertexAttribute, PrimitiveTopology},
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems,
        render_asset::RenderAssets,
        render_resource::VertexFormat,
        renderer::RenderQueue,
        storage::{GpuShaderBuffer, ShaderBuffer},
    },
};

/// The number of a corner. Its own, as the meshes of the renderer share one buffer.
pub const NUMBER: MeshVertexAttribute =
    MeshVertexAttribute::new("Number", 7719103, VertexFormat::Uint32);
/// Bytes before the first corner: how many there are.
const HEAD: usize = 4;
const LEAST: usize = 4096;

pub struct StrokesPlugin;
impl Plugin for StrokesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Strokes>();
        if let Some(app) = app.get_sub_app_mut(RenderApp) {
            app.init_resource::<Sent>()
                .add_systems(ExtractSchedule, take)
                .add_systems(Render, write.in_set(RenderSystems::PrepareResources));
        }
    }
}

struct Layer {
    corners: Vec<Vertex>,
    used: usize,
    room: usize,
    data: Handle<ShaderBuffer>,
    mesh: Handle<Mesh>,
}
/// The solid layer and the transparent one.
#[derive(Resource, Default)]
pub struct Strokes {
    layers: Vec<Layer>,
    fresh: bool,
}
impl Strokes {
    pub fn add(
        &mut self,
        meshes: &mut Assets<Mesh>,
        buffers: &mut Assets<ShaderBuffer>,
    ) -> (Handle<Mesh>, Handle<ShaderBuffer>) {
        let (mesh, data) = (meshes.add(numbers(LEAST)), buffers.add(buffer(LEAST)));
        self.layers.push(Layer {
            corners: vec![],
            used: 0,
            room: LEAST,
            data: data.clone(),
            mesh: mesh.clone(),
        });
        (mesh, data)
    }
    pub fn used(&self, layer: usize) -> usize {
        self.layers[layer].used
    }
    /// Takes the painted corners and leaves an old list, which the next picture clears.
    pub fn hand_over(
        &mut self,
        painted: [&mut Vec<Vertex>; 2],
        meshes: &mut Assets<Mesh>,
        buffers: &mut Assets<ShaderBuffer>,
    ) {
        for (layer, corners) in self.layers.iter_mut().zip(painted) {
            std::mem::swap(&mut layer.corners, corners);
            layer.used = layer.corners.len();
            let room = room(layer.room, layer.used);
            if room != layer.room {
                layer.room = room;
                meshes.insert(layer.mesh.id(), numbers(room)).unwrap();
                buffers.insert(layer.data.id(), buffer(room)).unwrap();
            }
        }
        self.fresh = true;
    }
}
/// Grows by doubling and never shrinks, so that a long fight soon stops asking for more.
fn room(now: usize, used: usize) -> usize {
    if used <= now {
        now
    } else {
        used.next_power_of_two()
    }
}
fn bytes(corners: usize) -> usize {
    HEAD + corners * size_of::<Vertex>()
}
fn buffer(room: usize) -> ShaderBuffer {
    ShaderBuffer::with_size(bytes(room) as u64, RenderAssetUsages::RENDER_WORLD)
}
fn numbers(room: usize) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    // Whole triangles: a power of two is no multiple of three.
    .with_inserted_attribute(
        NUMBER,
        (0..room.next_multiple_of(3) as u32).collect::<Vec<_>>(),
    )
}

#[derive(Resource, Default)]
struct Sent(Vec<(AssetId<ShaderBuffer>, Vec<Vertex>, bool)>);
fn take(mut main: ResMut<MainWorld>, mut sent: ResMut<Sent>) {
    let Some(mut strokes) = main.get_resource_mut::<Strokes>() else {
        return;
    };
    if !std::mem::take(&mut strokes.fresh) {
        return;
    }
    let ids = strokes.layers.iter().map(|l| l.data.id());
    if sent.0.is_empty() {
        sent.0 = ids.map(|id| (id, vec![], false)).collect();
    }
    for (layer, (_, corners, waits)) in strokes.layers.iter_mut().zip(&mut sent.0) {
        std::mem::swap(&mut layer.corners, corners);
        *waits = true;
    }
}
fn write(
    mut sent: ResMut<Sent>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    queue: Res<RenderQueue>,
) {
    for (id, corners, waits) in sent.0.iter_mut().filter(|s| s.2) {
        let Some(to) = buffers.get(*id).map(|b| &b.buffer) else {
            continue;
        };
        // A larger one is on its way.
        if to.size() < bytes(corners.len()) as u64 {
            continue;
        }
        queue.write_buffer(to, 0, &(corners.len() as u32).to_le_bytes());
        queue.write_buffer(to, HEAD as u64, bytemuck::cast_slice(corners));
        *waits = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_buffer_grows_when_needed_and_then_stays() {
        assert_eq!(room(LEAST, 0), LEAST);
        assert_eq!(room(LEAST, LEAST), LEAST);
        assert_eq!(room(LEAST, LEAST + 1), 2 * LEAST);
        assert_eq!(room(2 * LEAST, 3), 2 * LEAST);
        let mut now = LEAST;
        let mut grown = 0;
        for used in (0..200_000).step_by(300) {
            let next = room(now, used);
            assert!(next >= used);
            grown += (next != now) as usize;
            now = next;
        }
        assert_eq!(grown, 6);
    }
    #[test]
    fn the_shader_reads_corners_as_they_lie_in_memory() {
        let floats = size_of::<Vertex>() / 4;
        assert!(include_str!("ink.wgsl").contains(&format!("let i=number*{floats}u;")));
        let v = Vertex {
            position: [0., 1., 2.],
            color: [3., 4., 5., 6.],
            ink: [7., 8., 9., 10.],
        };
        let flat: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&v));
        assert_eq!(flat, (0..11).map(|i| i as f32).collect::<Vec<_>>());
    }
    #[test]
    fn a_painted_list_changes_hands_without_a_copy() {
        let (mut meshes, mut buffers) = (Assets::default(), Assets::default());
        let mut strokes = Strokes::default();
        strokes.add(&mut meshes, &mut buffers);
        strokes.add(&mut meshes, &mut buffers);
        let mut solid = vec![Vertex::new(Vec3::ZERO, Vec4::ONE, 0., 0., 0., 0.); LEAST + 2];
        let (place, mut fx) = (solid.as_ptr(), vec![]);
        strokes.hand_over([&mut solid, &mut fx], &mut meshes, &mut buffers);
        assert_eq!(strokes.layers[0].corners.as_ptr(), place);
        assert_eq!((strokes.used(0), strokes.used(1)), (LEAST + 2, 0));
        assert_eq!(strokes.layers[0].room, 2 * LEAST);
        assert_eq!(strokes.layers[1].room, LEAST);
        assert!(solid.is_empty() && strokes.fresh);
        let corners = meshes
            .get(&strokes.layers[0].mesh)
            .unwrap()
            .count_vertices();
        assert!(corners >= 2 * LEAST && corners % 3 == 0);
    }
}
