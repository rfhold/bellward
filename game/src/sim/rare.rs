//! Powers of worn gear. A press, a hit or a step reaches here through the ordinary rules.
use super::{
    ails::{Ail, Bout},
    items::{CAPE, CHEST, FEET, HANDS, HEAD, MAIN, NECKLACE, OFF, RINGS},
    play::Melee,
    solid::reaches,
    trace::Via,
    *,
};

pub(super) const LIFE: f32 = 1.3;
pub(super) const LEDGE: f32 = 1.15;
const OWL: f32 = 7.;
const COALS: u32 = 90;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Powers {
    frost: u8,
    rose: bool,
    ram: u32,
}

impl Powers {
    pub(crate) fn restored(self) -> Self {
        Self {
            frost: self.frost % 3,
            rose: self.rose,
            ram: self.ram.min(90),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Ember {
    pub by: usize,
    pub at: Vec2,
    pub lift: f32,
    pub age: u32,
    harm: f32,
}

impl Gear {
    pub fn webs(&self, ring: usize) -> bool {
        RINGS
            .get(ring)
            .and_then(|&slot| self.item(slot))
            .is_some_and(|i| i.id == "P09")
    }
}

impl Fighter {
    pub(crate) fn wears(&self, slot: usize, id: &str) -> bool {
        self.gear.item(slot).is_some_and(|i| i.id == id)
    }
    pub(super) fn ring(&self, id: &str) -> bool {
        RINGS.iter().any(|&slot| self.wears(slot, id))
    }
    pub(super) fn silk(&self) -> bool {
        self.wears(CHEST, "K10")
    }
    pub(super) fn unicorn(&self) -> bool {
        [MAIN, OFF]
            .into_iter()
            .any(|slot| self.held(slot).is_some_and(|i| i.id == "F04"))
    }
    pub(super) fn fire_share(&self) -> f32 {
        if self.wears(CHEST, "K09") { 0.5 } else { 1. }
    }
    pub(crate) fn bats(&self) -> bool {
        self.roll != 0 && self.wears(CAPE, "O07")
    }
    pub(super) fn passes(&self) -> bool {
        self.roll != 0 && (self.wears(CAPE, "O06") || self.bats())
    }
    /// A rock can hold the wearer of Ibex boots above the terrain.
    pub fn on_ledge(&self, p: &Actor, actors: &[Actor], solid: Option<&Solid>) -> bool {
        p.kind == Body::Person
            && p.hp > 0.
            && self.wears(FEET, "M07")
            && actors.iter().any(|rock| {
                rock.kind == Body::Rock
                    && rock.hp > 0.
                    && p.lift == rock.lift + LEDGE
                    && p.at.distance(rock.at) < p.radius() + rock.radius()
                    && self.climbs(p, rock, solid)
            })
    }
    pub(super) fn climbs(&self, p: &Actor, rock: &Actor, solid: Option<&Solid>) -> bool {
        (self.wears(FEET, "M07")
            || self.mount.is_some() && p.kind.beast() == Some(super::Beast::Ibex))
            && self.doll.is_none()
            && self.frozen == 0.
            && !self.bursting()
            && !self.ails.has(Ail::Hold)
            && (p.lift >= rock.lift + LEDGE || p.locomotion.dot(rock.at - p.at) > 0.)
            && p.lift <= rock.lift + LEDGE
            && reaches(solid, p.at, p.lift, rock.at, rock.lift)
            && solid.is_none_or(|s| s.room(p.at, rock.lift + LEDGE))
    }
    pub(crate) fn noticed(&self, distance: f32) -> f32 {
        if self.wears(FEET, "M06") {
            distance * 0.55
        } else {
            distance
        }
    }
    pub(crate) fn reveals(&self, eye: &Actor, at: Vec2, lift: f32, solid: Option<&Solid>) -> bool {
        eye.hp > 0.
            && eye.kind == Body::Person
            && self.wears(HEAD, "J08")
            && eye.at.distance_squared(at) <= OWL * OWL
            && reaches(solid, eye.at, eye.lift, at, lift)
    }
    pub fn magpie(&self) -> bool {
        self.wears(NECKLACE, "Q09")
    }

    pub(super) fn widow(&mut self, id: usize, p: Actor, pad: &Pad, way: Vec2) -> Option<webs::Web> {
        let ring = pad
            .ring
            .filter(|&r| self.gear.webs(r) && self.gear.rests[r] == 0)?;
        if self.beast.is_some()
            || self.travel.is_some()
            || self.making.is_some()
            || self.toil.is_some()
            || self.gathering.is_some()
        {
            return None;
        }
        self.gear.rests[ring] = rules::BLINK_TICKS;
        Some(webs::Web {
            owner: id,
            at: p.at,
            lift: p.lift,
            way,
            left: webs::RANGE,
            age: 0,
            spit: None,
            leaves: (Ail::Hold, 180, 0.),
        })
    }
}

impl Play {
    pub(super) fn in_pack(&self, id: usize, actors: &[Actor]) -> bool {
        let party = self.fighters[id].party;
        let p = actors[id];
        party != 0
            && land::around(Some(&self.land), actors.len(), p.at, p.at, 6.)
                .into_iter()
                .any(|i| {
                    let q = actors[i];
                    i != id
                        && q.kind.living()
                        && q.hp > 0.
                        && self.fighters[i].party == party
                        && q.at.distance_squared(p.at) <= 36.
                        && reaches(self.land.solid, p.at, p.lift, q.at, q.lift)
                })
    }

    pub(super) fn on_hit(&mut self, by: usize, damage: f32) {
        if damage > 0.
            && let Some(f) = self.fighters.get_mut(by)
            && f.ring("P12")
        {
            f.stamina = (f.stamina + damage * 0.4).min(self.balance.stamina.all);
        }
    }

    fn restore(&mut self, id: usize, p: &mut Actor, tick: u32, amount: f32, item: &'static str) {
        let old = p.hp;
        p.hp = (old + amount * self.fighters[id].healing())
            .min(self.most_health(id))
            .max(old);
        if p.hp > old {
            p.heal_glow(1, tick);
            p.heal_soft = true;
            self.trace.health(id, old, p.hp, id, Via::Equipment(item));
            self.touches.push(Touch {
                id,
                by: id,
                amount: old - p.hp,
                with: Action::Cast(Mend),
            });
        }
    }

    pub(super) fn enchant(
        &mut self,
        actors: &mut [Actor],
        tick: u32,
        id: usize,
        j: usize,
        item: &Item,
        damage: f32,
    ) {
        if damage <= 0. {
            return;
        }
        match item.id {
            "A06" if actors[id].hp > 0. => {
                self.restore(id, &mut actors[id], tick, damage * 0.25, item.name)
            }
            "B07" if actors[j].hp > 0. && !self.fighters[j].silk() => {
                let bite = Bout::new(240, id, Action::Knife, 2.5 * self.harm(id));
                self.fighters[j].ails.give(Ail::Poison, bite);
            }
            "A08" => {
                let count = &mut self.fighters[id].powers.frost;
                *count = (*count + 1) % 3;
                if *count == 0 && actors[j].hp > 0. {
                    let q = actors[j];
                    self.cues
                        .push(Cue::new(CueKind::Freeze, j, q.at, q.at).on(q.lift));
                    let f = &mut self.fighters[j];
                    f.frozen = f.frozen.max(1.25);
                    f.cancel();
                }
            }
            _ => {}
        }
    }

    fn damage_from(
        &mut self,
        actors: &mut [Actor],
        by: usize,
        id: usize,
        amount: f32,
        with: Action,
        item: &'static str,
    ) {
        if id >= self.fighters.len() {
            return;
        }
        let old = actors[id].hp;
        if old <= 0. || !actors[id].kind.living() || self.fighters[id].evading() {
            return;
        }
        let damage = amount * self.suffered(id);
        let p = &mut actors[id];
        p.hurt(self.hostile(by, id, old, damage));
        p.flinch = 0.15;
        self.fighters[id].hurt = true;
        self.trace.health(id, old, p.hp, by, Via::Equipment(item));
        self.touches.push(Touch {
            id,
            by,
            amount: old - p.hp,
            with,
        });
        self.memory.sources.push((id, actors[by].at));
    }
}

impl Server {
    pub(super) fn rare_moves(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut strikes = Vec::new();
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let mut p = s.actors[id];
            if p.kind != Body::Person
                || p.hp <= 0.
                || f.doll.is_some()
                || f.trance.is_some()
                || f.frozen > 0.
                || f.stagger > 0
                || f.ails.has(Ail::Hold)
            {
                continue;
            }
            f.powers.ram = f.powers.ram.saturating_sub(1);
            if !f.wears(MAIN, "A08") {
                f.powers.frost = 0;
            }
            if f.dash != 0 {
                p.dir = f.roll_dir;
                if f.ring("P11") && matches!(f.dash, 1 | 4 | 7 | 10) && p.depth() == 0. {
                    play.embers.push(Ember {
                        by: id,
                        at: f.previous_at,
                        lift: p.lift,
                        age: 0,
                        harm: f.harm(&play.balance),
                    });
                }
                if f.dash == DASH_TICKS && f.ring("P10") {
                    strikes.push((
                        id,
                        p,
                        Action::Punch,
                        Melee {
                            range: 1.35,
                            cos: 0.25,
                            push: 1.8,
                            sweep: true,
                        },
                        12.,
                    ));
                }
            } else if f.sprinting
                && f.roll == 0
                && f.wears(HEAD, "J09")
                && f.powers.ram == 0
                && p.locomotion.length() > motion::WALK
                && f.gesture.action.is_none()
            {
                p.dir = p.locomotion.normalize();
                let near = land::around(Some(&play.land), s.actors.len(), p.at, p.at, 3.);
                if near.into_iter().any(|j| {
                    let q = s.actors[j];
                    let to = q.closest(p.at) - p.at;
                    j != id
                        && q.hp > 0.
                        && q.kind.living()
                        && to.dot(p.dir) > 0.65 * to.length()
                        && to.length() < 1.05 + q.radius() * 0.62
                        && reaches(play.land.solid, p.at, p.lift, q.at, q.lift)
                }) && f.exert(play.balance.stamina.dash, &play.balance)
                {
                    f.powers.ram = 90;
                    strikes.push((
                        id,
                        p,
                        Action::Natural(Natural::Butt),
                        Melee {
                            range: 1.05,
                            cos: 0.65,
                            push: 8.,
                            sweep: false,
                        },
                        14.,
                    ));
                }
            }
        }
        for (id, p, a, hit, damage) in strikes {
            if self.state.actors[id].hp <= 0. {
                continue;
            }
            let play = self.state.play.as_mut().unwrap();
            let mut cue =
                Cue::new(CueKind::Slash(a), id, p.at, p.at + p.dir * hit.range).on(p.lift);
            cue.height = -1.;
            play.cues.push(cue);
            let damage = damage * play.harm(id);
            self.land_blow(id, &p, a, &hit, damage, cue);
        }
    }

    pub(super) fn equipment(&mut self) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        for (by, id, amount) in std::mem::take(&mut play.reflected) {
            play.damage_from(&mut s.actors, by, id, amount, Action::Block, "Shell shield");
        }
        let mut embers = std::mem::take(&mut play.embers);
        embers.retain_mut(|e| {
            e.age += 1;
            e.age <= COALS && land::depth_at(e.at, e.lift) == 0.
        });
        // Adjacent patches cannot multiply one burn.
        if !embers.is_empty() && s.tick.is_multiple_of(15) {
            let mut burned = std::collections::BTreeSet::new();
            for e in &embers {
                for j in land::around(Some(&play.land), s.actors.len(), e.at, e.at, 2.) {
                    let q = s.actors[j];
                    if j == e.by
                        || !q.kind.living()
                        || q.hp <= 0.
                        || q.depth() > 0.
                        || q.gap(e.at) > 0.46
                        || play.fighters[j].evading()
                        || !reaches(play.land.solid, e.at, e.lift, q.at, q.lift)
                        || !burned.insert(j)
                    {
                        continue;
                    }
                    let amount = 2.5 * e.harm * play.fighters[j].fire_share();
                    play.damage_from(
                        &mut s.actors,
                        e.by,
                        j,
                        amount,
                        Action::Cast(Fire),
                        "Cinder ring",
                    );
                    s.actors[j].heat = 0.7;
                    s.actors[j].heat_power = 1;
                }
            }
        }
        play.embers = embers;
        for id in 0..play.fighters.len() {
            let f = &mut play.fighters[id];
            let p = &mut s.actors[id];
            if p.kind != Body::Person {
                continue;
            }
            if f.silk() {
                f.ails.end(Ail::Poison);
                if f.ails
                    .get(Ail::Hold)
                    .is_some_and(|b| b.with == Action::Natural(Natural::Web))
                {
                    f.ails.end(Ail::Hold);
                }
            }
            if p.hp <= 0.
                && !f.powers.rose
                && f.wears(HANDS, "N04")
                && f.down_ticks >= 45
                && f.doll.is_some()
                && f.ghost.as_ref().is_none_or(|g| g.bound)
            {
                f.powers.rose = true;
                play.restore(
                    id,
                    p,
                    s.tick,
                    play.balance.healing.risen,
                    "Gravedigger's gloves",
                );
                play.cues
                    .push(Cue::new(CueKind::Rise(1), id, p.at, p.at).on(p.lift));
            } else if p.hp > 0.
                && p.heat == 0.
                && s.tick.is_multiple_of(60)
                && f.wears(NECKLACE, "Q10")
            {
                play.restore(id, p, s.tick, 2., "Troll heart necklace");
            }
        }
    }
}
