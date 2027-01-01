use super::{Animal, Beast, Clip, What};
use crate::sim::{
    Server,
    ails::{Ail, Bout},
    play::{Action, Natural},
    solid::reaches,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wing {
    Repeat,
    Roar,
    Guard,
    Step,
}

pub(super) const ROAR: f32 = 5.;

impl Animal {
    pub(super) fn silent(&self) -> bool {
        self.kind == Beast::Owl
            && (self
                .next
                .is_some_and(|i| self.kind.row().moves[i].clip == Clip::Dive)
                || self.act.is_some_and(|a| a.clip == Clip::Dive))
    }

    pub(super) fn sides(&self) -> bool {
        self.current()
            .is_some_and(|m| matches!(m.what, What::Wing(Wing::Step)))
    }

    pub(crate) fn claw_up(&self) -> bool {
        matches!(self.kind, Beast::Crab | Beast::Skeleton)
            && self.act.is_some_and(|a| {
                a.clip == Clip::Guard
                    && self
                        .model()
                        .hold(a.clip)
                        .is_some_and(|[from, to]| (from..to).contains(&a.time))
            })
    }
}

impl Server {
    pub(super) fn bear_roar(&mut self, id: usize, number: usize) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let Some((Ail::Falter, ticks, _)) = play.balance.animal(Beast::Bear).moves[number].leaves
        else {
            return;
        };
        let p = s.actors[id];
        let leader = play.fighters[id].ridden;
        for (j, (q, f)) in s.actors.iter_mut().zip(&mut play.fighters).enumerate() {
            if id == j
                || Some(j) == leader
                || q.hp <= 0.
                || !q.kind.living()
                || f.ghost.is_some()
                || f.wisp.is_some()
                || q.kind == p.kind && leader.is_none() && f.ridden.is_none()
                || p.at.distance(q.at) > ROAR
                || !reaches(play.land.solid, p.at, p.lift, q.at, q.lift)
            {
                continue;
            }
            let bout = Bout::new(ticks, id, Action::Natural(Natural::Roar), 0.);
            f.ails.give(Ail::Falter, bout);
            f.stagger = f.stagger.max(ticks);
            q.flinch = q.flinch.max(0.25);
        }
    }
}
