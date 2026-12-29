//! What the homes of animals and monsters do to the land around them.
use super::{Terrain, Tree};
use crate::build::land::wave;
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haunt {
    /// Goblins and ogres: bare, trodden ground behind a belt of pines.
    Camp,
    /// Bears: stones and ferns under thin trees.
    Den,
    /// Wolves: tracks in the snow.
    Range,
    /// Spiders: moss under crowded trees.
    Nest,
    /// Stags and unicorns: an open lawn in flower.
    Glade,
    /// Goats and ibexes: scree.
    Crag,
    /// Horses, cows and camels: ground eaten short.
    Graze,
    /// The dead: earth that was turned over.
    Graves,
    /// Vampires: a clearing that dark trees close.
    Court,
    /// Werewolves: pale birches in a ring.
    Howl,
    /// Crocodiles: a slide of mud and tall sedge.
    Wallow,
    /// Imps and scorpions: scratched, stony ground.
    Scrape,
}
pub(super) struct Row {
    haunt: Haunt,
    name: &'static str,
    /// What is left of the trees in the middle, and the least share of them round it.
    core: f32,
    rim: f32,
    /// Bare earth in the middle, from 0 to 1.
    worn: f32,
    /// Stones (more than 0) or dry earth (less), and moss.
    grit: f32,
    moss: f32,
}
#[rustfmt::skip]
const ROWS: [Row; 12] = [
    Row { haunt: Haunt::Camp, name: "camp", core: 0., rim: 0.75, worn: 0.95, grit: -0.5, moss: 0. },
    Row { haunt: Haunt::Den, name: "den", core: 0.3, rim: 0.3, worn: 0.45, grit: 0.9, moss: 0. },
    Row { haunt: Haunt::Range, name: "range", core: 0.2, rim: 0.26, worn: 0.62, grit: 0.5, moss: 0. },
    Row { haunt: Haunt::Nest, name: "nest", core: 0.8, rim: 0.42, worn: 0., grit: 0., moss: 1. },
    Row { haunt: Haunt::Glade, name: "glade", core: 0., rim: 0.62, worn: 0., grit: 0., moss: 0.5 },
    Row { haunt: Haunt::Crag, name: "crag", core: 0.12, rim: 0., worn: 0.3, grit: 1., moss: 0. },
    Row { haunt: Haunt::Graze, name: "graze", core: 0., rim: 0.13, worn: 0.6, grit: -0.9, moss: 0. },
    Row { haunt: Haunt::Graves, name: "graves", core: 0.12, rim: 0., worn: 0.8, grit: -0.8, moss: 0. },
    Row { haunt: Haunt::Court, name: "court", core: 0., rim: 0.95, worn: 0.5, grit: 0.6, moss: 0. },
    Row { haunt: Haunt::Howl, name: "howl", core: 0., rim: 0.85, worn: 0.25, grit: 0., moss: 0.6 },
    Row { haunt: Haunt::Wallow, name: "wallow", core: 0.15, rim: 0., worn: 0.9, grit: 0., moss: 0.4 },
    Row { haunt: Haunt::Scrape, name: "scrape", core: 0., rim: 0., worn: 0.7, grit: 0.8, moss: 0. },
];
impl Haunt {
    pub(super) fn named(name: &str) -> Option<Self> {
        ROWS.iter().find(|r| r.name == name).map(|r| r.haunt)
    }
    fn row(self) -> &'static Row {
        ROWS.iter().find(|r| r.haunt == self).unwrap()
    }
}
#[derive(Clone, Debug)]
pub struct Habitat {
    pub haunt: Haunt,
    pub at: Vec2,
    pub radius: f32,
    /// The trees round it, where they differ from those of the district.
    pub trees: Vec<Tree>,
}
/// The place of a home that a point lies in.
#[derive(Clone, Copy)]
pub struct Within<'a> {
    pub habitat: &'a Habitat,
    /// From 0 at the uneven rim to 1 in the middle.
    pub deep: f32,
}
/// Less than this is the belt of trees, more is the open middle.
const BELT: f32 = 0.34;

impl Within<'_> {
    /// Bare earth, stones or dry earth, and moss.
    pub fn ground(&self, p: Vec2) -> [f32; 3] {
        let row = self.habitat.haunt.row();
        let ragged = 0.22 * wave(p * 0.33, 211) + 0.12 * wave(p * 0.8, 212);
        let share = |from: f32| ((self.deep + ragged - from) / 0.24).clamp(0., 1.);
        [
            row.worn * share(BELT + 0.1),
            row.grit * share(0.12),
            row.moss * share(0.08),
        ]
    }
}
impl Terrain {
    /// The home of a herd here, if any. The old grove by the river has none.
    pub fn habitat(&self, p: Vec2) -> Option<Within<'_>> {
        if p.cmpge(self.grove[0]).all() && p.cmple(self.grove[1]).all() {
            return None;
        }
        (self.habitats.iter())
            .filter(|h| h.at.distance_squared(p) < (h.radius * 1.4).powi(2))
            .map(|h| {
                // Every home has its own outline, so no two are round.
                let salt = (h.at.x * 7. + h.at.y * 13.) as i32;
                let bent = 1. + 0.32 * wave((p - h.at) * 0.17, salt);
                Within {
                    habitat: h,
                    deep: 1. - h.at.distance(p) / (h.radius * bent),
                }
            })
            .filter(|w| w.deep > 0.)
            .max_by(|a, b| a.deep.total_cmp(&b.deep))
    }
    /// How thick the trees stand here and which they are, homes of herds included.
    pub fn stand(&self, p: Vec2) -> Option<(f32, &[Tree])> {
        let wood = self.wood(p).map(|w| (w.share, &w.trees[..]));
        let Some(w) = self.habitat(p) else {
            return wood;
        };
        let own = &w.habitat.trees[..];
        let (share, trees) = wood.unwrap_or((0., own));
        let row = w.habitat.haunt.row();
        let share = if w.deep > BELT {
            share * row.core
        } else {
            share.max(row.rim)
        };
        let trees = if own.is_empty() { trees } else { own };
        (!trees.is_empty()).then_some((share, trees))
    }
}
