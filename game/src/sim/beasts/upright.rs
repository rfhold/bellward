use super::{Animal, Beast, Clip, Fierce, Place, Temper, What};
use crate::sim::{
    Actor, DT, Kind, Server,
    ails::{Ail, Bout},
    arrow, land, motion,
    play::{Action, Cue, CueKind, Natural, Touch},
    solid::{level, reaches},
    trace::Via,
    ward_hit,
};
use glam::{Vec2, Vec3Swizzles};

pub(super) const fn hunter(near: f32, far: f32, darts: bool) -> Temper {
    hunts(near, far, darts, 2)
}
/// One goes in, and the others wait.
pub(super) const fn alone(near: f32, far: f32) -> Temper {
    hunts(near, far, false, 1)
}
/// One drives, and the others cut off the way.
pub(super) const fn pack(near: f32, far: f32) -> Temper {
    hunts(near, far, true, 1)
}
/// One goes in, steps back after its blow and waits for the next opening.
pub(super) const fn duellist(near: f32, far: f32) -> Temper {
    match hunts(near, far, true, 1) {
        Temper::Fierce(how) => Temper::Fierce(Fierce {
            pause: [0.8, 1.5],
            ..how
        }),
        calm => calm,
    }
}
const fn hunts(near: f32, far: f32, darts: bool, turns: usize) -> Temper {
    Temper::Fierce(Fierce {
        near,
        far,
        darts,
        turns,
        ring: 5.,
        pause: [0.35, 0.95],
        roams: 0.24,
        later: [&[], &[]],
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upright {
    Knife,
    Boulder,
    Dart,
    /// From the bow that it holds, by the rules for all arrows.
    Arrow,
    Wail,
    Pass,
    Mist,
    Blink,
    Change,
}

impl Upright {
    pub(super) fn strike(self) -> Option<Natural> {
        Some(match self {
            Self::Knife => Natural::ThrownKnife,
            Self::Boulder => Natural::Boulder,
            Self::Dart => Natural::FireDart,
            Self::Wail => Natural::Wail,
            _ => return None,
        })
    }
    pub(super) fn step(self, b: &Animal) -> Option<[f32; 2]> {
        match self {
            Self::Pass => Some([0.38, 0.64]),
            Self::Mist => b.model().hold(Clip::Mist),
            Self::Blink => Some([0.40, 0.47]),
            _ => None,
        }
    }
    pub(super) fn fits(self, gap: f32, ahead: f32) -> bool {
        match self {
            Self::Knife => (1.3..8.).contains(&gap) && ahead > 0.8,
            Self::Boulder => (3.5..15.).contains(&gap) && ahead > 0.8,
            Self::Dart => gap < 11. && ahead > 0.8,
            Self::Arrow => (2.5..15.).contains(&gap) && ahead > 0.8,
            Self::Wail => gap < WAIL - 0.5,
            Self::Pass => (1.8..6.).contains(&gap),
            Self::Mist => (2.4..8.).contains(&gap),
            Self::Blink => gap < 6.,
            Self::Change => false,
        }
    }
}

const WAIL: f32 = 6.;
/// Metres that a wild imp blinks at most.
pub(super) const BEHIND: f32 = 12.;
/// Metres that a wild ghost which haunts somebody goes through walls and people at most.
pub(super) const THROUGH: f32 = 12.;
const DRAIN: f32 = 38.;
pub(crate) const SPEED: f32 = 14.;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Missile {
    pub owner: usize,
    pub with: Natural,
    pub at: Vec2,
    pub way: Vec2,
    pub lift: f32,
    pub height: f32,
    pub range: f32,
    pub left: f32,
    damage: f32,
}

impl Animal {
    pub fn bat(&self) -> bool {
        let flies = self.place == Place::Air && self.act.is_none();
        self.kind == Beast::Vampire && (flies || self.swoops())
    }
    pub fn knife_away(&self) -> bool {
        self.kind == Beast::Goblin
            && self.act.is_some_and(|a| {
                a.clip == Clip::Throw && a.time + DT * 0.5 >= self.model().hits(a.clip)[0]
            })
    }
    pub(super) fn step_due(&self) -> bool {
        if self.haunts() {
            let time = self.act.unwrap().time;
            return (time..time + DT).contains(&super::moves::GONE);
        }
        let Some(What::Upright(move_)) = self.current().map(|m| m.what) else {
            return false;
        };
        let Some([a, b]) = move_.step(self) else {
            return false;
        };
        let time = self.act.unwrap().time;
        (time..time + DT).contains(&((a + b) * 0.5))
    }
}

fn ignite(p: &mut Actor) {
    if p.chill > 0. {
        p.chill = 0.;
    } else {
        p.heat = 0.7;
        p.heat_power = 1;
    }
}

impl Server {
    pub(super) fn upright_move(&mut self, id: usize, number: usize, which: Upright) {
        match which {
            Upright::Change => (),
            Upright::Arrow => {
                let play = self.state.play.as_mut().unwrap();
                let p = self.state.actors[id];
                let aim = play.fighters[id].beast.as_ref().unwrap().mark;
                let rise = crate::terrain::TERRAIN.follow(p.at, p.lift, aim) - p.lift;
                arrow::loose(play, id, &p, aim, 1. + rise, 1.);
            }
            Upright::Mist | Upright::Pass | Upright::Blink => self.cross(id, which),
            Upright::Wail => {
                let s = &mut self.state;
                let play = s.play.as_mut().unwrap();
                let p = s.actors[id];
                let f = &play.fighters[id];
                let kind = f.beast.as_ref().unwrap().kind;
                let chills = play.balance.animal(kind).moves[number].leaves;
                let chills = chills.filter(|_| Beast::wild(f));
                for j in land::around(Some(&play.land), s.actors.len(), p.at, p.at, WAIL + 1.) {
                    let q = s.actors[j];
                    if j == id
                        || q.hp <= 0.
                        || !q.kind.living()
                        || q.gap(p.at) > WAIL
                        || !reaches(play.land.solid, p.at, p.lift, q.at, q.lift)
                        || warded(&s.effects, id, p.at, q.at, p.lift)
                    {
                        continue;
                    }
                    let f = &mut play.fighters[j];
                    if f.ghost.is_none() && !f.evading() {
                        f.stamina = (f.stamina - DRAIN).max(0.);
                        f.winded = play.balance.stamina.wait;
                        f.tired |= f.stamina == 0.;
                        if let Some((ail, left, takes)) = chills {
                            let with = Action::Natural(Natural::Wail);
                            f.ails.give(ail, Bout::new(left, id, with, takes));
                        }
                    }
                }
            }
            _ => {
                let (tip, _) = self.tip(id);
                let p = self.state.actors[id];
                let at = self.outlet(id, tip.xz(), (tip.xz() - p.at).normalize_or(p.dir), true);
                let play = self.state.play.as_mut().unwrap();
                let b = play.fighters[id].beast.as_ref().unwrap();
                let range = match which {
                    Upright::Knife => 9.,
                    Upright::Boulder => 16.,
                    _ => 12.,
                };
                let range = b.mark.distance(at).clamp(1., range);
                let aim = (b.mark - at).normalize_or(p.dir);
                let way = if aim.dot(p.dir) > 0.7 { aim } else { p.dir };
                play.missiles.push(Missile {
                    owner: id,
                    with: which.strike().unwrap(),
                    at,
                    way,
                    lift: p.lift,
                    height: tip.y,
                    range,
                    left: range,
                    damage: play.balance.animal(b.kind).moves[number].damage * play.harm(id),
                });
            }
        }
    }

    pub(super) fn cross(&mut self, id: usize, which: Upright) {
        let s = &mut self.state;
        let p = s.actors[id];
        let play = s.play.as_mut().unwrap();
        let f = &play.fighters[id];
        let foe = f.beast.as_ref().and_then(|b| b.mind.as_ref()?.prey());
        if f.ails.has(Ail::Hold) || p.fall != 0. {
            return;
        }
        let wild = Beast::wild(f);
        let haunts = f.beast.as_ref().unwrap().haunts();
        let to = f.beast.as_ref().unwrap().mark - p.at;
        let limit = match which {
            Upright::Pass if haunts && wild => THROUGH,
            Upright::Pass => 3.5,
            Upright::Mist => 4.5,
            // Far enough to come out behind somebody.
            Upright::Blink if wild => BEHIND,
            _ => 5.,
        };
        let way = to.normalize_or(p.dir);
        let distance = to.length().min(limit);
        for i in (1..=24).rev() {
            let at = p.at + way * (distance * i as f32 / 24.);
            if at.distance(p.at) < 0.45 || warded(&s.effects, id, p.at, at, p.lift) {
                continue;
            }
            let lift = if let Some(solid) = play.land.solid {
                let terrain = &crate::terrain::TERRAIN;
                if at != at.clamp(terrain.low, terrain.high) {
                    continue;
                }
                if which == Upright::Pass {
                    let floor = solid.stand(at, p.lift);
                    if (floor - p.lift).abs() > 0.35 || solid.blink(at, at, floor).is_none() {
                        continue;
                    }
                    floor
                } else {
                    let Some(floor) = solid.blink(p.at, at, p.lift) else {
                        continue;
                    };
                    floor
                }
            } else {
                if at.abs().max_element() > motion::EDGE {
                    continue;
                }
                p.lift
            };
            let near = land::around(Some(&play.land), s.actors.len(), at, at, 1.5);
            if near.into_iter().any(|j| {
                let q = s.actors[j];
                j != id
                    && (q.hp > 0. || play.land.falling(j))
                    && level(q.lift, lift)
                    && q.closest(at).distance(at) < q.radius() + p.radius()
            }) {
                continue;
            }
            (s.actors[id].at, s.actors[id].lift) = (at, lift);
            // A ghost comes out with its face to its foe.
            if let Some(foe) = foe.filter(|_| wild && which == Upright::Pass) {
                let to = s.actors[foe].at - at;
                s.actors[id].dir = to.normalize_or(p.dir);
            }
            play.fighters[id].previous_at = at;
            play.land.stray(id);
            play.cues
                .push(Cue::new(CueKind::Blink, id, p.at, at).on(lift));
            break;
        }
    }

    pub(super) fn upright_blow(&mut self, id: usize, with: Natural, met: &[usize]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        if with == Natural::Drink
            && let Some(&j) = met.first()
        {
            let Some(touch) = play
                .touches
                .last()
                .filter(|t| t.by == id && t.id == j && t.amount > 0.)
            else {
                return;
            };
            let p = &mut s.actors[id];
            let max = play.balance.animal(p.kind.beast().unwrap()).health;
            if p.hp > 0. && p.hp < max {
                let before = p.hp;
                p.hp = (p.hp + touch.amount).min(max);
                play.trace.health(id, before, p.hp, id, Via::SelfCast);
                p.heal_glow(1, s.tick);
            }
        }
        if with == Natural::FireBurst {
            for &j in met {
                ignite(&mut s.actors[j]);
            }
        }
    }

    pub(in crate::sim) fn missiles(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut shots = std::mem::take(&mut play.missiles);
        shots.retain_mut(|shot| {
            let from = shot.at;
            let step = shot.left.min(SPEED * DT);
            let to = from + shot.way * step;
            let solid = play.land.solid;
            if !reaches(solid, from, shot.lift, to, shot.lift)
                || warded(&s.effects, shot.owner, from, to, shot.lift)
            {
                return false;
            }
            let wide = if shot.with == Natural::Boulder {
                0.32
            } else {
                0.09
            };
            let near = land::around(Some(&play.land), s.actors.len(), from, to, wide + 1.5);
            let target = near
                .into_iter()
                .filter(|&j| {
                    let q = s.actors[j];
                    j != shot.owner
                        && q.hp > 0.
                        && (q.kind.rooted()
                            || q.kind.living()
                                && play.fighters[j].ghost.is_none()
                                && !play.fighters[j].evading())
                        && q.closest(to).distance(to) < q.radius() + wide
                        && reaches(solid, from, shot.lift, q.at, q.lift)
                })
                .min_by(|&a, &b| s.actors[a].gap(from).total_cmp(&s.actors[b].gap(from)));
            shot.left -= step;
            shot.at = to;
            let Some(j) = target else {
                return shot.left > 0.;
            };
            let q = &mut s.actors[j];
            if !q.kind.living() || warded(&s.effects, shot.owner, from, q.at, shot.lift) {
                return false;
            }
            if play.fighters[j].guards(q, from) {
                play.cues
                    .push(Cue::new(CueKind::Block, j, to, from).on(q.lift));
                play.parry(j, q, shot.damage, shot.owner);
                return false;
            }
            let old = q.hp;
            let push = if shot.with == Natural::Boulder {
                8.
            } else {
                0.5
            };
            let damage = if shot.with == Natural::FireDart {
                shot.damage * play.fighters[j].fire_share()
            } else {
                shot.damage
            };
            play.wound(j, q, damage, shot.way * push);
            if shot.with == Natural::FireDart {
                ignite(q);
            }
            let with = Action::Natural(shot.with);
            play.trace
                .health(j, old, q.hp, shot.owner, Via::Blow(with, None));
            play.touches.push(Touch {
                id: j,
                by: shot.owner,
                with,
                amount: old - q.hp,
            });
            play.memory.sources.push((j, s.actors[shot.owner].at));
            false
        });
        play.missiles = shots;
    }
}

fn warded(effects: &[crate::sim::Effect], id: usize, from: Vec2, to: Vec2, lift: f32) -> bool {
    let d = to - from;
    effects.iter().any(|w| {
        w.owner != id
            && matches!(w.kind, Kind::Ward(_))
            && ward_hit(from, d.normalize_or_zero(), lift, *w).is_some_and(|(t, _)| t < d.length())
    })
}
