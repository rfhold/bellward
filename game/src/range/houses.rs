//! Draws buildings. `build::resolve` says what is where; equal recipes share one mesh, and each part
//! is one entity that only changes when the plan does or when someone looks inside.
use super::*;
use bellward_effects::terrain::{Area, TERRAIN};
use bellward_effects::{
    build::{Cut, Part, Place, RANKS, Recipe, TOWN, material::Wear, plan::Hole, shape, storey_at},
    sim::{BENCHES, Snapshot, Station},
};
use bevy::{
    mesh::{Indices, MeshTag, VertexAttributeValues},
    render::{render_resource::Face, storage::ShaderBuffer},
};
use std::{collections::HashMap, sync::Arc};

const HOUSE: Handle<Shader> = uuid_handle!("5e0c1d7a-9f0e-4c0b-8d53-1f6b7c2a4e91");
const FACET: MeshVertexAttribute =
    MeshVertexAttribute::new("Facet", 7719105, VertexFormat::Snorm8x4);
const COAT: MeshVertexAttribute = MeshVertexAttribute::new("Coat", 7719106, VertexFormat::Unorm8x4);
const HEAD: usize = bellward_effects::ROWS * 16;

/// Seconds that a building stays open after it last hid the player.
const STAYS: f32 = 0.5;
/// Toward the moon, as in sky.rs.
const SUN: Vec3 = Vec3::new(0.420, 0.840, 0.344);
/// A door opens for whoever comes this near, and closes when all are farther away than that.
const DOOR: [f32; 2] = [1.5, 2.1];

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Masonry {
    #[storage(0, read_only)]
    data: Handle<ShaderBuffer>,
    #[storage(3, read_only)]
    sky: Handle<ShaderBuffer>,
    #[texture(4)]
    #[sampler(6)]
    moon: Handle<Image>,
    #[texture(7)]
    nearby: Handle<Image>,
    #[texture(5, sample_type = "float", filterable = false)]
    ground: Handle<Image>,
}
impl Material for Masonry {
    fn vertex_shader() -> ShaderRef {
        HOUSE.into()
    }
    fn fragment_shader() -> ShaderRef {
        HOUSE.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        d: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        d.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            FACET.at_shader_location(1),
            COAT.at_shader_location(2),
        ])?];
        d.primitive.cull_mode = Some(Face::Back);
        Ok(())
    }
}
/// The shared light of ink.wgsl with this file's own bindings.
fn shader() -> String {
    let ink = include_str!("ink.wgsl");
    let from = ink.find("fn spill(").expect("spill in ink.wgsl");
    let to = ink
        .find("// End of Lantern dusk.")
        .expect("dusk in ink.wgsl");
    format!(
        "import bevy_pbr::render::mesh_functions::{{get_world_from_local, get_tag}};\n{}\
         struct Scene {{ row: array<vec4f,44> }}\n\
         @group(3) @binding(0) var<storage, read> scene: Scene;\n{}{}",
        sky::native(),
        &ink[from..to],
        include_str!("house.wesl")
    )
}
fn upload(model: shape::Mesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    let corners = &model.corners;
    let position: Vec<_> = corners.iter().map(|c| c.position).collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, position);
    let facet = corners.iter().map(|c| c.normal).collect();
    mesh.insert_attribute(FACET, VertexAttributeValues::Snorm8x4(facet));
    let coat = corners.iter().map(|c| c.color).collect();
    mesh.insert_attribute(COAT, VertexAttributeValues::Unorm8x4(coat));
    mesh.insert_indices(Indices::U32(model.indices));
    mesh
}

struct Shown {
    part: Part,
    entity: Entity,
    high: Handle<Mesh>,
    low: Option<Handle<Mesh>>,
    /// Where its doors are, and both meshes with open doors.
    doors: Vec<Vec2>,
    ajar: [Option<Handle<Mesh>>; 2],
    /// Where it stands, the space that it fills there and its triangles.
    place: (Vec3, Quat),
    space: Space,
    faces: Arc<[[Vec3; 3]]>,
    now: Look,
}
type Space = [Vec3; 2];
type Known = (Handle<Mesh>, Space, Arc<[[Vec3; 3]]>);
impl Shown {
    /// Whether it stands on a way from a place.
    fn covers(&self, from: Vec3, way: Vec3) -> bool {
        let [low, high] = self.space;
        let back = self.place.1.inverse();
        let (from, way) = (back * (from - self.place.0), back * way);
        let (a, b) = ((low - from) / way, (high - from) / way);
        let (enter, leave) = (a.min(b).max_element(), a.max(b).min_element());
        enter.max(0.) < leave
            && self.faces.iter().any(|[a, b, c]| {
                let (u, v) = (*b - *a, *c - *a);
                let n = way.cross(v);
                let det = u.dot(n);
                if det.abs() < 1e-7 {
                    return false;
                }
                let to = from - *a;
                let x = to.dot(n) / det;
                let up = to.cross(u);
                let y = way.dot(up) / det;
                x >= 0. && y >= 0. && x + y <= 1. && v.dot(up) / det > 0.
            })
    }
}
#[derive(Clone, Copy, PartialEq)]
struct Look {
    low: bool,
    visible: bool,
    open: bool,
}
/// The same wall with its doors open, and where they are along it in metres.
fn opened(recipe: &Recipe) -> Option<(Recipe, Vec<f32>)> {
    let Recipe::Run(run) = recipe else {
        return None;
    };
    let mut run = run.clone();
    let mut doors = vec![];
    for (at, hole) in &mut run.holes {
        if *hole == Hole::Door {
            *hole = Hole::Open;
            doors.push(*at as f32 * 0.01);
        }
    }
    (!doors.is_empty()).then_some((Recipe::Run(run), doors))
}
/// Whether someone alive stands at one of these doors.
fn used(doors: &[Vec2], floor: f32, state: &Snapshot, open: bool) -> bool {
    let near = DOOR[usize::from(open)];
    let count = state.play.as_ref().map_or(0, |p| p.fighters.len());
    state.actors[..count].iter().any(|a| {
        a.hp > 0.
            && (a.lift - floor).abs() < 1.5
            && doors.iter().any(|d| d.distance_squared(a.at) < near * near)
    })
}
struct Built {
    place: &'static Place,
    parts: Vec<Shown>,
    /// See `Place::drawn`.
    reach: f32,
    /// Until when it stays open after it hid the player.
    until: f32,
}
#[derive(Resource)]
pub struct Town {
    built: Vec<Built>,
    data: Handle<ShaderBuffer>,
}
#[derive(Component)]
pub struct Piece;

pub fn setup(
    mut commands: Commands,
    mut shaders: ResMut<Assets<Shader>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<Masonry>>,
    sky: Res<sky::Sky>,
) {
    shaders
        .insert(HOUSE.id(), Shader::from_wesl(shader(), "house.wesl"))
        .unwrap();
    let data = buffers.add(ShaderBuffer::from(vec![0u8; HEAD]));
    let material = materials.add(Masonry {
        data: data.clone(),
        sky: sky.data.clone(),
        moon: sky.moon.clone(),
        nearby: sky.nearby.clone(),
        ground: sky.ground.clone(),
    });
    let start = std::time::Instant::now();
    let mut stock: HashMap<(Recipe, Wear), Known> = HashMap::new();
    let mut corners = 0;
    let mut used = 0;
    let mut get = |recipe: &Recipe, wear: Wear| {
        used += 1;
        let key = (recipe.clone(), wear);
        if let Some(known) = stock.get(&key) {
            return known.clone();
        }
        let model = recipe.mesh_in(wear);
        corners += model.corners.len();
        let space = model.space();
        let at = |i: &u32| Vec3::from(model.corners[*i as usize].position);
        let faces = model.indices.as_chunks::<3>().0;
        let faces = faces.iter().map(|t| t.each_ref().map(at)).collect();
        let known = (meshes.add(upload(model)), space, faces);
        stock.insert(key, known.clone());
        known
    };
    let mut built = vec![];
    for place in TOWN.iter() {
        let parts = place
            .house
            .parts
            .iter()
            .cloned()
            .enumerate()
            .map(|(k, part)| {
                let (high, space, faces) = get(&part.recipe, place.house.wear);
                let low = part.low.as_ref().map(|low| get(low, place.house.wear).0);
                let at = place.site.to_world(part.at.xz());
                let turn = place.site.turn.to_radians() + part.turn;
                let along = (Quat::from_rotation_y(turn) * Vec3::X).xz();
                let (mut doors, mut ajar) = (vec![], [None, None]);
                if let Some((recipe, places)) = opened(&part.recipe) {
                    doors = places.iter().map(|x| at + along * *x).collect();
                    ajar[0] = Some(get(&recipe, place.house.wear).0);
                }
                if let Some((recipe, _)) = part.low.as_ref().and_then(opened) {
                    ajar[1] = Some(get(&recipe, place.house.wear).0);
                }
                let stand = (vec3(at.x, part.at.y, at.y), Quat::from_rotation_y(turn));
                let entity = commands
                    .spawn((
                        Piece,
                        Mesh3d(high.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(stand.0).with_rotation(stand.1),
                        MeshTag::new((k % RANKS) as u32),
                        NoFrustumCulling,
                        sky::casts(),
                    ))
                    .id();
                Shown {
                    part,
                    entity,
                    high,
                    low,
                    doors,
                    ajar,
                    place: stand,
                    space,
                    faces,
                    now: Look {
                        low: false,
                        visible: true,
                        open: false,
                    },
                }
            })
            .collect::<Vec<_>>();
        let reach = place.drawn(parts.iter().map(|p| p.space));
        built.push(Built {
            place,
            parts,
            reach,
            until: f32::NEG_INFINITY,
        });
    }
    info!(
        "{} buildings, {used} parts, {} meshes, {corners} corners in {:?}",
        built.len(),
        stock.len(),
        start.elapsed()
    );
    commands.insert_resource(Town { built, data });
}

/// Whether a building, if it were whole, hides the player from the camera. Only what goes when it is
/// opened counts. Once open it must give a wider view before it closes.
fn hides(b: &Built, storey: u8, g: &Range, open: bool) -> bool {
    let s = g.server.snapshot();
    let (cam, me) = (&g.frame.cam, *s.self_of(s.you()));
    let reach = b.reach + b.place.tall.max(12.) * 1.5;
    if !b.place.is_building() || b.place.middle().distance_squared(me.at) > reach * reach {
        return false;
    }
    let blocked = views(g, open)
        .into_iter()
        .filter(|&from| {
            b.parts
                .iter()
                .filter(|p| !matches!(p.part.recipe, Recipe::Prop(kind) if kind.towers() || kind.slim()))
                .filter(|p| p.part.level > storey || p.part.cut != Cut::Keep)
                .any(|p| p.covers(from, cam.eye))
        })
        .count();
    blocked >= if open { 1 } else { 2 }
}
/// Points of the player that should be seen, a little wider for what is open already.
fn views(g: &Range, open: bool) -> [Vec3; 5] {
    let s = g.server.snapshot();
    let (cam, me) = (&g.frame.cam, *s.self_of(s.you()));
    let wide = if open { 0.55 } else { 0.2 };
    [(0., 0.5), (0., 1.), (0., 1.5), (-wide, 1.), (wide, 1.)]
        .map(|(side, height)| vec3(me.at.x, me.lift + height, me.at.y) + cam.right * side)
}

pub fn update(
    mut game: ResMut<Game>,
    session: Res<grounds::Session>,
    mut town: ResMut<Town>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    sky: Res<sky::Sky>,
    mut moon: Single<&mut Camera, With<sky::Moon>>,
    mut shown: Query<(&mut Mesh3d, &mut Visibility), With<Piece>>,
) {
    let g = &game.0;
    let state = g.server.snapshot();
    let cam = &g.frame.cam;
    let me = *state.self_of(state.you());
    let mut lamps: Vec<Vec4> = vec![];
    // A furnace shines only while it is hot.
    let cold: Vec<Vec2> = (BENCHES.iter().enumerate())
        .filter(|(i, b)| {
            let hot = state.play.as_ref().is_some_and(|p| p.heat(*i) > 0);
            b.station == Station::Furnace && !hot
        })
        .map(|(_, b)| b.to_world(vec3(0., 0., 1.5)).xz())
        .collect();
    let mut any = g.frame.moon_shadows && !g.frame.figures.owners.is_empty();
    // Buildings that hide the player open just like the one the player is in.
    let level = g
        .frame
        .open
        .map_or(storey_at(TERRAIN.over(me.at, me.lift)), |o| o.1);
    let now = g.frame.time;
    let mut cut = vec![];
    for (i, b) in town.built.iter_mut().enumerate() {
        if g.frame.underground {
            break;
        }
        if (now - b.until).abs() > 1. {
            b.until = f32::NEG_INFINITY;
        }
        if hides(b, level, g, now < b.until) {
            b.until = now + STAYS;
        }
        let whole = session.field || !b.place.is_building();
        if !whole && (session.roofless || now < b.until || g.frame.open.is_some_and(|o| o.0 == i)) {
            cut.push((i, level));
        }
    }
    for (i, b) in town.built.iter_mut().enumerate() {
        let seen = !g.frame.underground
            && g.frame
                .shows(b.place.middle(), b.reach, b.place.tall.max(12.));
        let storey = cut.iter().find(|o| o.0 == i).map(|o| o.1);
        let eye = b.place.site.turned(cam.eye.xz());
        let building = b.place.is_building();
        let outside = g.frame.open.is_none_or(|o| o.0 != i);
        let mut low = vec![false; b.parts.len()];
        for k in 0..b.parts.len() {
            let part = &b.parts[k].part;
            low[k] = storey == Some(part.level)
                && match &part.cut {
                    Cut::Keep => false,
                    // Seen from outside, a wall right before the player goes low as well.
                    Cut::Wall(rooms) => {
                        rooms.iter().any(|way| way.dot(eye) < -0.2)
                            || outside && {
                                let was = b.parts[k].now.low;
                                let mut all = views(g, was).into_iter();
                                all.any(|from| b.parts[k].covers(from, cam.eye))
                            }
                    }
                    // Corners come after the walls they join.
                    Cut::With(all) => all.iter().all(|&k| low[k]),
                };
            // Paths run through the whole village, so each part counts by itself.
            let seen = seen && (building || g.frame.shows(part.at.xz(), 5., 2.));
            let gone = low[k] && part.low.is_none();
            let visible = seen && !gone && storey.is_none_or(|s| part.level <= s);
            let shown_part = &mut b.parts[k];
            let now = Look {
                low: low[k],
                visible,
                open: visible
                    && !shown_part.doors.is_empty()
                    && used(
                        &shown_part.doors,
                        shown_part.part.at.y,
                        state,
                        shown_part.now.open,
                    ),
            };
            if shown_part.now == now {
                continue;
            }
            shown_part.now = now;
            let Ok((mut mesh, mut visibility)) = shown.get_mut(shown_part.entity) else {
                continue;
            };
            let lower = now.low && shown_part.low.is_some();
            let (closed, ajar) = if lower {
                (shown_part.low.as_ref(), &shown_part.ajar[1])
            } else {
                (Some(&shown_part.high), &shown_part.ajar[0])
            };
            if let Some(wanted) = ajar.as_ref().filter(|_| now.open).or(closed) {
                mesh.0 = wanted.clone();
            }
            *visibility = if visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        if !seen {
            continue;
        }
        // The ground of the village reaches far beyond its houses and shades nothing.
        any |= building;
        for lamp in &b.place.house.lamps {
            // Light stays in its own storey, and in the house unless it is open.
            let on = if lamp.inside {
                storey == Some(lamp.level)
            } else {
                storey.is_none_or(|s| lamp.level <= s)
            };
            let at = b.place.site.to_world(lamp.at.xz());
            if on && !cold.iter().any(|mouth| mouth.distance(at) < 0.5) {
                let flicker = 1. + 0.05 * (g.frame.time * 7. + at.x * 9.).sin();
                lamps.push(Vec4::new(
                    at.x,
                    lamp.at.y,
                    at.y,
                    lamp.power * flicker * if lamp.inside { -1. } else { 1. },
                ));
            }
        }
    }
    // What the middle of the picture shows, on the storey of the player.
    let centre = Vec3::new(cam.center.x, 0.8, cam.center.y) + cam.eye * (cam.lift / cam.eye.y);
    // Pale sand and snow throw back so much light that a lamp on them needs less.
    let dim = |p: Vec2| {
        let around = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
        let pale = |d: &Vec2| match TERRAIN.area(p + *d * 7.) {
            Area::Tundra => 0.76,
            Area::Beach => 0.6,
            _ => 0.,
        };
        let ground = around.iter().map(pale).sum::<f32>() / around.len() as f32;
        1. - (0.68 * TERRAIN.soil(p).drift).max(ground)
    };
    let posts = (TERRAIN.lanterns.iter().map(|p| (p, 1.5)))
        .chain(TERRAIN.fires.iter().map(|p| (p, 2.1)))
        .filter(|_| !session.field);
    let mut all: Vec<Vec4> = posts
        .filter(|(p, _)| p.distance(centre.xz()) < cam.width + 8.)
        .map(|(p, high)| {
            let deck = TERRAIN.deck(*p).map_or(0., |d| d.1);
            let flicker = 1. + 0.031 * (g.frame.time * 6. + p.x * 1.7).sin();
            Vec4::new(p.x, deck + high, p.y, 1.18 * dim(*p) * flicker)
        })
        .collect();
    nearest(&mut all, centre, sky::WIDE);
    nearest(&mut lamps, centre, sky::MOST - sky::WIDE);
    let wide = all.len();
    all.extend(lamps);
    // The moon's map lies on the ground, so shift it to where the light through that place lands.
    let mut below = *cam;
    let sun = SUN.normalize();
    below.center = centre.xz() - sun.xz() * (cam.lift / sun.y);
    let outdoors = !g.frame.underground;
    let glows = glows::rows(
        centre.xz(),
        cam.reach(),
        outdoors,
        outdoors && !session.field,
    );
    sky.write(&mut buffers, &below, any, g.frame.time, &all, wide, &glows);
    if moon.is_active != any {
        moon.is_active = any;
    }
    let mut data: Vec<u8> = Vec::with_capacity(HEAD);
    data.extend_from_slice(bytemuck::cast_slice(&g.frame.uniforms[..]));
    let _ = buffers.insert(town.data.id(), ShaderBuffer::from(data));
    game.0.frame.cut = cut;
}

/// Keeps this many lamps. The last ones are dim, so that no light jumps on or off.
fn nearest(lamps: &mut Vec<Vec4>, centre: Vec3, most: usize) {
    let far = |l: &Vec4| l.xyz().distance(centre);
    lamps.sort_by(|a, b| far(a).total_cmp(&far(b)));
    if let Some(rim) = lamps.get(most).map(far) {
        lamps.truncate(most);
        for l in lamps {
            l.w *= ((rim - far(l)) / 4.).clamp(0., 1.);
        }
    }
}
