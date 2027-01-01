//! The skeleton in the ring of the island in the sky. Each pupil who has learned to block and to roll
//! gets one of its own. It turns on nobody else, and nobody else can hurt it. It has no mind of a mob but
//! a slow plain way to fight, and limits of its own that do not follow the numbers of the wild ones.
use super::{
    Action, Actor, Body, Pad, Server, WORLD,
    beasts::{Animal, Beast, Bones},
    bell::Step,
    foot, items,
    play::Fighter,
    stay,
};
use crate::terrain::TERRAIN;
use glam::Vec2;

/// The most that one of its blows takes, and its own health.
pub(super) const HARM: f32 = 8.;
const HEALTH: f32 = 45.;
/// Metres round the middle of the ring in which it comes, and out of which it goes again.
const NEAR: f32 = 6.5;
const GONE: f32 = 13.;
/// Metres from the middle within which it follows and strikes, so that it pushes nobody off the island.
pub(super) const FIGHTS: f32 = 8.;
/// Metres from the pupil at which it rises, and from which it strikes.
const COMES: f32 = 4.;
const REACH: f32 = 1.45;
/// Ticks: it stands after it has come, raises the sword, holds it, and rests after the blow.
const STANDS: u32 = 80;
const WARNS: u32 = 34;
const SWINGS: u32 = 12;
const RESTS: u32 = 95;
/// Ticks that a pupil stands in the ring until it comes in any case, if the teacher is busy.
const WAITS: u32 = 25 * 60;
/// Ticks that its bones lie, and in which they fade.
const LIES: u32 = 240;
const FADES: u32 = 90;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Trial {
    pub whom: usize,
    /// The stay of the pupil, so that nobody else inherits it.
    life: u32,
    /// Ticks until the next blow begins, of the blow, and since it fell.
    rest: u32,
    blow: u32,
    dead: u32,
}

impl Server {
    /// Lets the skeletons of the pupils come, fight and go.
    pub(super) fn trials(&mut self, pads: &mut Vec<Pad>) {
        let s = &mut self.state;
        let Some(ring) = TERRAIN.piece("ring") else {
            return;
        };
        let play = s.play.as_mut().unwrap();
        let (mut comes, mut goes) = (vec![], vec![]);
        for id in 0..play.fighters.len() {
            let has = play
                .fighters
                .iter()
                .any(|f| f.trial.is_some_and(|t| t.whom == id));
            let (f, p) = (&mut play.fighters[id], &s.actors[id]);
            let ready = p.hp > 0. && f.leap.is_none() && p.at.distance(ring) < NEAR;
            let Some(pupil) = f.pupil.as_mut().filter(|p| ready && !p.has(Step::Hit)) else {
                continue;
            };
            pupil.ring += 1;
            let taught = pupil.has(Step::Block) && pupil.has(Step::Roll);
            if (taught || pupil.ring > WAITS) && !has {
                comes.push(id);
            }
        }
        for id in 0..play.fighters.len() {
            let Some(mut t) = play.fighters[id].trial else {
                continue;
            };
            while pads.len() <= id {
                pads.push(Pad::still(&s.actors[pads.len()]));
            }
            let (me, it) = (s.actors[id], s.actors[t.whom]);
            let whom = &mut play.fighters[t.whom];
            let there = whom.life == t.life && whom.pupil.is_some();
            pads[id] = Pad::still(&me);
            if me.hp <= 0. {
                if t.dead == 0 && there {
                    whom.pupil.as_mut().unwrap().note(Step::Hit);
                }
                t.dead += 1;
                let b = play.fighters[id].beast.as_mut().unwrap();
                // These bones do not come together again, and nothing lies among them.
                b.bones = Bones::Scattered;
                b.left = (1. - (t.dead as f32 - LIES as f32) / FADES as f32).clamp(0., 1.);
                if t.dead > LIES + FADES {
                    goes.push(id);
                }
            } else if !there
                || it.hp <= 0.
                || whom.leap.is_some()
                || it.at.distance(ring) > GONE
                || whom.pupil.is_some_and(|p| p.has(Step::Hit))
            {
                goes.push(id);
            } else {
                pads[id] = t.fights(&me, &it, it.at.distance(ring) < FIGHTS);
            }
            play.fighters[id].trial = Some(t);
        }
        for id in goes {
            self.leave(id);
        }
        for id in comes {
            self.rises(id, ring);
        }
    }
    fn rises(&mut self, whom: usize, ring: Vec2) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let Some(&(id, _)) = play.free.front().filter(|f| f.1 <= s.tick) else {
            return;
        };
        let pupil = s.actors[whom].at;
        let way = (ring - pupil).normalize_or(Vec2::X);
        let free = |p: Vec2| p.distance(pupil) > COMES * 0.7 && stay::room(p, 0., play, &s.actors);
        let Some((at, lift)) = foot::nearest(pupil + way * COMES, free) else {
            return;
        };
        let mut a = Actor::new(at, -way, Body::Beast(Beast::Skeleton));
        (a.hp, a.lift) = (HEALTH, WORLD.stand(at, lift));
        let mut beast = Animal::new(Beast::Skeleton, id * 131);
        (beast.born, beast.born_lift) = (at, a.lift);
        play.free.pop_front();
        play.lives += 1;
        let mut f = Fighter {
            previous_at: at,
            stamina: 100.,
            beast: Some(Box::new(beast)),
            life: play.lives,
            trial: Some(Trial {
                whom,
                life: play.fighters[whom].life,
                rest: STANDS,
                blow: 0,
                dead: 0,
            }),
            ..Default::default()
        };
        for arm in ["A01", "H01"] {
            f.gear.equip(items::index(arm).unwrap());
        }
        (s.actors[id], play.fighters[id]) = (a, f);
        play.land.stray(id);
    }
}
impl Trial {
    /// Goes up to the pupil, shows the blow for a while, strikes and rests.
    fn fights(&mut self, me: &Actor, it: &Actor, within: bool) -> Pad {
        let far = me.at.distance(it.at);
        let mut pad = Pad {
            aim: it.at,
            ground: it.at,
            ..Pad::still(me)
        };
        self.rest = self.rest.saturating_sub(1);
        if self.blow > 0 {
            self.blow += 1;
            pad.action = (self.blow > WARNS).then_some(Action::Sword);
            if self.blow > WARNS + SWINGS {
                (self.blow, self.rest) = (0, RESTS);
            }
        } else if !within {
            // It waits for them to come back.
        } else if far > REACH {
            pad.movement = (it.at - me.at) / far * 0.6;
        } else if self.rest == 0 {
            self.blow = 1;
        }
        pad
    }
}
