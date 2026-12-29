//! People come into a world that runs, and leave it again.
use super::{
    land::{Land, around, depth_at},
    *,
};

/// Ticks until the next one gets the place of somebody who left. By then no picture, text or wound
/// names the one before.
const REST: u32 = 120;
/// Metres that somebody who comes keeps from everybody else.
const APART: f32 = 1.2;

/// A place in the list that nobody has.
pub(crate) fn vacant() -> (Actor, Fighter) {
    let mut a = Actor::new(start::START, Vec2::X, Body::Gone);
    a.hp = 0.;
    (a, Fighter::default())
}
pub(crate) fn empty(a: &Actor, f: &Fighter) -> bool {
    a.kind == Body::Gone && f.ghost.is_none() && f.beast.is_none() && f.wisp.is_none()
}
/// Whether no tree or rock covers a place.
pub(crate) fn clear(at: Vec2, land: &Land, actors: &[Actor]) -> bool {
    clear_at(at, 0., land, actors)
}
pub(crate) fn clear_at(at: Vec2, lift: f32, land: &Land, actors: &[Actor]) -> bool {
    (around(Some(land), actors.len(), at, at, 2.).into_iter())
        .map(|i| &actors[i])
        .all(|a| {
            !a.kind.rooted()
                || a.hp <= 0.
                || !solid::level(a.lift, lift)
                || a.at.distance(at) > a.radius() + 0.4
        })
}

/// Whether somebody who comes has room here: no tree, no body and no grave near by.
pub(super) fn room(p: Vec2, lift: f32, play: &Play, actors: &[Actor]) -> bool {
    let near = around(Some(&play.land), actors.len(), p, p, APART);
    let far = |at: Vec2| at.distance(p) >= APART;
    clear_at(p, lift, &play.land, actors)
        && (near.into_iter().map(|i| &actors[i]))
            .all(|a| !a.kind.living() || !solid::level(a.lift, lift) || far(a.at))
        && (!solid::level(lift, 0.) || play.graves.iter().all(|g| far(g.at)))
}

impl Server {
    /// Somebody comes in, on foot level and as close to the place of the part as there is room.
    /// `None`: the world is full.
    pub fn join(&mut self, part: &Part) -> Option<usize> {
        let s = &mut self.state;
        let play = s.play.as_mut()?;
        let id = play.free.front().filter(|f| f.1 <= s.tick)?.0;
        let (at, lift) = foot::nearest(part.at, |p| room(p, 0., play, &s.actors))?;
        let (mut a, mut f) = part.begin();
        (a.at, a.lift) = (at, lift);
        (f.previous_at, f.depth) = (at, depth_at(at, lift));
        play.lives += 1;
        f.life = play.lives;
        play.free.pop_front();
        (s.actors[id], play.fighters[id]) = (a, f);
        play.land.stray(id);
        Some(id)
    }
    /// Somebody goes out, and with them all that they cast, shot or dug and that is still there.
    /// Whoever wants to keep what they own has to look at it before.
    pub fn leave(&mut self, id: usize) {
        self.forfeit(id);
        let s = &mut self.state;
        let Some(play) = &mut s.play else { return };
        let wild = |f: &Fighter| f.beast.as_ref().is_some_and(|b| b.mind.is_some());
        if !(play.fighters.get(id)).is_some_and(|f| f.life > 0 && !wild(f)) {
            return;
        }
        play.loose_rope(id);
        play.unbind(id);
        if let Some(physics) = &mut self.physics {
            physics.remove(id);
        }
        let other = |v: &Effect| v.owner != id && v.source != id;
        s.effects.retain(other);
        s.beam_history.retain(|(_, v)| other(v));
        s.stream_history.retain(other);
        s.discharges.retain(|d| other(&d.ray));
        s.fire_history.retain(|p| other(&p.ray));
        for p in s.fire_history.iter_mut().filter(|p| p.target == Some(id)) {
            p.target = None;
        }
        s.grains.retain(|g| g.owner != id);
        s.flows.retain(|f| f.source != id && other(&f.ray));
        s.lulls.retain(|l| l.owner != id);
        s.cover.retain(|c| other(&c.wave) && other(&c.ward));
        play.arrows.retain(|a| a.owner != id);
        play.graves.retain(|g| g.owner != id);
        play.cues.retain(|c| c.owner != id);
        play.touches.retain(|t| t.id != id && t.by != id);
        play.shocks.retain(|t| t.id != id && t.by != id);
        play.blows.retain(|b| b.owner != id);
        play.webs.retain(|w| w.owner != id);
        play.embers.retain(|e| e.by != id);
        play.summons.retain(|s| s.owner != id);
        play.missiles.retain(|m| m.owner != id);
        play.rest(id, None);
        play.cries.retain(|c| c.by != id);
        play.memory.forget(id);
        for f in &mut play.fighters {
            f.tether = f.tether.filter(|t| t.target != id);
            f.ails.forget(id);
            if let Some(b) = &mut f.beast {
                b.grip = b.grip.filter(|j| *j != id);
                if let Some(mind) = &mut b.mind {
                    mind.forget(id);
                }
            }
        }
        for (i, t) in self.triggers.iter_mut().enumerate() {
            if i == id {
                *t = Trigger::default();
            }
            t.flame_lock = t.flame_lock.filter(|j| *j != id);
            for c in &mut t.contacts {
                *c = c
                    .filter(|c| !matches!(c.0, Contact::Actor(j) | Contact::Ward(j, _) if j == id));
            }
        }
        self.met.forget(id);
        // Pictures of what hit this one still look for its place.
        let (at, lift) = (s.actors[id].at, s.actors[id].lift);
        (s.actors[id], play.fighters[id]) = vacant();
        (s.actors[id].at, s.actors[id].lift) = (at, lift);
        play.free.push_back((id, s.tick + REST));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::rand;
    use std::collections::BTreeSet;

    const ROOM: usize = 40;
    const SPELLS: [Spell; 14] = [
        Fire, Shield, Orb, Ice, Wall, Beam, Nova, Spark, Push, Dome, Gust, Lance, Chain, Link,
    ];

    fn part(n: usize) -> Part {
        let kit: &[&'static str] = match n % 3 {
            0 => &["E01", "G04", "P08"],
            1 => &["C01", "D01", "J01", "K01"],
            _ => &["A01", "H01", "G04"],
        };
        Part {
            name: format!("P{n}"),
            at: start::START + Vec2::from_angle(n as f32 * 2.4) * 5.,
            dir: Vec2::X,
            human: n,
            kit: kit.to_vec(),
            runes: 500,
            skills: Default::default(),
        }
    }
    /// Everybody who is named as the one that did or felt something.
    fn named(s: &Snapshot) -> BTreeSet<usize> {
        let play = s.play.as_ref().unwrap();
        let effects = (s.effects.iter())
            .chain(s.beam_history.iter().map(|b| &b.1))
            .chain(&s.stream_history)
            .chain(s.discharges.iter().map(|d| &d.ray))
            .chain(s.fire_history.iter().map(|p| &p.ray))
            .chain(s.flows.iter().map(|f| &f.ray))
            .chain(s.cover.iter().flat_map(|c| [&c.wave, &c.ward]));
        let tethers = play.fighters.iter().filter_map(|f| f.tether);
        let leaders = play.fighters.iter().filter_map(|f| f.ridden);
        (effects.flat_map(|v| [v.owner, v.source]))
            .chain(s.grains.iter().map(|g| g.owner))
            .chain(s.flows.iter().map(|f| f.source))
            .chain(s.lulls.iter().map(|l| l.owner))
            .chain(play.arrows.iter().map(|a| a.owner))
            .chain(play.summons.iter().map(|a| a.owner))
            .chain(play.missiles.iter().map(|a| a.owner))
            .chain(play.graves.iter().map(|g| g.owner))
            .chain(play.cues.iter().map(|c| c.owner))
            .chain(play.blows.iter().map(|b| b.owner))
            .chain(play.touches.iter().flat_map(|t| [t.id, t.by]))
            .chain(play.shocks.iter().flat_map(|t| [t.id, t.by]))
            .chain(tethers.map(|t| t.target))
            .chain(leaders)
            .collect()
    }
    /// What a player with no plan does.
    fn wild(s: &Snapshot, id: usize) -> Pad {
        let k = (s.tick as usize / 40) * 977 + id * 31;
        let pick = |n: usize, of: usize| (rand(k + n) * of as f32) as usize;
        let at = s.actors[pick(1, ROOM)].at;
        Pad {
            movement: Vec2::from_angle(rand(k + 2) * 6.3) * f32::from(pick(3, 3) > 0),
            aim: at,
            ground: at,
            action: match pick(4, 5) {
                0 => Some(Action::Bow),
                1 => Some(Action::Sword),
                _ => Some(Action::Cast(SPELLS[pick(5, SPELLS.len())])),
            }
            .filter(|_| s.tick % 40 < 30),
            power: 1 + pick(6, 3) as u8,
            roll: s.tick % 40 == 35 && pick(7, 4) == 0,
            // The dead give up now and then.
            hold: s.tick % 200 < 150,
            // Only those with the mark of the world get what they want. Some of them want an animal.
            pick: match pick(8, 6) {
                0 => Some(items::Pick::Possess(Some(pick(9, ROOM + 8)))),
                1 => Some(items::Pick::Possess(None)),
                2 => Some(items::Pick::Wisp {
                    dark: pick(9, 2) == 0,
                }),
                _ => None,
            }
            .filter(|_| s.tick % 40 == 20),
            ..Default::default()
        }
    }

    #[test]
    fn people_come_and_go_while_spells_fly() {
        let mut s = Server::open_to(&[part(0)], ROOM);
        s.endless(0, true);
        let mut here = BTreeSet::from([0]);
        let mut lives = BTreeSet::from([s.state.play.as_ref().unwrap().fighters[0].life]);
        let mut left = [None; ROOM];
        let (mut came, mut dead, mut buried, mut lying) = (1, 0, 0, 0);
        let (mut trances, mut wisps) = (0, 0);
        for t in 0..5000_u32 {
            let pads: Vec<_> = (0..ROOM).map(|id| wild(&s.state, id)).collect();
            s.play_step(pads);
            let all = &s.state.play.as_ref().unwrap().fighters;
            for (id, f) in all.iter().enumerate() {
                let led = f.trance.is_none_or(|i| all[i].ridden == Some(id));
                let leads = f.ridden.is_none_or(|i| all[i].trance == Some(id));
                assert!(led && leads, "{id} in tick {t}");
                let begins = |e: &&Event| matches!(e, Event::Possessed(_));
                trances += f.events.iter().filter(begins).count();
                wisps += usize::from(f.wisp.is_some_and(|w| w.age == 1));
            }
            if t % 25 == 9 {
                let n = (rand(t as usize + 5) * here.len() as f32) as usize;
                s.state.actors[*here.iter().nth(n).unwrap()].hp = 0.;
            }
            if t % 6 == 0 && here.len() < 30 {
                if let Some(id) = s.join(&part(came)) {
                    let now = s.state.tick;
                    let play = s.state.play.as_ref().unwrap();
                    let (a, f) = (&s.state.actors[id], &play.fighters[id]);
                    assert!(here.insert(id), "{id} was here");
                    assert!(lives.insert(f.life), "life {} for the second time", f.life);
                    assert!(left[id].is_none_or(|t| now >= t + REST), "{id} had no rest");
                    assert!(a.hp > 0. && a.kind == Body::Person && f.name == format!("P{came}"));
                    assert!(!named(&s.state).contains(&id), "{id} did something already");
                    s.endless(id, true);
                    if came % 4 == 0 {
                        assert!(s.state.play.as_mut().unwrap().mark(id, true));
                    }
                    came += 1;
                }
            } else if t % 6 == 1 && here.len() > 25 {
                let n = (rand(t as usize) * here.len() as f32) as usize;
                let id = *here.iter().nth(n).unwrap();
                here.remove(&id);
                left[id] = Some(s.state.tick);
                let f = &s.state.play.as_ref().unwrap().fighters[id];
                match &f.ghost {
                    Some(g) if g.bound => dead += 1,
                    Some(_) => buried += 1,
                    None => lying += u32::from(f.doll.is_some()),
                }
                s.leave(id);
            }
            let play = s.state.play.as_ref().unwrap();
            for id in 0..ROOM {
                let free = empty(&s.state.actors[id], &play.fighters[id]);
                assert_eq!(free, !here.contains(&id), "{id} in tick {t}");
            }
            let ghosts = named(&s.state);
            let ghosts: Vec<_> = (0..ROOM)
                .filter(|id| ghosts.contains(id) && !here.contains(id))
                .collect();
            assert!(ghosts.is_empty(), "{ghosts:?} are gone, tick {t}");
        }
        println!("{came} came. Of those who left {dead} were dead, {buried} buried, {lying} lay");
        println!("{trances} trances and {wisps} wisps");
        assert!(came > 600 && dead > 50 && buried > 20 && lying > 20);
        assert!(trances > 20 && wisps > 20);
        for id in here {
            s.leave(id);
        }
        assert_eq!(s.state.play.as_ref().unwrap().free.len(), ROOM);
        assert!(named(&s.state).iter().all(|id| *id >= ROOM));
    }

    #[test]
    fn a_full_world_waits_until_somebody_left() {
        let mut s = Server::open_to(&[part(0)], 2);
        assert_eq!(s.join(&part(1)), Some(1));
        assert_eq!(s.join(&part(2)), None);
        // Animals stay.
        s.leave(2);
        assert!(s.state.actors[2].kind.beast().is_some());
        s.leave(0);
        s.leave(0);
        assert_eq!(s.state.play.as_ref().unwrap().free.len(), 1);
        for _ in 0..REST {
            assert_eq!(s.join(&part(2)), None);
            s.play_step([Pad::default(); 2]);
        }
        assert_eq!(s.join(&part(2)), Some(0));
        let [a, b] = [0, 1].map(|id| s.state.actors[id].at);
        assert!(a.distance(b) > APART);
    }
}
