//! A field with any people on it, for bots and their matches.
use super::{
    items::{self, OUTFITS, RUNE_BAG, RUNES, Thing},
    land::depth,
    *,
};

/// One character of a crowd.
#[derive(Clone, Debug)]
pub struct Part {
    pub at: Vec2,
    pub dir: Vec2,
    pub team: u8,
    pub human: usize,
    /// Catalog IDs, put on in this order. Pages go into the book worn before them.
    pub kit: Vec<&'static str>,
    /// Runes of each element in a bag.
    pub runes: u16,
}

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
                human: part.human % (OUTFITS.len() + 1),
                team: part.team,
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
}
