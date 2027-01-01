//! A picture has public poses, the controls of one body, and the ground in view.
use super::Report;
use crate::{
    bots::{Bonds, Friends},
    link::{World, race::Standing},
    sim::{
        self,
        items::ItemIndex,
        replay::{Moment, Sights},
        *,
    },
    stance,
    terrain::cave,
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

const SIGHT: f32 = 64.;

// Keep the two directions together and opt in to each field. A new fact about a fighter
// never goes to another window by default.
macro_rules! fields {
    ($name:ident { $($field:ident: $ty:ty),* $(,)? }) => {
        #[derive(Clone, Serialize, Deserialize)]
        struct $name {
            $($field: $ty),*
        }
        impl $name {
            fn of(f: &Fighter) -> Self {
                Self { $($field: f.$field.clone()),* }
            }
            fn put(&self, f: &mut Fighter) {
                $(f.$field.clone_from(&self.$field);)*
            }
        }
    }
}

fields! { Pose {
    reputation: i8,
    leap: Option<crate::sim::isle::Leap>, pupil: Option<crate::sim::bell::Pupil>, keeper: bool,
    life: u32, human: usize, name: String, party: u32,
    gesture: Hand, aim: Vec2, roll: u32, roll_dir: Vec2,
    depth: f32, wet: f32, frozen: f32, ice_pose: Option<[Vec3; 17]>,
    doll: Option<doll::Doll>, down_ticks: u32, recovery: u32, chop_reach: f32,
    start_pose: Option<[Vec3; 17]>, fell: (Vec2, f32), rising: u32,
    feet: [f32; 2], pivot: u32, slip: Option<stance::Slip>,
    dry: u32, conduct: u32, draw: f32, reaching: u32, haste: u32,
    dash: u32, enter: f32, leave: f32, broken: bool, stagger: u32, sprinting: bool, spent: bool,
    spin: f32, surge: Vec2, veer: bool, tether: Option<Tether>,
    toil: Option<Toil>, making: Option<Making>, tool: Option<ItemIndex>,
    travel: Option<teleport::Travel>, gathering: Option<food::Gathering>,
    wisp: Option<Wisp>, ails: ails::Ails, beast: Option<Box<beasts::Animal>>,
    saddle: Option<usize>, seat: Option<Vec3>, rope: Option<mounts::Rope>, wary: u32,
    trance: Option<usize>, ridden: Option<usize>,
} }

fields! { Personal {
    trade: crate::sim::trade::Trade,
    skills: Skills, gear: Gear, admin: bool, circles: u32, meal: food::Meal,
    stamina: f32, winded: f32, endurance: u32, tired: bool, endless: bool,
    blink_cd: u32, roll_cd: u32, self_cd: u32, notice: Option<Notice>,
    powers: Powers, was_ridden: bool,
} }

#[derive(Clone, Serialize, Deserialize)]
struct Spirit {
    bound: bool,
    me: Actor,
    worn: [Option<ItemIndex>; 12],
    age: u32,
    held: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Person {
    pub id: usize,
    pub actor: Actor,
    most: f32,
    pose: Pose,
    worn: [Option<ItemIndex>; 12],
    spirit: Option<Spirit>,
    mount: Option<Box<mounts::Mount>>,
    mount_stamina: Option<(f32, bool)>,
    personal: Option<Personal>,
}

#[test]
fn reputation_is_public_only_in_view() {
    let mut server = Server::sandbox(1);
    server.stage().1.fighters[1].reputation = -2;
    let person = Person::of(server.snapshot(), 1, 0, 0);
    assert!(person.personal.is_none());
    server.stage().1.fighters[1].reputation = 0;
    person.put(server.screen());
    assert_eq!(server.stage().1.fighters[1].reputation, -2);
    server.stage().0[1].at = Vec2::X * (SIGHT + 1.);
    assert_eq!(Person::of(server.snapshot(), 1, 0, 0).pose.reputation, 0);
}

impl Person {
    fn of(s: &Snapshot, id: usize, player: usize, view: usize) -> Self {
        let play = s.play.as_ref().unwrap();
        let f = &play.fighters[id];
        let mut mount = f.mount.clone();
        let mount_stamina = mount.as_mut().and_then(|m| {
            if m.belongs(view, &play.fighters[view]) {
                return Some((f.stamina, f.tired));
            }
            m.pack.clear();
            m.owner.clear();
            None
        });
        let spirit = f.ghost.as_ref().map(|g| Spirit {
            bound: g.bound,
            me: g.me,
            worn: g.form.gear.worn,
            age: g.age,
            held: g.held,
        });
        let mut pose = Pose::of(f);
        if player != id {
            pose.reputation = s.visible_reputation(view, id, SIGHT);
        }
        Self {
            id,
            actor: s.actors[id],
            most: play.most_health(id),
            pose,
            worn: f.gear.worn,
            spirit,
            mount,
            mount_stamina,
            personal: (id == view || id == player).then(|| {
                let mut data = Personal::of(f);
                if id != player {
                    data.trade = Default::default();
                }
                data
            }),
        }
    }

    pub fn life(&self) -> u32 {
        self.pose.life
    }

    pub fn draw(&self, later: &Self, part: f32, m: Moment, s: &mut Snapshot) {
        // Nobody goes up into the cloud, so only a fall below it is this fast.
        let falls = self.pose.leap.is_some_and(|l| l.below()) && later.pose.leap.is_some();
        if self.life() != later.life()
            || self.actor.kind != later.actor.kind
            || self.actor.at.distance_squared(later.actor.at) > 9.
            || (self.actor.lift - later.actor.lift).abs() > if falls { 6. } else { 1.5 }
        {
            if part >= 1. {
                later.put(s);
            } else {
                self.put(s);
            }
            return;
        }
        if part < 0.5 {
            self.put(s);
        } else {
            later.put(s);
        }
        s.actors[self.id] = self.actor.between(&later.actor, part);
        self.falls(later, part, s);
        self.reach(later, m, s);
        if self.pose.saddle == later.pose.saddle
            && let (Some(a), Some(b)) = (self.pose.seat, later.pose.seat)
        {
            s.play.as_mut().unwrap().fighters[self.id].seat = Some(a.lerp(b, part));
        }
        if let (Some(g), Some(a), Some(b)) = (
            &mut s.play.as_mut().unwrap().fighters[self.id].ghost,
            &self.spirit,
            &later.spirit,
        ) && a.bound == b.bound
        {
            g.me = a.me.between(&b.me, part);
        }
    }

    /// A fall goes on between two pictures.
    fn falls(&self, later: &Self, part: f32, s: &mut Snapshot) {
        if let (Some(a), Some(b)) = (self.pose.leap, later.pose.leap)
            && a.from == b.from
            && let Some(now) = &mut s.play.as_mut().unwrap().fighters[self.id].leap
        {
            let mix = |a: u32, b: u32| (a as f32 + (b as f32 - a as f32) * part).round() as u32;
            (now.age, now.down) = (mix(a.age, b.age), mix(a.down, b.down));
        }
    }

    /// Arms and the clips of animals go on between two pictures.
    pub fn reach(&self, later: &Self, m: Moment, s: &mut Snapshot) {
        let f = &mut s.play.as_mut().unwrap().fighters[self.id];
        f.gesture = m.hand(self.pose.gesture, later.pose.gesture);
        let act = |p: &Self| p.pose.beast.as_ref().and_then(|b| b.act);
        if let (Some(a), Some(b)) = (act(self), act(later))
            && (a.clip, a.rounds) == (b.clip, b.rounds)
            && a.time <= b.time
            && let Some(now) = f.beast.as_mut().and_then(|b| b.act.as_mut())
        {
            *now = b;
            now.time = m.mix(a.time, b.time);
        }
    }
    pub fn holds(&self, action: Action) -> bool {
        self.pose.gesture.action == Some(action) && self.pose.gesture.release == 0
    }
    /// The world decides by this one, not by the one on screen.
    pub fn grip(&self, s: &mut Snapshot) {
        let f = &mut s.play.as_mut().unwrap().fighters[self.id];
        f.gesture = self.pose.gesture;
        if let (Some(now), Some(b)) = (&mut f.beast, &self.pose.beast) {
            now.act = b.act;
        }
    }

    pub fn put(&self, s: &mut Snapshot) {
        let f = &mut s.play.as_mut().unwrap().fighters[self.id];
        *f = Fighter::default();
        self.pose.put(f);
        f.previous_at = self.actor.at;
        f.shown_health = Some(self.most);
        f.gear.worn = self.worn;
        f.mount.clone_from(&self.mount);
        if let Some((stamina, tired)) = self.mount_stamina {
            (f.stamina, f.tired) = (stamina, tired);
        }
        if let Some(p) = &self.personal {
            p.put(f);
        }
        if let Some(g) = &self.spirit {
            let mut ghost = Ghost::new(&self.actor, f, g.me.at, g.bound);
            ghost.form.gear.worn = g.worn;
            (ghost.me, ghost.age, ghost.held) = (g.me, g.age, g.held);
            f.ghost = Some(ghost);
        }
        s.actors[self.id] = self.actor;
    }
}

#[derive(Serialize, Deserialize)]
struct Company {
    name: String,
    friends: Friends,
    together: Vec<String>,
    invited: Vec<String>,
    by: Vec<String>,
}
impl Company {
    fn of(bonds: &Bonds, name: &str) -> Self {
        let party = &bonds.parties;
        Self {
            name: name.into(),
            friends: bonds.friends.get(name).cloned().unwrap_or_default(),
            together: party.with(name).cloned().collect(),
            invited: party.invited(name).map(str::to_owned).collect(),
            by: party.invited_by(name).map(str::to_owned).collect(),
        }
    }
    fn put(&self, bonds: &mut Bonds, tick: u32) {
        *bonds = Bonds::default();
        bonds
            .friends
            .insert(self.name.clone(), self.friends.clone());
        if !self.together.is_empty() {
            let mut all = self.together.clone();
            all.push(self.name.clone());
            bonds.parties.gather(all);
        }
        for other in &self.invited {
            let _ = bonds.parties.invite(&self.name, other, tick);
        }
        for other in &self.by {
            let _ = bonds.parties.invite(other, &self.name, tick);
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct Picture {
    pub tick: u32,
    pub player: usize,
    pub view: usize,
    pub slots: usize,
    pub turn: u32,
    pub ack: u64,
    /// Last input whose held action the world interrupted.
    pub stopped: u64,
    pub people: Vec<Person>,
    pub reports: Vec<Report>,
    pub ore_news: bool,
    pub race: Option<Standing>,
    company: Company,
    roots: Vec<(usize, Actor, land::Damage)>,
    drops: Vec<land::Drop>,
    items: Vec<Loose>,
    plants: Vec<(usize, Plant)>,
    heat: Vec<u16>,
    graves: Vec<Grave>,
    messes: Vec<Mess>,
    webs: Vec<webs::Web>,
    pub summons: Vec<beasts::boss::Summon>,
    duel: Option<duel::Duel>,
    verdict: Option<duel::Verdict>,
    pub sights: Sights,
}

impl Picture {
    pub fn of(
        world: &World,
        s: &Snapshot,
        player: usize,
        turn: u32,
        ack: u64,
        reports: Vec<Report>,
    ) -> Self {
        let p = s.play.as_ref().unwrap();
        let view = s.leads(player);
        let me = s.self_of(view);
        let slots = p.fighters.len();
        let floor = cave::below(me.at, me.lift);
        let close = |at: Vec2| at.distance_squared(me.at) < SIGHT * SIGHT;
        let near = |at, lift| close(at) && cave::below(at, lift) == floor;
        let ray = |e: &Effect| near(e.a, e.lift) || near(e.b, e.lift);
        let ids = s.nearest(player, view);
        let people = ids
            .iter()
            .map(|&i| Person::of(s, i, player, view))
            .collect();
        let roots = land::around(Some(&p.land), s.actors.len(), me.at, me.at, SIGHT)
            .into_iter()
            .filter(|&i| i >= slots)
            .filter_map(|i| {
                let a = s.actors[i];
                let d = p.land.damage.get(i).copied().unwrap_or_default();
                (near(a.at, a.lift) && (a.hp != 100. || d != land::Damage::default()))
                    .then_some((i, a, d))
            })
            .collect();
        let plants = p
            .plants
            .iter()
            .enumerate()
            .filter_map(|(i, plant)| {
                ((plant.done != 0. || plant.gone.is_some()) && near(plant.at, plant.lift))
                    .then_some((i, *plant))
            })
            .collect();
        let f = &p.fighters[view];
        Self {
            tick: s.tick,
            player,
            view,
            slots,
            turn,
            ack,
            stopped: 0,
            people,
            reports,
            ore_news: world.awaits_ore_news(&p.fighters[player].name),
            race: world.standing().cloned(),
            company: Company::of(&world.bots.bonds, &f.name),
            roots,
            plants,
            heat: p.heat.clone(),
            drops: p
                .land
                .drops
                .iter()
                .filter(|d| near(d.at.xz(), d.at.y))
                .cloned()
                .collect(),
            items: p
                .items
                .nearby(me.at, SIGHT)
                .filter(|(_, x)| near(x.at, x.lift))
                .map(|(_, x)| x.clone())
                .collect(),
            graves: p
                .graves
                .iter()
                .filter(|g| g.owner == view || close(g.at))
                .cloned()
                .collect(),
            messes: p
                .messes
                .iter()
                .filter(|m| close(BENCHES[m.bench].at.xz()))
                .copied()
                .collect(),
            webs: p
                .webs
                .iter()
                .filter(|w| near(w.at, w.lift))
                .copied()
                .collect(),
            summons: p
                .summons
                .iter()
                .filter(|h| near(h.at, h.lift))
                .cloned()
                .collect(),
            duel: (p.duel.clone()).filter(|_| close(duel::MIDDLE)),
            verdict: (p.verdict.clone()).filter(|_| close(duel::MIDDLE)),
            sights: Sights {
                arrows: p
                    .arrows
                    .iter()
                    .filter(|a| a.below == floor && close(a.at.xz()))
                    .copied()
                    .collect(),
                missiles: p
                    .missiles
                    .iter()
                    .filter(|m| near(m.at, m.lift))
                    .copied()
                    .collect(),
                cries: p
                    .cries
                    .iter()
                    .filter(|c| near(c.at, c.lift))
                    .copied()
                    .collect(),
                cues: p
                    .cues
                    .iter()
                    .filter(|c| near(c.at, c.lift) || c.owner == view)
                    .copied()
                    .collect(),
                effects: s.effects.iter().filter(|e| ray(e)).copied().collect(),
                beams: s
                    .beam_history
                    .iter()
                    .filter(|(_, e)| ray(e))
                    .copied()
                    .collect(),
                streams: s
                    .stream_history
                    .iter()
                    .filter(|e| ray(e))
                    .copied()
                    .collect(),
                discharges: s
                    .discharges
                    .iter()
                    .filter(|d| ray(&d.ray))
                    .copied()
                    .collect(),
                fire: s
                    .fire_history
                    .iter()
                    .filter(|p| ray(&p.ray))
                    .copied()
                    .collect(),
                grains: s
                    .grains
                    .iter()
                    .filter(|g| near(g.from, g.lift))
                    .copied()
                    .collect(),
                flows: s.flows.iter().filter(|f| ray(&f.ray)).cloned().collect(),
                frost: s
                    .frost
                    .iter()
                    .filter(|f| near(f.at, f.lift))
                    .copied()
                    .collect(),
                lulls: s
                    .lulls
                    .iter()
                    .filter(|l| near(l.at, l.lift))
                    .copied()
                    .collect(),
                cover: s.cover.iter().filter(|c| ray(&c.wave)).copied().collect(),
            },
        }
    }

    pub fn put(&self, s: &mut Snapshot, bonds: &mut Bonds) {
        s.local = self.player;
        s.tick = self.tick;
        for person in &self.people {
            person.put(s);
        }
        let p = s.play.as_mut().unwrap();
        self.company.put(bonds, self.tick);
        p.land.damage.resize(s.actors.len(), Default::default());
        for &(i, a, d) in &self.roots {
            s.actors[i] = a;
            p.land.damage[i] = d;
        }
        for &(i, plant) in &self.plants {
            p.plants[i] = plant;
        }
        p.heat.clone_from(&self.heat);
        p.land.drops = self.drops.clone().into();
        p.items = self.items.clone().into();
        p.graves.clone_from(&self.graves);
        p.messes.clone_from(&self.messes);
        p.webs.clone_from(&self.webs);
        p.summons.clone_from(&self.summons);
        p.duel.clone_from(&self.duel);
        p.verdict.clone_from(&self.verdict);
        self.sights.clone().put(s);
        s.play.as_mut().unwrap().land.note(&s.actors);
    }

    pub fn clear(&self, s: &mut Snapshot) {
        let p = s.play.as_mut().unwrap();
        for person in &self.people {
            (s.actors[person.id], p.fighters[person.id]) = sim::stay::vacant();
        }
        for &(i, mut a, _) in &self.roots {
            let lift = a.lift;
            a = start::untouched(a.at, a.kind);
            a.lift = lift;
            s.actors[i] = a;
            p.land.damage[i] = Default::default();
        }
        for &(i, _) in &self.plants {
            p.plants[i].done = 0.;
            p.plants[i].gone = None;
        }
    }
}
