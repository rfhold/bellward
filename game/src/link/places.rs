//! The main places of the River road by the names that people use. Where they are follows from the
//! plans of the town and from the terrain.
use crate::{
    build::TOWN,
    sim::{foot, land::POND, start::START, teleport::CIRCLES},
    terrain::{Crop, Span, TERRAIN},
};
use glam::Vec2;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub struct Spot {
    pub name: &'static str,
    /// Where one can stand, on foot level.
    pub at: Vec2,
    pub what: &'static str,
}
impl Spot {
    fn point(&self) -> Value {
        let [x, y] = self
            .at
            .to_array()
            .map(|v| (f64::from(v) * 10.).round() / 10.);
        json!({ "x": x, "y": y })
    }
    pub fn tell(&self) -> Value {
        json!({ "name": self.name, "at": self.point(), "what": self.what })
    }
    /// For a look, with the metres to it.
    pub fn brief((spot, far): (&Self, f32)) -> Value {
        json!({ "name": spot.name, "at": spot.point(), "metres": far.round() as u32 })
    }
}
/// Buildings by their label in town.txt.
const BUILDINGS: [(&str, &str, &str); 41] = [
    (
        "inn",
        "the inn",
        "Two floors with tables, a hearth and beds, north of the road",
    ),
    (
        "townhouse",
        "the townhouse",
        "A narrow house of two floors at the edge of the village",
    ),
    (
        "square",
        "the village square",
        "The paved middle of the village",
    ),
    (
        "cottage",
        "the cottage",
        "A small house east of the village",
    ),
    ("market", "the market", "Stalls south of the square"),
    (
        "tower",
        "the watchtower",
        "Three floors beside the village, with a wide view",
    ),
    ("smithy", "the smithy", "Metal weapons and tools lie there"),
    ("cabin", "the cabin", "A hut on the way to the river"),
    ("barn", "the barn", "Hay and room, near the river"),
    (
        "mill-barn",
        "the mill barn",
        "Cattle and donkeys near the windmill",
    ),
    (
        "east-barn",
        "the east barn",
        "Cows in the eastern Flower meadows",
    ),
    (
        "north-barn",
        "the north barn",
        "A pasture west of the flower ring",
    ),
    (
        "brook-barn",
        "the brook barn",
        "Cows in the middle of the meadows",
    ),
    (
        "stilts",
        "the stilt house",
        "A house on posts, one climbs up to it",
    ),
    (
        "castle",
        "the castle",
        "Walls, a yard and three floors, east of the village",
    ),
    (
        "headframe",
        "the mine",
        "The shaft in the west, below the cliffs",
    ),
    (
        "smelter",
        "the smelter",
        "Bars of metal lie there, beside the mine",
    ),
    (
        "minerow",
        "the miners' houses",
        "Where the miners live, near the mine",
    ),
    (
        "abbey",
        "the abbey",
        "Quiet halls in the woods of the north",
    ),
    (
        "sawmill",
        "the sawmill",
        "Wood is cut there, north of the river",
    ),
    (
        "lodge",
        "the hunting lodge",
        "Bows and arrows lie there, in the pine woods",
    ),
    ("hut", "the forest hut", "A lonely hut in the pine woods"),
    ("hut-b", "the far hut", "The last hut in the west"),
    (
        "treehouse",
        "the treehouse",
        "Up between the pines, reached by a stair",
    ),
    ("watermill", "the watermill", "Two floors at the river"),
    ("windmill", "the windmill", "Two floors above the wheat"),
    (
        "farmhouse",
        "the farmhouse",
        "The house of the farm south of the river",
    ),
    ("longbarn", "the long barn", "The great barn of the farm"),
    (
        "granary",
        "the granary",
        "Grain is kept there on an upper floor",
    ),
    (
        "guildhall",
        "the guildhall",
        "The great house of the harbour town, two floors",
    ),
    (
        "warehouse",
        "the warehouse",
        "Goods from the ships, two floors",
    ),
    (
        "stonerow",
        "the stone houses",
        "A row of stone houses in the harbour town",
    ),
    (
        "stonerow-b",
        "the stone houses by the road",
        "Stone houses where the road comes to the harbour town",
    ),
    (
        "timberrow",
        "the timber houses",
        "A row of timber houses in the harbour town",
    ),
    (
        "timberrow-b",
        "the timber houses north of the river",
        "Timber houses between the village and the river",
    ),
    (
        "timberrow-c",
        "the timber houses by the bridge",
        "Timber houses south of the stone bridge",
    ),
    (
        "fishhouse",
        "the fish house",
        "Fish is cleaned and sold there",
    ),
    (
        "boathouse",
        "the boathouse",
        "Boats are mended there, beside the docks",
    ),
    (
        "netshed",
        "the net shed",
        "Nets hang there, above the water",
    ),
    (
        "netshed-b",
        "the second net shed",
        "Nets hang there, at the southern shore",
    ),
    (
        "beacon",
        "the lighthouse",
        "Six floors above the sea, books and pages lie at the top",
    ),
];
/// Bridges and docks in the order of world.txt.
const DECKS: [(Span, &str, &str); 10] = [
    (Span::Wood, "the west bridge", "A wooden bridge to the mine"),
    (
        Span::Stone,
        "the stone bridge",
        "The road over the river, to the farm and the harbour town",
    ),
    (
        Span::Wood,
        "the footbridge",
        "A narrow wooden bridge to the harbour town",
    ),
    (Span::Dock, "the first dock", "Boats lie there"),
    (
        Span::Dock,
        "the second dock",
        "Boats lie there, south of the first dock",
    ),
    (
        Span::Wood,
        "the snow bridge",
        "At the head of the river in the Tundra",
    ),
    (
        Span::Wood,
        "the high bridge",
        "A narrow crossing below the falls in the Hills",
    ),
    (
        Span::Stone,
        "the ash bridge",
        "The road to the Volcanic waste",
    ),
    (
        Span::Wood,
        "the stilt bridge",
        "The way through the Swamp village",
    ),
    (
        Span::Wood,
        "the west causeway",
        "Over the western pool in the Swamp",
    ),
];
const FIELDS: [(Crop, &str, &str); 4] = [
    (
        Crop::Wheat,
        "the wheat field",
        "The largest field of the farm",
    ),
    (Crop::Green, "the green field", "Young plants in rows"),
    (Crop::Cabbage, "the cabbage field", "Cabbages in rows"),
    (Crop::Soil, "the bare field", "Ploughed soil"),
];

static ALL: LazyLock<Vec<Spot>> = LazyLock::new(|| {
    let spot = |name, at, what| Spot {
        name,
        at: foot::nearest(at, |_| true).map_or(at, |p| p.0),
        what,
    };
    let mut all = vec![spot(
        "the start",
        START,
        "The road in the village where everybody begins",
    )];
    for (label, name, what) in BUILDINGS {
        let place = TOWN.iter().find(|p| p.label == label);
        all.extend(place.map(|p| spot(name, p.middle(), what)));
    }
    for (deck, (_, name, what)) in TERRAIN.decks.iter().zip(DECKS) {
        // A dock is found by the end on land.
        let at = match deck.span {
            Span::Dock => deck.a,
            _ => deck.a.lerp(deck.b, 0.5),
        };
        all.push(spot(name, at, what));
    }
    for (crop, name, what) in FIELDS {
        let field = TERRAIN.fields.iter().find(|f| f.crop == crop);
        all.extend(field.map(|f| spot(name, f.at, what)));
    }
    let trees: Vec<_> = TERRAIN
        .orchard
        .iter()
        .copied()
        .filter(|&at| TERRAIN.area(at) == crate::terrain::Area::Road)
        .collect();
    let middle = trees.iter().sum::<Vec2>() / trees.len().max(1) as f32;
    all.push(spot(
        "the orchard",
        middle,
        "Fruit trees in rows, west of the farm",
    ));
    all.push(spot("the pond", POND, "Deep water west of the village"));
    if !TERRAIN.landmarks.is_empty() {
        all.push(spot(
            "the caravan camp",
            Vec2::new(-212., 80.),
            "Tents along the road across the Desert",
        ));
        all.push(spot(
            "the oasis",
            Vec2::new(-264., 113.),
            "A spring under date palms in the Desert",
        ));
        all.push(spot(
            "the tomb",
            Vec2::new(-276., 102.),
            "Stone steps leading under a gate in the Desert",
        ));
        for (name, x, z, what) in [
            ("the wreck", -51., 191., "A broken ship on the Beach"),
            ("the smugglers' cave", -118., 158., "A cave on the Beach"),
            ("the unicorn hollow", 206., -169., "A hollow in the Meadows"),
            (
                "the apiary",
                98.,
                -135.,
                "Hives by the orchard in the Meadows",
            ),
            ("the goblin burrow", 62., -165., "A burrow in the Hills"),
            ("the ogre den", -23., -208., "In the camp above the falls"),
            ("the sinkhole", -452., -5., "A way down in the Swamp"),
            ("the troll cave", -250., -389., "A cave in the frozen north"),
            ("the bear den", -150., -349., "A den in the Tundra"),
            (
                "the hot spring",
                -96.,
                -361.,
                "Steam rises from the pool in the snow",
            ),
            (
                "the crypt",
                -505.,
                -247.,
                "Beneath the graveyard in the Haunted forest",
            ),
            (
                "the ruined chapel",
                -466.,
                -247.,
                "An old chapel in the Haunted forest",
            ),
            (
                "the old smelter",
                -177.,
                -84.,
                "A furnace in the Volcanic waste",
            ),
            ("the lava cave", -215., -85., "A cave beneath the volcano"),
        ] {
            all.push(spot(name, Vec2::new(x, z), what));
        }
    }
    for c in CIRCLES.iter() {
        // The list is made once and stays.
        let name = format!("the {} circle", c.name).leak();
        let what = format!(
            "A ring of rune stones, where the {} teleport tablet leads",
            c.name
        );
        all.push(spot(name, c.at, what.leak()));
    }
    all
});
pub fn all() -> &'static [Spot] {
    &ALL
}
/// By its name, with or without the article.
pub fn find(name: &str) -> Option<&'static Spot> {
    let bare = |n: &str| n.trim_start_matches("the ").to_lowercase();
    ALL.iter().find(|s| bare(s.name) == bare(name))
}
/// Those within so many metres, the nearest first.
pub fn near(at: Vec2, metres: f32) -> impl Iterator<Item = (&'static Spot, f32)> {
    let mut near: Vec<_> = (ALL.iter())
        .map(|s| (s, s.at.distance(at)))
        .filter(|(_, far)| *far <= metres)
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_with_a_plan_has_a_name_of_its_own() {
        let named: Vec<_> = BUILDINGS.iter().map(|b| b.0).collect();
        for place in TOWN.iter().filter(|p| p.is_building()) {
            assert!(named.contains(&&*place.label), "{}", place.label);
        }
        assert!(named.iter().all(|l| TOWN.iter().any(|p| p.label == *l)));
        assert_eq!(TERRAIN.decks.len(), DECKS.len());
        for (deck, (span, name, _)) in TERRAIN.decks.iter().zip(DECKS) {
            assert_eq!(deck.span, span, "{name}");
        }
        assert_eq!(TERRAIN.fields.len(), FIELDS.len());
        for s in all() {
            assert!(foot::walkable(s.at), "{}", s.name);
            assert_eq!(find(s.name).unwrap().at, s.at, "{}", s.name);
        }
        for c in CIRCLES.iter() {
            let spot = find(&format!("{} circle", c.name.to_lowercase())).unwrap();
            assert!(spot.at.distance(c.at) < 0.1, "{}", c.name);
        }
        for (label, name, _) in BUILDINGS {
            let place = TOWN.iter().find(|p| p.label == label).unwrap();
            let far = find(name).unwrap().at.distance(place.middle());
            println!("{name}: {far:.1} m from its middle");
            assert!(far < 12., "{name}: {far}");
        }
    }
}
