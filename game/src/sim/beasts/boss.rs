#[cfg(feature = "minds")]
use super::duel;
use super::{Animal, Beast, Button, Clip, Fierce, Move, Temper, What, mind::Me};
use crate::sim::{
    Actor, DT, Kind, Server,
    ails::{Ail, Bout},
    play::{Action, Cue, CueKind, Fighter, Melee, Natural, Play, Touch},
    solid::reaches,
    trace::Via,
    ward_hit,
    webs::{self, Web},
};
use glam::{Vec2, Vec3Swizzles};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Boss {
    Field,
    Spray,
    Eggs,
    Brood,
    Drink,
    Bats,
    Mist,
    Dead,
    Gaze,
    Ice,
    Slam,
    Roar,
    Charge,
    Stone,
}

/// Metres between the skins up to which somebody is around it, for its script.
const AROUND: f32 = 5.;

pub(super) const fn skill(key: Button, name: &'static str, clip: Clip, skill: Boss) -> Move {
    Move::new(key, name, clip, What::Boss(skill))
}

pub(super) const fn temper(
    second: &'static [&'static str],
    third: &'static [&'static str],
) -> Temper {
    Temper::Fierce(Fierce {
        near: 18.,
        far: 48.,
        turns: 1,
        ring: 6.,
        pause: [0.65, 1.4],
        darts: false,
        roams: 0.1,
        later: [second, third],
    })
}

impl Boss {
    fn strike(self) -> Option<(Natural, Melee)> {
        use Boss::*;
        let (with, range, cos, push, sweep) = match self {
            Drink => (Natural::Bite, 2.4, 0.6, 0., false),
            Spray => (Natural::Sting, 7., 0.65, 1., true),
            Gaze => (Natural::Sting, 11., 0.94, 0., false),
            Ice => (Natural::Slam, 14., 0.985, 6., false),
            Slam => (Natural::Slam, 5., -1.1, 12., true),
            Roar => (Natural::Slam, 8., -1.1, 16., true),
            Charge => (Natural::Butt, 2.4, 0., 18., true),
            _ => return None,
        };
        Some((
            with,
            Melee {
                range,
                cos,
                push,
                sweep,
            },
        ))
    }

    pub(super) fn strikes(self) -> bool {
        self.strike().is_some()
    }
    pub(super) fn fits(self, gap: f32, ahead: f32, held: bool) -> bool {
        match self {
            Self::Charge => (3. ..6.5).contains(&gap) && ahead > 0.85,
            Self::Field => !held && gap < webs::RANGE && ahead > 0.6,
            Self::Mist => (3. ..9.).contains(&gap) && ahead > 0.8,
            _ => self
                .strike()
                .map_or(gap < 12., |(_, m)| gap < m.range && ahead > m.cos),
        }
    }
}

impl Animal {
    pub(crate) fn boss_hold(&self, clip: Clip) -> bool {
        self.act.is_some_and(|a| {
            a.clip == clip
                && self
                    .model()
                    .hold(clip)
                    .is_some_and(|[start, end]| (start..end).contains(&a.time))
        })
    }
    pub(super) fn boss_rush(&self) -> bool {
        matches!(
            self.current().map(|m| m.what),
            Some(What::Boss(Boss::Charge))
        ) || self.kind == Beast::Dracula && self.boss_hold(Clip::Mist)
    }
    pub(super) fn boss_signal(&self) -> bool {
        let Some(act) = self.act else { return false };
        if !matches!(self.current().map(|m| m.what), Some(What::Boss(_))) {
            return false;
        }
        if act.clip == Clip::Charge {
            return act.time + DT >= self.model().length(act.clip);
        }
        if !self.model().hits(act.clip).is_empty() {
            return false;
        }
        self.model()
            .hold(act.clip)
            .is_some_and(|[start, _]| (act.time..act.time + DT).contains(&(start - DT / 2.)))
    }
}

impl Fighter {
    pub(in crate::sim) fn in_mist(&self) -> bool {
        self.beast.as_ref().is_some_and(|b| {
            matches!(b.kind, Beast::Dracula | Beast::Vampire) && b.boss_hold(Clip::Mist)
        })
    }
    pub(in crate::sim) fn stone_skin(&self) -> f32 {
        if self
            .beast
            .as_ref()
            .is_some_and(|b| b.kind == Beast::Troll && b.boss_hold(Clip::StoneSkin))
        {
            0.25
        } else {
            1.
        }
    }
}

fn recover(play: &mut Play, id: usize, p: &mut Actor, amount: f32) {
    let old = p.hp;
    if old > 0. && old < play.most_health(id) {
        p.hp = (old + amount).min(play.most_health(id));
        play.trace.health(id, old, p.hp, id, Via::SelfCast);
    }
}

/// A window gets no `life` and no `damage`: only the world moves helpers and lets them bite.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Summon {
    pub owner: usize,
    #[serde(skip)]
    life: u32,
    pub at: Vec2,
    pub lift: f32,
    pub kind: Boss,
    pub age: u32,
    #[serde(skip)]
    damage: f32,
}

impl Play {
    /// Each call replaces the oldest of this owner's six helpers.
    fn summon(&mut self, id: usize, p: &Actor, kind: Boss, count: usize, damage: f32) {
        for _ in 0..count {
            let mut own = self
                .summons
                .iter()
                .enumerate()
                .filter(|(_, s)| s.owner == id);
            let first = own.next().map(|(i, _)| i);
            let n = own.count() + usize::from(first.is_some());
            if let Some(i) = first.filter(|_| n >= 6) {
                self.summons.remove(i);
            }
            let at = p.at + Vec2::from_angle(n as f32 * 2.4) * 0.7;
            let at = if reaches(self.land.solid, p.at, p.lift, at, p.lift) {
                at
            } else {
                p.at
            };
            self.summons.push(Summon {
                owner: id,
                life: self.fighters[id].life,
                at,
                lift: p.lift,
                kind,
                age: 0,
                damage,
            });
        }
    }
    pub(crate) fn brood_staff(&mut self, id: usize, p: &Actor) {
        self.summons.retain(|s| s.owner != id);
        self.summon(id, p, Boss::Brood, 2, 6.);
    }
}

impl Server {
    pub(super) fn boss_move(&mut self, id: usize, number: usize, skill: Boss) {
        let p = self.state.actors[id];
        let play = self.state.play.as_ref().unwrap();
        let might = play.balance.animal(p.kind.beast().unwrap()).moves[number];
        let damage = might.damage * play.harm(id);
        if skill == Boss::Field {
            let (tip, _) = self.tip(id);
            let at = self.outlet(id, tip.xz(), (tip.xz() - p.at).normalize_or(p.dir), true);
            let Some(leaves) = might.leaves else { return };
            let play = self.state.play.as_mut().unwrap();
            for k in -3..=3 {
                let way = Vec2::from_angle(k as f32 * 0.18).rotate(p.dir);
                play.webs.push(Web {
                    owner: id,
                    at,
                    lift: p.lift,
                    way,
                    left: webs::RANGE,
                    age: 0,
                    spit: None,
                    leaves,
                });
            }
            return;
        }
        if let Some((with, hit)) = skill.strike() {
            let cue = Cue::new(
                CueKind::Slash(Action::Natural(with)),
                id,
                p.at,
                p.at + p.dir * hit.range,
            )
            .on(p.lift);
            let start = play.touches.len();
            let met = self.land_blow(id, &p, Action::Natural(with), &hit, damage, cue);
            let play = self.state.play.as_mut().unwrap();
            if skill == Boss::Drink {
                let taken = play.touches[start..].iter().map(|t| t.amount).sum();
                recover(play, id, &mut self.state.actors[id], taken);
            }
            if let Some((ail, left, takes)) = might.leaves {
                for j in met {
                    if self.state.actors[j].hp > 0. {
                        play.fighters[j]
                            .ails
                            .give(ail, Bout::new(left, id, Action::Natural(with), takes));
                    }
                }
            }
        } else {
            let count = match skill {
                Boss::Brood | Boss::Eggs => 1,
                Boss::Bats | Boss::Dead => 3,
                _ => return,
            };
            self.state
                .play
                .as_mut()
                .unwrap()
                .summon(id, &p, skill, count, damage);
        }
    }

    pub(super) fn boss_tick(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        if s.tick.is_multiple_of(60) {
            for (id, p) in s.actors.iter_mut().take(play.fighters.len()).enumerate() {
                if p.kind.beast() == Some(Beast::Troll)
                    && p.heat == 0.
                    && play.fighters[id].doll.is_none()
                {
                    recover(play, id, p, 5.);
                }
            }
        }
        // Nobody hangs in one web of a queen after the other. Her next one tears.
        for id in 0..play.fighters.len() {
            let queen = play.fighters[id].beast.as_ref();
            if queen.is_none_or(|b| b.kind != Beast::SpiderQueen) {
                continue;
            }
            let mut freed = std::mem::take(&mut play.fighters[id].beast.as_mut().unwrap().freed);
            freed.iter_mut().for_each(|f| f.1 -= 1);
            freed.retain(|f| f.1 > 0);
            for (j, f) in play.fighters.iter().enumerate() {
                if f.ails.get(Ail::Hold).is_some_and(|h| h.by == id) {
                    freed.retain(|f| f.0 != j);
                    freed.push((j, super::duel::FREED));
                }
            }
            let near = |w: &Web| {
                freed.iter().any(|&(j, _)| {
                    let q = &s.actors[j];
                    q.closest(w.at).distance(w.at) < webs::WIDE + q.radius() + 0.3
                })
            };
            play.webs
                .retain(|w| w.owner != id || w.spit.is_some() || !near(w));
            play.fighters[id].beast.as_mut().unwrap().freed = freed;
        }
        let mut helpers = std::mem::take(&mut play.summons);
        helpers.retain_mut(|h| {
            let id = h.owner;
            let Some(owner) = play.fighters.get(id) else {
                return false;
            };
            h.age += 1;
            if owner.life != h.life || s.actors[id].hp <= 0. || owner.doll.is_some() || h.age > 480
            {
                return false;
            }
            if h.kind == Boss::Eggs && h.age < 90 {
                return true;
            }
            let target = play
                .fighters
                .iter()
                .enumerate()
                .filter_map(|(j, f)| {
                    let q = &s.actors[j];
                    if j == id
                        || owner.ridden == Some(j)
                        || q.hp <= 0.
                        || !q.kind.living()
                        || f.doll.is_some()
                        || f.wisp.is_some()
                        || f.evading()
                        || owner.party != 0 && f.party == owner.party
                        || Beast::wild(f) && Beast::wild(owner)
                    {
                        return None;
                    }
                    let dist = q.at.distance(h.at);
                    (dist < 14. && reaches(play.land.solid, h.at, h.lift, q.at, q.lift))
                        .then_some((dist, j))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((dist, j)) = target else { return true };
            let q = &mut s.actors[j];
            let dir = (q.at - h.at).normalize_or_zero();
            if s.effects.iter().any(|w| {
                matches!(w.kind, Kind::Ward(_))
                    && w.owner != id
                    && ward_hit(h.at, dir, h.lift, *w).is_some_and(|(t, _)| t < dist)
            }) {
                return true;
            }
            if dist > q.radius() + 0.45 {
                let speed = match h.kind {
                    Boss::Bats => 9.,
                    Boss::Dead => 2.5,
                    _ => 5.,
                };
                h.at += dir * DT * speed;
            } else if h.age.is_multiple_of(60) && !play.fighters[j].guards(q, h.at) {
                let old = q.hp;
                let with = Action::Natural(Natural::Bite);
                play.wound(j, q, h.damage, dir);
                play.trace.health(j, old, q.hp, id, Via::Blow(with, None));
                play.touches.push(Touch {
                    id: j,
                    by: id,
                    with,
                    amount: old - q.hp,
                });
                play.memory.sources.push((j, h.at));
            }
            true
        });
        play.summons = helpers;
    }
}

#[derive(Default)]
pub(crate) struct Controllers {
    #[cfg(feature = "minds")]
    brains: std::sync::Mutex<std::collections::HashMap<usize, Brain>>,
}

/// The script does not work, so somebody else has to choose.
pub(super) struct Broken;

#[cfg(feature = "minds")]
pub(super) struct Brain {
    source: String,
    mind: bellward_mind::Mind,
}

#[cfg(feature = "minds")]
impl Brain {
    pub(super) fn new(id: usize) -> Self {
        Self {
            source: String::new(),
            mind: bellward_mind::Mind::new(id as u64 + 1),
        }
    }
    #[cfg(test)]
    pub(super) fn choose(
        &mut self,
        source: &str,
        now: f64,
        view: &serde_json::Value,
    ) -> Option<Button> {
        self.decide(source, now, view).ok().flatten()
    }
    /// The same. A script that works may also press nothing.
    pub(super) fn decide(
        &mut self,
        source: &str,
        now: f64,
        view: &serde_json::Value,
    ) -> Result<Option<Button>, Broken> {
        if self.source != source {
            let draft = bellward_mind::Draft::new(source).map_err(|_| Broken)?;
            self.mind.change(draft, "boss", now);
            self.source = source.to_owned();
        }
        let thought = self
            .mind
            .think::<_, (), crate::bots::Change>(now, view, &[]);
        if thought.guard || !thought.failures.is_empty() {
            return Err(Broken);
        }
        Ok(thought.orders.and_then(|o| o.raw?.press))
    }
}

impl Controllers {
    pub(super) fn pick(&self, me: &Me, choices: &[usize]) -> Option<usize> {
        self.asks(me, choices).ok().flatten()
    }
    #[cfg(not(feature = "minds"))]
    pub(super) fn asks(&self, _: &Me, _: &[usize]) -> Result<Option<usize>, Broken> {
        Err(Broken)
    }

    /// What the script of this one presses. Nothing if it wants to come closer first.
    #[cfg(feature = "minds")]
    pub(super) fn asks(&self, me: &Me, choices: &[usize]) -> Result<Option<usize>, Broken> {
        let kind = me.b.kind;
        let source = match kind {
            Beast::Dragon => include_str!("../../../assets/bosses/dragon.luau"),
            Beast::Dracula => include_str!("../../../assets/bosses/dracula.luau"),
            Beast::Troll => include_str!("../../../assets/bosses/troll.luau"),
            Beast::SpiderQueen => include_str!("../../../assets/bosses/spiderqueen.luau"),
            _ => return Err(Broken),
        };
        let path = format!("assets/bosses/{}.luau", kind.name().to_ascii_lowercase());
        let edit = [path.clone(), format!("game/{path}")]
            .into_iter()
            .find_map(|p| {
                use std::io::Read;
                let mut text = String::new();
                std::fs::File::open(p)
                    .ok()?
                    .take(65536)
                    .read_to_string(&mut text)
                    .ok()?;
                Some(text)
            });
        let now = me.scene.s.tick as f64 * DT as f64;
        let hp = me.p.hp;
        let most = me.scene.play.most_health(me.id);
        let phase = if hp > most * 2. / 3. {
            1
        } else if hp > most / 3. {
            2
        } else {
            3
        };
        let moves: Vec<_> = choices.iter().map(|&i| me.row.moves[i].name).collect();
        // What it could see of its foe a moment ago, see `Duel::seen`.
        let fight = me.b.mind.as_ref().map(|m| (m.fight.duel, m.prey()));
        let (seen, done) = fight.map_or((0, 0), |(d, _)| (d.seen(), d.done));
        let far = fight.and_then(|(_, foe)| {
            let q = &me.scene.s.actors[foe?];
            Some(q.at.distance(me.p.at) - q.radius() - me.p.radius())
        });
        let above = fight.and_then(|(_, foe)| Some(me.below(&me.scene.s.actors[foe?])));
        let is = |bit: u16| seen & bit != 0;
        let foe = serde_json::json!({
            "far":far.unwrap_or(0.),"behind":is(duel::BEHIND),"casting":is(duel::CASTS),
            "healing":is(duel::HEALS),"blocking":is(duel::BLOCKS),"rolling":is(duel::ROLLS),
            "swung":is(duel::SWUNG),"tired":is(duel::TIRED),"standing":is(duel::STANDS),
            "above":above.unwrap_or(false),
        });
        let view = serde_json::json!({"time":now,"lag":0,"me":{
            "at":{"x":me.p.at.x,"y":me.p.at.y},"facing":{"x":me.p.dir.x,"y":me.p.dir.y},
            "health":hp,"most_health":most,"stamina":me.f.stamina,"animal":kind.name(),
            "available":moves,"phase":phase,"foe":foe,"close":me.crowd(),"around":me.around(AROUND),"string":done,"belt":{},"skills":{},"runes":{},"most_runes":{}
        }});
        let mut brains = self.brains.lock().map_err(|_| Broken)?;
        let brain = brains.entry(me.id).or_insert_with(|| Brain::new(me.id));
        let button = brain.decide(edit.as_deref().unwrap_or(source), now, &view)?;
        let is = |i: &usize| Some(me.row.moves[*i].button) == button;
        Ok(choices.iter().copied().find(is))
    }
}
