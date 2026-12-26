//! What mobs can do. Every move has a key, a clip and an effect, and a brain, a script and a player
//! press the same keys. Damage, stamina and rest of each stand in `assets/balance.txt`.
use super::{Beast, model::Clip, pose::Animal};
use crate::sim::{
    DT, Server,
    play::{Action, Cue, CueKind, Melee, Natural},
};

/// The keys for whoever leads a mob.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Button {
    Left,
    Right,
    Space,
    One,
    Two,
    Three,
}
impl Button {
    /// The key in the window.
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Space => "Space",
            Self::One => "1",
            Self::Two => "2",
            Self::Three => "3",
        }
    }
}
/// No kind has more moves than this.
pub(super) const MOST_MOVES: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub button: Button,
    /// In `assets/balance.txt`, and for whoever leads it.
    pub name: &'static str,
    pub clip: Clip,
    pub what: What,
}
#[derive(Clone, Copy, Debug)]
pub enum What {
    /// A jump the way it goes.
    Leap,
    /// Strikes in the ticks that the clip names.
    Blow(Blow),
}
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub with: Natural,
    pub way: Way,
    /// Metres that it reaches past the own body.
    pub reach: f32,
    /// Cosine of half the angle in which it hits.
    pub cos: f32,
    pub push: f32,
    /// Hits all who stand there and not only the nearest.
    pub sweep: bool,
    /// The most metres that the body jumps with it.
    pub far: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Front,
    Rear,
    Round,
}
/// A blow with the head, to the front.
pub(super) const fn head(name: &'static str, with: Natural, reach: f32, push: f32) -> Move {
    Move {
        button: Button::Left,
        name,
        clip: Clip::Striking,
        what: What::Blow(Blow {
            with,
            way: Way::Front,
            reach,
            cos: 0.55,
            push,
            sweep: false,
            far: 0.,
        }),
    }
}
pub(super) const LEAP: Move = Move {
    button: Button::Space,
    name: "leap",
    clip: Clip::Leaping,
    what: What::Leap,
};

impl Beast {
    /// The number of the move on this key. One that strikes to the rear is for what stands there.
    pub(super) fn on(self, key: Button, behind: bool) -> Option<usize> {
        let all = self.row().moves;
        let rear = |i: &usize| matches!(all[*i].what, What::Blow(b) if b.way == Way::Rear);
        let mine = |i: &usize| all[*i].button == key;
        let fits = (0..all.len()).filter(mine).find(|i| rear(i) == behind);
        fits.or_else(|| (0..all.len()).find(mine))
    }
    /// Its main blow to the front.
    pub(super) fn blow(self) -> Blow {
        let blows = self.row().moves.iter().filter_map(|m| match m.what {
            What::Blow(blow) => Some(blow),
            _ => None,
        });
        let mut front = blows.filter(|b| b.way == Way::Front);
        front.next().expect("a mob without a blow")
    }
}
impl Animal {
    /// The move that goes on now.
    pub fn current(&self) -> Option<&'static Move> {
        Some(&self.kind.row().moves[self.act?.number?])
    }
    /// Seconds into a blow, while one goes on.
    pub fn striking(&self) -> Option<f32> {
        let blow = matches!(self.current()?.what, What::Blow(_));
        self.act.filter(|_| blow).map(|a| a.time)
    }
    /// While a move can still be aimed: 1 if the front turns there, -1 if the rear does.
    pub(crate) fn aims(&self) -> Option<f32> {
        let side = match self.current()?.what {
            What::Leap => return None,
            What::Blow(Blow { way: Way::Rear, .. }) => -1.,
            What::Blow(_) => 1.,
        };
        let (m, act) = (self.model(), self.act?);
        let held = m.hold(act.clip).map(|h| h[1]);
        let until = held.or(m.hits(act.clip).first().copied())?;
        (act.time < until).then_some(side)
    }
    /// The number of a move whose clip strikes in this tick.
    fn due(&self) -> Option<usize> {
        let act = self.act?;
        // The clip goes on by a tick after this.
        let now = |hit: &f32| (act.time..act.time + DT).contains(&(hit - DT / 2.));
        let mut hits = self.model().hits(act.clip).iter();
        act.number.filter(|_| hits.any(now))
    }
}

impl Server {
    /// What happens in the ticks that the clips of the mobs name.
    pub(in crate::sim) fn mob_moves(&mut self) {
        let s = &self.state;
        let all = s.play.as_ref().unwrap().fighters.iter().zip(&s.actors);
        let due: Vec<(usize, usize)> = (all.enumerate())
            .filter(|(_, (f, p))| p.hp > 0. && f.doll.is_none() && f.frozen == 0.)
            .filter_map(|(id, (f, _))| Some((id, f.beast.as_ref()?.due()?)))
            .collect();
        for (id, number) in due {
            self.mob_blow(id, number);
        }
    }
    fn mob_blow(&mut self, id: usize, number: usize) {
        let play = self.state.play.as_ref().unwrap();
        let mut p = self.state.actors[id];
        let kind = play.fighters[id].beast.as_ref().unwrap().kind;
        let What::Blow(blow) = kind.row().moves[number].what else {
            return;
        };
        let [rear, front] = kind.model().reach;
        let past = match blow.way {
            Way::Front => front,
            Way::Rear => {
                p.dir = -p.dir;
                -rear
            }
            Way::Round => 0.,
        };
        let hit = Melee {
            range: past + blow.reach,
            cos: blow.cos,
            push: blow.push,
            sweep: blow.sweep,
        };
        let damage = play.balance.animal(kind).moves[number].damage * play.harm(id);
        let with = Action::Natural(blow.with);
        let cue = Cue::new(CueKind::Slash(with), id, p.at, p.at + p.dir * hit.range);
        self.land_blow(id, &p, with, &hit, damage, cue.on(p.lift));
    }
}
