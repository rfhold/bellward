//! A field with any people on it, for bots and their matches.
use super::{
    items::{self, OUTFITS, RUNE_BAG, RUNES, Thing},
    land::depth,
    *,
};
use glam::{Quat, Vec3, Vec3Swizzles};

/// One character of a crowd.
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub at: Vec2,
    pub dir: Vec2,
    pub human: usize,
    /// Catalog IDs, put on in this order. Pages go into the book worn before them.
    pub kit: Vec<&'static str>,
    /// Runes of each element in a bag.
    pub runes: u16,
    pub skills: Skills,
}

impl Part {
    pub(super) fn begin(&self) -> (Actor, Fighter) {
        let mut f = Fighter {
            previous_at: self.at,
            human: self.human % BODIES,
            name: self.name.clone(),
            depth: depth(self.at),
            stamina: Numbers::default().stamina.all,
            led: true,
            skills: self.skills,
            ..Default::default()
        };
        for id in &self.kit {
            f.gear.equip(items::index(id).expect("unknown item ID"));
        }
        if self.runes > 0 {
            let mut bag = Thing::new(items::index(RUNE_BAG).unwrap());
            bag.runes = [self.runes; RUNES.len()];
            f.gear.pack.push(bag);
        }
        let dir = self.dir.normalize_or(Vec2::X);
        let mut actor = Actor::new(self.at, dir, Body::Person);
        actor.hp = f.most_health(&Numbers::default());
        (actor, f)
    }
}

/// Bodies to choose from.
pub const HUMANS: usize = OUTFITS.len() + 1;
/// The body of a goblin smith. Only planted people have it.
pub const GOBLIN: usize = HUMANS;
pub const BODIES: usize = HUMANS + 1;

impl Server {
    /// The small flat field with these people.
    pub fn crowd(seed: u32, people: &[Part]) -> Self {
        let mut server = Self::new(LIVE);
        let s = &mut server.state;
        s.effects.clear();
        s.actors.clear();
        let mut play = Play::default();
        for part in people {
            let (actor, fighter) = part.begin();
            s.actors.push(actor);
            play.fighters.push(fighter);
        }
        play.items = items::layout();
        play.land.populate(&mut s.actors, seed);
        s.play = Some(play);
        server
    }
    /// Trees and rocks stand again as new.
    pub(crate) fn regrow(&mut self, ids: &[usize]) {
        let Some(play) = &mut self.state.play else {
            return;
        };
        for &id in ids {
            let a = &mut self.state.actors[id];
            *a = Actor {
                lift: a.lift,
                ..Actor::new(a.at, Vec2::X, a.kind)
            };
            if let Some(damage) = play.land.damage.get_mut(id) {
                *damage = Default::default();
            }
            if let Some(physics) = &mut self.physics {
                physics.stand(id, a);
            }
        }
    }
    /// Put somebody back on the ground as it lay there. `false`: this is no pose of a body.
    pub(crate) fn lay(&mut self, id: usize, joints: [Vec3; 17], head: Quat, still: bool) -> bool {
        const PARENT: [usize; 17] = [0, 0, 1, 2, 3, 0, 5, 6, 2, 8, 9, 0, 11, 12, 2, 14, 15];
        let s = &mut self.state;
        let play = s.play.as_mut().expect("nobody plays here");
        let f = &mut play.fighters[id];
        let p = &s.actors[id];
        let stands = f.joints(p, s.tick);
        let whole = (0..17).all(|i| {
            let long = |j: &[Vec3; 17]| j[i].distance(j[PARENT[i]]);
            joints[i].is_finite()
                && (-3. ..9.).contains(&joints[i].y)
                && (long(&joints) - long(&stands)).abs() < 0.12
        });
        let near = joints[0].xz().distance(p.at) < 0.1;
        if !whole || !near || !(head.length() - 1.).abs().lt(&0.01) {
            return false;
        }
        let physics = (self.physics)
            .get_or_insert_with(|| Box::new(doll::Physics::of(&play.land, &s.actors)));
        f.doll = Some(physics.lay(id, joints, p.lift, head.normalize(), still));
        true
    }
    /// The people and the land, between two ticks.
    pub(crate) fn field(&mut self) -> (&mut Vec<Actor>, &mut Play) {
        let s = &mut self.state;
        (&mut s.actors, s.play.as_mut().expect("nobody plays here"))
    }
}
