//! Things of one trade: a wizard's, a miner's, a forester's, a miller's and a fisher's.
//!
//! As in `props.rs`, a thing stands on y 0 with its back toward -z.
use super::{
    chambers,
    joinery::*,
    manor,
    marks::{self, Vane},
    material::*,
    plan::way,
    props::*,
    rooms,
    shape::*,
    ward,
    yard::rubble,
};
#[cfg(feature = "native")]
use crate::models::{Facet, facets};
use glam::{Affine3A, Quat, Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
#[cfg(feature = "native")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Craft {
    /// Cloth on an inner wall. Hangs from y 0.
    Drape(Dye),
    Crystal,
    Ledge,
    Finial,
    Books,
    Tomes,
    Cauldron,
    Flasks,
    Drying,
    Globe,
    Chart,
    Telescope,
    Orrery,
    Pillar,
    Stub,
    Rubble,
    Grave,
    Cross,
    Slab,
    Altar,
    Altarware,
    Bell,
    Hoist,
    Shaft,
    Track,
    Orecart,
    Ore,
    Coal,
    Ingots,
    Furnace,
    Stack,
    Sawbench,
    Logs,
    Planks,
    Firewood,
    Stump,
    Trunk,
    Crown,
    Waterwheel,
    Sails,
    Millstones,
    Hay,
    Trough,
    Hurdle,
    Net,
    Buoys,
    Fishrack,
    Boat,
    Oars,
    Boom,
    Turret,
    Sign,
    Basket,
    Workbench,
    RuneTable,
    Tankard,
    /// Two metres of iron bars on a low stone, along x.
    Railing,
    /// Two leaves of iron that stand open.
    Irongate,
    /// The stone at both sides of a gate.
    Pier,
    /// Leans against a wall. The dark one goes with dark stone.
    Buttress,
    Darkbuttress,
    /// These stand on a roof, see `marks.rs`. A dormer has the covering of this row.
    Dormer(u8),
    Haydormer,
    Louvre,
    Clocktower,
    Spire,
    Pinnacle,
    /// The slender tower of the mansion, from the roof it grows out of.
    Needle,
    Weathervane(Vane),
    Hammer,
    Sawblade,
    Horseshoe,
    Antlers,
    Pennant(Dye),
    Ferrylight,
    Kettle,
    /// And these hang on a wall or stand in one.
    Pelt,
    Herbs,
    Tracery,
    Portal,
    /// A round window of glass and stone, by its middle.
    Rose,
    Crest,
    /// Only for the mansion: see `manor.rs`.
    Medallion,
    Runner,
    /// Through a window in the east or in the south.
    Moonlight(bool),
    Greatpillar,
    Candelabra,
    Brazier,
    Throne,
    Master,
    Gateway,
    Wicket,
    Fountain,
    Deadtree,
    Briar,
    /// One for each room of the mansion, and its grounds: see `chambers.rs`.
    Coffin,
    Bookwall(bool),
    Greatglobe,
    Banquet,
    Clock,
    Rosecage,
    Deadbed,
    Portrait(u8),
    Shroud(u8),
    Fourposter,
    Organ,
    Mirror,
    Gouges,
    Fallen,
    Brokendoor,
    /// Only for the castle: see `ward.rs`.
    Cheek(u8),
    Leanto,
    Greathearth,
    Longtable,
    Colors(bool),
    Gatearch,
    Oldtree,
    Goldcrown,
    Casing,
    Kitchenboard,
    Greattun,
    Loom,
    Landtable,
    Boxbed,
    Horn,
    Armrack,
    Bunks,
    Ballista,
    Winch,
    Runering,
    Stairrunner,
    /// These are large and tell what a room is for: see `rooms.rs`.
    Tun,
    /// The high one hangs on a long chain.
    Chandelier(bool),
    Seamap,
    Catch,
    Bolts,
    Arms,
    Supper,
    Trophy,
    Tackle,
}
use Craft::*;
const NAMES: [(&str, Craft); 155] = [
    ("cheek-1", Cheek(1)),
    ("cheek-2", Cheek(2)),
    ("cheek-3", Cheek(3)),
    ("cheek-4", Cheek(4)),
    ("leanto", Leanto),
    ("greathearth", Greathearth),
    ("longtable", Longtable),
    ("colors", Colors(false)),
    ("colors-long", Colors(true)),
    ("gatearch", Gatearch),
    ("oldtree", Oldtree),
    ("goldcrown", Goldcrown),
    ("casing", Casing),
    ("kitchenboard", Kitchenboard),
    ("greattun", Greattun),
    ("loom", Loom),
    ("landtable", Landtable),
    ("boxbed", Boxbed),
    ("horn", Horn),
    ("armrack", Armrack),
    ("bunks", Bunks),
    ("ballista", Ballista),
    ("winch", Winch),
    ("runering", Runering),
    ("stair-runner", Stairrunner),
    ("crystal", Crystal),
    ("ledge", Ledge),
    ("finial", Finial),
    ("books", Books),
    ("tomes", Tomes),
    ("cauldron", Cauldron),
    ("flasks", Flasks),
    ("drying", Drying),
    ("globe", Globe),
    ("chart", Chart),
    ("telescope", Telescope),
    ("orrery", Orrery),
    ("pillar", Pillar),
    ("stub", Stub),
    ("rubble", Rubble),
    ("grave", Grave),
    ("cross", Cross),
    ("slab", Slab),
    ("altar", Altar),
    ("altarware", Altarware),
    ("bell", Bell),
    ("hoist", Hoist),
    ("shaft", Shaft),
    ("track", Track),
    ("orecart", Orecart),
    ("ore", Ore),
    ("coal", Coal),
    ("ingots", Ingots),
    ("furnace", Furnace),
    ("stack", Stack),
    ("sawbench", Sawbench),
    ("logs", Logs),
    ("planks", Planks),
    ("firewood", Firewood),
    ("stump", Stump),
    ("trunk", Trunk),
    ("crown", Crown),
    ("waterwheel", Waterwheel),
    ("sails", Sails),
    ("millstones", Millstones),
    ("hay", Hay),
    ("trough", Trough),
    ("hurdle", Hurdle),
    ("net", Net),
    ("buoys", Buoys),
    ("fishrack", Fishrack),
    ("boat", Boat),
    ("oars", Oars),
    ("boom", Boom),
    ("turret", Turret),
    ("sign", Sign),
    ("basket", Basket),
    ("workbench", Workbench),
    ("rune-table", RuneTable),
    ("tankard", Tankard),
    ("railing", Railing),
    ("irongate", Irongate),
    ("pier", Pier),
    ("buttress", Buttress),
    ("buttress-dark", Darkbuttress),
    ("dormer", Dormer(0)),
    ("dormer-slate", Dormer(1)),
    ("dormer-clay", Dormer(7)),
    ("dormer-moss", Dormer(6)),
    ("dormer-raven", Dormer(8)),
    ("haydormer", Haydormer),
    ("louvre", Louvre),
    ("clocktower", Clocktower),
    ("spire", Spire),
    ("pinnacle", Pinnacle),
    ("needle", Needle),
    ("vane-cock", Weathervane(Vane::Cock)),
    ("vane-ship", Weathervane(Vane::Ship)),
    ("vane-fish", Weathervane(Vane::Fish)),
    ("hammer", Hammer),
    ("sawblade", Sawblade),
    ("horseshoe", Horseshoe),
    ("antlers", Antlers),
    ("ferrylight", Ferrylight),
    ("kettle", Kettle),
    ("pelt", Pelt),
    ("herbs", Herbs),
    ("tracery", Tracery),
    ("portal", Portal),
    ("rose", Rose),
    ("crest", Crest),
    ("medallion", Medallion),
    ("runner", Runner),
    ("moonlight", Moonlight(false)),
    ("moonlight-east", Moonlight(true)),
    ("pillar-great", Greatpillar),
    ("candelabra", Candelabra),
    ("brazier", Brazier),
    ("throne", Throne),
    ("master", Master),
    ("gateway", Gateway),
    ("wicket", Wicket),
    ("fountain", Fountain),
    ("deadtree", Deadtree),
    ("briar", Briar),
    ("coffin", Coffin),
    ("bookwall", Bookwall(false)),
    ("bookwall-ladder", Bookwall(true)),
    ("greatglobe", Greatglobe),
    ("banquet", Banquet),
    ("clock", Clock),
    ("rosecage", Rosecage),
    ("deadbed", Deadbed),
    ("portrait-red", Portrait(0)),
    ("portrait-old", Portrait(1)),
    ("portrait-torn", Portrait(2)),
    ("shroud-chair", Shroud(0)),
    ("shroud-mirror", Shroud(1)),
    ("shroud-table", Shroud(2)),
    ("fourposter", Fourposter),
    ("organ", Organ),
    ("mirror", Mirror),
    ("gouges", Gouges),
    ("railing-fallen", Fallen),
    ("door-broken", Brokendoor),
    ("tun", Tun),
    ("chandelier", Chandelier(false)),
    ("chandelier-high", Chandelier(true)),
    ("seamap", Seamap),
    ("catch", Catch),
    ("bolts", Bolts),
    ("arms", Arms),
    ("supper", Supper),
    ("trophy", Trophy),
    ("tackle", Tackle),
];
const BRASS: u32 = 0x9c7c45;
const STRAW: u32 = 0xa08a5a;
const BRICK: u32 = 0x7d5346;

impl Craft {
    pub fn named(name: &str) -> Option<Self> {
        NAMES.iter().find(|n| n.0 == name).map(|n| n.1)
    }
    pub fn all() -> impl Iterator<Item = (&'static str, Craft)> {
        NAMES.into_iter()
    }
    /// Hangs so high that it must go when the storey is opened up.
    pub fn hung(self) -> bool {
        self.perched()
            || matches!(
                self,
                Crown
                    | Sails
                    | Boom
                    | Turret
                    | Sign
                    | Finial
                    | Crest
                    | Rose
                    | Pelt
                    | Herbs
                    | Master
                    | Gateway
                    | Leanto
                    | Colors(true)
                    | Gatearch
                    | Goldcrown
            )
    }
    /// Stands on the roof over its place. Its lift counts from there.
    pub fn perched(self) -> bool {
        matches!(
            self,
            Dormer(_)
                | Haydormer
                | Louvre
                | Clocktower
                | Spire
                | Pinnacle
                | Needle
                | Weathervane(_)
                | Hammer
                | Sawblade
                | Horseshoe
                | Antlers
                | Pennant(_)
                | Ferrylight
                | Kettle
        )
    }
    /// Hangs on an inner wall and goes with it when it is cut low.
    pub fn on_wall(self) -> bool {
        matches!(
            self,
            Drape(_) | Chart | Trophy | Portrait(_) | Colors(false)
        )
    }
    pub fn lamp(self) -> Option<(Vec3, f32)> {
        Some(match self {
            Crystal => (vec3(0., 2.6, 0.), 5.),
            Tankard => (vec3(0., 1.9, 1.5), 1.2),
            Cauldron => (vec3(0., 0.9, 0.3), 0.8),
            Flasks => (vec3(0., 0.4, 0.), 0.35),
            Furnace => (vec3(0., 0.8, 1.5), 1.9),
            Ferrylight => (vec3(0., 1.4, 0.), 1.2),
            Chandelier(_) => (vec3(0., 2.3, 0.), 1.1),
            // The chandelier it belongs to hangs higher than the view reaches.
            Medallion => (vec3(0., 3.6, 0.), 3.0),
            Candelabra => (vec3(0., 1.9, 0.3), 2.4),
            Brazier => (vec3(0., 2.2, 0.), 2.0),
            Coffin => (vec3(0., 0.9, 2.3), 1.2),
            Banquet => (vec3(0., 1.9, -0.5), 1.7),
            Rosecage => (vec3(0., 2.2, 1.0), 0.7),
            Greathearth => (vec3(0., 1.1, 2.0), 3.2),
            Longtable => (vec3(0., 1.7, 0.), 1.1),
            _ => return None,
        })
    }
    /// Half its size along x and z in metres, for bodies that walk into it. Things at a wall reach
    /// from z 0 forward, so their middle is given too. None can be walked over or under.
    pub fn solid(self) -> Option<(Vec2, Vec2)> {
        let middle = |x: f32, z: f32| Some((Vec2::ZERO, vec2(x, z)));
        let wall = |x: f32, z: f32| Some((vec2(0., z / 2.), vec2(x, z / 2.)));
        match self {
            Crystal => middle(1.2, 1.2),
            Books => wall(1., 0.42),
            Tun => wall(0.77, 0.85),
            Throne => wall(1.75, 2.2),
            Coffin => wall(1.7, 2.1),
            Bookwall(_) => wall(1.85, 0.56),
            Greatglobe => middle(0.62, 0.62),
            Banquet => Some((vec2(0., -0.25), vec2(1.1, 2.55))),
            Clock => wall(1.15, 0.78),
            Cheek(_) => Some((vec2(0.5, 0.), vec2(0.5, 0.2))),
            Greathearth => wall(2.08, 1.3),
            Longtable => middle(3., 1.1),
            Oldtree => middle(1.5, 1.5),
            Casing => middle(0.56, 0.56),
            Kitchenboard => middle(1.55, 0.65),
            Greattun => wall(1.25, 1.75),
            Loom => middle(1.2, 0.55),
            Landtable => middle(1.35, 1.0),
            Boxbed => wall(1.15, 1.15),
            Horn => wall(1.0, 0.75),
            Armrack => wall(1.25, 0.55),
            Bunks => wall(1.1, 1.0),
            Ballista => middle(0.8, 1.2),
            Winch => middle(1.6, 0.6),
            Rosecage => middle(0.96, 0.96),
            Deadbed => wall(2.3, 1.12),
            Shroud(0) => middle(0.5, 0.5),
            Shroud(1) => middle(0.5, 0.3),
            Shroud(_) => middle(1.0, 0.6),
            Fourposter => wall(1.05, 2.32),
            Organ => wall(1.55, 1.05),
            Mirror => wall(0.86, 0.26),
            Greatpillar => middle(0.6, 0.6),
            Candelabra => middle(0.2, 0.2),
            Brazier => middle(0.38, 0.38),
            Fountain => middle(1.9, 1.9),
            Deadtree => middle(0.24, 0.24),
            Cauldron => middle(0.5, 0.5),
            Drying => wall(0.9, 0.4),
            Globe | Telescope => middle(0.4, 0.4),
            Orrery => middle(0.7, 0.7),
            Pillar | Stub => middle(0.32, 0.32),
            Tankard => middle(0.24, 0.24),
            Railing => middle(1., 0.13),
            Pier => middle(0.36, 0.36),
            Buttress | Darkbuttress => wall(0.36, 1.1),
            Rubble => middle(0.7, 0.5),
            Grave | Cross => middle(0.38, 0.14),
            Slab => middle(0.45, 0.85),
            Altar => middle(0.9, 0.45),
            Bell => middle(0.75, 0.5),
            Shaft => middle(1.25, 1.25),
            Orecart => middle(0.65, 0.45),
            Ore | Coal => middle(0.8, 0.65),
            Ingots => middle(0.5, 0.4),
            Furnace => wall(1.3, 1.8),
            Stack => middle(0.95, 0.95),
            Sawbench => middle(2., 0.5),
            Logs => middle(1.6, 0.8),
            Planks => middle(1.25, 0.5),
            Firewood => wall(0.9, 0.5),
            Stump => middle(0.32, 0.32),
            Trunk => middle(0.62, 0.62),
            Waterwheel => wall(2.2, 1.3),
            Millstones => middle(0.85, 0.85),
            Hay => middle(1.1, 0.8),
            Trough => middle(0.8, 0.3),
            Hurdle => middle(1., 0.08),
            Net => middle(1.25, 0.2),
            Buoys => middle(0.45, 0.35),
            Fishrack => middle(1.1, 0.3),
            Boat => middle(1.95, 0.75),
            Basket => middle(0.28, 0.28),
            Workbench => middle(0.92, 0.4),
            RuneTable => middle(0.52, 0.52),
            _ => None,
        }
    }
    /// What was made in Blender, with the front toward +z. The rules go by `solid` and do without.
    #[cfg(feature = "native")]
    pub(crate) fn model(self) -> &'static [Facet] {
        static ALL: [OnceLock<Vec<Facet>>; 2] = [const { OnceLock::new() }; 2];
        let bytes: &[u8];
        let place = match self {
            Workbench => {
                bytes = include_bytes!("../../assets/world/workbench.glb");
                0
            }
            RuneTable => {
                bytes = include_bytes!("../../assets/world/rune-table.glb");
                1
            }
            _ => return &[],
        };
        ALL[place].get_or_init(|| facets(bytes))
    }
    pub fn build(self, m: &mut Mason) {
        match self {
            Drape(dye) => banner(m, dye.color()),
            Dormer(8) => larger(m, 1.35, -0.1, |m| {
                marks::dormer(m, tone(COVERS[8].color) * 1.1, Some(tone(0x8b8880)))
            }),
            Dormer(cover) => {
                marks::dormer(m, tone(COVERS[usize::from(cover)].color), None);
            }
            Haydormer => marks::haydormer(m),
            Louvre => larger(m, 1.1, 0.35, |m| marks::louvre(m)),
            Clocktower => larger(m, 1.22, 0.0, |m| marks::clocktower(m)),
            Spire => larger(m, 1.35, 0.2, |m| marks::spire(m)),
            Weathervane(of) => larger(m, 1.6, 0.15, |m| marks::vane(m, of)),
            Hammer => larger(m, 1.75, 0.1, |m| marks::hammer(m)),
            Sawblade => marks::sawblade(m),
            Horseshoe => marks::horseshoe(m),
            Antlers => marks::antlers(m),
            Pennant(dye) => larger(m, 1.5, 0.0, |m| marks::pennant(m, dye.color())),
            Ferrylight => marks::ferrylight(m),
            Kettle => marks::kettle(m),
            Medallion => manor::medallion(m),
            Runner => manor::runner(m),
            Moonlight(east) => manor::moonlight(m, if east { 0.5 } else { -1.2 }),
            Greatpillar => manor::greatpillar(m),
            Candelabra => manor::candelabra(m),
            Brazier => manor::brazier(m),
            Throne => manor::throne(m),
            Master => manor::master(m),
            Gateway => manor::gateway(m),
            Wicket => manor::wicket(m),
            Fountain => manor::fountain(m),
            Deadtree => manor::deadtree(m),
            Briar => manor::briar(m),
            Coffin => chambers::coffin(m),
            Greatglobe => chambers::greatglobe(m),
            Banquet => chambers::banquet(m),
            Clock => chambers::clock(m),
            Rosecage => chambers::rosecage(m),
            Deadbed => chambers::deadbed(m),
            Fourposter => chambers::fourposter(m),
            Organ => chambers::organ(m),
            Mirror => chambers::mirror(m),
            Gouges => chambers::gouges(m),
            Fallen => chambers::fallen(m),
            Brokendoor => chambers::brokendoor(m),
            Bookwall(ladder) => chambers::bookwall(m, ladder),
            Portrait(who) => chambers::portrait(m, who),
            Shroud(what) => chambers::shroud(m, what),
            Cheek(part) => ward::cheek(m, part),
            Leanto => ward::leanto(m),
            Greathearth => ward::greathearth(m),
            Longtable => ward::longtable(m),
            Colors(false) => ward::colors(m, 1.15, 2.2),
            Colors(true) => ward::colors(m, 1.4, 4.6),
            Gatearch => ward::gatearch(m),
            Oldtree => ward::oldtree(m),
            Goldcrown => ward::goldcrown(m),
            Casing => ward::casing(m),
            Kitchenboard => ward::kitchenboard(m),
            Greattun => ward::greattun(m),
            Loom => ward::loom(m),
            Landtable => ward::landtable(m),
            Boxbed => ward::boxbed(m),
            Horn => ward::horn(m),
            Armrack => ward::armrack(m),
            Bunks => ward::bunks(m),
            Ballista => ward::ballista(m),
            Winch => ward::winch(m),
            Runering => ward::runering(m),
            Stairrunner => ward::stairrunner(m),
            Tun => rooms::tun(m),
            Chandelier(high) => rooms::chandelier(m, high),
            Seamap => rooms::seamap(m),
            Tackle => rooms::tackle(m),
            Catch => rooms::catch(m),
            Bolts => rooms::bolts(m),
            Arms => rooms::arms(m),
            Supper => rooms::supper(m),
            Trophy => larger(m, 0.68, 0., |m| marks::antlers(m)),
            Pelt => marks::pelt(m),
            Herbs => marks::herbs(m),
            Tracery => larger(m, 1.42, 0.0, |m| marks::tracery(m)),
            Portal => marks::portal(m),
            Rose => marks::rose(m),
            Pinnacle => marks::pinnacle(m),
            Needle => marks::needle(m),
            Crest => marks::crest(m),
            Crystal => crystal(m),
            Ledge => ledge(m),
            Finial => finial(m),
            Books => books(m),
            Tomes => {
                for (i, dye) in [Dye::Violet, Dye::Red, Dye::Blue].into_iter().enumerate() {
                    tilted(m, vec3(-0.22, 0.09 * i as f32, 0.02), 0.3 * i as f32, |m| {
                        book(m, vec2(0.19, 0.14), 0.085, dye.color());
                    });
                }
                // One lies open.
                for side in [-1., 1.] {
                    let page = |y: f32| {
                        [(0.01, -0.15), (0.2, -0.15), (0.2, 0.15), (0.01, 0.15)]
                            .map(|(x, z)| vec3(0.28 + side * x, y + 0.03 * (1. - x / 0.2), z))
                    };
                    m.solid(&page(0.), &page(0.03), tone(0xc4b596), 0.);
                }
            }
            Cauldron => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + 0.5) * 0.36;
                    let foot = vec3(d.x * 1.2, 0., d.y * 1.2);
                    beam(m, foot, vec3(d.x, 0.5, d.y), 0.07, IRON);
                }
                glow(m, vec3(0., 0.02, 0.), (0.22, 0.05, 0.24), FIRE, 1.);
                for (y, low, high, tall) in [(0.26, 0.3, 0.46, 0.2), (0.46, 0.46, 0.44, 0.26)] {
                    drum(m, Vec3::Y * y, (low, high, tall), tone(IRON), 9);
                }
                drum(m, Vec3::Y * 0.72, (0.49, 0.49, 0.07), tone(IRON) * 1.3, 9);
                // It lies still. What boils in it is drawn by `world/stations.rs`.
                drum(m, Vec3::Y * 0.74, (0.4, 0.38, 0.045), tone(0x4a5f58), 9);
            }
            Flasks => {
                for (x, z, r, tall, color) in [
                    (-0.5, 0.05, 0.12, 0.16, 0xa87fd8),
                    (-0.18, -0.12, 0.09, 0.26, 0x7fd0b0),
                    (0.12, 0.1, 0.13, 0.13, 0xe0a050),
                    (0.44, -0.04, 0.10, 0.22, 0x86a8e0),
                ] {
                    let at = vec3(x, 0., z);
                    glow(m, at, (r, r * 0.8, tall), color, 0.22);
                    drum(
                        m,
                        at + Vec3::Y * tall,
                        (r * 0.45, r * 0.4, 0.1),
                        tone(0x9aa6a8),
                        6,
                    );
                }
                // A coil still on its stand.
                beam(m, vec3(0.75, 0., -0.1), vec3(0.75, 0.55, -0.1), 0.05, IRON);
                drum(m, vec3(0.72, 0.4, 0.05), (0.13, 0.05, 0.2), tone(BRASS), 7);
                beam(m, vec3(0.72, 0.6, 0.05), vec3(0.46, 0.34, 0.), 0.05, BRASS);
            }
            Drying => drying(m),
            Globe => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + 0.5) * 0.34;
                    beam(
                        m,
                        vec3(d.x, 0., d.y),
                        vec3(d.x * 0.3, 0.62, d.y * 0.3),
                        0.07,
                        DARK,
                    );
                }
                circle(
                    m,
                    vec3(0., 0.86, 0.),
                    0.44,
                    0.05,
                    Quat::from_rotation_x(0.12),
                    BRASS,
                );
                ball(m, vec3(0., 0.86, 0.), 0.36, &|m, i, k| {
                    let land = (i * 5 + k * 3) % 7 < 3;
                    m.tint(tone(if land { 0x76845c } else { 0x3f6078 }), 0.05)
                });
            }
            Chart => {
                m.block(
                    vec3(-0.95, 0., 0.02),
                    vec3(0.95, 1.25, 0.05),
                    tone(0x2c3654),
                );
                for y in [-0.06, 1.22] {
                    slab(m, (-1.03, y, 0.), (2.06, 0.1, 0.1), DARK, 0.04);
                }
                let stars = [
                    (-0.7, 0.9),
                    (-0.42, 0.72),
                    (-0.2, 0.94),
                    (0.1, 0.8),
                    (0.3, 0.5),
                    (0.62, 0.36),
                    (0.72, 0.92),
                    (-0.55, 0.3),
                    (-0.1, 0.24),
                ];
                for (i, (x, y)) in stars.into_iter().enumerate() {
                    let r = if i % 3 == 0 { 0.045 } else { 0.028 };
                    let at = vec3(x - r, y - r, 0.05);
                    m.block(at, at + vec3(2. * r, 2. * r, 0.012), tone(0xd8d2b8));
                }
                for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (7, 8)] {
                    let p = |i: usize| vec3(stars[i].0, stars[i].1, 0.052);
                    beam(m, p(a), p(b), 0.014, 0x8a8fae);
                }
            }
            Telescope => {
                for i in 0..3 {
                    let d = Vec2::from_angle(i as f32 * TAU / 3. + FRAC_PI_2) * 0.42;
                    beam(m, vec3(d.x, 0., d.y), vec3(0., 1.15, 0.), 0.06, DARK);
                }
                let (a, b) = (vec3(0., 1.02, 0.55), vec3(0., 1.95, -0.95));
                m.log(a, a.lerp(b, 0.55), 0.09, tone(BRASS), tone(IRON));
                m.log(a.lerp(b, 0.5), b, 0.13, tone(0x4a4266), tone(0x9fb4c8));
                m.log(
                    a.lerp(b, 0.96),
                    a.lerp(b, 1.01),
                    0.155,
                    tone(BRASS),
                    tone(0x9fb4c8),
                );
            }
            Orrery => {
                drum(m, Vec3::ZERO, (0.42, 0.3, 0.16), tone(DARK), 8);
                drum(m, Vec3::Y * 0.16, (0.09, 0.07, 0.75), tone(BRASS), 6);
                let at = vec3(0., 1.25, 0.);
                let sun = |m: &mut Mason, _, _| m.tint(tone(0xe8b860), 0.05);
                ball(m, at, 0.17, &sun);
                for (r, turn) in [
                    (0.42, Quat::from_rotation_x(0.25)),
                    (0.62, Quat::from_rotation_z(0.35)),
                    (0.82, Quat::from_rotation_x(-0.15)),
                ] {
                    circle(m, at, r, 0.035, turn, BRASS);
                    let p = at + turn * (Quat::from_rotation_y(r * 9.) * vec3(r, 0., 0.));
                    let color = [0x8a5a50, 0x5a7a90, 0x8a7aa8][(r * 5.) as usize % 3];
                    ball(m, p, 0.075, &|_, _, _| tone(color));
                }
            }
            Pillar => {
                let stone = tone(TRIM);
                m.drumstone(
                    &rectangle(Vec2::splat(-0.38), Vec2::splat(0.38)),
                    (0., 0.12),
                    stone,
                    0.02,
                );
                let foot = [(0.36, 0.12), (0.37, 0.18), (0.30, 0.24), (0.25, 0.28)];
                pot(m, Vec3::ZERO, 12, &foot, stone * 1.04);
                for i in 0..4 {
                    let y = 0.28 + 0.58 * i as f32;
                    let r = |y: f32| 0.25 - 0.012 * y;
                    let drum = [
                        (r(y) - 0.012, y),
                        (r(y), y + 0.02),
                        (r(y), y + 0.56),
                        (r(y) - 0.012, y + 0.58),
                    ];
                    let color = m.tint(stone, 0.05);
                    // Fluted: every second face lies in shade.
                    lathe(m, Vec3::ZERO, 12, &drum, 0., &|_, k| {
                        color * if k % 2 == 0 { 1.04 } else { 0.9 }
                    });
                }
                // It ends inside the floor above. Any higher and it shows between the boards.
                let head = [(0.24, 2.60), (0.25, 2.66), (0.33, 2.76)];
                pot(m, Vec3::ZERO, 12, &head, stone * 1.04);
                m.drumstone(
                    &rectangle(Vec2::splat(-0.38), Vec2::splat(0.38)),
                    (2.76, 2.88),
                    stone * 1.08,
                    0.02,
                );
            }
            Stub => {
                let stone = tone(STONE) * 1.1;
                drum(m, Vec3::ZERO, (0.4, 0.37, 0.24), stone, 8);
                drum(m, Vec3::Y * 0.24, (0.3, 0.3, 0.5), stone, 8);
                let (low, mut top) = (ring(Vec3::Y * 0.74, 0.3, 8), ring(Vec3::Y * 1., 0.3, 8));
                top.iter_mut().for_each(|p| p.y += 0.5 * p.x + 0.2 * p.z);
                m.solid(&low, &top, stone * 0.96, 0.);
            }
            Rubble => {
                let stone = tone(STONE);
                for (x, z, turn, lean, size) in [
                    (-0.35, 0.05, 0.4, 0.12, vec3(0.8, 0.42, 0.48)),
                    (0.42, -0.12, -0.5, -0.2, vec3(0.62, 0.4, 0.46)),
                    (0.05, 0.42, 1.2, 0.3, vec3(0.5, 0.34, 0.4)),
                    (0.08, -0.1, 0.2, 0.35, vec3(0.55, 0.3, 0.42)),
                ] {
                    let up = if x == 0.08 { 0.36 } else { -0.04 };
                    let turn = Quat::from_rotation_y(turn) * Quat::from_rotation_z(lean);
                    let place = Affine3A::from_rotation_translation(turn, vec3(x, up, z));
                    let color = m.tint(stone, 0.08);
                    turned(m, place, |m| {
                        let half = vec3(size.x / 2., 0., size.z / 2.);
                        m.rough(-half, half + Vec3::Y * size.y, color, 0.03);
                    });
                }
                for (x, z) in [(-0.9, 0.35), (0.8, 0.45), (-0.2, 0.8)] {
                    rubble(m, vec3(x, 0., z), Vec3::splat(0.12));
                }
            }
            Grave | Cross | Slab => grave(m, self),
            Altar => altar(m),
            Altarware => altarware(m),
            Bell => {
                for x in [-0.7, 0.7] {
                    beam(m, vec3(x, 0., -0.4), vec3(x, 1.75, 0.), 0.13, DARK);
                    beam(m, vec3(x, 0., 0.4), vec3(x, 1.75, 0.), 0.13, DARK);
                }
                beam(m, vec3(-0.95, 1.75, 0.), vec3(0.95, 1.75, 0.), 0.17, WOOD);
                let bronze = tone(0x93703f);
                let rows = [
                    (0.44, 0.62),
                    (0.52, 0.60),
                    (0.50, 0.68),
                    (0.42, 0.80),
                    (0.34, 1.0),
                    (0.30, 1.24),
                    (0.24, 1.38),
                    (0.08, 1.46),
                ];
                lathe(m, Vec3::ZERO, 12, &rows, 0., &|row, _| {
                    bronze * [0.4, 1.25, 1., 0.92, 1.0, 1.2, 1.05, 1.][row]
                });
                for (y, r) in [(0.77, 0.45), (1.2, 0.315)] {
                    let band = [(r, y), (r, y + 0.04)];
                    lathe(m, Vec3::ZERO, 12, &band, 0., &|_, _| bronze * 1.3);
                }
                drum(m, Vec3::Y * 0.44, (0.07, 0.1, 0.16), tone(IRON), 7);
                for x in [-0.09, 0.09] {
                    beam(m, vec3(x, 1.44, 0.), vec3(x, 1.76, 0.), 0.06, IRON);
                }
                // The rope to ring it with.
                beam(m, vec3(0.42, 1.72, 0.1), vec3(0.46, 0.72, 0.2), 0.03, ROPE);
                drum(m, vec3(0.46, 0.6, 0.2), (0.05, 0.035, 0.16), tone(ROPE), 5);
            }
            Hoist => hoist(m),
            Shaft => {
                for (i, y) in [0., 0.22].into_iter().enumerate() {
                    for s in [-1., 1.] {
                        let out = 1.28 - 0.02 * i as f32;
                        let ends = [(-out - 0.1, out * s), (out + 0.1, out * s)];
                        let bar = ends.map(|(x, z)| vec3(x, y + 0.1, z));
                        beam(m, bar[0], bar[1], 0.21, DARK);
                        let bar = ends.map(|(x, z)| vec3(z, y + 0.1, x));
                        beam(m, bar[0], bar[1], 0.21, WOOD);
                    }
                }
                let hole = rectangle(Vec2::splat(-1.2), Vec2::splat(1.2));
                m.column(&hole, (0.02, 0.06), tone(0x08090c), 0.);
                // The first rungs of a ladder go down.
                for x in [-0.95, -0.45] {
                    beam(m, vec3(x, 0.05, -1.1), vec3(x, 0.95, -1.14), 0.07, WOOD);
                }
                for y in [0.3, 0.62] {
                    beam(m, vec3(-0.95, y, -1.12), vec3(-0.45, y, -1.12), 0.05, WOOD);
                }
            }
            Track => {
                for i in 0..4 {
                    let x = -0.8 + 0.5 * i as f32 + m.random(-0.04, 0.04);
                    slab(m, (x, -0.02, -0.55), (0.16, 0.07, 1.1), DARK, 0.1);
                }
                for z in [-0.34, 0.28] {
                    slab(m, (-1., 0.04, z), (2., 0.08, 0.06), IRON, 0.05);
                }
            }
            Orecart => {
                tub(
                    m,
                    vec3(0., 0.34, 0.),
                    (vec2(0.45, 0.28), vec2(0.62, 0.42), 0.5),
                );
                for (x, z) in [(-0.3, -0.36), (0.3, -0.36), (-0.3, 0.3), (0.3, 0.3)] {
                    wheel(m, vec3(x, 0.24, z), 0.17, 0.07, IRON);
                }
                slab(m, (-0.5, 0.26, -0.26), (1., 0.09, 0.52), IRON, 0.03);
                heap(
                    m,
                    vec3(0., 0.74, 0.),
                    vec3(0.5, 0.3, 0.32),
                    &[0x5c5a5e, 0x8a5e40],
                );
            }
            Ore => heap(
                m,
                Vec3::ZERO,
                vec3(0.95, 0.6, 0.8),
                &[0x5c5a5e, 0x6a6668, 0x8a5e40],
            ),
            Coal => heap(m, Vec3::ZERO, vec3(0.95, 0.5, 0.8), &[0x25262c, 0x30323a]),
            Ingots => {
                for x in [-0.36, 0.26] {
                    slab(m, (x, 0., -0.4), (0.1, 0.1, 0.8), DARK, 0.05);
                }
                let metal = [0x9a6242, 0x9a6242, 0x777c86];
                for (row, y) in [0.1, 0.23, 0.36].into_iter().enumerate() {
                    for i in 0..4 - row {
                        let v = -0.33 + 0.2 * i as f32 + 0.1 * row as f32;
                        let bar = |y: f32, by: f32| {
                            [
                                vec3(-0.42 + by, y, v + by * 0.6),
                                vec3(0.42 - by, y, v + by * 0.6),
                                vec3(0.42 - by, y, v + 0.17 - by * 0.6),
                                vec3(-0.42 + by, y, v + 0.17 - by * 0.6),
                            ]
                        };
                        let color = m.tint(tone(metal[row]), 0.06);
                        m.solid(&bar(y, 0.), &bar(y + 0.12, 0.04), color, 0.);
                    }
                }
            }
            Furnace => furnace(m),
            #[cfg(not(feature = "native"))]
            Workbench | RuneTable => {}
            #[cfg(feature = "native")]
            Workbench | RuneTable => {
                for f in self.model() {
                    let [a, b, c] = f.corners;
                    let out = (b - a).cross(c - a);
                    // The file has light, not tones.
                    m.face(&f.corners, a - out, f.color.powf(1. / 2.2), 0.);
                }
            }
            Stack => stack(m),
            Sawbench => {
                for x in [-1.75, 0., 1.6] {
                    for z in [-0.42, 0.3] {
                        slab(m, (x, 0., z), (0.13, 0.62, 0.13), DARK, 0.05);
                    }
                }
                for z in [-0.46, 0.14] {
                    slab(m, (-2., 0.62, z), (4., 0.1, 0.32), WOOD, 0.06);
                }
                // The blade stands in the gap, halfway through a log.
                let teeth = |z: f32| -> Vec<Vec3> {
                    (0..36)
                        .map(|i| {
                            let r = if i % 2 == 0 { 0.54 } else { 0.46 };
                            let p =
                                Vec2::from_angle(TAU * (i as f32 + 0.45 * (i % 2) as f32) / 36.);
                            vec3(0.25, 0.72, z) + (p * r).extend(0.)
                        })
                        .collect()
                };
                m.solid(&teeth(-0.03), &teeth(0.), tone(0x9aa0a6), 0.);
                m.log(
                    vec3(0.25, 0.72, -0.12),
                    vec3(0.25, 0.72, 0.09),
                    0.1,
                    tone(IRON),
                    tone(IRON) * 1.4,
                );
                // A belt drives it from below.
                m.log(
                    vec3(0.25, 0.3, -0.3),
                    vec3(0.25, 0.3, 0.2),
                    0.16,
                    tone(DARK),
                    tone(WOOD),
                );
                let (a, b) = (vec3(0.1, 0.96, 0.), vec3(-1.9, 0.96, 0.));
                m.log(a, b, 0.24, tone(BARK), tone(PALE));
                slab(m, (0.55, 0.72, -0.2), (1.3, 0.07, 0.4), PALE, 0.05);
                let dust = tone(0xb09468);
                let heap = [(0.46, -0.01), (0.33, 0.1), (0.14, 0.2), (0.04, 0.23)];
                lathe(m, vec3(0.3, 0., 0.75), 9, &heap, 0.1, &|row, i| {
                    dust * (0.92 + 0.05 * row as f32 + 0.03 * (i % 3) as f32)
                });
                for _ in 0..7 {
                    let at = vec3(m.random(-0.5, 1.2), 0., m.random(0.35, 1.));
                    let to = at + vec3(m.random(-0.15, 0.15), 0.02, m.random(-0.12, 0.12));
                    beam(m, at + Vec3::Y * 0.02, to, 0.035, PALE);
                }
            }
            Logs => {
                for (row, n) in [3, 2, 1].into_iter().enumerate() {
                    for i in 0..n {
                        let r = m.random(0.22, 0.26);
                        let z = (i as f32 - (n - 1) as f32 / 2.) * 0.5;
                        let y = 0.24 + 0.42 * row as f32;
                        let (a, b) = (m.random(-1.65, -1.4), m.random(1.4, 1.65));
                        let color = m.tint(tone(BARK), 0.1);
                        let end = m.tint(tone(PALE), 0.06);
                        m.log(vec3(a, y, z), vec3(b, y, z), r, color, end);
                    }
                }
                for x in [-1., 1.] {
                    for z in [-0.82, 0.76] {
                        slab(m, (x, 0., z), (0.08, 0.6, 0.08), DARK, 0.06);
                    }
                }
            }
            Planks => {
                for x in [-0.9, 0., 0.82] {
                    slab(m, (x, 0., -0.45), (0.1, 0.09, 0.9), DARK, 0.05);
                }
                for row in 0..6 {
                    let y = 0.09 + 0.1 * row as f32;
                    let mut z = -0.45;
                    while z < 0.4 {
                        let wide = m.random(0.24, 0.32).min(0.47 - z);
                        let x = m.random(-0.05, 0.05);
                        slab(
                            m,
                            (x - 1.2, y, z),
                            (2.4, 0.08, wide - 0.015),
                            0x94795a,
                            0.09,
                        );
                        z += wide;
                    }
                }
            }
            Firewood => {
                for x in [-0.9, 0.82] {
                    slab(m, (x, 0., 0.05), (0.08, 1.05, 0.4), DARK, 0.05);
                }
                for row in 0..5 {
                    for i in 0..8 - row % 2 {
                        let x = -0.7 + 0.2 * i as f32 + 0.1 * (row % 2) as f32;
                        let y = 0.1 + 0.18 * row as f32;
                        let front = m.random(0.44, 0.52);
                        let color = m.tint(tone(BARK), 0.1);
                        let end = m.tint(tone(PALE), 0.1);
                        m.log(vec3(x, y, 0.04), vec3(x, y, front), 0.095, color, end);
                    }
                }
            }
            Stump => {
                let rows = [
                    (0.44, -0.02),
                    (0.34, 0.09),
                    (0.30, 0.28),
                    (0.31, 0.5),
                    (0.27, 0.515),
                ];
                let bark = m.tint(tone(BARK), 0.05);
                lathe(m, Vec3::ZERO, 10, &rows, 0.05, &|row, i| {
                    if row > 2 {
                        tone(PALE)
                    } else {
                        bark * [1., 0.8, 1.12, 0.88][(i + row) % 4]
                    }
                });
                // Rings of its years.
                for (r, k) in [(0.2, 0.82), (0.13, 1.02), (0.06, 0.8)] {
                    let y = 0.53 - r * 0.05;
                    m.face(&ring(Vec3::Y * y, r, 9), Vec3::ZERO, tone(PALE) * k, 0.);
                }
                beam(m, vec3(0.02, 0.62, 0.), vec3(0.5, 1.02, 0.16), 0.05, WOOD);
                let edge = |x: f32| [vec3(x - 0.1, 0.48, 0.03), vec3(x - 0.02, 0.76, 0.03)];
                let ring = |z: f32| {
                    [edge(0.02), edge(0.14)]
                        .concat()
                        .iter()
                        .map(|p| *p + Vec3::Z * z)
                        .collect::<Vec<_>>()
                };
                let (a, b) = (ring(-0.04), ring(0.02));
                let square = |r: Vec<Vec3>| vec![r[0], r[2], r[3], r[1]];
                m.solid(&square(a), &square(b), tone(0x8a9098), 0.);
            }
            Trunk => trunk(m),
            Crown => crown(m),
            Waterwheel => waterwheel(m),
            Sails => sails(m),
            Millstones => {
                drum(m, Vec3::ZERO, (0.86, 0.82, 0.62), tone(WOOD), 10);
                drum(m, Vec3::Y * 0.62, (0.72, 0.72, 0.16), tone(STONE), 10);
                drum(m, Vec3::Y * 0.79, (0.66, 0.64, 0.2), tone(TRIM), 10);
                for x in [-0.8, 0.72] {
                    slab(m, (x, 0.6, -0.06), (0.09, 0.86, 0.12), DARK, 0.04);
                }
                let square = |y: f32, r: f32| {
                    [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, z)| vec3(x, y, z))
                };
                m.solid(&square(1.12, 0.12), &square(1.62, 0.44), tone(WOOD), 0.);
                m.solid(&square(1.6, 0.38), &square(1.64, 0.36), tone(0xb39a68), 0.);
                slab(m, (-0.8, 1.38, -0.05), (1.6, 0.1, 0.1), DARK, 0.04);
            }
            Hay => hay(m),
            Trough => {
                tub(
                    m,
                    vec3(0., 0.16, 0.),
                    (vec2(0.7, 0.18), vec2(0.8, 0.28), 0.36),
                );
                let water = rectangle(vec2(-0.70, -0.20), vec2(0.70, 0.20));
                m.column(&water, (0.4, 0.44), tone(0x35506a), 0.);
                for (x, z, r) in [(-0.32, 0.03, 0.13), (0.3, -0.05, 0.09)] {
                    let ripple = ring(vec3(x, 0.446, z), r, 8);
                    m.face(&ripple, Vec3::ZERO, tone(0x4d6c84), 0.);
                }
                for x in [-0.55, 0.42] {
                    slab(m, (x, 0., -0.3), (0.13, 0.17, 0.6), DARK, 0.05);
                    for z in [-0.33, 0.24] {
                        slab(m, (x, 0.08, z), (0.11, 0.38, 0.08), DARK, 0.05);
                    }
                }
            }
            Hurdle => {
                // Rods woven round stakes.
                for i in 0..5 {
                    let x = -0.94 + 0.47 * i as f32;
                    let tall = m.random(1.16, 1.3);
                    leg(
                        m,
                        vec3(x, 0., 0.),
                        vec3(x, tall, 0.),
                        (0.09, 0.075),
                        tone(DARK),
                    );
                    m.face(
                        &ring(vec3(x, tall + 0.004, 0.), 0.035, 4),
                        Vec3::ZERO,
                        tone(PALE),
                        0.,
                    );
                }
                for row in 0..8 {
                    let y = 0.14 + 0.125 * row as f32 + m.random(-0.01, 0.01);
                    let color = [WOOD, 0x8a6b4c, PLANK][(row * 5 % 3) as usize];
                    for i in 0..4 {
                        let z = |i: i32| if (i + row) % 2 == 0 { 0.055 } else { -0.055 };
                        let x = |i: i32| -0.94 + 0.47 * i as f32;
                        let (a, b) = (vec3(x(i), y, z(i)), vec3(x(i + 1), y, z(i + 1)));
                        beam(m, a, b, 0.075, color);
                    }
                }
            }
            Net => net(m),
            Buoys => {
                for (x, z, r, color) in [
                    (-0.28, 0., 0.17, 0x8d4a3a),
                    (0.05, 0.16, 0.15, 0xb8ab90),
                    (0.1, -0.16, 0.16, 0x8d4a3a),
                    (0.38, 0.06, 0.14, 0x5a7080),
                ] {
                    ball(m, vec3(x, r * 0.9, z), r, &|m, i, _| {
                        let band = if i == 1 { 0xc4b99e } else { color };
                        m.tint(tone(band), 0.03)
                    });
                }
                for r in [0.2, 0.15] {
                    circle(
                        m,
                        vec3(-0.5, 0.05 + (0.2 - r), 0.3),
                        r,
                        0.05,
                        Quat::IDENTITY,
                        ROPE,
                    );
                }
            }
            Fishrack => {
                for x in [-1.05, 1.05] {
                    beam(m, vec3(x, 0., -0.28), vec3(x, 1.7, 0.), 0.08, DARK);
                    beam(m, vec3(x, 0., 0.28), vec3(x, 1.7, 0.), 0.08, DARK);
                }
                for y in [1.05, 1.62] {
                    beam(m, vec3(-1.2, y, 0.), vec3(1.2, y, 0.), 0.06, WOOD);
                    for i in 0..7 {
                        let x = -0.85 + 0.28 * i as f32 + m.random(-0.03, 0.03);
                        let color = m.tint(tone(0x8d8f8a), 0.1);
                        let (low, mid, top) = (y - 0.44, y - 0.24, y - 0.03);
                        let cut = |y: f32, w: f32| {
                            [(-w, 0.), (0., -0.03), (w, 0.), (0., 0.03)]
                                .map(|(u, z)| vec3(x + u, y, z))
                        };
                        m.solid(&cut(low, 0.07), &cut(low + 0.09, 0.02), color * 0.9, 0.);
                        m.solid(&cut(low + 0.09, 0.02), &cut(mid, 0.075), color, 0.);
                        m.solid(&cut(mid, 0.075), &cut(top, 0.02), color, 0.);
                    }
                }
            }
            Boat => boat(m),
            Oars => {
                for (i, x) in [-0.16, 0.06, 0.24].into_iter().enumerate() {
                    let (a, b) = (
                        vec3(x, 0., 0.5),
                        vec3(x + 0.12 - 0.1 * i as f32, 2.25, 0.08),
                    );
                    beam(m, a, b, 0.055, PALE);
                    let up = (b - a).normalize();
                    let blade = |k: f32, w: f32| {
                        let p = a + up * k;
                        [
                            vec3(-w, 0., 0.),
                            vec3(0., 0., -0.02),
                            vec3(w, 0., 0.),
                            vec3(0., 0., 0.02),
                        ]
                        .map(|d| p + d)
                    };
                    m.solid(&blade(1.65, 0.05), &blade(2.35, 0.1), tone(WOOD), 0.);
                }
            }
            Boom => {
                // Sticks out of a wall over a loading door.
                slab(m, (-0.1, 0., -0.2), (0.2, 0.22, 1.7), DARK, 0.04);
                beam(m, vec3(0., -0.75, 0.1), vec3(0., 0.02, 0.95), 0.12, DARK);
                wheel(m, vec3(0., -0.12, 1.3), 0.16, 0.08, IRON);
                beam(m, vec3(0., -0.2, 1.34), vec3(0., -2.1, 1.34), 0.04, ROPE);
                sack(m, vec3(0., -2.65, 1.34));
            }
            Turret => turret(m),
            Railing => railing(m, 2., 0.),
            Irongate => {
                for side in [-1., 1.] {
                    // Swung inward, clear of the way.
                    let hinge = Affine3A::from_translation(vec3(side * 1.05, 0., 0.));
                    let turn = Affine3A::from_rotation_y(side * 1.75);
                    let old = m.place;
                    m.place = m.place * hinge * turn;
                    let back =
                        Affine3A::from_translation(vec3(if side > 0. { -1. } else { 0. }, 0., 0.));
                    m.place *= back;
                    leaf_of_iron(m);
                    m.place = old;
                }
            }
            Pier => pier(m),
            Buttress => buttress(m, tone(TRIM)),
            Darkbuttress => buttress(m, tone(0x50515f) * 1.06),
            Tankard => tankard(m),
            Sign => {
                // A swinging board on a curled arm, for whoever sells something.
                slab(m, (-0.09, -0.24, 0.), (0.18, 0.42, 0.05), IRON, 0.03);
                beam(m, vec3(0., 0.07, 0.), vec3(0., 0.07, 1.16), 0.06, IRON);
                let mut last = vec3(0., -0.18, 0.04);
                for i in 1..=5 {
                    let a = FRAC_PI_2 * i as f32 / 5.;
                    let next = vec3(0., -0.18 + 0.22 * a.sin(), 0.04 + 0.36 * (1. - a.cos()));
                    beam(m, last, next, 0.035, IRON);
                    last = next;
                }
                drum(m, vec3(0., 0.05, 1.16), (0.05, 0.02, 0.12), tone(BRASS), 6);
                for z in [0.4, 0.92] {
                    beam(m, vec3(0., 0.05, z), vec3(0., -0.15, z), 0.028, IRON);
                }
                let shape = [
                    (0.24, -0.16),
                    (1.08, -0.16),
                    (1.08, -0.60),
                    (0.90, -0.76),
                    (0.66, -0.82),
                    (0.42, -0.76),
                    (0.24, -0.60),
                ]
                .map(Vec2::from);
                let turn = Affine3A::from_rotation_y(-FRAC_PI_2);
                turned(m, turn, |m| {
                    let board = |m: &mut Mason, by: f32, half: f32, color: Vec3| {
                        let part = inset(&shape, by);
                        m.boss(&part, (-half, half), color, 0.008);
                    };
                    board(m, 0., 0.035, tone(EDGE));
                    board(m, 0.05, 0.045, tone(DARK));
                    // A gilt sheaf on it.
                    for (x, lean) in [(0.54, -0.10), (0.66, 0.), (0.78, 0.10)] {
                        let shape = [(0., -0.70), (0.045, -0.42), (0., -0.26), (-0.045, -0.42)];
                        let shape = shape.map(|(u, y)| vec2(x + u + lean * (y + 0.6), y));
                        m.panel(&shape, (-0.056, 0.056), tone(GILT) * 1.1, 0.);
                    }
                    m.panel(
                        &rectangle(vec2(0.55, -0.60), vec2(0.77, -0.55)),
                        (-0.062, 0.062),
                        tone(ROPE),
                        0.,
                    );
                });
            }
            Basket => {
                let rows = [
                    (0.2, 0.),
                    (0.25, 0.08),
                    (0.275, 0.16),
                    (0.285, 0.24),
                    (0.31, 0.3),
                    (0.31, 0.34),
                    (0.26, 0.34),
                ];
                let reed = m.tint(tone(0x957a4e), 0.06);
                // Woven over and under.
                lathe(m, Vec3::ZERO, 12, &rows, 0., &|row, i| match row {
                    4.. => reed * 1.18,
                    _ => reed * if (row + i) % 2 == 0 { 1.08 } else { 0.78 },
                });
                m.face(
                    &ring(Vec3::Y * 0.335, 0.262, 12),
                    Vec3::ZERO,
                    reed * 0.4,
                    0.,
                );
                let mut last = vec3(-0.29, 0.3, 0.);
                for i in 1..=6 {
                    let a = PI * (1. - i as f32 / 6.);
                    let next = vec3(0.29 * a.cos(), 0.3 + 0.3 * a.sin(), 0.);
                    beam(m, last, next, 0.04, 0x9c8256);
                    last = next;
                }
                let filling = [0x8d8f8a, 0xa8573c, 0x7d8a4a][m.random(0., 2.99) as usize];
                goods(
                    m,
                    (Vec2::splat(-0.21), Vec2::splat(0.21)),
                    0.27,
                    0.075,
                    tone(filling),
                );
            }
        }
    }
}

/// The same in another size, a little higher or lower.
fn larger(m: &mut Mason, by: f32, up: f32, build: impl FnOnce(&mut Mason)) {
    let place =
        Affine3A::from_scale_rotation_translation(Vec3::splat(by), Quat::IDENTITY, Vec3::Y * up);
    turned(m, place, build);
}
fn tilted(m: &mut Mason, at: Vec3, turn: f32, build: impl FnOnce(&mut Mason)) {
    let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), at);
    turned(m, place, build);
}
fn glow(m: &mut Mason, at: Vec3, (low, high, tall): Triple, color: u32, strength: f32) {
    let top = ring(at + Vec3::Y * tall, high, 7);
    m.solid(&ring(at, low, 7), &top, tone(color), strength);
}
/// A closed book, flat, with pages between its covers.
fn book(m: &mut Mason, half: Vec2, thick: f32, color: Vec3) {
    let (low, high) = (vec3(-half.x, 0., -half.y), vec3(half.x, thick, half.y));
    m.block(low, high, color);
    let page = vec3(half.x - 0.02, thick * 0.75, half.y + 0.004);
    m.block(
        vec3(0.03 - half.x, thick * 0.25, half.y - 0.01),
        page,
        tone(0xc4b596),
    );
}
/// A ball of 8 by 4 faces. `color` gets the row from below and the place in it.
pub(super) fn ball(
    m: &mut Mason,
    at: Vec3,
    r: f32,
    color: &dyn Fn(&mut Mason, usize, usize) -> Vec3,
) {
    let row = |i: usize| -> (f32, f32) {
        let a = -FRAC_PI_2 + PI * i as f32 / 4.;
        (a.sin() * r, a.cos().max(0.02) * r)
    };
    for i in 0..4 {
        let ((y, u), (z, v)) = (row(i), row(i + 1));
        let (low, high) = (ring(at + Vec3::Y * y, u, 8), ring(at + Vec3::Y * z, v, 8));
        for k in 0..8 {
            let n = (k + 1) % 8;
            let color = color(m, i, k);
            m.face(&[low[k], low[n], high[n], high[k]], at, color, 0.);
        }
    }
}
/// A thin ring, lying flat before `turn`.
fn circle(m: &mut Mason, at: Vec3, r: f32, wide: f32, turn: Quat, color: u32) {
    let points: Vec<Vec3> = ring(Vec3::ZERO, r, 12)
        .iter()
        .map(|p| at + turn * *p)
        .collect();
    for (i, a) in points.iter().enumerate() {
        beam(m, *a, points[(i + 1) % points.len()], wide, color);
    }
}
/// A wheel that stands along x, from z forward: a raised rim, a dish, and a hub.
fn wheel(m: &mut Mason, at: Vec3, r: f32, wide: f32, color: u32) {
    let disc = |r: f32, z: f32| -> Vec<Vec3> {
        (0..12)
            .map(|i| {
                let p = Vec2::from_angle(TAU * i as f32 / 12.) * r;
                at + vec3(p.x, p.y, z)
            })
            .collect()
    };
    let color = tone(color);
    let (rim, dish) = (
        [disc(r, 0.), disc(r, wide)],
        [disc(r * 0.76, 0.), disc(r * 0.76, wide)],
    );
    let mid = at + Vec3::Z * wide / 2.;
    for i in 0..12 {
        let k = (i + 1) % 12;
        m.face(
            &[rim[0][i], rim[0][k], rim[1][k], rim[1][i]],
            mid,
            color,
            0.,
        );
        for z in 0..2 {
            m.face(
                &[rim[z][i], rim[z][k], dish[z][k], dish[z][i]],
                mid,
                color * 1.25,
                0.,
            );
        }
    }
    m.solid(
        &disc(r * 0.77, wide * 0.15),
        &disc(r * 0.77, wide * 0.85),
        color * 0.8,
        0.,
    );
    let axle = Vec3::Z * wide * 0.75;
    m.log(mid - axle, mid + axle, r * 0.3, color * 1.1, color * 1.35);
}
/// An open box of boards, wider above: half its size below and above, and its height.
fn tub(m: &mut Mason, at: Vec3, (low, high, tall): (Vec2, Vec2, f32)) {
    let square = |k: f32, out: f32| {
        let h = low.lerp(high, k) + out;
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(x, z)| at + vec3(x * h.x, (tall - 0.05) * k, z * h.y))
    };
    // Two boards high, with a joint between them.
    for (a, b) in [(0., 0.49), (0.52, 1.)] {
        let color = m.tint(tone(WOOD), 0.09);
        m.solid(&square(a, 0.), &square(b, 0.), color, 0.);
    }
    m.solid(
        &square(0.4, -0.02),
        &square(0.6, -0.02),
        tone(DARK) * 0.6,
        0.,
    );
    let (foot, head) = (square(0., 0.), square(1., 0.));
    let top = head.map(|p| p + Vec3::Y * 0.05);
    for i in 0..4 {
        beam(m, foot[i], head[i], 0.075, IRON);
        beam(m, top[i], top[(i + 1) % 4], 0.09, IRON);
    }
    for (i, k) in [(0, 1), (2, 3)] {
        for u in [0.33, 0.67] {
            beam(
                m,
                foot[i].lerp(foot[k], u),
                head[i].lerp(head[k], u),
                0.05,
                IRON,
            );
        }
    }
}
/// Loose lumps that lie on each other.
fn heap(m: &mut Mason, at: Vec3, size: Vec3, colors: &[u32]) {
    for i in 0..26 {
        let r = ((i as f32 + 0.5) / 26.).sqrt();
        let d = Vec2::from_angle(i as f32 * 2.4) * r;
        let y = size.y * (1. - r).max(0.) * 0.95;
        let lump = m.random(0.13, 0.24) * (size.x / 0.95).max(0.55);
        let at = at + vec3(d.x * size.x * 0.88, y - 0.04, d.y * size.z * 0.88);
        let color = m.tint(tone(colors[i % colors.len()]), 0.08);
        let turn = m.random(0., 6.);
        let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), at);
        turned(m, place, |m| {
            let (low, high) = (
                ring(Vec3::ZERO, lump, 5),
                ring(Vec3::Y * lump * 1.1, lump * 0.6, 5),
            );
            m.solid(&low, &high, color, 0.);
        });
    }
}

/// The light of the tower: a tall stone that glows by itself, held by brass on a stepped foot.
fn crystal(m: &mut Mason) {
    let stone = tone(TRIM);
    drum(m, Vec3::ZERO, (1.2, 1.16, 0.2), stone, 8);
    drum(m, Vec3::Y * 0.2, (0.92, 0.86, 0.4), stone * 1.08, 8);
    for i in 0..4 {
        let d = Vec2::from_angle(FRAC_PI_4 + i as f32 * FRAC_PI_2);
        let p = |r: f32, y: f32| vec3(d.x * r, y, d.y * r);
        beam(m, p(0.8, 0.56), p(1.08, 1.5), 0.11, BRASS);
        beam(m, p(1.08, 1.46), p(0.88, 2.1), 0.1, BRASS);
    }
    circle(m, Vec3::Y * 0.66, 0.82, 0.1, Quat::IDENTITY, BRASS);
    let faces = [0xffe2a6, 0xffc46e, 0xffd58c, 0xf0a86a, 0xffeecb, 0xffb95e];
    let rows = [(0.62, 0.2), (1.5, 0.78), (3.3, 0.9), (4.7, 0.05)];
    for (r, w) in rows.windows(2).enumerate() {
        let low = ring(Vec3::Y * w[0].0, w[0].1, 6);
        let high = ring(Vec3::Y * w[1].0, w[1].1, 6);
        for k in 0..6 {
            let n = (k + 1) % 6;
            // The lower faces keep a violet edge of the stone it was cut from.
            let color = tone(faces[(k * 2 + r) % 6]);
            let color = if r == 0 {
                color.lerp(tone(0xb088d8), 0.55)
            } else {
                color
            };
            let shape = [low[k], low[n], high[n], high[k]];
            m.face(&shape, Vec3::Y * 2.4, color, [0.22, 0.4, 0.5][r]);
        }
    }
    for (turn, lean, tall) in [(0.6, 0.5, 1.1), (2.5, 0.55, 0.8), (4.5, 0.5, 0.95)] {
        let d = Vec2::from_angle(turn);
        let a = vec3(d.x, 0., d.y) * 0.46 + Vec3::Y * 0.6;
        let b = a + vec3(d.x * lean, 1., d.y * lean) * tall;
        let side = (b - a).normalize();
        let u = side.cross(Vec3::Y).normalize();
        let v = side.cross(u);
        let cut = |p: Vec3, r: f32| [u, v, -u, -v].map(|d| p + d * r);
        let waist = cut(a.lerp(b, 0.6), 0.19);
        m.solid(&cut(a, 0.16), &waist, tone(0xb48fe0), 0.35);
        m.solid(&waist, &cut(b, 0.01), tone(0xd0b0f0), 0.45);
    }
}
/// A ledge of stone in two steps round the head of a tower that is 10 m wide with corners cut by 2 m.
/// y 0 is the floor of the gallery on it.
fn ledge(m: &mut Mason) {
    let corners = |out: f32| -> Vec<Vec2> {
        let far = 5. + out;
        // Where two sides meet that both moved out.
        let near = 3. + out * (FRAC_PI_4 / 2.).tan();
        let (a, b) = (vec2(near, far), vec2(far, near));
        let quarter = [b, a];
        (0..4)
            .flat_map(|i| {
                let turn = Vec2::from_angle(i as f32 * FRAC_PI_2);
                quarter.map(|p| turn.rotate(p))
            })
            .collect()
    };
    let inner = corners(0.1);
    for (low, high, out, foot) in [(-0.62, -0.34, 0.42, 0.28), (-0.34, 0.06, 0.72, 0.62)] {
        let (bottom, top) = (corners(foot), corners(out));
        for i in 0..8 {
            let n = (i + 1) % 8;
            let color = m.tint(tone(0xaeaca4), 0.03);
            let at = |p: Vec2, y: f32| vec3(p.x, y, p.y);
            let under = [inner[i], inner[n], bottom[n], bottom[i]].map(|p| at(p, low));
            let over = [inner[i], inner[n], top[n], top[i]].map(|p| at(p, high));
            m.solid(&under, &over, color, 0.);
        }
    }
}
/// A brass spike with two balls for the point of a roof.
fn finial(m: &mut Mason) {
    drum(m, Vec3::Y * -0.35, (0.3, 0.14, 0.6), tone(BRASS), 8);
    drum(m, Vec3::Y * 0.25, (0.07, 0.04, 1.5), tone(BRASS), 6);
    ball(m, Vec3::Y * 0.6, 0.2, &|m, _, _| {
        m.tint(tone(BRASS) * 1.15, 0.04)
    });
    ball(m, Vec3::Y * 1.2, 0.12, &|m, _, _| {
        m.tint(tone(BRASS) * 1.15, 0.04)
    });
}
fn books(m: &mut Mason) {
    for x in [-1., 0.92] {
        slab(m, (x, 0., 0.), (0.08, 2.35, 0.42), DARK, 0.05);
    }
    slab(m, (-0.95, 0., 0.), (1.9, 2.3, 0.04), DARK, 0.05);
    let covers = [
        0x6a3f3a, 0x46566a, 0x51604a, 0x5b4a72, 0x86703f, 0x6a5545, 0x3e4450,
    ];
    for i in 0..6 {
        let y = 0.1 + 0.44 * i as f32;
        slab(m, (-1., y, 0.), (2., 0.06, 0.42), WOOD, 0.06);
        let mut x = -0.88;
        while i < 5 && x < 0.72 {
            // Books of one kind stand together, now and then with a gap.
            let wide = m.random(0.14, 0.34).min(0.88 - x);
            let tall = m.random(0.24, 0.35);
            let color = tone(covers[m.random(0., 6.99) as usize]);
            let color = m.tint(color, 0.08);
            let deep = m.random(0.24, 0.3);
            if m.random(0., 1.) > 0.12 {
                let low = vec3(x, y + 0.06, 0.05);
                m.block(low, low + vec3(wide - 0.015, tall, deep), color);
            }
            x += wide;
        }
    }
}
fn grave(m: &mut Mason, kind: Craft) {
    let stone = m.tint(tone(STONE) * 1.08, 0.06);
    let lean = Affine3A::from_rotation_x(-0.09) * Affine3A::from_rotation_z(0.06);
    let moss = tone(0x5d6a48);
    if kind == Slab {
        let flat = |a: f32, b: f32| rectangle(vec2(-a, -b), vec2(a, b));
        m.drumstone(&flat(0.45, 0.85), (-0.02, 0.12), stone * 0.88, 0.03);
        m.drumstone(&flat(0.38, 0.77), (0.11, 0.25), stone, 0.035);
        // A cross with a long foot, raised from it.
        for (low, high) in [
            (vec2(-0.045, -0.6), vec2(0.045, 0.6)),
            (vec2(-0.2, -0.36), vec2(0.2, -0.27)),
        ] {
            m.drumstone(
                &rectangle(low, high),
                (0.245, 0.285 + 0.004 * high.y),
                stone * 1.16,
                0.012,
            );
        }
        let patch = [
            (-0.38, 0.5),
            (-0.3, 0.42),
            (-0.2, 0.58),
            (-0.24, 0.72),
            (-0.38, 0.72),
        ];
        m.column(&patch.map(Vec2::from), (0.2, 0.262), moss, 0.);
        return;
    }
    // Earth that has sunk again, with a rim of small stones.
    m.matter = GROUND;
    let mut last = ring(vec3(0., -0.02, 0.85), 0.62, 11);
    for (r, y) in [(0.5, 0.07), (0.28, 0.13)] {
        let mut next = ring(vec3(0., y, 0.85), r, 11);
        for p in &mut next {
            *p += m.shake(0.02);
        }
        m.solid(&last, &next, Vec3::ONE, 0.);
        last = next;
    }
    m.matter = BUILT;
    for i in 0..9 {
        let a = -0.75 + TAU * i as f32 / 10.4;
        let d = Vec2::from_angle(a) * vec2(0.52, 0.62);
        let size = m.random(0.07, 0.11);
        rubble(m, vec3(d.x, 0., 0.85 + d.y), vec3(size, size * 0.8, size));
    }
    turned(m, lean, |m| {
        let foot = rectangle(vec2(-0.40, -0.14), vec2(0.40, 0.14));
        m.drumstone(&foot, (-0.06, 0.12), stone * 0.84, 0.03);
        let round = |r: f32, y: f32, low: f32| -> Vec<Vec2> {
            let arc = (0..=6).map(|i| Vec2::from_angle(PI * i as f32 / 6.) * r + Vec2::Y * y);
            [vec2(-r, low), vec2(r, low)]
                .into_iter()
                .chain(arc)
                .collect()
        };
        if kind == Cross {
            // Arms that widen outward, held by a ring.
            let arm = |a: f32| {
                let d = Vec2::from_angle(a);
                let at = vec2(0., 0.78);
                [(0.05, -0.055), (0.36, -0.10), (0.36, 0.10), (0.05, 0.055)]
                    .map(|(u, v)| at + d * u + d.perp() * v)
            };
            for i in 0..12 {
                let at =
                    |i: usize, r: f32| Vec2::from_angle(TAU * i as f32 / 12.) * r + vec2(0., 0.78);
                let shape = [at(i, 0.2), at(i, 0.265), at(i + 1, 0.265), at(i + 1, 0.2)];
                m.panel(&shape, (-0.045, 0.045), stone * 0.86, 0.);
            }
            for i in 0..3 {
                let color = m.tint(stone, 0.04);
                m.boss(&arm(FRAC_PI_2 * i as f32), (-0.075, 0.075), color, 0.015);
            }
            let shaft = [(-0.12, 0.1), (0.12, 0.1), (0.075, 0.76), (-0.075, 0.76)];
            m.boss(&shaft.map(Vec2::from), (-0.08, 0.08), stone * 0.97, 0.015);
            drum(m, vec3(0., 0.72, 0.03), (0.09, 0.09, 0.12), stone * 1.1, 8);
            return;
        }
        m.boss(&round(0.35, 0.58, 0.1), (-0.09, 0.09), stone, 0.03);
        m.boss(&round(0.26, 0.60, 0.24), (-0.05, 0.105), stone * 0.84, 0.01);
        // Worn lines, and the sign of the sun over them.
        for (y, half) in [(0.52, 0.17), (0.43, 0.19), (0.34, 0.13)] {
            m.block(
                vec3(-half, y, 0.06),
                vec3(half, y + 0.028, 0.112),
                stone * 0.6,
            );
        }
        m.log(
            vec3(0., 0.69, 0.06),
            vec3(0., 0.69, 0.12),
            0.075,
            stone,
            stone * 1.2,
        );
        let patch = [
            (-0.35, 0.1),
            (-0.1, 0.1),
            (-0.17, 0.24),
            (-0.27, 0.36),
            (-0.35, 0.4),
        ];
        m.panel(&patch.map(Vec2::from), (0.05, 0.111), moss, 0.);
    });
}
/// Four legs over a shaft, wide at the foot, with a wheel in the head and two stays to the back.
fn hoist(m: &mut Mason) {
    let top = 8.6;
    let leg = |x: f32, z: f32, y: f32| {
        let k = 1. - 0.62 * y / top;
        vec3(x * 1.75 * k, y, z * 1.75 * k)
    };
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    for (x, z) in corners {
        beam(m, leg(x, z, 0.), leg(x, z, top), 0.28, DARK);
        rubble(m, leg(x, z, 0.), vec3(0.34, 0.24, 0.34));
    }
    for y in [2.9, 5.6, 8.4] {
        for i in 0..4 {
            let ((a, b), (c, d)) = (corners[i], corners[(i + 1) % 4]);
            beam(m, leg(a, b, y), leg(c, d, y), 0.2, WOOD);
        }
    }
    for (from, to) in [(2.9, 5.6), (5.6, 8.4)] {
        for i in 0..4 {
            let ((a, b), (c, d)) = (corners[i], corners[(i + 1) % 4]);
            let (p, q) = if from > 3. { (from, to) } else { (to, from) };
            beam(m, leg(a, b, p), leg(c, d, q), 0.14, WOOD);
        }
    }
    for x in [-0.55, 0.55] {
        beam(m, vec3(x, 8.4, -0.4), vec3(x * 1.6, 0., -5.2), 0.26, DARK);
    }
    // The wheel turns across the building, over the middle of the shaft.
    for x in [-0.3, 0.3] {
        beam(
            m,
            vec3(x, top - 0.1, -0.7),
            vec3(x, top - 0.1, 0.7),
            0.16,
            DARK,
        );
    }
    let hub = vec3(0., top + 0.55, 0.);
    let rim: Vec<Vec3> = (0..12)
        .map(|i| {
            let p = Vec2::from_angle(TAU * i as f32 / 12.) * 0.95;
            hub + vec3(0., p.x, p.y)
        })
        .collect();
    for i in 0..12 {
        beam(m, rim[i], rim[(i + 1) % 12], 0.13, IRON);
        if i % 2 == 0 {
            beam(m, hub, rim[i], 0.07, IRON);
        }
    }
    for x in [-0.28, 0.2] {
        beam(m, vec3(x, top, -0.35), hub + Vec3::X * x, 0.12, DARK);
        beam(m, vec3(x, top, 0.35), hub + Vec3::X * x, 0.12, DARK);
    }
    beam(m, hub + Vec3::Z * 0.95, vec3(0., 0.9, 0.12), 0.05, ROPE);
    beam(m, hub - Vec3::Z * 0.95, vec3(0., 1.1, -4.6), 0.05, ROPE);
    drum(m, vec3(0., 0.25, 0.12), (0.34, 0.4, 0.62), tone(WOOD), 9);
    drum(m, vec3(0., 0.66, 0.12), (0.42, 0.42, 0.07), tone(IRON), 9);
}
fn furnace(m: &mut Mason) {
    let brick = tone(BRICK) * 1.04;
    // A stout body, then shoulders that draw in to the flue.
    taper(m, (0.12, 1.42), ((1.22, 1.6), (1.14, 1.56)), 5, 0.55, brick);
    taper(
        m,
        (1.42, 2.62),
        ((1.10, 1.52), (0.52, 0.96)),
        5,
        0.5,
        brick * 0.94,
    );
    taper(
        m,
        (2.62, 3.05),
        ((0.50, 0.92), (0.48, 0.90)),
        2,
        0.45,
        brick,
    );
    let iron = tone(IRON) * 1.15;
    for (y, half, deep) in [(1.36, 1.19, 1.61), (2.56, 0.58, 1.02)] {
        m.drumstone(
            &rectangle(vec2(-half, -0.01), vec2(half, deep)),
            (y, y + 0.11),
            iron,
            0.015,
        );
    }
    for (a, b) in [(-1.35, -0.46), (-0.45, 0.44), (0.45, 1.35)] {
        let color = m.tint(tone(STONE), 0.06);
        let deep = m.random(1.95, 2.02);
        m.drumstone(
            &rectangle(vec2(a, 0.), vec2(b, deep)),
            (0., 0.14),
            color,
            0.03,
        );
    }
    // The mouth and the hole where the metal runs out, both cold. `world/stations.rs` draws the
    // fire and the metal.
    let stone = tone(STONE) * 1.08;
    for side in [-1., 1.] {
        for (y, top) in [(0.14, 0.44), (0.445, 0.74)] {
            let (a, b) = (side * 0.42, side * m.random(0.70, 0.76));
            let color = m.tint(stone, 0.08);
            let shape = rectangle(vec2(a.min(b), 1.5), vec2(a.max(b), 1.80));
            m.drumstone(&shape, (y, top), color, 0.03);
        }
    }
    for i in 0..5 {
        let at =
            |i: usize, r: f32| vec2(0., 0.74) + Vec2::from_angle(PI * (1. - i as f32 / 5.)) * r;
        let shape = [at(i, 0.42), at(i + 1, 0.42), at(i + 1, 0.73), at(i, 0.73)];
        let color = m.tint(stone * if i == 2 { 1.14 } else { 1. }, 0.07);
        m.boss(
            &shape,
            (1.5, if i == 2 { 1.83 } else { 1.79 }),
            color,
            0.025,
        );
    }
    let mouth = [
        (-0.44, 0.13),
        (0.44, 0.13),
        (0.44, 0.76),
        (0.26, 1.08),
        (-0.26, 1.08),
        (-0.44, 0.76),
    ];
    m.panel(&mouth.map(Vec2::from), (1.5, 1.625), tone(0x17120f), 0.);
    slab(m, (-0.2, 0., 1.9), (0.4, 0.16, 0.64), IRON, 0.02);
    slab(m, (-0.09, 0.1, 1.7), (0.18, 0.065, 0.8), 0x2a2624, 0.02);
    slab(m, (-0.32, 0.02, 2.5), (0.64, 0.14, 0.44), IRON, 0.03);
}
/// Courses of brick that draw in from one half width and depth to another. The back stays at z 0.
pub(super) fn taper(
    m: &mut Mason,
    (low, high): (f32, f32),
    (a, b): ((f32, f32), (f32, f32)),
    courses: usize,
    long: f32,
    color: Vec3,
) {
    let size = |k: f32| Vec2::from(a).lerp(Vec2::from(b), k);
    let n = courses as f32;
    for i in 0..courses {
        let (k, next) = (i as f32 / n, (i as f32 + 0.94) / n);
        let (p, q) = (size(k), size(next));
        let y = |k: f32| low + (high - low) * k;
        let parts = (2. * p.x / long).round().max(1.) as usize;
        // Half a brick over in every second course.
        let mut cuts: Vec<f32> = (0..=parts)
            .map(|k| 2. * k as f32 / parts as f32 - 1.)
            .collect();
        if i % 2 == 1 {
            let half = 1. / parts as f32;
            cuts = [-1.]
                .into_iter()
                .chain(cuts[..parts].iter().map(|c| c + half))
                .chain([1.])
                .collect();
        }
        for w in cuts.windows(2) {
            let color = m.tint(color, 0.09);
            let out = m.random(0., 0.018);
            let gap = |c: f32, by: f32| if c.abs() > 0.99 { c } else { c + by };
            let (l, r) = (gap(w[0], 0.006 / p.x), gap(w[1], -0.006 / p.x));
            let ring = |s: Vec2, y: f32| {
                [
                    vec3(l * s.x, y, 0.),
                    vec3(r * s.x, y, 0.),
                    vec3(r * s.x, y, s.y + out),
                    vec3(l * s.x, y, s.y + out),
                ]
            };
            m.solid(&ring(p, y(k)), &ring(q, y(next)), color, 0.);
        }
        // What shows in the joints.
        let core = |s: Vec2, y: f32| {
            // Its back stays behind that of the stones, which can be seen as well.
            let (x, z) = (s.x - 0.03, s.y - 0.03);
            [
                vec3(-x, y, 0.03),
                vec3(x, y, 0.03),
                vec3(x, y, z),
                vec3(-x, y, z),
            ]
        };
        let (p, q) = (size((k - 0.04).max(0.)), size(i as f32 / n + 1. / n));
        m.solid(
            &core(p, y((k - 0.04).max(0.))),
            &core(q, y((i as f32 + 1.) / n) - 0.012),
            color * 0.5,
            0.,
        );
    }
}
/// Bark in ridges: a row of rings, each with its middle and its radius.
pub(super) fn bark(m: &mut Mason, rows: &[(Vec3, f32)], n: usize) {
    let color = tone(BARK) * 0.96;
    let shades: Vec<Vec3> = (0..n)
        .map(|i| m.tint(color * [1.12, 0.78, 1., 0.84][i % 4], 0.07))
        .collect();
    let rings: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|&(at, r)| {
            let points = ring(at, r, n);
            points
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    at + (*p - at)
                        * (1. + if i % 2 == 0 { 0.07 } else { -0.05 } + m.random(-0.03, 0.03))
                })
                .collect()
        })
        .collect();
    for (row, w) in rings.windows(2).enumerate() {
        let inside = (rows[row].0 + rows[row + 1].0) / 2.;
        for i in 0..n {
            let k = (i + 1) % n;
            m.face(&[w[0][i], w[0][k], w[1][k], w[1][i]], inside, shades[i], 0.);
        }
    }
}
/// A bough or a root that gets thinner and bends in the middle.
pub(super) fn bough(m: &mut Mason, (a, b, c): (Vec3, Vec3, Vec3), (thick, thin): (f32, f32)) {
    let color = m.tint(tone(BARK) * 0.96, 0.06);
    let ring = |p: Vec3, d: Vec3, r: f32| -> Vec<Vec3> {
        let side = d.any_orthonormal_vector();
        let up = d.cross(side);
        (0..6)
            .map(|i| {
                let v = Vec2::from_angle(TAU * i as f32 / 6.) * r;
                p + side * v.x + up * v.y
            })
            .collect()
    };
    let (d, e) = ((b - a).normalize(), (c - b).normalize());
    let mid = ring(b, (d + e).normalize(), (thick + thin) / 2.);
    // One frame for all three, so that the faces do not twist.
    let low: Vec<Vec3> = mid
        .iter()
        .map(|p| a + (*p - b) * 2. * thick / (thick + thin))
        .collect();
    let high: Vec<Vec3> = mid
        .iter()
        .map(|p| c + (*p - b) * 2. * thin / (thick + thin))
        .collect();
    m.solid(&low, &mid, color, 0.);
    m.solid(&mid, &high, color * 1.05, 0.);
}
/// One storey of a thick tree, with roots that run out into the ground.
fn trunk(m: &mut Mason) {
    let at = |x: f32, y: f32, z: f32| vec3(x, y, z);
    let rows = [
        (at(0., -0.05, 0.), 0.84),
        (at(0., 0.35, 0.), 0.67),
        (at(0.02, 1.2, 0.01), 0.60),
        (at(0., 2.1, 0.02), 0.58),
        (at(0., 3.05, 0.), 0.58),
    ];
    bark(m, &rows, 14);
    // Shows when the floor above is cut away.
    let top = ring(Vec3::Y * 3.045, 0.53, 14);
    m.face(&top, Vec3::ZERO, tone(PALE) * 0.8, 0.);
    for i in 0..6 {
        let d = Vec2::from_angle(i as f32 * TAU / 6. + m.random(0.2, 0.6));
        let far = m.random(1.05, 1.3);
        let at = |r: f32, y: f32| vec3(d.x * r, y, d.y * r);
        bough(
            m,
            (at(0.45, 0.62), at(0.8, 0.14), at(far, -0.08)),
            (0.2, 0.07),
        );
    }
    // A knot, and moss on one side.
    let d = Vec2::from_angle(0.9);
    let p = |r: f32, y: f32| vec3(d.x * r, y, d.y * r);
    m.log(
        p(0.5, 1.5),
        p(0.66, 1.56),
        0.13,
        tone(BARK) * 1.1,
        tone(BARK) * 0.55,
    );
}
/// What comes out of the roof: the trunk, its boughs and leaves behind them.
fn crown(m: &mut Mason) {
    let green = [0x21343a, 0x29424a, 0x34544f, 0x44675a];
    let rows = [
        (vec3(0., 3., 0.), 0.58),
        (vec3(0.04, 4.8, -0.06), 0.50),
        (vec3(0.1, 6.6, -0.2), 0.40),
        (vec3(0.12, 7.6, -0.45), 0.24),
        (vec3(0.1, 8.8, -1.0), 0.12),
    ];
    bark(m, &rows, 12);
    for (to, r) in [
        (vec3(-2.2, 7.9, -1.1), 1.25),
        (vec3(2.1, 8.2, -1.5), 1.35),
        (vec3(0.1, 9.7, -1.4), 1.55),
        (vec3(-0.7, 8.0, -2.9), 1.3),
        (vec3(-1.2, 9.0, -1.9), 1.2),
        (vec3(1.3, 9.2, -2.3), 1.25),
    ] {
        let from = vec3(0.08, 6.2, -0.2);
        let mid = from.lerp(to, 0.55) - Vec3::Y * 0.25;
        bough(m, (from, mid, to), (0.2, 0.07));
        leaves(m, to, r, green);
        // Smaller ones break its outline.
        for k in 0..3 {
            let d = Vec2::from_angle(TAU * k as f32 / 3. + to.x) * r * 0.85;
            let at = to + vec3(d.x, m.random(-0.3, 0.35) * r, d.y);
            let small = m.random(0.45, 0.62) * r;
            leaves(m, at, small, green);
        }
    }
}
/// A tuft of leaves in small facets, light above and dark below, as on the trees of the wood.
pub(super) fn leaves(m: &mut Mason, at: Vec3, r: f32, tones: [u32; 4]) {
    let n = 9;
    let mut row = |y: f32, k: f32| -> Vec<Vec3> {
        ring(at + Vec3::Y * y * r, k * r, n)
            .into_iter()
            .enumerate()
            .map(|(i, p)| p + m.shake(0.10 * r) - Vec3::Y * if i % 2 == 0 { 0.1 * r } else { 0. })
            .collect()
    };
    let rows = [
        row(-0.5, 0.45),
        row(-0.18, 0.92),
        row(0.2, 0.95),
        row(0.55, 0.66),
        row(0.8, 0.2),
    ];
    for (i, w) in rows.windows(2).enumerate() {
        let color = tone(tones[i]);
        for k in 0..n {
            let next = (k + 1) % n;
            let (a, b) = (m.tint(color, 0.10), m.tint(color * 0.92, 0.10));
            m.face(&[w[0][k], w[0][next], w[1][next]], at, a, 0.);
            m.face(&[w[0][k], w[1][next], w[1][k]], at, b, 0.);
        }
    }
    m.face(&rows[4], at, tone(tones[3]) * 1.15, 0.);
}
/// Bunches that hang head down from a pole, and a flat basket for what has dried.
fn drying(m: &mut Mason) {
    for x in [-0.82, 0.82] {
        leg(
            m,
            vec3(x, 0., 0.34),
            vec3(x, 2.02, 0.18),
            (0.10, 0.08),
            tone(DARK),
        );
        leg(
            m,
            vec3(x, 0., 0.04),
            vec3(x, 1.2, 0.2),
            (0.08, 0.06),
            tone(DARK) * 1.1,
        );
    }
    for (y, r) in [(1.95, 0.045), (1.25, 0.032)] {
        let end = tone(PALE);
        m.log(vec3(-1., y, 0.2), vec3(1., y, 0.2), r, tone(WOOD), end);
    }
    let herbs = [0x6b8a5c, 0x8a76a8, 0xa39a5c, 0x567a68, 0xb8864a];
    for (i, color) in herbs.into_iter().enumerate() {
        let x = -0.6 + 0.3 * i as f32;
        let long = 0.44 + 0.1 * (i % 2) as f32;
        let top = 1.92;
        // Stems, a cord, and heads that spread.
        drum(
            m,
            vec3(x, top - 0.17, 0.2),
            (0.032, 0.05, 0.2),
            tone(0x7a7a4e),
            6,
        );
        drum(
            m,
            vec3(x, top - 0.14, 0.2),
            (0.045, 0.045, 0.035),
            tone(ROPE),
            6,
        );
        for k in 0..6 {
            let d = Vec2::from_angle(TAU * k as f32 / 6. + i as f32) * m.random(0.07, 0.12);
            let foot = vec3(x + d.x, top - 0.15 - long * m.random(0.85, 1.05), 0.2 + d.y);
            let mid = vec3(x + d.x * 0.8, top - 0.15 - long * 0.55, 0.2 + d.y * 0.8);
            let head = vec3(x + d.x * 0.15, top - 0.14, 0.2 + d.y * 0.15);
            let part = m.tint(tone(color), 0.12);
            let ring = |p: Vec3, r: f32| ring(p, r, 4);
            m.solid(&ring(foot, 0.012), &ring(mid, 0.05), part, 0.);
            m.solid(&ring(mid, 0.05), &ring(head, 0.012), part * 0.86, 0.);
        }
    }
    let tray = [(0.22, 0.), (0.27, 0.09), (0.24, 0.09)];
    pot(m, vec3(0.28, 0., 0.36), 10, &tray, tone(0x957a4e));
    heap(
        m,
        vec3(0.28, 0.07, 0.36),
        vec3(0.2, 0.07, 0.2),
        &[0x7d8a52, 0x8a76a8],
    );
}
/// A block with a foot and a table on it, a runner of linen, two lights and a bowl.
fn altar(m: &mut Mason) {
    let stone = tone(TRIM) * 0.80;
    let flat = |x: f32, z: f32| rectangle(vec2(-x, -z), vec2(x, z));
    m.drumstone(&flat(0.86, 0.42), (0., 0.14), stone * 0.9, 0.03);
    m.block(
        vec3(-0.68, 0.1, -0.30),
        vec3(0.68, 0.84, 0.30),
        stone * 0.72,
    );
    // Three arched fields in its front and back, between posts.
    for z in [-1., 1.] {
        let turn = Affine3A::from_rotation_y(if z > 0. { 0. } else { PI });
        turned(m, turn, |m| {
            for i in 0..4 {
                let x = -0.65 + 0.4333 * i as f32;
                let color = m.tint(stone, 0.04);
                let (a, b) = ((x - 0.07).max(-0.72), (x + 0.07).min(0.72));
                m.boss(
                    &rectangle(vec2(a, 0.13), vec2(b, 0.80)),
                    (0.2, 0.345),
                    color,
                    0.012,
                );
            }
            for i in 0..3 {
                let x = -0.4333 + 0.4333 * i as f32;
                for s in [-1., 1.] {
                    let shape = [
                        (0.15, 0.56),
                        (0.15, 0.80),
                        (0., 0.80),
                        (0., 0.74),
                        (0.09, 0.69),
                    ];
                    let shape = shape.map(|(u, y)| vec2(x + s * u, y));
                    // The corner over an arch, in two convex parts.
                    m.panel(&[shape[0], shape[1], shape[4]], (0.2, 0.33), stone, 0.);
                    m.panel(
                        &[shape[1], shape[2], shape[3], shape[4]],
                        (0.2, 0.33),
                        stone,
                        0.,
                    );
                }
            }
        });
    }
    for x in [-1., 1.] {
        m.block(
            vec3(if x > 0. { 0.6 } else { -0.725 }, 0.13, -0.33),
            vec3(if x > 0. { 0.725 } else { -0.6 }, 0.79, 0.33),
            stone * 0.94,
        );
    }
    m.drumstone(&flat(0.81, 0.39), (0.79, 0.87), stone * 1.02, 0.02);
    m.drumstone(&flat(0.9, 0.45), (0.86, 0.98), stone * 1.16, 0.025);
    // The runner hangs over the front and the back.
    let (linen, gilt) = (tone(0xb9ad97), tone(GILT));
    let half = 0.34;
    m.block(vec3(-half, 0.97, -0.462), vec3(half, 0.996, 0.462), linen);
    for (y, x, color, out) in [
        (0.60, half, linen, 0.470),
        (0.64, half - 0.04, gilt, 0.476),
        (0.67, half - 0.04, linen * 0.94, 0.480),
    ] {
        let top = if color == gilt { 0.662 } else { 0.99 };
        m.block(vec3(-x, y, 0.44), vec3(x, top, out), color);
        m.block(vec3(-x, y, -out), vec3(x, top, -0.44), color);
    }
}
/// What stands on an altar, from y 0. Apart from it, for shots pass over the stone.
fn altarware(m: &mut Mason) {
    let bowl = [
        (0.09, 0.),
        (0.05, 0.03),
        (0.05, 0.07),
        (0.17, 0.13),
        (0.19, 0.18),
        (0.16, 0.18),
    ];
    pot(m, vec3(0., 0.016, 0.), 10, &bowl, tone(BRASS));
    for x in [-0.62, 0.62] {
        let stick = [(0.09, 0.), (0.03, 0.03), (0.03, 0.12), (0.075, 0.14)];
        pot(m, vec3(x, 0., 0.), 8, &stick, tone(BRASS));
        drum(m, vec3(x, 0.14, 0.), (0.04, 0.036, 0.22), tone(0xc4b596), 7);
        glow(m, vec3(x, 0.365, 0.), (0.028, 0.004, 0.10), FIRE, 1.);
    }
}
/// A heap of straw with a skin that runs down, wisps at its foot and a fork in it.
pub(super) fn hay(m: &mut Mason) {
    let base = tone(STRAW) * 1.04;
    let n = 16;
    for (x, z, r, tall) in [
        (-0.35, 0., 0.85, 1.02),
        (0.55, 0.12, 0.66, 0.70),
        (0.1, -0.35, 0.6, 1.2),
    ] {
        let rows: Vec<Vec<Vec3>> = [
            (1.06, -0.02),
            (1., 0.2),
            (0.9, 0.48),
            (0.68, 0.76),
            (0.36, 0.94),
            (0.04, 1.),
        ]
        .iter()
        .map(|&(k, y)| {
            ring(vec3(x, tall * y, z), r * k, n)
                .into_iter()
                .map(|p| p + m.shake(0.035) * k)
                .collect()
        })
        .collect();
        let middle = vec3(x, tall * 0.25, z);
        let normal = |p: Vec3| ((p - middle) * vec3(1., 1.3, 1.)).normalize();
        for (i, w) in rows.windows(2).enumerate() {
            for k in 0..n {
                let next = (k + 1) % n;
                let mid = (w[0][k] + w[0][next]) / 2. - middle;
                // The way that lies nearest to straight down this side.
                let down = (0..8)
                    .max_by(|a, b| {
                        let by = |i: &usize| way(*i).as_vec2().normalize().dot(mid.xz());
                        by(a).total_cmp(&by(b))
                    })
                    .unwrap();
                m.matter = super::shape::STRAW + down as i8;
                let color = |p: Vec3| {
                    base * (0.74 + 0.36 * (p.y / tall))
                        * (0.94 + 0.12 * drift(p.xz() * 2.5 + p.y, 31))
                };
                let points = [w[0][k], w[0][next], w[1][next], w[1][k]];
                m.skin(&points.map(|p| (p, normal(p), color(p))));
                m.matter = BUILT;
                // Bundles that stick out.
                if (i + k * 3) % 5 == 0 && i < 4 {
                    let p = (points[0] + points[2]) / 2.;
                    let out = normal(p);
                    let drop = (points[0] - points[3]).normalize_or(Vec3::NEG_Y);
                    let to = p + drop * m.random(0.16, 0.3) + out * m.random(0.03, 0.08);
                    let color = m.tint(base * 1.12, 0.08);
                    let side = (points[1] - points[0]).normalize_or(Vec3::X) * 0.04;
                    let root = p - drop * 0.06 + out * 0.012;
                    m.solid(
                        &[root - side, root + side, root - out * 0.03],
                        &[to - side * 0.5, to + side * 0.5, to - out * 0.02],
                        color,
                        0.,
                    );
                }
            }
        }
    }
    for _ in 0..16 {
        let d = Vec2::from_angle(m.random(0., TAU)) * m.random(0.8, 1.3);
        let at = vec3(d.x, 0.02, d.y * 0.8);
        let to = at + vec3(m.random(-0.25, 0.25), 0.02, m.random(-0.2, 0.2));
        beam(m, at, to, 0.025, STRAW);
    }
}
/// A tall chimney of brick that gets narrower, with bands, on a foot of cut stone.
fn stack(m: &mut Mason) {
    let n = 10;
    let stone = tone(STONE) * 1.05;
    for (y, r, top) in [(0., 1.06, 0.3), (0.305, 1.0, 0.6), (0.605, 0.98, 0.88)] {
        for i in 0..n {
            let turn = 0.5 * (y > 0.3 && y < 0.6) as u8 as f32;
            let at = |i: f32, r: f32| Vec2::from_angle(TAU * (i + turn) / n as f32) * r;
            let i = i as f32;
            let color = m.tint(stone, 0.09);
            m.drumstone(
                &[
                    at(i + 0.01, 0.6),
                    at(i + 0.01, r),
                    at(i + 0.99, r),
                    at(i + 0.99, 0.6),
                ],
                (y, top),
                color,
                0.03,
            );
        }
    }
    drum(m, Vec3::Y * 0.86, (1.02, 0.94, 0.12), stone * 1.12, n);
    let (low, high, courses) = (0.96, 10.5, 26);
    let r = |y: f32| 0.86 - 0.31 * (y - low) / (high - low);
    let step = (high - low) / courses as f32;
    for c in 0..courses {
        let y = low + step * c as f32;
        // Bricks reach over every second corner, course by course.
        let shades: Vec<Vec3> = (0..n).map(|_| m.tint(tone(BRICK) * 1.02, 0.10)).collect();
        let soot = 1. - 0.45 * ((y - 8.) / 2.5).clamp(0., 1.);
        let out = 0.012 * (c % 2) as f32;
        let ring = |y: f32, r: f32| ring(Vec3::Y * y, r, n);
        let (a, b) = (ring(y, r(y) + out), ring(y + step, r(y + step) + out));
        for i in 0..n {
            let k = (i + 1) % n;
            m.face(&[a[i], a[k], b[k], b[i]], Vec3::Y * y, shades[i] * soot, 0.);
        }
    }
    for (y, out) in [(5.2, 0.09), (9.75, 0.12), (10.28, 0.17)] {
        let r = r(y) + out;
        let color = tone(BRICK) * if y > 9. { 0.62 } else { 0.86 };
        let rows = [
            (r - 0.08, y - 0.08),
            (r, y),
            (r, y + 0.16),
            (r - 0.10, y + 0.24),
        ];
        lathe(m, Vec3::ZERO, n, &rows, 0., &|row, _| {
            color * [0.8, 1., 1.15, 1.][row]
        });
    }
    drum(m, Vec3::Y * 10.5, (0.40, 0.40, 0.03), tone(0x0d0d10), n);
    // Irons to climb by.
    for i in 0..18 {
        let y = 1.3 + 0.48 * i as f32;
        beam(
            m,
            vec3(-0.16, y, r(y) + 0.06),
            vec3(0.16, y, r(y) + 0.06),
            0.045,
            IRON,
        );
    }
}
/// Turns along the wall behind it, half under the ground.
fn waterwheel(m: &mut Mason) {
    let (hub, r) = (vec3(0., 1.35, 0.72), 2.15);
    for z in [0.3, 1.06] {
        let point = |i: usize, r: f32| {
            let p = Vec2::from_angle(TAU * i as f32 / 12.) * r;
            vec3(hub.x + p.x, hub.y + p.y, z + 0.05)
        };
        for i in 0..12 {
            beam(m, point(i, r), point(i + 1, r), 0.16, WOOD);
            beam(m, point(i, r - 0.5), point(i + 1, r - 0.5), 0.1, WOOD);
            if i % 2 == 0 {
                beam(m, vec3(hub.x, hub.y, z + 0.05), point(i, r), 0.12, DARK);
            }
        }
    }
    for i in 0..12 {
        let turn =
            Affine3A::from_rotation_translation(Quat::from_rotation_z(TAU * i as f32 / 12.), hub);
        turned(m, turn, |m| {
            slab(m, (r - 0.56, -0.04, -0.38), (0.72, 0.08, 0.86), PLANK, 0.1);
        });
    }
    m.log(
        vec3(0., 1.35, -0.3),
        vec3(0., 1.35, 1.6),
        0.16,
        tone(DARK),
        tone(PALE),
    );
    // The outer end of the axle rests on a frame.
    for x in [-0.55, 0.55] {
        beam(
            m,
            vec3(x * 1.6, -0.3, 1.5),
            vec3(x * 0.2, 1.3, 1.5),
            0.17,
            DARK,
        );
    }
    beam(m, vec3(-0.9, 0.2, 1.5), vec3(0.9, 0.2, 1.5), 0.13, WOOD);
}
/// Four sails round a hub at y 0. They stand still, a little off the straight.
fn sails(m: &mut Mason) {
    m.log(
        vec3(0., 0., -0.7),
        vec3(0., 0., 0.75),
        0.22,
        tone(DARK),
        tone(PALE),
    );
    for i in 0..4 {
        let turn = Affine3A::from_rotation_z(FRAC_PI_2 * i as f32 + 0.32);
        turned(m, turn, |m| {
            beam(m, vec3(0., 0., 0.5), vec3(0., 4.7, 0.5), 0.15, DARK);
            for x in [0.42, 0.86] {
                beam(m, vec3(x, 1., 0.5), vec3(x, 4.6, 0.5), 0.05, WOOD);
            }
            for k in 0..8 {
                let y = 1. + 0.51 * k as f32;
                beam(m, vec3(-0.2, y, 0.5), vec3(0.9, y, 0.5), 0.05, WOOD);
            }
            // Cloth is drawn over the outer part.
            let from = [1.55, 1.0, 1.9, 1.3][i as usize];
            let shape = [(0.06, from), (0.84, from + 0.2), (0.84, 4.55), (0.06, 4.55)];
            let ring = |z: f32| shape.map(|(x, y)| vec3(x, y, z));
            m.solid(&ring(0.53), &ring(0.56), tone(0xa3957c), 0.);
        });
    }
}
fn net(m: &mut Mason) {
    for x in [-1.2, 1.2] {
        beam(m, vec3(x, 0., 0.), vec3(x, 1.85, 0.), 0.1, DARK);
    }
    beam(m, vec3(-1.35, 1.82, 0.), vec3(1.35, 1.82, 0.), 0.08, WOOD);
    let at = |u: f32, v: f32| {
        // It hangs over the bar and spreads below.
        let y = 1.8 - v * (1.4 + 0.18 * (u * 7.).sin());
        vec3(
            -1.05 + 2.1 * u,
            y,
            0.06 + 0.34 * v * v + 0.05 * (u * 11.).sin() * v,
        )
    };
    let n = 9;
    for i in -4..n {
        for side in [1., -1.] {
            let k = |v: f32| {
                let u = (i as f32 + 0.5 + v * 4.) / n as f32;
                if side > 0. { u } else { 1. - u }
            };
            for s in 0..4 {
                let (v, w) = (s as f32 / 4., (s + 1) as f32 / 4.);
                let (a, b) = (k(v), k(w));
                if a.min(b) >= 0. && a.max(b) <= 1. {
                    beam(m, at(a, v), at(b, w), 0.022, ROPE);
                }
            }
        }
    }
    for i in 0..6 {
        let p = at((i as f32 + 0.5) / 6., 1.);
        ball(m, p, 0.075, &|_, _, _| tone(0x8d4a3a));
    }
}
/// Pulled up on land, bow toward +x.
fn boat(m: &mut Mason) {
    let cut = |x: f32, half: f32, keel: f32, top: f32| {
        [
            vec3(x, top, -half),
            vec3(x, keel + 0.16, -half * 0.72),
            vec3(x, keel, 0.),
            vec3(x, keel + 0.16, half * 0.72),
            vec3(x, top, half),
        ]
    };
    let cuts = [
        cut(-1.85, 0.42, 0.14, 0.62),
        cut(-0.9, 0.68, 0.03, 0.55),
        cut(0.3, 0.7, 0.02, 0.54),
        cut(1.25, 0.46, 0.08, 0.62),
        cut(1.95, 0.04, 0.32, 0.8),
    ];
    let middle = vec3(0., 0.7, 0.);
    for (i, w) in cuts.windows(2).enumerate() {
        for k in 0..4 {
            let shape = [w[0][k], w[0][k + 1], w[1][k + 1], w[1][k]];
            let color = m.tint(tone(if k == 0 || k == 3 { 0x5f7078 } else { WOOD }), 0.05);
            m.face(&shape, middle, color, 0.);
            // The same from inside.
            let inner = shape.map(|p| p + (middle - p) * vec3(0.03, 0., 0.06) + Vec3::Y * 0.02);
            m.face(&inner, middle - Vec3::Y * 9., tone(PLANK) * 0.8, 0.);
        }
        for side in [0, 4] {
            beam(m, cuts[i][side], cuts[i + 1][side], 0.075, PALE);
        }
    }
    let stern: Vec<Vec3> = cuts[0].to_vec();
    m.face(&stern, middle, tone(WOOD), 0.);
    for x in [-1.1, 0.1, 0.95] {
        let half = if x > 0.5 { 0.5 } else { 0.62 };
        slab(m, (x, 0.42, -half), (0.26, 0.05, 2. * half), WOOD, 0.06);
    }
    for z in [-0.25, 0.2] {
        beam(
            m,
            vec3(-1.5, 0.56, z),
            vec3(1.1, 0.58, z * 0.7),
            0.055,
            PALE,
        );
    }
}
/// The sign of an inn, large enough to be read from any side: a full mug as tall as a child on a
/// crooked post, higher than the eaves, with a lantern on an arm along z.
/// Bars with spear heads. `foot` is where they start.
/// The sides of a thin thing whose ends are hidden in others.
pub(super) fn sleeve(m: &mut Mason, low: &[Vec3], high: &[Vec3], color: Vec3) {
    let n = low.len();
    let inside = low.iter().chain(high).sum::<Vec3>() / (2 * n) as f32;
    for i in 0..n {
        let k = (i + 1) % n;
        m.face(&[low[i], low[k], high[k], high[i]], inside, color, 0.);
    }
}
/// The sides of a thin thing that ends in a point.
pub(super) fn spike(m: &mut Mason, low: &[Vec3], tip: Vec3, color: Vec3, glow: f32) {
    let inside = low.iter().sum::<Vec3>() / low.len() as f32;
    for (i, a) in low.iter().enumerate() {
        m.face(&[*a, low[(i + 1) % low.len()], tip], inside, color, glow);
    }
}
fn spears(m: &mut Mason, (from, to): (f32, f32), foot: f32, tall: &dyn Fn(f32) -> f32) {
    let iron = tone(IRON);
    let n = ((to - from) / 0.25).round();
    let square = |half: f32, y: f32, x: f32| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(u, v)| vec3(x + u * half, y, v * half))
    };
    for i in 0..n as usize {
        let x = from + (i as f32 + 0.5) * (to - from) / n;
        let top = tall(x);
        sleeve(m, &square(0.026, foot, x), &square(0.026, top, x), iron);
        spike(
            m,
            &square(0.055, top, x),
            vec3(x, top + 0.2, 0.),
            iron * 1.5,
            0.,
        );
    }
    for y in [foot + 0.14, tall(from).min(tall(to)) - 0.16] {
        m.block(
            vec3(from, y, -0.035),
            vec3(to, y + 0.06, 0.035),
            iron * 1.25,
        );
    }
}
fn railing(m: &mut Mason, length: f32, at: f32) {
    let (a, b) = (at - length / 2., at + length / 2.);
    for i in 0..2 {
        let [a, b] = [i, i + 1].map(|k| a + (b - a) * k as f32 / 2.);
        let stone = m.tint(tone(TRIM) * 0.86, 0.06);
        let foot = rectangle(vec2(a, -0.15), vec2(b, 0.15));
        m.drumstone(&foot, (-0.1, 0.30), stone, 0.06);
    }
    spears(m, (a, b), 0.26, &|_| 1.45);
}
/// One leaf along x from 0 to 1, higher toward the middle of the gate.
fn leaf_of_iron(m: &mut Mason) {
    spears(m, (0., 1.), 0.08, &|_| 1.75);
    for x in [0.02, 0.98] {
        m.block(
            vec3(x - 0.04, 0.04, -0.045),
            vec3(x + 0.04, 1.9, 0.045),
            tone(IRON),
        );
    }
}
fn pier(m: &mut Mason) {
    let square = |half: f32| rectangle(Vec2::splat(-half), Vec2::splat(half));
    let dark = tone(0x50515f);
    m.drumstone(&square(0.36), (-0.1, 0.42), dark * 0.94, 0.07);
    for (low, high) in [(0.42, 1.06), (1.06, 1.72)] {
        let color = m.tint(dark, 0.06);
        m.drumstone(&square(0.29), (low, high), color, 0.05);
    }
    m.drumstone(&square(0.38), (1.72, 1.90), dark * 1.22, 0.06);
    ball(m, vec3(0., 2.10, 0.), 0.24, &|_, _, _| dark * 1.16);
}
/// Three heavy steps with sloped tops. Its back is at z 0.
fn buttress(m: &mut Mason, color: Vec3) {
    let mut low = -0.1;
    for (wide, deep, high, slope) in [
        (0.38, 1.10, 0.62, 0.16),
        (0.31, 0.86, 1.62, 0.40),
        (0.27, 0.52, 2.45, 0.42),
    ] {
        let stone = m.tint(color, 0.05);
        let box_of = |y: f32, front: f32, wide: f32| {
            [(-wide, 0.), (wide, 0.), (wide, front), (-wide, front)].map(|(x, z)| vec3(x, y, z))
        };
        m.solid(
            &box_of(low, deep, wide),
            &box_of(high, deep, wide),
            stone,
            0.,
        );
        // The weathering: a pale slab that throws off the rain.
        let lid = |by: f32| {
            let w = wide + 0.05;
            [
                vec3(-w, high + slope + by, 0.),
                vec3(w, high + slope + by, 0.),
                vec3(w, high + by, deep + 0.06),
                vec3(-w, high + by, deep + 0.06),
            ]
        };
        m.solid(&lid(-0.08), &lid(0.04), stone * 1.24, 0.);
        low = high - 0.05;
    }
}
fn tankard(m: &mut Mason) {
    let bend = [
        (-0.3, 0., 0.24),
        (1.5, -0.14, 0.20),
        (2.9, -0.02, 0.18),
        (4.2, 0.03, 0.17),
    ];
    for w in bend.windows(2) {
        let ring = |(y, z, r): (f32, f32, f32)| ring(vec3(0., y, z), r * 1.3, 4);
        m.solid(&ring(w[0]), &ring(w[1]), tone(DARK) * 1.08, 0.);
    }
    for i in 0..4 {
        let d = Vec2::from_angle((i as f32 + 0.5) * FRAC_PI_2);
        let (foot, head) = (
            vec3(d.x * 0.1, 3.55, d.y * 0.1),
            vec3(d.x * 0.62, 4.24, d.y * 0.62),
        );
        beam(m, foot, head, 0.13, DARK);
    }
    drum(m, Vec3::Y * 4.18, (0.80, 0.86, 0.15), tone(EDGE), 8);
    let tilt = Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.09), Vec3::Y * 4.36);
    turned(m, tilt, |m| {
        const N: usize = 12;
        let (low, high) = (ring(Vec3::ZERO, 0.74, N), ring(Vec3::Y * 1.42, 0.62, N));
        for i in 0..N {
            let k = (i + 1) % N;
            let tint = if i % 2 == 0 { 0.92 } else { 1.12 };
            let color = m.tint(tone(0xa06d3f) * tint, 0.03);
            m.face(
                &[low[i], low[k], high[k], high[i]],
                Vec3::Y * 0.6,
                color,
                0.,
            );
        }
        for (y, r) in [(0.14, 0.78), (1.02, 0.71)] {
            drum(m, Vec3::Y * y, (r, r - 0.015, 0.17), tone(BRASS), N);
        }
        let grip = [
            (0.55, 1.22),
            (1.08, 1.2),
            (1.22, 0.7),
            (1.05, 0.28),
            (0.66, 0.24),
        ];
        for w in grip.windows(2) {
            let [a, b] = [w[0], w[1]].map(|(x, y)| vec3(x, y, 0.));
            beam(m, a, b, 0.2, 0x8a5c36);
        }
        foam(m, 1.36);
    });
    beam(m, vec3(0., 2.2, 0.), vec3(0., 2.5, 1.45), 0.13, DARK);
    let at = vec3(0., 1.72, 1.36);
    beam(m, at + Vec3::Y * 0.5, at + Vec3::Y * 0.8, 0.05, IRON);
    glow(m, at, (0.14, 0.19, 0.34), FIRE, 0.7);
    drum(m, at - Vec3::Y * 0.06, (0.18, 0.18, 0.07), tone(IRON), 6);
    drum(m, at + Vec3::Y * 0.34, (0.26, 0.05, 0.2), tone(IRON), 6);
}
/// One lumpy head of foam that leans to one side and runs over the rim in two places.
fn foam(m: &mut Mason, rim: f32) {
    const N: usize = 24;
    // Out from the middle and up, from the hem to the top.
    const SHAPE: [(f32, f32); 7] = [
        (0.70, -0.02),
        (0.82, 0.10),
        (0.84, 0.27),
        (0.71, 0.46),
        (0.47, 0.60),
        (0.22, 0.67),
        (0., 0.69),
    ];
    let point = |i: usize, k: usize| -> Vec3 {
        let turn = TAU * (k % N) as f32 / N as f32;
        let (out, up) = SHAPE[i];
        let fade = 1. - (i as f32 / 5.).powi(3).min(1.);
        let lump = fade * 0.09 * (3. * turn + 0.6).sin()
            + fade * 0.05 * (5. * turn + 2.1 * i as f32).sin();
        // Drips: angle, half width, length.
        let drip: f32 = [(1.75, 0.34, 0.62), (4.35, 0.30, 0.36)]
            .iter()
            .map(|(at, wide, long)| long * (1. - ((turn - at) / wide).abs()).max(0.).sqrt())
            .sum();
        let hem = if i == 0 { drip } else { drip * 0.12 / i as f32 };
        let out = 0.92 * out * (1. + lump) + if i == 0 { 0.06 * drip } else { 0. };
        let d = Vec2::from_angle(turn) * out;
        let lean = 0.16 * up.max(0.);
        vec3(d.x - lean, rim + up * (1. + 1.6 * lump) - hem, d.y + lean)
    };
    let normal = |i: usize, k: usize| {
        let along = point(i, k + 1) - point(i, k + N - 1);
        let up = point((i + 1).min(6), k) - point(i.max(1) - 1, k);
        if i == 6 {
            Vec3::Y
        } else {
            up.cross(along).normalize_or(Vec3::Y)
        }
    };
    let corner = |i: usize, k: usize| {
        let color = tone(0x94805c).lerp(tone(0xc4b48e), (i as f32 / 4.).min(1.));
        (point(i, k), normal(i, k), color)
    };
    for i in 0..6 {
        for k in 0..N {
            m.skin(&[
                corner(i, k),
                corner(i, k + 1),
                corner(i + 1, k + 1),
                corner(i + 1, k),
            ]);
        }
    }
}
/// A small lantern of timber and copper for the ridge of a large roof.
fn turret(m: &mut Mason) {
    let n = 8;
    drum(m, Vec3::Y * -1.6, (1.12, 1.12, 1.7), tone(WOOD) * 0.92, n);
    drum(m, Vec3::Y * 0.1, (1.24, 1.24, 0.14), tone(DARK), n);
    drum(m, Vec3::Y * 0.24, (0.9, 0.9, 1.25), tone(FIRE), n);
    for i in 0..n {
        let turn = Affine3A::from_rotation_y(TAU * i as f32 / n as f32);
        turned(m, turn, |m| {
            let d = Vec2::from_angle(PI / n as f32) * 1.02;
            beam(m, vec3(d.x, 0.2, d.y), vec3(d.x, 1.5, d.y), 0.15, DARK);
            let (x, w) = (0.89, 0.3);
            let ring = |x: f32| {
                [
                    vec3(x, 0.36, -w),
                    vec3(x, 0.36, w),
                    vec3(x, 1.36, w),
                    vec3(x, 1.36, -w),
                ]
            };
            m.solid(&ring(x - 0.1), &ring(x), tone(FIRE), 0.5);
            beam(m, vec3(x, 0.86, -w), vec3(x, 0.86, w), 0.05, DARK);
        });
    }
    drum(m, Vec3::Y * 1.46, (1.2, 1.2, 0.12), tone(DARK), n);
    let copper = tone(COVERS[4].color);
    let rows = [(1.54, 1.42), (2.35, 0.86), (3.1, 0.42), (4.1, 0.03)];
    for w in rows.windows(2) {
        let (low, high) = (
            ring(Vec3::Y * w[0].0, w[0].1, n),
            ring(Vec3::Y * w[1].0, w[1].1, n),
        );
        for k in 0..n {
            let i = (k + 1) % n;
            let color = m.tint(copper, 0.05);
            m.face(
                &[low[k], low[i], high[i], high[k]],
                Vec3::Y * 1.6,
                color,
                0.,
            );
        }
    }
    ball(m, Vec3::Y * 4.15, 0.12, &|_, _, _| tone(BRASS));
}
/// Two ropes on posts, sagging between them. Along x with the middle at z 0, as `rail`.
pub fn ropes(m: &mut Mason, length: f32) {
    let n = (length / 2.).round().max(1.) as usize;
    let at = |i: usize| (i as f32 / n as f32 * length).clamp(0.06, length - 0.06);
    for i in 0..=n {
        slab(m, (at(i) - 0.05, 0., -0.05), (0.1, 1.05, 0.1), DARK, 0.06);
    }
    for i in 0..n {
        for y in [0.5, 0.98] {
            let p = |t: f32| {
                let sag = 0.16 * (4. * t * (1. - t));
                vec3(at(i) + (at(i + 1) - at(i)) * t, y - sag, 0.)
            };
            for k in 0..4 {
                beam(m, p(k as f32 / 4.), p((k + 1) as f32 / 4.), 0.045, ROPE);
            }
        }
    }
}
