//! Buildings. A `Plan` says what stands where on a 2 m grid, `resolve` turns it into parts, and each
//! part is a `Recipe` for a mesh plus a place. Equal recipes share one mesh, in every building.
//! Nothing here knows about drawing; `src/range/houses.rs` puts the parts on screen.
pub mod chambers;
pub mod crafts;
pub mod grounds;
pub mod joinery;
pub mod land;
pub mod manor;
pub mod marks;
pub mod material;
pub mod outlines;
pub mod plan;
pub mod props;
pub mod resolve;
pub mod roof;
pub mod rooms;
pub mod shape;
pub mod town;
pub mod wall;
pub mod ward;
pub mod yard;

pub use material::{COVERS, MATERIALS};
pub use plan::{Plan, Site};
pub use resolve::{Cut, House, Lamp, Part, resolve};
pub use town::{Place, TOWN};

/// Width of a cell, height of a storey and height of a course, in metres.
pub const CELL: f32 = 2.;
pub const STOREY: f32 = 3.;
/// The storey that someone outside is level with.
pub fn storey_at(lift: f32) -> u8 {
    ((lift + 1.2) / STOREY).max(0.) as u8
}
/// Parts of a building take turns through this many ranks. The higher one is drawn in front where
/// two lie in one plane.
pub const RANKS: usize = 61;
pub const COURSE: f32 = 0.5;
/// Courses in a storey.
pub const COURSES: u8 = 6;

/// What to build for a part. All sizes are whole numbers, so equal parts compare equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Recipe {
    Run(wall::Run),
    Corner(wall::Corner),
    Gable(wall::Gable),
    Roof(roof::Roof),
    Floor(resolve::Floor),
    /// Length in centimetres.
    Rail(i32),
    /// The same of ropes, beside boards that hang on ropes.
    Rope(i32),
    /// Height in centimetres.
    Post(i32),
    /// Length in centimetres. Carries a roof from post to post.
    Beam(i32),
    /// Name index in `material::FLOORS`.
    Stairs(u8),
    /// Courses, and whether the cap is on it.
    Chimney(u8, material::Flue),
    Prop(props::Kind),
    Bank(yard::Bank),
    Paving(yard::Paving),
    Treads(yard::Treads),
    Rim(yard::Rim),
    Mound(yard::Mound),
    /// The last number picks one of a few shapes.
    Plant(yard::Plant, u8),
}
impl Recipe {
    pub fn mesh(&self) -> shape::Mesh {
        self.mesh_in(material::Wear::Kept)
    }
    pub fn mesh_in(&self, wear: material::Wear) -> shape::Mesh {
        let mut m = shape::Mason::new(7);
        m.wear = wear;
        match self {
            Recipe::Run(run) => run.build(&mut m),
            Recipe::Corner(corner) => corner.build(&mut m),
            Recipe::Gable(gable) => gable.build(&mut m),
            Recipe::Roof(roof) => roof.build(&mut m),
            Recipe::Floor(floor) => floor.build(&mut m),
            Recipe::Rail(length) => props::rail(&mut m, *length as f32 / 100., 0.02),
            Recipe::Rope(length) => crafts::ropes(&mut m, *length as f32 / 100.),
            Recipe::Post(height) => props::post(&mut m, *height as f32 / 100.),
            Recipe::Beam(length) => props::plate(&mut m, *length as f32 / 100.),
            Recipe::Stairs(kind) => props::stairs(&mut m, *kind),
            Recipe::Chimney(courses, flue) => props::chimney(&mut m, *courses, *flue),
            Recipe::Prop(kind) => {
                kind.build(&mut m);
                outlines::fit(*kind, &mut m.mesh);
            }
            Recipe::Bank(bank) => bank.build(&mut m),
            Recipe::Paving(paving) => paving.build(&mut m),
            Recipe::Treads(treads) => treads.build(&mut m),
            Recipe::Rim(rim) => rim.build(&mut m),
            Recipe::Mound(mound) => mound.build(&mut m),
            Recipe::Plant(plant, variant) => plant.build(&mut m, *variant),
        }
        m.mesh.weathered(wear).layered()
    }
}
