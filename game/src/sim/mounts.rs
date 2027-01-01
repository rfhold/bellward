//! A mount stays in its herd's slot. Only after its last breath may a new wild animal take it.
use super::{
    items::{Pick, Thing},
    *,
};
use crate::{
    bots::way,
    terrain::{Area, TERRAIN},
};
use glam::Vec3;
use std::collections::BTreeMap;

pub const LAST: u32 = 300 * 60;
pub const THROW: u32 = 18;
pub const HOLD: u32 = THROW + 150;
pub const REACH: f32 = 2.5;
pub const TRAVEL: f32 = 2.;
pub const RANGE: f32 = 9.;
pub const LEVEL: f32 = 300.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    Lasso(usize),
    Ride(usize),
    Dismount,
    Whistle,
    Care(usize),
    Feed(usize),
    Revive(usize),
    Load(usize, usize),
    Unload(usize, usize),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Rope {
    pub target: usize,
    pub age: u32,
    pub end: Vec2,
    life: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mount {
    pub owner: String,
    // Unnamed characters in unsaved scenes.
    pub(crate) guest: (usize, u32),
    pub pack: Vec<Thing>,
    pub metres: f32,
    pub fallen: u32,
    pub following: bool,
    pub(crate) rest: u32,
    fright: Vec2,
    flee: u32,
}

impl Beast {
    pub fn taming(self) -> Option<u8> {
        match self {
            Self::Donkey => Some(1),
            Self::Camel => Some(10),
            Self::Horse => Some(20),
            Self::Ibex => Some(30),
            _ => None,
        }
    }
}
impl Mount {
    pub fn belongs(&self, id: usize, f: &Fighter) -> bool {
        f.beast.is_none()
            && self.owner == f.name
            && (!self.owner.is_empty() || self.guest == (id, f.life))
    }
    pub fn level(&self) -> u8 {
        1 + (self.metres / LEVEL).min(19.) as u8
    }
    pub fn capacity(&self, kind: Beast) -> usize {
        let base = match kind {
            Beast::Donkey => 12,
            Beast::Camel => 16,
            Beast::Horse => 4,
            _ => return 0,
        };
        base + usize::from(self.level() / 5)
    }
    pub fn pace(&self, kind: Beast, at: Vec2, sprint: bool) -> f32 {
        let area = TERRAIN.area(at);
        let road = TERRAIN.soil(at).trail > 0.5;
        let dunes = !road && area == Area::Desert;
        let base: f32 = match kind {
            Beast::Donkey => 5.5,
            Beast::Camel => 6.5,
            Beast::Horse if road || matches!(area, Area::Road | Area::Meadows) => 10.5,
            Beast::Horse => 7.,
            Beast::Ibex => 7.,
            _ => return 0.,
        };
        let soil = if dunes && kind != Beast::Camel {
            0.7
        } else {
            1.
        };
        let pace = if sprint { base } else { base.min(4.3) };
        pace * soil * (1. + f32::from(self.level() - 1) * 0.01)
    }
}

impl Fighter {
    pub fn stamina_limit(&self, n: &Balance) -> f32 {
        n.stamina.all
            * self
                .mount
                .as_ref()
                .map_or(1., |m| 1. + f32::from(m.level() - 1) * 0.03)
    }
    fn lesson(&mut self, xp: f64, n: &Balance) {
        self.skills.learn(Skill::Taming, xp, n, &mut self.events);
    }
    pub(super) fn note(&mut self, message: &'static str) {
        self.mount_note = Some((message, 150));
    }
    fn answer(&mut self, why: Option<&'static str>) {
        self.mount_reply = (self.mount_reply.0.wrapping_add(1), why);
        if let Some(msg) = why {
            self.note(msg);
        }
    }
    fn ready(&self, p: &Actor) -> bool {
        p.hp > 0.
            && self.doll.is_none()
            && self.frozen == 0.
            && self.recovery == 0
            && self.stagger == 0
            && self.trance.is_none()
            && !self.ails.has(ails::Ail::Hold)
    }
}

#[derive(Default)]
pub(super) struct Paths {
    ways: Option<way::Ways>,
    trails: BTreeMap<usize, way::Trail>,
}

impl Play {
    pub fn owns_mount(&self, id: usize, j: usize) -> bool {
        self.fighters
            .get(j)
            .and_then(|f| f.mount.as_ref())
            .is_some_and(|m| m.belongs(id, &self.fighters[id]))
    }
    pub fn closest_mount(&self, actors: &[Actor], id: usize, reach: f32) -> Option<usize> {
        let distance = |j: usize| actors[id].at.distance(actors[j].at);
        (0..self.fighters.len())
            .filter(|&j| self.owns_mount(id, j) && self.near_animal(actors, id, j, reach))
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
    }
    fn near_animal(&self, a: &[Actor], id: usize, j: usize, reach: f32) -> bool {
        let (p, q) = (&a[id], &a[j]);
        p.at.distance(q.at) <= reach && solid::reaches(self.land.solid, p.at, p.lift, q.at, q.lift)
    }
    pub(super) fn loose_rope(&mut self, id: usize) {
        let Some(rope) = self.fighters[id].rope.take() else {
            return;
        };
        if let Some(f) = self.fighters.get_mut(rope.target)
            && f.life == rope.life
            && f.mount.is_none()
        {
            f.wary = 3600;
        }
        self.fighters[id].answer(Some("It broke loose. Give it a minute."));
    }
    fn lasso(
        &mut self,
        actors: &mut [Actor],
        id: usize,
        j: usize,
        pads: &mut [Pad],
    ) -> Result<(), &'static str> {
        let f = &self.fighters[id];
        let b = self
            .fighters
            .get(j)
            .and_then(|f| f.beast.as_ref())
            .ok_or("Aim at a wild mount.")?;
        let need = b.kind.taming().ok_or("You cannot tame that animal.")?;
        if b.mind.is_none()
            || self.fighters[j].mount.is_some()
            || self.fighters[j].ridden.is_some()
            || !self.fighters[j].ready(&actors[j])
            || !b.free()
        {
            return Err("Wait for a wild mount on its feet.");
        }
        if f.gear.owned(items::index("I32").unwrap()) == 0 {
            return Err("You need a lasso.");
        }
        if f.skills.level(Skill::Taming, &self.balance) < need {
            return Err("Your Taming level is too low.");
        }
        if self.fighters[j].wary > 0 {
            return Err("Still wary. Wait a little.");
        }
        if let Some(mut r) = f.rope {
            if r.target != j
                || r.life != self.fighters[j].life
                || !self.near_animal(actors, id, j, RANGE + 2.)
            {
                return Err("It slipped away.");
            }
            r.age += 1;
            self.fighters[id].rope = Some(r);
            if r.age == THROW && r.end.distance(actors[j].at) > 2. {
                return Err("The loop missed.");
            }
            if r.age >= THROW {
                let away = (actors[j].at - actors[id].at).normalize_or(actors[j].dir);
                let tug = (r.age as f32 * 0.13).sin();
                actors[id].velocity += away * (0.16 + tug * 0.1);
                pads[j] = Pad {
                    movement: away * (0.32 + tug * 0.17),
                    ..Pad::still(&actors[j])
                };
            }
            if r.age == HOLD {
                let skill =
                    f32::from(self.fighters[id].skills.level(Skill::Taming, &self.balance) - need);
                if self.roll() >= (0.3 + 0.003 * skill).min(0.46) {
                    return Err("It broke loose.");
                }
                self.fighters[id].rope = None;
                let bond = Mount {
                    owner: self.fighters[id].name.clone(),
                    guest: (id, self.fighters[id].life),
                    following: true,
                    ..Default::default()
                };
                let f = &mut self.fighters[j];
                f.mount = Some(Box::new(bond));
                f.beast.as_mut().unwrap().coming = None;
                self.fighters[id].note("Tamed. Come close to ride.");
            }
        } else {
            if !self.near_animal(actors, id, j, RANGE) {
                return Err("Get within 9 m, with a clear throw.");
            }
            if self
                .fighters
                .iter()
                .any(|f| f.rope.is_some_and(|r| r.target == j))
            {
                return Err("Already on a rope.");
            }
            self.fighters[id].rope = Some(Rope {
                target: j,
                age: 0,
                end: actors[j].at,
                life: self.fighters[j].life,
            });
            self.fighters[id].lesson(35., &self.balance);
            self.fighters[j].beast.as_mut().unwrap().rouse();
        }
        Ok(())
    }
    fn dismount(
        &mut self,
        actors: &mut [Actor],
        id: usize,
        forced: bool,
    ) -> Result<(), &'static str> {
        let j = self.fighters[id].saddle.ok_or("Already on foot.")?;
        let p = actors[j];
        let place = (0..48).find_map(|i| {
            let at = p.at
                + p.dir.perp().rotate(Vec2::from_angle(i as f32 * 2.4))
                    * (1.25 + 0.33 * (i / 16) as f32);
            let lift = self.land.solid.map_or(0., |s| s.stand(at, p.lift));
            (solid::reaches(self.land.solid, p.at, p.lift, at, lift)
                && self.land.solid.is_none_or(|s| s.room(at, lift))
                && land::depth_at(at, lift) < 0.6
                && actors.iter().enumerate().all(|(k, a)| {
                    k == id
                        || a.hp <= 0.
                        || !level(lift, a.lift)
                        || at.distance(a.at) > a.radius() + 0.39
                }))
            .then_some((at, lift))
        });
        if place.is_none() && !forced {
            return Err("Find open ground to get off.");
        }
        let f = &mut self.fighters[id];
        f.saddle = None;
        f.seat = None;
        if let Some((at, lift)) = place
            && f.doll.is_none()
            && actors[id].hp > 0.
        {
            (actors[id].at, actors[id].lift) = (at, lift);
            f.previous_at = at;
        }
        actors[id].locomotion = Vec2::ZERO;
        Ok(())
    }
    fn handle_mount(
        &mut self,
        actors: &mut [Actor],
        id: usize,
        order: Order,
        pads: &mut [Pad],
    ) -> Result<(), &'static str> {
        use Order::*;
        let p = actors[id];
        let f = &self.fighters[id];
        if p.kind != Body::Person
            || !f.ready(&p)
            || f.ghost.is_some()
            || f.wisp.is_some()
            || f.ridden.is_some()
            || f.bursting()
            || f.gesture.action.is_some()
            || f.making.is_some()
            || f.toil.is_some()
        {
            return Err("Free your hands first.");
        }
        if order == Dismount {
            return self.dismount(actors, id, false);
        }
        if f.saddle.is_some() {
            return Err("Dismount first.");
        }
        let j = match order {
            Lasso(j) => return self.lasso(actors, id, j, pads),
            Whistle => {
                if f.gear.owned(items::index("I33").unwrap()) == 0 {
                    return Err("You need a whistle.");
                }
                let mut heard = false;
                for k in 0..self.fighters.len() {
                    if self.owns_mount(id, k)
                        && actors[k].hp > 0.
                        && actors[k].at.distance(p.at) <= 60.
                    {
                        self.fighters[k].mount.as_mut().unwrap().following = true;
                        heard = true;
                    }
                }
                if !heard {
                    return Err("No mount heard you within 60 m.");
                }
                self.fighters[id].note("Your mount heard you.");
                return Ok(());
            }
            Ride(j) | Care(j) | Feed(j) | Revive(j) | Load(j, _) | Unload(j, _) => j,
            Dismount => unreachable!(),
        };
        if !self.owns_mount(id, j) || !self.near_animal(actors, id, j, REACH) {
            return Err("Stand beside your own mount.");
        }
        let animal = &self.fighters[j];
        if animal.ridden.is_some() {
            return Err("The mount is occupied.");
        }
        let kind = animal.beast.as_ref().unwrap().kind;
        let mount = animal.mount.as_ref().unwrap();
        let most = self.most_health(j);
        if order != Revive(j) && actors[j].hp <= 0. {
            return Err("Use Revive or a Health potion.");
        }
        match order {
            Ride(_) => {
                if !animal.ready(&actors[j])
                    || !animal.beast.as_ref().unwrap().free()
                    || mount.flee > 0
                {
                    return Err("Wait for it to settle.");
                }
                self.fighters[id].let_go();
                self.fighters[id].saddle = Some(j);
                self.fighters[j].mount.as_mut().unwrap().following = false;
                actors[id].locomotion = Vec2::ZERO;
            }
            Load(_, slot) => {
                if mount.pack.len() >= mount.capacity(kind) {
                    return Err("No room on this mount.");
                }
                let thing = self.fighters[id]
                    .gear
                    .drop_pick(Pick::DropStack(slot))
                    .ok_or("That cannot be packed.")?;
                self.fighters[j].mount.as_mut().unwrap().pack.push(thing);
                self.fighters[id].note("Packed on your mount.");
            }
            Unload(_, slot) => {
                if slot >= mount.pack.len() {
                    return Err("That place is empty.");
                }
                if f.gear.pack.len() >= items::PACK_SLOTS {
                    return Err("Your pack is full.");
                }
                let thing = self.fighters[j].mount.as_mut().unwrap().pack.remove(slot);
                self.fighters[id].gear.pack.push(thing);
                self.fighters[id].note("Back in your pack.");
            }
            Revive(_) => {
                if actors[j].hp > 0. {
                    return Err("Already on its feet.");
                }
                let potion = items::index("T01").unwrap();
                if !self.fighters[id].gear.spend(potion) {
                    return Err("You need a Health potion.");
                }
                self.trace.item(id, Deed::Drank, potion, 1);
                let before = actors[j].hp;
                actors[j].hp = most * 0.4;
                self.trace
                    .health(j, before, actors[j].hp, id, trace::Via::ReviveMount);
                self.fighters[j].mount.as_mut().unwrap().fallen = 0;
                self.fighters[id].note("Your mount lives.");
            }
            Care(_) | Feed(_) => {
                if actors[j].hp >= most {
                    return Err("Already in good health.");
                }
                if mount.rest > 0 {
                    return Err("Let it rest a moment.");
                }
                let feed = order == Feed(j);
                if feed {
                    let wheat = items::index("Z38").unwrap();
                    if !self.fighters[id].gear.spend(wheat) {
                        return Err("You need Wheat.");
                    }
                    self.trace.item(id, Deed::Ate, wheat, 1);
                }
                let before = actors[j].hp;
                actors[j].hp = (actors[j].hp + if feed { 25. } else { 8. }).min(most);
                let via = if feed {
                    trace::Via::Feed
                } else {
                    trace::Via::Care
                };
                self.trace.health(j, before, actors[j].hp, id, via);
                self.fighters[j].mount.as_mut().unwrap().rest = 180;
                self.fighters[id].lesson(if feed { 30. } else { 10. }, &self.balance);
                self.fighters[id].note(if feed {
                    "Fed Wheat."
                } else {
                    "Tended the wounds."
                });
            }
            _ => unreachable!(),
        }
        Ok(())
    }
    pub(super) fn riders(&mut self, actors: &mut [Actor], before: &[(Vec2, f32)]) {
        for id in 0..self.fighters.len() {
            let Some(j) = self.fighters[id].saddle else {
                continue;
            };
            if !self.fighters[j].ready(&actors[j]) || !self.fighters[id].ready(&actors[id]) {
                let _ = self.dismount(actors, id, true);
                continue;
            }
            let q = actors[j];
            let p = &mut actors[id];
            (p.at, p.lift, p.dir, p.fall, p.velocity) = (q.at, q.lift, q.dir, 0., Vec2::ZERO);
            let distance = q.at.distance(before[j].0).min(0.25);
            if distance > 0. && q.speed > 0. {
                let m = self.fighters[j].mount.as_mut().unwrap();
                m.metres = (m.metres + distance).min(19. * LEVEL);
                self.fighters[id].lesson(f64::from(distance) * 2., &self.balance);
            }
        }
    }
    pub(super) fn seats(&mut self, actors: &[Actor]) {
        for i in 0..self.fighters.len() {
            if let Some(j) = self.fighters[i].saddle {
                self.place_rider(actors, i, j);
            }
        }
    }
    pub(super) fn place_rider(&mut self, actors: &[Actor], i: usize, j: usize) {
        let f = &self.fighters[j];
        let model = f.beast.as_ref().unwrap().model();
        let (bone, offset) = model.seat.unwrap();
        let seat = f.limbs(&actors[j])[bone].point(offset);
        self.fighters[i].seat = Some(seat + Vec3::Y * (model.pad + 0.11));
    }
    pub(super) fn tend_mount(&mut self, j: usize, a: &mut [Actor]) -> Option<Vec<Thing>> {
        let f = &mut self.fighters[j];
        let m = f.mount.as_mut().unwrap();
        m.rest = m.rest.saturating_sub(1);
        for t in &mut m.pack {
            t.rest = t.rest.saturating_sub(1);
        }
        if a[j].hp > 0. {
            m.fallen = 0;
            return None;
        }
        m.fallen += 1;
        if m.fallen < LAST {
            return None;
        }
        let pack = f.mount.take().unwrap().pack;
        a[j].kind = Body::Gone;
        f.doll = None;
        let b = f.beast.as_mut().unwrap();
        b.left = 0.;
        b.dead = 0.;
        Some(pack)
    }
}

pub(super) fn orders(s: &mut Snapshot, pads: &mut [Pad], paths: &mut Paths) {
    let play = s.play.as_mut().unwrap();
    let a = &mut s.actors;
    for f in &mut play.fighters {
        f.wary = f.wary.saturating_sub(1);
        f.mount_note = f
            .mount_note
            .and_then(|(msg, n)| (n > 1).then(|| (msg, n - 1)));
    }
    for id in 0..pads.len() {
        let order = match pads[id].pick {
            Some(Pick::Mount(o)) => Some(o),
            _ => None,
        };
        if play.fighters[id].rope.is_some() && !matches!(order, Some(Order::Lasso(_))) {
            play.loose_rope(id);
        }
        if let Some(order) = order {
            play.halt(id, &a[id], teleport::Why::Acted);
            let result = play.handle_mount(a, id, order, pads);
            let aim = play.fighters[id]
                .rope
                .map_or(pads[id].aim, |r| a[r.target].at);
            pads[id] = Pad {
                aim,
                ..Default::default()
            };
            if result.is_err() && play.fighters[id].rope.is_some() {
                play.loose_rope(id);
            } else if play.fighters[id].rope.is_none() {
                play.fighters[id].answer(result.err());
            }
        }
    }
    let mut work = false;
    for j in 0..pads.len() {
        if play.fighters[j].mount.is_none() {
            continue;
        }
        let rider = play.fighters.iter().position(|f| f.saddle == Some(j));
        let free = play.fighters[j].ridden.is_none() && play.fighters[j].ready(&a[j]);
        if let Some(id) = rider
            && (!free
                || !play.owns_mount(id, j)
                || !play.fighters[id].ready(&a[id])
                || play.fighters[id].ridden.is_some())
        {
            let _ = play.dismount(a, id, true);
        }
        if !free {
            continue;
        }
        let p = a[j];
        let kind = play.fighters[j].beast.as_ref().unwrap().kind;
        let f = &mut play.fighters[j];
        let m = f.mount.as_mut().unwrap();
        if kind != Beast::Donkey && m.flee == 0 {
            let danger = play
                .cries
                .iter()
                .find(|c| c.age == 1 && p.at.distance(c.at) < 8.)
                .map(|c| c.at)
                .or_else(|| {
                    s.effects
                        .iter()
                        .find(|v| {
                            v.age <= DT
                                && p.at.distance(v.a) < 5.
                                && matches!(
                                    v.kind,
                                    Kind::Shot(_) | Kind::Hit(_) | Kind::Wave(Nova | Burst | Gust)
                                )
                        })
                        .map(|v| v.a)
                });
            if let Some(at) = danger {
                m.flee = 90;
                m.fright = (p.at - at).normalize_or(p.dir);
            }
        }
        pads[j] = Pad::still(&p);
        if let Some(id) = rider.filter(|&id| play.fighters[id].saddle == Some(j)) {
            let pad = pads[id];
            pads[id] = Pad::still(&a[id]);
            if play.fighters[j].mount.as_ref().unwrap().flee == 0 {
                let climb = kind == Beast::Ibex && pad.roll;
                pads[j] = Pad {
                    movement: pad.movement,
                    sprint: pad.sprint,
                    aim: if climb {
                        pad.aim
                    } else {
                        p.at + pad.movement.normalize_or(p.dir) * 5.
                    },
                    press: climb.then_some(Button::Space),
                    ..Default::default()
                };
                continue;
            }
            let _ = play.dismount(a, id, true);
            play.fighters[id].note("Your mount shied.");
        }
        let m = play.fighters[j].mount.as_mut().unwrap();
        if m.flee > 0 {
            m.flee -= 1;
            pads[j].movement = m.fright;
            pads[j].sprint = true;
            continue;
        }
        if !m.following {
            continue;
        }
        let Some(id) = play.fighters.iter().enumerate().position(|(i, f)| {
            play.owns_mount(i, j) && a[i].kind == Body::Person && a[i].hp > 0. && f.ghost.is_none()
        }) else {
            continue;
        };
        if play.near_animal(a, id, j, 1.6) {
            play.fighters[j].mount.as_mut().unwrap().following = false;
            paths.trails.remove(&j);
            if let Some(ways) = &mut paths.ways {
                ways.forget(j);
            }
        } else if play.land.solid.is_some() {
            let ways = paths.ways.get_or_insert_with(way::Ways::new);
            if !work {
                ways.renew(a);
                work = true;
            }
            let near = land::around(Some(&play.land), a.len(), p.at, p.at, 4.);
            pads[j].movement = paths
                .trails
                .entry(j)
                .or_default()
                .lead(ways, a, j, id, near);
        } else {
            pads[j].movement = (a[id].at - p.at).normalize_or_zero();
        }
    }
    if work {
        paths.ways.as_mut().unwrap().work(a);
    }
}

#[cfg(test)]
mod tests;
