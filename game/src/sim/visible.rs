#[cfg(feature = "minds")]
use super::{
    Action, Beast, Command, DT, Pad, Server, Spell, ails::Ail, blend, isle::Fall, land, motion,
    stay,
};
use super::{Actor, Body, Snapshot};
use crate::terrain::cave::below;

/// The window's character and at most a hundred others.
pub const VISIBLE: usize = 101;

#[cfg(feature = "minds")]
impl Server {
    pub(crate) fn display(slots: usize) -> Self {
        Self::populate((0..slots).map(|_| stay::vacant()).collect())
    }

    pub(crate) fn screen(&mut self) -> &mut Snapshot {
        &mut self.state
    }

    /// The window can move its feet while waiting for the world. Costs, hits, and even
    /// the start of a roll are decisions of the world.
    pub(crate) fn predict(&mut self, mut pad: Pad) {
        let s = &mut self.state;
        let view = s.you();
        let play = s.play.as_mut().unwrap();
        if play.fighters[s.local].unaware() {
            return;
        }
        let solid = play.land.solid.unwrap();
        let rider = &mut play.fighters[view];
        if let Some(g) = &mut rider.ghost {
            g.haunt(&pad, &s.actors[view], Some(solid), s.tick);
            return;
        }
        if rider.wisp.is_some() {
            self.hover(view, &pad);
            return;
        }
        // The world lets somebody fall. From then on the way is fixed.
        if let Some(leap) = &mut rider.leap {
            let p = &mut s.actors[view];
            match leap.step(p, Some(&pad)) {
                Fall::Busy => {
                    (p.velocity, p.locomotion) = (glam::Vec2::ZERO, glam::Vec2::ZERO);
                    return;
                }
                Fall::Shaken(false) => pad.aim = p.at + leap.face * 5.,
                Fall::Shaken(true) => {}
                Fall::Over => rider.leap = None,
            }
        }
        let id = rider.saddle.unwrap_or(view);
        play.fighters[id].advance_burst();
        let f = &play.fighters[id];
        let mut p = s.actors[id];
        if p.hp <= 0.
            || f.doll.is_some()
            || f.frozen > 0.
            || f.trance.is_some()
            || f.ails.has(Ail::Hold)
            || Beast::asleep(f)
        {
            return;
        }
        let at = p.at;
        let (movement, wish) = if f.beast.is_some() {
            (pad.movement, pad.sprint)
        } else {
            f.walking(pad, f.stagger == 0)
        };
        let spell = match f.gesture.action {
            Some(Action::Cast(spell)) if f.gesture.release == 0 => Some(spell),
            _ => None,
        };
        let cmd = Command {
            movement,
            aim: pad.aim,
            sprint: wish && !f.spent && !f.tired,
            spell: spell.unwrap_or(Spell::Beam),
            pressed: spell.is_some(),
        };
        let (_, stuck) = motion::stride(&mut p, Some(f), Some(cmd), Some(solid), glam::Vec2::ZERO);
        let mut climbs = false;
        if !f.beast.as_ref().is_some_and(|b| b.lifted()) {
            for j in land::around(
                Some(&play.land),
                s.actors.len(),
                p.at,
                p.at,
                p.radius().max(1.) + 0.4,
            ) {
                let q = s.actors[j];
                if j == id
                    || j == view
                    || q.kind == Body::Gone
                    || q.hp <= 0.
                    || !super::level(p.lift, q.lift)
                    || play
                        .fighters
                        .get(j)
                        .is_some_and(|g| g.saddle.is_some() || g.passes() || f.passes())
                {
                    continue;
                }
                let delta = p.at - q.at;
                let overlap = p.radius() + q.radius() - delta.length();
                if overlap <= 0. {
                    continue;
                }
                if q.kind == Body::Rock && f.climbs(&p, &q, Some(solid)) {
                    if !climbs {
                        p.lift = (p.lift + DT * motion::WALK).min(q.lift + super::rare::LEDGE);
                        p.fall = 0.;
                        climbs = true;
                    }
                    continue;
                }
                let n = delta.normalize_or(glam::Vec2::X);
                p.at = solid.slide(p.at, p.at + overlap * n, p.lift).0;
                if q.kind.rooted() {
                    p.at = solid
                        .slide(p.at, p.at + motion::skirt(p.locomotion, n) * DT, p.lift)
                        .0;
                }
            }
            if !climbs {
                solid.settle(&mut p);
            }
        }
        if stuck {
            p.speed = p.speed.min(p.at.distance(at) / (DT * motion::WALK));
        }
        p.stride += DT * motion::cadence(p.speed);
        let aim = if view != id || cmd.sprint {
            movement
        } else {
            pad.aim - p.at
        };
        let turn = p.dir.angle_to(aim.normalize_or(p.dir));
        let most = super::play::VEER;
        p.dir = glam::Vec2::from_angle(turn.clamp(-most, most)).rotate(p.dir);
        s.actors[id] = p;
        let f = &mut play.fighters[id];
        f.depth = land::depth_at(p.at, p.lift);
        f.sprinting = cmd.sprint;
        if view != id {
            let a = &mut s.actors[view];
            (a.at, a.lift, a.dir) = (p.at, p.lift, p.dir);
            play.place_rider(&s.actors, view, id);
        }
    }
}

#[cfg(feature = "minds")]
impl Actor {
    pub(crate) fn between(&self, later: &Self, part: f32) -> Self {
        blend::between(self, later, part)
    }
}

impl Snapshot {
    /// Both the renderer and the server keep a place for the body in a trance.
    pub fn nearest(&self, player: usize, view: usize) -> Vec<usize> {
        let Some(play) = &self.play else {
            return vec![];
        };
        let me = self.self_of(view);
        let eye = me.at;
        let level = below(me.at, me.lift);
        let same = |a: &Actor| self.solid().is_none() || below(a.at, a.lift) == level;
        let mut near = Vec::with_capacity(play.fighters.len());
        for (i, (f, a)) in play.fighters.iter().zip(&self.actors).enumerate() {
            if i == player {
                continue;
            }
            if i == view || play.fighters[view].saddle == Some(i) {
                near.push((-1., i));
                continue;
            }
            if f.wisp.is_some_and(|w| w.dark)
                || f.beast.as_ref().is_some_and(|b| b.buried())
                    && !play.fighters[view].reveals(
                        &self.actors[view],
                        a.at,
                        a.lift,
                        play.land.solid,
                    )
            {
                continue;
            }
            let mut distance = f
                .ghost
                .as_ref()
                .filter(|g| same(&g.me))
                .map_or(f32::INFINITY, |g| g.me.at.distance_squared(eye));
            if same(a)
                && (a.kind != Body::Gone
                    || f.beast.as_ref().is_some_and(|b| b.left > 0.)
                    || f.wisp.is_some())
            {
                distance = distance.min(a.at.distance_squared(eye));
            }
            if distance.is_finite() {
                near.push((distance, i));
            }
        }
        if near.len() >= VISIBLE {
            near.select_nth_unstable_by(VISIBLE - 1, |a, b| {
                a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
            });
            near.truncate(VISIBLE - 1);
        }
        std::iter::once(player)
            .chain(near.into_iter().map(|(_, i)| i))
            .collect()
    }
}
