//! A field with any people on it, for bots and their matches.
use super::{
    items::{self, OUTFITS, RUNE_BAG, RUNES, Thing},
    land::depth,
    *,
};

/// One character of a crowd.
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub at: Vec2,
    pub dir: Vec2,
    pub team: u8,
    pub human: usize,
    /// Catalog IDs, put on in this order. Pages go into the book worn before them.
    pub kit: Vec<&'static str>,
    /// Runes of each element in a bag.
    pub runes: u16,
}

/// Bodies to choose from.
pub const HUMANS: usize = OUTFITS.len() + 1;

impl Server {
    /// The training grounds with these people instead of the usual six.
    pub fn crowd(seed: u32, people: &[Part]) -> Self {
        let mut server = Self::new(LIVE);
        let s = &mut server.state;
        s.effects.clear();
        s.actors.clear();
        let mut play = Play::default();
        for part in people {
            let dir = part.dir.normalize_or(Vec2::X);
            s.actors.push(Actor::new(part.at, dir, Body::Person));
            let mut f = Fighter {
                previous_at: part.at,
                human: part.human % HUMANS,
                team: part.team,
                name: part.name.clone(),
                depth: depth(part.at),
                stamina: rules::STAMINA,
                ..Default::default()
            };
            for id in &part.kit {
                f.gear.equip(items::index(id).expect("unknown item ID"));
            }
            if part.runes > 0 {
                let mut bag = Thing::new(items::index(RUNE_BAG).unwrap());
                bag.runes = [part.runes; RUNES.len()];
                f.gear.pack.push(bag);
            }
            play.fighters.push(f);
        }
        play.items = items::layout();
        play.land.populate(&mut s.actors, seed);
        s.play = Some(play);
        server
    }
    /// Get somebody up where it lies, with full health and this many runes of each element.
    pub fn raise(&mut self, id: usize, runes: u16) {
        let Some(play) = &mut self.state.play else {
            return;
        };
        if id >= play.fighters.len() {
            return;
        }
        (self.state.actors[id].hp, play.fighters[id].stamina) = (100., rules::STAMINA);
        let bag = items::index(RUNE_BAG);
        let pack = &mut play.fighters[id].gear.pack;
        if let Some(bag) = pack.iter_mut().find(|t| Some(t.item) == bag) {
            bag.runes = bag.runes.map(|n| n.max(runes));
        }
    }
}
