use super::{
    arrow::{self, Arrow},
    doll::Doll,
    items::{self, Gear, Loose, MAIN, OFF},
    land::{Land, depth},
    *,
};
use crate::{draw::pos, stance};
use glam::{Vec2, Vec3, Vec3Swizzles};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Cast(Spell),
    Sword,
    Knife,
    Axe,
    Pick,
    Punch,
    Staff,
    Wand,
    /// Held: age counts the draw, release looses.
    Bow,
    /// Held: the off hand shield stops hits from the front.
    Block,
}
/// Reach, facing cosine, damage at tier 1 and push of one melee hit.
struct Melee {
    range: f32,
    cos: f32,
    damage: f32,
    push: f32,
    /// Hits everyone in the arc instead of the nearest.
    sweep: bool,
}
/// Share of a spell's damage that a raised shield stops from the front.
pub const BLOCK_SPELL: f32 = 0.5;
const BLOCK_ARC: f32 = 0.4;
/// Health potion healing, and how long a Stamina potion doubles recovery.
pub const POTION_HEAL: f32 = 45.;
pub const HASTE_TICKS: u32 = 900;
pub const PICKUP_TICKS: u32 = 22;
/// Getting up from a fall. The Keeper can already act; only the pose takes this long.
const RISE_TICKS: u32 = 34;

pub const CHOP_CONTACT: u32 = 17;
pub const CHOP_PERIOD: u32 = 37;

impl Spell {
    pub fn braced(self) -> bool {
        matches!(
            self,
            Beam | Fire
                | Ice
                | Link
                | Inferno
                | Shield
                | Wall
                | Dome
                | Nova
                | Gust
                | Vortex
                | Burst
                | Mend
                | Revive
                | Flash
        )
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Hand {
    pub action: Option<Action>,
    pub age: u32,
    pub release: u32,
    /// Weapon action performed by the off (left) hand.
    pub off: bool,
    /// Alternates on each repeat: 0 thrust or jab, 1 slash or cross.
    pub step: u8,
    /// Rune stack of a cast, 1 to 3.
    pub power: u8,
    /// The bow let its arrow go, instead of being lowered.
    pub loosed: bool,
}
impl Hand {
    /// Arm that leads the action: 0 left, 1 right.
    pub fn lead(self) -> usize {
        match self.action {
            Some(Action::Cast(_)) | None => self.action.map_or(0, Action::lead),
            Some(Action::Block) => 0,
            _ => usize::from(!self.off),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Took,
    Dropped,
    Drank,
}
/// The last item handled, for the HUD.
#[derive(Clone, Copy, Debug)]
pub struct Notice {
    pub deed: Deed,
    pub item: u8,
    pub age: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Fighter {
    pub(crate) previous_at: Vec2,
    pub gesture: Hand,
    pub aim: Vec2,
    pub roll: u32,
    pub roll_dir: Vec2,
    pub depth: f32,
    pub wet: f32,
    pub frozen: f32,
    pub(crate) ice_pose: Option<[Vec3; 17]>,
    pub doll: Option<Doll>,
    pub down_ticks: u32,
    pub recovery: u32,
    pub blink_cd: u32,
    pub roll_cd: u32,
    pub keeper: usize,
    pub chop_reach: f32,
    pub start_pose: Option<[Vec3; 17]>,
    /// How many ticks getting up from `start_pose` takes. Only the pose depends on it.
    pub(crate) rising: u32,
    /// Direction of each foot against the aim, left first, and the tick of a step on the spot.
    pub(crate) feet: [f32; 2],
    pub(crate) pivot: u32,
    pub(crate) slip: Option<stance::Slip>,
    pub dry: u32,
    pub conduct: u32,
    pub(crate) cooldown: u32,
    pub(crate) impulse: Vec3,
    pub tether: Option<Tether>,
    pub gear: Gear,
    /// Bow draw, 0 to 1. Zero unless a bow is being drawn.
    pub draw: f32,
    /// Counts up to `PICKUP_TICKS` while reaching for an item.
    pub reaching: u32,
    /// Ticks left of doubled roll and blink recovery.
    pub haste: u32,
    pub notice: Option<Notice>,
}
/// The one Keeper a held Heal follows, and how long they have been out of reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tether {
    pub target: usize,
    pub lost: u32,
}
pub const TETHER_GRACE: u32 = 20;
pub const HEAL_REACH: f32 = 12.;
#[derive(Clone, Copy, Debug)]
pub enum CueKind {
    Blink,
    Slash(Action),
    Hit,
    /// A raised shield stopped a hit: `at` is the contact, `end` its source.
    Block,
    Splash,
    Drip,
    Shock,
    Dry,
    Freeze,
    Thaw,
    /// Raised from the dead by a Revive of this rune power, 1 to 3.
    Rise(u8),
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub kind: CueKind,
    pub at: Vec2,
    pub end: Vec2,
    pub owner: usize,
    pub hand: usize,
    pub age: u32,
    pub amount: f32,
    pub shown: f32,
    pub impact_age: u32,
    pub elapsed: u32,
    pub height: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Play {
    pub fighters: Vec<Fighter>,
    pub land: Land,
    pub cues: Vec<Cue>,
    /// Items lying on the ground.
    pub items: Vec<Loose>,
    pub arrows: Vec<Arrow>,
}

/// The closest loose item within reach.
pub fn nearest(items: &[Loose], at: Vec2) -> Option<usize> {
    items
        .iter()
        .enumerate()
        .map(|(i, l)| (i, l.at.distance(at)))
        .filter(|(_, d)| *d <= items::PICKUP_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
/// A weapon hit, reduced by armor.
pub(super) fn wound(p: &mut Actor, f: &Fighter, damage: f32, push: Vec2) {
    p.hp = (p.hp - damage * (1. - f.gear.protection())).max(0.);
    p.velocity += push;
    p.flinch = 0.15;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pad {
    pub aim: Vec2,
    pub ground: Vec2,
    pub movement: Vec2,
    pub sprint: bool,
    pub roll: bool,
    /// Ring key pressed: 0 for the first ring slot, 1 for the second.
    pub ring: Option<usize>,
    pub action: Option<Action>,
    /// Prefer the off hand when both hold the same kind of weapon.
    pub off: bool,
    /// Rune stack for a cast. 0 counts as 1.
    pub power: u8,
    pub pickup: bool,
    pub drop: bool,
    pub quaff: bool,
    /// An item chosen in the pack screen.
    pub pick: Option<items::Pick>,
}

impl Snapshot {
    pub(super) fn evading(&self, id: usize) -> bool {
        self.play
            .as_ref()
            .and_then(|play| play.fighters.get(id))
            .is_some_and(Fighter::evading)
    }
}

impl Play {
    fn follow(&self, actors: &[Actor], id: usize, action: Option<Action>) -> Option<Tether> {
        let f = &self.fighters[id];
        let held = Some(Action::Cast(Link));
        let mut t = f.tether?;
        if action != held || f.gesture.action != held || f.gesture.release != 0 {
            return None;
        }
        let (p, q) = (&actors[id], &actors[t.target]);
        if q.hp <= 0. {
            return None;
        }
        let run = p.at.distance(q.at) - q.radius();
        let dir = (q.at - p.at).normalize_or(p.dir);
        let blocked = actors.iter().enumerate().any(|(j, b)| {
            b.kind != Body::Person
                && b.hp > 0.
                && land::ray_actor(Some(&self.land), j, b, p.at, dir, b.radius() + 0.035)
                    .is_some_and(|d| d < run)
        });
        t.lost = if blocked || run > HEAL_REACH {
            t.lost + 1
        } else {
            0
        };
        (t.lost <= TETHER_GRACE).then_some(t)
    }
}

impl Fighter {
    pub fn dampness(&self) -> f32 {
        (self.wet / 3.6).min(1.)
    }
    pub fn frost_cover(&self) -> f32 {
        ((1.25 - self.frozen) * 5.5).clamp(0., 1.) * (self.frozen * 12.).min(1.)
    }
    pub fn blocking(&self) -> bool {
        let h = self.gesture;
        h.action == Some(Action::Block) && h.release == 0 && h.age >= 3 && self.doll.is_none()
    }
    /// Whether the raised shield covers a hit from `source`.
    pub(crate) fn guards(&self, p: &Actor, source: Vec2) -> bool {
        let to = source - p.at;
        self.blocking() && to.dot(p.dir) >= BLOCK_ARC * to.length()
    }
    fn tell(&mut self, deed: Deed, item: u8) {
        self.notice = Some(Notice { deed, item, age: 0 });
    }
    fn quaff(&mut self, p: &mut Actor, tick: u32) {
        if let Some(item) = self.next_potion(p.hp) {
            self.drink(p, item, tick);
        }
    }
    /// The potion the drink key uses at this health.
    pub fn next_potion(&self, hp: f32) -> Option<u8> {
        let [health, stamina] = ["T01", "T02"].map(|id| items::index(id).unwrap());
        let item = if hp < 100. && self.gear.count(health) > 0 {
            health
        } else {
            stamina
        };
        (self.gear.count(item) > 0).then_some(item)
    }
    /// Drink one of a chosen potion. A health potion is kept at full health.
    fn drink(&mut self, p: &mut Actor, item: u8, tick: u32) {
        let [health, stamina] = ["T01", "T02"].map(|id| items::index(id).unwrap());
        let useful = item == stamina || item == health && p.hp < 100.;
        if !useful || !self.gear.spend(item) {
            return;
        }
        if item == health {
            p.hp = (p.hp + POTION_HEAL).min(100.);
            p.heal_glow(1, tick);
        } else {
            self.haste = HASTE_TICKS;
            self.roll_cd = 0;
            self.blink_cd = 0;
        }
        self.tell(Deed::Drank, item);
    }
    pub fn evading(&self) -> bool {
        (3..=19).contains(&self.roll)
    }
    pub fn joints(&self, p: &Actor, tick: u32) -> [Vec3; 17] {
        if let Some(doll) = &self.doll {
            return doll.joints;
        }
        if self.frozen > 0.
            && let Some(joints) = self.ice_pose
        {
            return joints.map(|q| q + pos(p.at, 0.));
        }
        let live = stance::pose(p, self, tick);
        match self.start_pose {
            Some(rest) => stance::rise(&rest, &live, self.risen()),
            None => live,
        }
    }
    fn cancel(&mut self) {
        self.gesture.release = self.gesture.release.max(1);
    }
}
impl Cue {
    pub(super) fn new(kind: CueKind, owner: usize, at: Vec2, end: Vec2) -> Self {
        Self {
            kind,
            owner,
            at,
            end,
            amount: 0.,
            shown: 0.,
            impact_age: 0,
            elapsed: 0,
            height: 0.,
            hand: 0,
            age: 0,
        }
    }
}

impl Play {
    pub(super) fn contact(
        &mut self,
        j: usize,
        p: &mut Actor,
        spell: Spell,
        v: Effect,
        damage: f32,
    ) {
        let f = &mut self.fighters[j];
        match spell {
            Fire | Spark | Inferno | Push | Gust | Vortex => {
                if f.wet > 0. && f.dry == 0 {
                    self.cues.push(Cue::new(CueKind::Dry, j, p.at, p.at));
                }
                f.wet = 0.;
                f.dry = 30;
                if matches!(spell, Fire | Spark | Inferno) && f.frozen > 0. {
                    self.cues.push(Cue::new(CueKind::Thaw, j, p.at, p.at));
                    f.frozen = 0.;
                }
            }
            Ice | Flash | Lance if f.wet > 0. && f.frozen == 0. => {
                self.cues.push(Cue::new(CueKind::Freeze, j, p.at, p.at));
                f.frozen = 1.25;
                f.wet = 0.;
                f.dry = 115;
                f.cancel();
            }
            _ => {}
        }
        let dir = if spell == Push || v.direct == Some(j) && spell == Inferno {
            if spell == Push {
                (v.b - v.a).normalize_or_zero()
            } else {
                v.b
            }
        } else {
            (p.at - v.a).normalize_or(-p.dir)
        };
        let falloff = (1. - p.at.distance(v.a) / v.radius().max(0.1)).clamp(0., 1.);
        // Knockback follows its own gentler curve instead of the damage curve.
        let damage = damage / v.might();
        let (force, lift) = match spell {
            Push => (325., 104.),
            Gust => (160. + 170. * falloff, 70. + 70. * falloff),
            Nova => (310. + 225. * falloff, 150. + 390. * falloff),
            Inferno if damage > 0. => (damage * 11., damage * 12.),
            Spark if damage > 0. => (damage * 9., damage * 4.),
            _ => return,
        };
        let (force, lift) = (force * v.force(), lift * v.force());
        if f.doll.is_some()
            || matches!(spell, Push | Gust)
            || force > 390.
            || p.hp <= damage * v.might()
        {
            f.impulse += pos(dir * force, lift);
            p.velocity = Vec2::ZERO;
        }
    }
}

impl Server {
    pub fn choose_keeper(&mut self, index: usize) {
        let fighters = &mut self.state.play.as_mut().unwrap().fighters;
        if let Some(i) = fighters.iter().position(|f| f.keeper == index) {
            fighters[i].keeper = fighters[0].keeper;
            fighters[0].keeper = index;
        }
    }
    /// Give a fighter an item without taking it from the ground.
    pub fn equip(&mut self, id: usize, item: &str) {
        let item = items::index(item).expect("unknown item ID");
        self.state.play.as_mut().unwrap().fighters[id]
            .gear
            .equip(item);
    }
    pub fn cancel_hands(&mut self) {
        if let Some(play) = &mut self.state.play {
            for f in &mut play.fighters {
                f.cancel()
            }
        }
    }
    /// Move the first Keeper to a loose item, for capture scenes.
    pub fn stand_on(&mut self, item: u8) {
        let play = self.state.play.as_mut().unwrap();
        if let Some(l) = play.items.iter().find(|l| l.item == item) {
            self.state.actors[0].at = l.at;
            play.fighters[0].previous_at = l.at;
        }
    }
    /// Direct access to the Keepers, for capture scenes. Time moves on by one tick.
    pub fn stage(&mut self) -> (&mut Vec<Actor>, &mut Play) {
        self.state.tick += 1;
        (&mut self.state.actors, self.state.play.as_mut().unwrap())
    }
    /// Knock one Keeper over, for capture scenes.
    pub fn shove(&mut self, id: usize, impulse: Vec3) {
        self.state.play.as_mut().unwrap().fighters[id].impulse = impulse;
    }
    /// Stop what one fighter holds without letting it go off.
    pub fn cancel_hand(&mut self, id: usize) {
        self.state.play.as_mut().unwrap().fighters[id].cancel();
    }
    pub fn cancel_drill(&mut self) {
        self.state.play.as_mut().unwrap().fighters[1].cancel();
    }
    pub fn grounds(seed: u32) -> Self {
        let mut server = Self::new(LIVE);
        let s = &mut server.state;
        s.effects.clear();
        s.actors.clear();
        let mut play = Play::default();
        for (i, at) in [
            Vec2::ZERO,
            vec2(4.3, -0.45),
            vec2(-2.2, -2.4),
            vec2(5.5, -2.8),
            vec2(-4.7, -1.1),
            vec2(1.7, -4.6),
        ]
        .into_iter()
        .enumerate()
        {
            let mut p = Actor::new(at, (-at).normalize_or(Vec2::X), Body::Person);
            if i == 2 {
                p.hp = 48.
            }
            s.actors.push(p);
            play.fighters.push(Fighter {
                previous_at: at,
                keeper: i,
                depth: depth(at),
                ..Default::default()
            });
            if let Some(outfit) = i.checked_sub(1).map(|i| items::OUTFITS[i]) {
                for id in outfit {
                    play.fighters[i].gear.equip(items::index(id).unwrap());
                }
            }
        }
        play.items = items::layout();
        play.land.populate(&mut s.actors, seed);
        assert!(s.actors.len() <= 64);
        s.play = Some(play);
        server
    }

    pub fn play_step(&mut self, mut pads: [Pad; 2]) {
        let s = &mut self.state;
        let play = s.play.as_mut().expect("play_step needs Server::grounds");
        play.cues.retain_mut(|c| {
            c.age += 1;
            c.elapsed = c.elapsed.saturating_add(1);
            if matches!(c.kind, CueKind::Hit) {
                c.impact_age = c.impact_age.saturating_add(1);
                let remaining = c.amount - c.shown;
                c.shown += remaining.min((remaining * 0.32).max(1.));
            }
            c.age < 55
        });
        let before: Vec<_> = s.actors.iter().map(|a| (a.at, a.hp)).collect();
        let tick = s.tick;
        let poses: Vec<_> = play
            .fighters
            .iter()
            .zip(&s.actors)
            .map(|(f, a)| (stance::Moment::of(a, f), f.outline(a, tick)))
            .collect();
        let mut commands = [Command::idle(Beam, Vec2::ZERO); 2];
        for (id, pad) in pads.iter_mut().enumerate() {
            let tether = play.follow(&s.actors, id, pad.action);
            if let Some(t) = tether {
                pad.aim = s.actors[t.target].at;
            }
            let f = &mut play.fighters[id];
            f.tether = tether;
            f.haste = f.haste.saturating_sub(1);
            let rate = if f.haste > 0 { 2 } else { 1 };
            f.blink_cd = f.blink_cd.saturating_sub(rate);
            f.roll_cd = f.roll_cd.saturating_sub(rate);
            if let Some(n) = &mut f.notice {
                n.age += 1;
            }
            if f.notice.is_some_and(|n| n.age > 150) {
                f.notice = None;
            }
            if f.reaching > 0 {
                f.reaching = (f.reaching + 1) % PICKUP_TICKS;
            }
            f.cooldown = f.cooldown.saturating_sub(1);
            let p = s.actors[id];
            if f.roll != 0 {
                f.roll = (f.roll + 1) % 26;
            }
            let enabled = p.hp > 0. && f.doll.is_none() && f.frozen == 0.;
            let aim = (pad.aim - p.at).normalize_or(p.dir);
            if enabled && pad.ring.is_some_and(|n| f.gear.blinks(n)) && f.blink_cd == 0 {
                let dist = p.at.distance(pad.ground).clamp(0.7, 5.2);
                let dir = (pad.ground - p.at).normalize_or(aim);
                for k in (1..=24).rev() {
                    let to = (p.at + dir * (dist * k as f32 / 24.))
                        .clamp(Vec2::splat(-21.), Vec2::splat(21.));
                    if to.distance(p.at) > 0.45
                        && !s.actors.iter().enumerate().any(|(j, b)| {
                            j != id
                                && (b.hp > 0. || play.land.falling(j))
                                && b.at.distance(to) < b.radius() + p.radius()
                        })
                    {
                        s.actors[id].at = to;
                        f.previous_at = to;
                        play.cues.push(Cue::new(CueKind::Blink, id, p.at, to));
                        f.blink_cd = 78;
                        f.roll = 0;
                        f.start_pose = None;
                        f.recovery = 0;
                        f.cancel();
                        break;
                    }
                }
            } else if enabled && pad.roll && f.roll_cd == 0 && f.depth < 1.1 {
                f.roll = 1;
                f.roll_cd = 42;
                f.roll_dir = pad.movement.normalize_or(aim);
                f.cancel();
            }
            if enabled && f.roll == 0 && f.depth < 1.1 {
                let at = s.actors[id].at;
                if pad.pickup
                    && let Some(i) = nearest(&play.items, at)
                {
                    let found = play.items.remove(i);
                    for old in f.gear.equip(found.item) {
                        items::settle(&mut play.items, old, found.at, &s.actors);
                    }
                    f.tell(Deed::Took, found.item);
                    f.reaching = 1;
                    f.cancel();
                    pad.action = None;
                } else if pad.drop
                    && let Some(old) = f.gear.drop_held()
                {
                    items::settle(&mut play.items, old, at + aim * 0.8, &s.actors);
                    f.tell(Deed::Dropped, old);
                    f.cancel();
                    pad.action = None;
                }
                if let Some(old) = pad.pick.and_then(|pick| f.gear.drop_pick(pick)) {
                    items::settle(&mut play.items, old, at + aim * 0.8, &s.actors);
                    f.tell(Deed::Dropped, old);
                    f.cancel();
                    pad.action = None;
                }
                // The step below advances the clock before anyone sees this.
                if pad.quaff {
                    f.quaff(&mut s.actors[id], s.tick + 1);
                } else if let Some(items::Pick::Drink(item)) = pad.pick {
                    f.drink(&mut s.actors[id], item, s.tick + 1);
                }
            }
            if !enabled || f.roll != 0 || f.blink_cd == 78 {
                f.reaching = 0;
                pad.action = None;
                pad.movement = Vec2::ZERO;
                f.cancel();
                s.actors[id].locomotion = Vec2::ZERO;
                if f.doll.is_some() || f.blink_cd == 78 {
                    s.actors[id].velocity = Vec2::ZERO;
                }
            }
            if f.depth > 1.04 {
                if !matches!(f.gesture.action, Some(Action::Cast(_))) {
                    f.gesture = Hand::default();
                }
                if !matches!(pad.action, Some(Action::Cast(_))) {
                    pad.action = None;
                }
            }
            if let Some(act) = pad.action
                && !matches!(act, Action::Cast(_))
            {
                match f.gear.hand_for(act, pad.off) {
                    Some(hand) => pad.off = hand == OFF,
                    None => pad.action = None,
                }
            }
            let h = f.gesture;
            let continuing = h.release == 0 && h.action == pad.action;
            // Commit tools through impact, then allow a spell during the follow-through.
            if h.release == 0 && h.action.is_some_and(Action::tool) && h.age < CHOP_CONTACT + 3 {
                pad.action = h.action;
            } else if !continuing {
                if h.action.is_some_and(Action::tool) && matches!(pad.action, Some(Action::Cast(_)))
                {
                    f.cooldown = 0;
                }
                if f.cooldown > 0 || h.action == Some(Action::Cast(Inferno)) && h.release == 0 {
                    pad.action = None;
                }
            }
            if pad.action.is_some_and(Action::tool) {
                let reach = s
                    .actors
                    .iter()
                    .enumerate()
                    .filter_map(|(other, target)| {
                        let delta = target.at - p.at;
                        let along = delta.dot(aim);
                        let cross = delta.perp_dot(aim).abs();
                        (other != id
                            && target.hp > 0.
                            && along > 0.
                            && cross < target.radius() + 0.14)
                            .then_some(along - target.radius() * 0.81)
                    })
                    .fold(f32::INFINITY, f32::min);
                f.chop_reach = reach.clamp(0.56, 1.39);
                if reach < 1.53 {
                    let approach = pad.movement.dot(aim).max(0.);
                    pad.movement -= aim * approach * ((1.53 - reach) * 3.).clamp(0., 1.);
                }
            }
            if pad.action == Some(Action::Cast(Shield)) && p.velocity.length() >= 0.05 {
                pad.action = None;
            }
            let stance = match pad.action {
                Some(Action::Cast(s)) => Some(s),
                _ => None,
            };
            let steady = pad.action.is_some_and(Action::held);
            let moving = pad.movement.clamp_length_max(1.)
                * (1. - 0.54 * f.depth.min(1.))
                * if steady { 0.55 } else { 1. };
            let spell = stance.unwrap_or(Beam);
            commands[id] = Command {
                movement: moving,
                aim: pad.aim,
                spell,
                pressed: stance.is_some(),
                sprint: pad.sprint && f.depth < 0.6 && !steady,
            };
        }
        self.tick_range(commands[0], Some(commands[1]), Some(pads));
        self.fly();
        self.aftermath(&before);
        let s = &mut self.state;
        let fighters = &mut s.play.as_mut().unwrap().fighters;
        for ((f, a), (was, old)) in fighters.iter_mut().zip(&s.actors).zip(poses) {
            f.settle(was, old, a, s.tick);
        }
    }

    pub(super) fn actions(&mut self, pads: [Pad; 2]) {
        let state = &mut self.state;
        let play = state.play.as_mut().unwrap();
        let mut casts = Vec::new();
        let mut swings = Vec::new();
        let mut shots = Vec::new();
        for (i, pad) in pads.into_iter().enumerate() {
            let f = &mut play.fighters[i];
            let p = &mut state.actors[i];
            let planted = f.gesture.action == Some(Action::Cast(Shield))
                && f.gesture.release == 0
                && pad.action == f.gesture.action;
            if !planted && f.doll.is_none() && f.frozen == 0. && p.hp > 0. && f.roll == 0 {
                p.dir = (pad.aim - p.at).normalize_or(p.dir);
            }
            p.charge = 0.;
            f.draw = 0.;
            f.aim = (pad.aim - p.at).normalize_or(p.dir);
            let request = pad.action;
            let tr = &mut self.triggers[i];
            let hand = &mut f.gesture;
            let cd = &mut f.cooldown;
            let live = hand.action.is_some() && hand.release == 0;
            let mut cmd = Command::idle(Beam, pad.aim);
            cmd.pressed = true;
            let mut start = request != hand.action || !live || pad.off != hand.off;
            if live && start && hand.action == Some(Action::Cast(Inferno)) {
                cmd.spell = Inferno;
                casts.push((
                    i,
                    cmd,
                    (hand.age as f32 / CHARGE_TICKS as f32).min(1.),
                    0,
                    hand.power,
                ));
                *cd = 11;
            }
            if live
                && request.is_none()
                && hand.action == Some(Action::Bow)
                && hand.age >= arrow::NOCK
            {
                shots.push((i, pad.aim, arrow::draw(hand.age)));
                hand.loosed = true;
                *cd = 14;
            }
            let pending = live
                && hand
                    .action
                    .is_some_and(|a| hand.age < a.delay() && !a.channel());
            if request.is_none() && !pending || start && *cd > 0 && !pending {
                hand.release = hand.release.saturating_add(1);
                if hand.release > 16 {
                    *hand = Hand::default()
                }
                *tr = Trigger::default();
                continue;
            }
            let action = if pending {
                start = false;
                hand.action.unwrap()
            } else {
                request.unwrap()
            };
            if !start
                && *cd == 0
                && matches!(
                    action,
                    Action::Cast(Orb | Spark | Lance)
                        | Action::Sword
                        | Action::Knife
                        | Action::Pick
                        | Action::Axe
                        | Action::Punch
                        | Action::Staff
                        | Action::Wand
                )
            {
                start = true
            }
            if start {
                let repeat = hand.action == request && hand.off == pad.off;
                *hand = Hand {
                    action: Some(action),
                    off: pad.off,
                    step: if repeat { hand.step ^ 1 } else { 0 },
                    power: pad.power.clamp(1, MAX_STACK),
                    ..Default::default()
                };
                *tr = Trigger::default();
                *cd = action.interval();
            }
            hand.age += 1;
            let age = hand.age;
            if let Action::Cast(spell) = action {
                p.casting = spell;
                p.pose = 1.;
                if spell == Inferno {
                    p.charge = (age as f32 / CHARGE_TICKS as f32).min(1.);
                    continue;
                }
                if age == action.delay()
                    || age > action.delay() && action.channel() && spell != Shield
                {
                    cmd.spell = spell;
                    if matches!(spell, Wall | Strike | Vortex) {
                        cmd.aim = pad.ground
                    }
                    tr.ticks += 1;
                    tr.active = Some(spell);
                    casts.push((i, cmd, 0., action.lead(), hand.power));
                }
            } else if action == Action::Bow {
                f.draw = arrow::draw(age);
            } else if age == action.delay() && action != Action::Block {
                swings.push((i, *hand))
            }
        }
        casts.sort_by_key(|(_, c, ..)| !matches!(c.spell, Shield | Wall | Dome));
        for (i, c, charge, hand, stack) in casts {
            let p = self.state.actors[i];
            if c.spell != Shield {
                self.state.actors[i].dir = (c.aim - p.at).normalize_or(p.dir);
            }
            self.cast(i, c, charge, hand, stack);
            self.state.actors[i].dir = p.dir;
        }
        for (id, hand) in swings {
            self.swing(id, hand)
        }
        for (id, aim, draw) in shots {
            let from = self.state.actors[id].at;
            arrow::loose(self.state.play.as_mut().unwrap(), id, from, aim, draw);
        }
    }

    fn swing(&mut self, id: usize, hand: Hand) {
        let Some(a) = hand.action else { return };
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut p = s.actors[id];
        if depth(p.at) > 1.04 {
            return;
        }
        p.dir = play.fighters[id].aim;
        let hit = a.melee(hand.step);
        let range = hit.range;
        let tier = play.fighters[id]
            .gear
            .item(if hand.off { OFF } else { MAIN })
            .map_or(1, |item| item.tier);
        let scale = if a == Action::Punch {
            1.
        } else {
            items::tier_damage(tier)
        };
        let mut cue = Cue::new(CueKind::Slash(a), id, p.at, p.at + p.dir * range);
        cue.hand = hand.lead();
        cue.height = f32::from(hand.step);
        if !a.tool() {
            play.cues.push(cue);
        }
        let mut targets: Vec<_> = s
            .actors
            .iter()
            .enumerate()
            .filter_map(|(j, b)| {
                let diff = b.at - p.at;
                (id != j
                    && b.hp > 0.
                    && diff.length() <= range + b.radius() * 0.62
                    && diff.dot(p.dir) > diff.length() * hit.cos)
                    .then_some((j, diff.length()))
            })
            .collect();
        targets.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (j, dist) in targets {
            let d = (s.actors[j].at - p.at).normalize_or(p.dir);
            if s.effects.iter().any(|w| {
                matches!(w.kind, Ward(_))
                    && w.owner != id
                    && ward_hit(p.at, d, *w).is_some_and(|(t, _)| t < dist)
            }) {
                continue;
            }
            if s.actors[j].kind != Body::Person {
                let hp = s.actors[j].hp;
                play.land.hit(&mut s.actors, j, a, d, 36. * scale);
                if s.actors[j].hp < hp {
                    cue.end = s.actors[j].at - d * s.actors[j].radius() * 0.81;
                    play.cues.push(cue);
                }
                break;
            }
            if a != Action::Knife && play.fighters[j].evading() {
                continue;
            }
            if play.fighters[j].guards(&s.actors[j], p.at) {
                let q = &mut s.actors[j];
                let contact = q.at - d * 0.45;
                q.velocity += d * hit.push * 0.4;
                play.cues.push(Cue::new(CueKind::Block, j, contact, p.at));
                break;
            }
            wound(
                &mut s.actors[j],
                &play.fighters[j],
                hit.damage * scale,
                d * hit.push,
            );
            if !hit.sweep {
                break;
            }
        }
    }

    fn aftermath(&mut self, before: &[(Vec2, f32)]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        play.land.step(&mut s.actors, &s.effects, s.tick);
        let source = s.effects.iter().find_map(|v| match v.kind {
            Hit(Strike) if v.struck.is_none() && v.age == 0. && depth(v.a) > 0. => {
                Some((v.a, v.might()))
            }
            Wave(Burst) if s.tick - v.born == BURST_TICKS && depth(v.a) > 0. => {
                Some((v.a, v.might()))
            }
            Ray(Chain) if v.struck.is_none() && depth(v.b) > 0. => Some((v.b, v.might())),
            _ => None,
        });
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let p = &mut s.actors[id];
            // Save the last collision sample before ragdoll physics moves the body.
            f.previous_at = p.at;
            let (prev, hp) = before[id];
            let depth = depth(p.at);
            if (depth > 0.) != (f.depth > 0.)
                || depth > 0. && p.speed > 0.1 && s.tick.is_multiple_of(16)
            {
                play.cues.push(Cue::new(CueKind::Splash, id, p.at, prev));
            }
            f.depth = depth;
            f.wet = (f.wet - DT).max(0.);
            if f.frozen > 0. {
                if f.ice_pose.is_none() && f.doll.is_none() {
                    f.ice_pose = Some(f.joints(p, s.tick).map(|q| q - pos(p.at, 0.)));
                    f.roll = 0;
                }
                f.frozen = (f.frozen - DT).max(0.);
                if f.frozen == 0. {
                    play.cues.push(Cue::new(CueKind::Thaw, id, p.at, p.at));
                }
            }
            if f.frozen == 0.
                && let Some(pose) = f.ice_pose.take()
                && f.doll.is_none()
            {
                f.start_pose = Some(pose.map(|q| q + pos(p.at, 0.)));
                (f.recovery, f.rising) = (18, 18);
            }
            f.conduct = f.conduct.saturating_sub(1);
            f.dry = f.dry.saturating_sub(1);
            if f.depth > 0. && f.dry == 0 {
                f.wet = 5.;
                p.heat = 0.;
            }
            if f.wet > 0.
                && prev.distance_squared(p.at) > 0.000001
                && s.effects.iter().any(|w| {
                    if !matches!(w.kind, Ward(_)) {
                        return false;
                    }
                    let d = (p.at - prev).normalize_or_zero();
                    [(prev, d), (p.at, -d)].into_iter().any(|(a, dir)| {
                        ward_hit(a, dir, *w).is_some_and(|(t, _)| t <= prev.distance(p.at))
                    })
                })
            {
                play.cues.push(Cue::new(CueKind::Dry, id, p.at, p.at));
                f.wet = 0.;
                f.dry = 30;
            }
            if f.wet > 0. && f.depth < 1.1 && (s.tick + id as u32 * 3).is_multiple_of(5) {
                let k = (s.tick / 5) as usize + id * 87;
                if crate::draw::rand(k + 4) < f.dampness() {
                    let j = f.joints(p, s.tick);
                    let side = (j[14] - j[8]).normalize_or(Vec3::X);
                    let (arm, leg, out) = if k.is_multiple_of(2) {
                        (9, 5, -side)
                    } else {
                        (15, 11, side)
                    };
                    let root = match k % 5 {
                        0 | 2 => j[arm].lerp(j[arm + 1], 0.8) + out * 0.05,
                        1 | 4 => j[leg].lerp(j[leg + 1], 0.55) + out * 0.12,
                        _ => j[arm - 1] + out * 0.11,
                    };
                    if root.y > 0.1 {
                        let velocity = (p.velocity + p.locomotion) * 0.43 + out.xz() * 0.34;
                        let mut drip = Cue::new(CueKind::Drip, id, root.xz(), velocity);
                        drip.height = root.y;
                        play.cues.push(drip);
                    }
                }
            }
            if let Some((at, might)) = source
                && f.depth > 0.
                && p.hp > 0.
                && f.conduct == 0
                && !s
                    .effects
                    .iter()
                    .any(|w| matches!(w.kind, Ward(Dome | Shield)) && w.roof(p.at).is_some())
            {
                p.hp = (p.hp - 18. * might).max(0.);
                p.shock = 0.34;
                p.flinch = 0.15;
                f.conduct = 26;
                play.cues.push(Cue::new(CueKind::Shock, id, p.at, at));
            }
            let delta = hp - p.hp;
            if delta > 0.0001 {
                let height = f.joints(p, s.tick)[4].y.max(0.05) + 0.29;
                if let Some(last) = play
                    .cues
                    .iter_mut()
                    .rev()
                    .find(|c| matches!(c.kind, CueKind::Hit) && c.owner == id && c.age < 48)
                {
                    last.amount += delta;
                    last.at = p.at;
                    last.height += (height - last.height) * 0.24;
                    last.age = 0;
                    if delta >= 3. {
                        last.impact_age = 0;
                    }
                } else {
                    let mut cue = Cue::new(CueKind::Hit, id, p.at, prev);
                    cue.amount = delta;
                    cue.shown = delta.min(1.);
                    cue.height = height;
                    play.cues.push(cue);
                }
            }
            if (p.hp <= 0. || f.impulse != Vec3::ZERO) && f.doll.is_none() {
                let initial = f.joints(p, s.tick);
                let physics = self
                    .physics
                    .get_or_insert_with(|| Box::new(doll::Physics::new(&s.actors)));
                f.doll = Some(physics.fall(
                    id,
                    initial,
                    pos(
                        (s.actors[id].locomotion + s.actors[id].velocity).clamp_length_max(8.),
                        0.,
                    ),
                ));
                f.down_ticks = 0;
                f.roll = 0;
                f.start_pose = None;
                f.ice_pose = None;
                f.recovery = 0;
                f.cancel();
            }
        }
        if let Some(physics) = &mut self.physics {
            physics.step(&s.actors, &mut play.fighters);
        }
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let p = &mut s.actors[id];
            if let Some(doll) = &f.doll {
                p.at = doll.joints[0].xz();
                p.velocity = Vec2::ZERO;
                p.locomotion = Vec2::ZERO;
                p.charge = 0.;
                f.down_ticks += 1;
                if p.hp > 0.
                    && f.frozen == 0.
                    && (before[id].1 <= 0.
                        || f.down_ticks >= 44 && (doll.joints[0].y < 0.42 || doll.resting()))
                {
                    f.start_pose = Some(doll.joints);
                    (f.recovery, f.rising) = (RISE_TICKS, RISE_TICKS);
                    self.physics.as_mut().unwrap().remove(id);
                    f.doll = None;
                }
            } else if f.recovery > 0 {
                f.recovery -= 1;
                if f.recovery == 0 {
                    f.start_pose = None
                }
            }
        }
    }
}

impl Action {
    pub(crate) fn lead(self) -> usize {
        usize::from(matches!(
            self,
            Self::Cast(Spark | Push | Chain | Strike | Lance)
                | Self::Knife
                | Self::Sword
                | Self::Axe
                | Self::Pick
                | Self::Punch
                | Self::Staff
                | Self::Wand
                | Self::Bow
        ))
    }
    fn melee(self, step: u8) -> Melee {
        let (range, cos, damage, push, sweep) = match (self, step) {
            (Self::Knife, 0) => (1.2, 0.72, 14., 0.6, false),
            (Self::Knife, _) => (1.07, 0.35, 14., 0.6, false),
            (Self::Sword, _) => (1.68, 0.25, 24., 2.3, true),
            (Self::Staff, _) => (1.95, 0.3, 18., 4.2, true),
            (Self::Wand, _) => (1.15, 0.7, 8., 1., false),
            (Self::Punch, _) => (1.05, 0.7, 5., 1.3, false),
            _ => (1.48, 0.86, 19., 2.3, false),
        };
        Melee {
            range,
            cos,
            damage,
            push,
            sweep,
        }
    }
    /// Damage of one melee hit at tier 1. Spells, bows and shields have none.
    pub fn damage(self) -> Option<f32> {
        (!matches!(self, Self::Cast(_) | Self::Bow | Self::Block)).then(|| self.melee(0).damage)
    }
    pub(crate) fn tool(self) -> bool {
        matches!(self, Self::Axe | Self::Pick)
    }
    pub fn two_handed(self) -> bool {
        self.tool()
            || matches!(self, Self::Staff | Self::Bow)
            || matches!(self, Self::Cast(s) if s.braced())
    }
    pub fn channel(self) -> bool {
        matches!(
            self,
            Self::Cast(Beam | Chain | Link | Ice | Fire | Shield | Inferno) | Self::Block
        )
    }
    fn interval(self) -> u32 {
        match self {
            Self::Cast(Orb) => ORB_INTERVAL,
            Self::Cast(Spark | Lance) => 20,
            Self::Cast(_) if self.channel() => 0,
            Self::Cast(_) => 17,
            Self::Knife => 11,
            Self::Sword => 20,
            Self::Punch => 15,
            Self::Wand => 16,
            Self::Staff => 32,
            Self::Bow | Self::Block => 0,
            _ => CHOP_PERIOD,
        }
    }
    pub(crate) fn delay(self) -> u32 {
        match self {
            Self::Cast(Shield) => 1,
            Self::Cast(_) if self.channel() => 7,
            Self::Cast(_) => 4,
            Self::Knife => 3,
            Self::Axe | Self::Pick => CHOP_CONTACT,
            Self::Bow => arrow::NOCK,
            Self::Block => 1,
            Self::Punch => 4,
            Self::Staff => 10,
            _ => 6,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heal(aim: Vec2) -> Pad {
        Pad {
            aim,
            ground: aim,
            action: Some(Action::Cast(Link)),
            ..Default::default()
        }
    }
    fn run(s: &mut Server, pad: Pad, n: usize) {
        for _ in 0..n {
            s.play_step([pad, Pad::default()]);
        }
    }
    fn tether(s: &Server) -> Option<Tether> {
        s.state.play.as_ref().unwrap().fighters[0].tether
    }
    fn heal_ray(s: &Server) -> Option<Effect> {
        let fx = &s.state.effects;
        fx.iter().copied().find(|v| v.kind == Ray(Link))
    }

    #[test]
    fn held_heal_passes_other_keepers_but_not_solid_things() {
        let mut s = Server::grounds(35);
        let aim = s.state.actors[2].at;
        run(&mut s, heal(aim), 24);
        let state = &mut s.state;
        let between = state.actors[0].at.lerp(aim, 0.5);
        state.actors[1].at = between;
        run(&mut s, heal(aim), 4);
        assert_eq!(heal_ray(&s).unwrap().direct, Some(2));
        // The same obstruction as a post stops the healing, then the lock.
        s.state.actors[1].kind = Body::Post;
        run(&mut s, heal(aim), 10);
        assert_ne!(heal_ray(&s).unwrap().direct, Some(2));
        assert!(tether(&s).is_some());
        run(&mut s, heal(aim), 16);
        assert!(tether(&s).is_none());
    }
    #[test]
    fn held_heal_lets_go_when_interrupted_or_the_target_falls_or_leaves() {
        for case in 0..3 {
            let mut s = Server::grounds(35);
            let aim = s.state.actors[2].at;
            let held = heal(aim);
            run(&mut s, held, 24);
            let away = heal(-aim);
            match case {
                0 => run(&mut s, Pad { roll: true, ..away }, 2),
                1 => {
                    s.state.actors[2].hp = 0.;
                    run(&mut s, away, 1)
                }
                _ => {
                    s.state.actors[2].at = aim.normalize() * 20.;
                    run(&mut s, away, 22)
                }
            }
            assert_ne!(tether(&s).map(|t| t.target), Some(2), "case {case}");
        }
    }

    const FORMS: [Spell; 21] = [
        Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Strike, Burst, Shield, Wall, Dome, Link,
        Revive, Mend, Push, Vortex, Gust, Ice, Lance, Flash,
    ];
    /// Cast at Keeper 1, standing at `at`, with everyone and everything else far away.
    /// Returns the change in health and the top speed or chill it causes.
    fn trial(spell: Spell, power: u8, at: Vec2, down: bool) -> [f32; 2] {
        let mut s = Server::grounds(35);
        for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
            a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
            if a.kind != Body::Person {
                a.hp = 0.;
            }
        }
        let heals = matches!(spell, Link | Mend);
        let target = &mut s.state.actors[1];
        target.at = at;
        target.hp = if down {
            0.
        } else if heals {
            1.
        } else {
            1000.
        };
        let start = target.hp;
        let aim = if matches!(spell, Strike | Vortex | Inferno) {
            vec2(4., 0.)
        } else {
            vec2(10., 0.)
        };
        let held = Action::Cast(spell).channel();
        let mut strongest = 0_f32;
        let mut last = at;
        for t in 0..75 {
            let on = if held { t < 60 } else { t == 0 };
            let pad = Pad {
                aim,
                ground: aim,
                power,
                action: on.then_some(Action::Cast(spell)),
                ..Default::default()
            };
            s.play_step([pad, Pad::default()]);
            let a = &s.state.actors[1];
            let doll = s.state.play.as_ref().unwrap().fighters[1].doll.is_some();
            strongest = strongest.max(match spell {
                Ice | Flash => a.chill,
                // Launch speed: how far a ragdoll then tumbles is not repeatable enough.
                _ => a.at.distance(last) / DT + if doll { 0.01 } else { 0. },
            });
            last = a.at;
        }
        [(s.state.actors[1].hp - start).abs(), strongest]
    }
    /// How far from the line, centre or caster the form still takes effect.
    fn reach(spell: Spell, power: u8) -> f32 {
        let radial = matches!(spell, Nova | Burst | Mend | Revive | Gust | Flash);
        // Casts leave from one hand, so a line needs both sides measured.
        let side = |sign: f32| {
            let mut best = 0.;
            let wide = radial || matches!(spell, Strike | Vortex | Inferno);
            let step = if wide { 0.05 } else { 0.02 };
            // Far enough to see the edge of a Nova with three runes.
            for i in 1..if radial { 240 } else { 150 } {
                let d = i as f32 * step;
                let at = if radial {
                    vec2(0.7 + d, 0.)
                } else if matches!(spell, Strike | Vortex | Inferno) {
                    vec2(4., d * sign)
                } else {
                    vec2(3., d * sign)
                };
                let [health, push] = trial(spell, power, at, spell == Revive);
                // A fallen Keeper always moves, so only its health counts.
                if health > 0.0001 || spell != Revive && push > 0.0001 {
                    best = if radial { 0.7 + d } else { d };
                }
            }
            best
        };
        if radial {
            side(1.)
        } else {
            side(1.) + side(-1.)
        }
    }
    #[test]
    fn strong_shots_leave_the_hand_past_bodies_beside_the_caster() {
        for spell in [Spark, Inferno, Orb, Lance] {
            for power in 1..=3 {
                for beside in [vec2(0., 1.35), vec2(-1., 0.9), vec2(0.4, -1.4)] {
                    let mut s = Server::grounds(35);
                    for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
                        a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
                    }
                    s.state.actors[1].at = beside;
                    let mut far = 0_f32;
                    for t in 0..60 {
                        let pad = Pad {
                            aim: vec2(10., 0.),
                            ground: vec2(10., 0.),
                            power,
                            action: (t == 0).then_some(Action::Cast(spell)),
                            ..Default::default()
                        };
                        s.play_step([pad, Pad::default()]);
                        for v in s.state.effects.iter().filter(|v| v.kind == Shot(spell)) {
                            far = far.max(v.flight);
                        }
                    }
                    assert!(far > 5., "{spell:?} {power} {beside}: {far}");
                }
            }
        }
    }
    #[test]
    fn strong_rays_open_up_past_bodies_beside_the_caster() {
        for spell in [Beam, Ice, Push] {
            for power in 1..=3 {
                for beside in [vec2(0., 1.35), vec2(-1., 0.9), vec2(0.2, -1.4)] {
                    let mut s = Server::grounds(35);
                    for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
                        a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
                    }
                    s.state.actors[1].at = beside;
                    let pad = Pad {
                        aim: vec2(10., 0.),
                        ground: vec2(10., 0.),
                        power,
                        action: Some(Action::Cast(spell)),
                        ..Default::default()
                    };
                    run(&mut s, pad, 30);
                    let a = s.state.actors[1];
                    let moved = a.at.distance(beside);
                    assert!(
                        a.hp == 100. && a.chill == 0. && moved < 0.01,
                        "{spell:?} {power} {beside}: {a:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn raising_a_ward_leaves_trees_standing() {
        for spell in [Shield, Wall, Dome] {
            for power in 1..=3 {
                let mut s = Server::grounds(35);
                let tree = s
                    .state
                    .actors
                    .iter()
                    .position(|a| a.kind == Body::Post)
                    .unwrap();
                // Put the ward's edge through the trunk.
                let edge = match spell {
                    Shield => GUARD_REACH * size(power),
                    Dome => 2.55 * size(power),
                    _ => 4.,
                };
                s.state.actors[tree].at = s.state.actors[0].at + Vec2::X * edge;
                let ground = s.state.actors[tree].at;
                let pad = Pad {
                    aim: ground,
                    ground,
                    power,
                    action: Some(Action::Cast(spell)),
                    ..Default::default()
                };
                let mut raised = false;
                for _ in 0..90 {
                    s.play_step([pad, Pad::default()]);
                    raised |= s.state.effects.iter().any(|v| v.kind == Ward(spell));
                }
                assert!(raised);
                assert_eq!(s.state.actors[tree].hp, 100., "{spell:?} {power}");
            }
        }
    }
    #[test]
    fn a_burning_body_remembers_the_power_of_its_fire() {
        for spell in [Fire, Spark, Inferno] {
            for power in 1..=3 {
                let mut s = Server::grounds(35);
                let aim = s.state.actors[1].at;
                let mut seen = false;
                for t in 0..140 {
                    let pad = Pad {
                        aim,
                        ground: aim,
                        power,
                        action: (t < 20).then_some(Action::Cast(spell)),
                        ..Default::default()
                    };
                    s.play_step([pad, Pad::default()]);
                    let a = &s.state.actors[1];
                    seen |= a.heat > 0.;
                    assert_eq!(a.heat_power, if a.heat > 0. { power } else { 0 });
                }
                assert!(seen && s.state.actors[1].heat == 0., "{spell:?} {power}");
            }
        }
    }
    #[test]
    fn stacked_runes_strengthen_and_widen_every_form() {
        for spell in FORMS {
            if matches!(spell, Shield | Wall | Dome) {
                let ward = [1, 2, 3].map(|power| {
                    let mut s = Server::grounds(35);
                    let pad = Pad {
                        aim: vec2(3., 0.),
                        ground: vec2(3., 0.),
                        power,
                        action: Some(Action::Cast(spell)),
                        ..Default::default()
                    };
                    run(&mut s, pad, 6);
                    let mut fx = s.state.effects.iter();
                    *fx.find(|v| v.kind == Ward(spell)).unwrap()
                });
                for i in 0..3 {
                    assert!((ward[i].radius() / ward[0].radius() - SIZE[i]).abs() < 0.001);
                    if spell != Shield {
                        assert!((ward[i].life / ward[0].life - MIGHT[i]).abs() < 0.001);
                    }
                }
                continue;
            }
            let near = if spell == Strike {
                vec2(4., 0.)
            } else if matches!(spell, Vortex | Inferno) {
                vec2(4., 0.6)
            } else {
                vec2(3., 0.)
            };
            let effect = [1, 2, 3].map(|p| trial(spell, p, near, spell == Revive));
            let reach = [1, 2, 3].map(|p| reach(spell, p));
            println!("{spell:?} {effect:?} {reach:?}");
            let value = |i: usize| match spell {
                Push | Vortex | Gust | Ice | Flash => effect[i][1],
                _ => effect[i][0],
            };
            assert!(value(1) > value(0) * 1.1, "{spell:?} {effect:?}");
            assert!(value(2) > value(1) * 1.05, "{spell:?} {effect:?}");
            for i in 1..3 {
                let ratio = reach[i] / reach[0];
                assert!((ratio / SIZE[i] - 1.).abs() < 0.13, "{spell:?} {reach:?}");
            }
        }
    }
    #[test]
    fn a_strong_guard_returns_shots_with_its_own_power() {
        let mut s = Server::grounds(35);
        let aim = s.state.actors[1].at;
        for t in 0..16 {
            let shot = Pad {
                aim,
                action: (t == 2).then_some(Action::Cast(Orb)),
                ..Default::default()
            };
            let guard = Pad {
                action: Some(Action::Cast(Shield)),
                power: 3,
                ..Default::default()
            };
            s.play_step([shot, guard]);
        }
        let hp = s.state.actors[0].hp;
        assert!((hp - (100. - 9. * MIGHT[2])).abs() < 0.01, "{hp}");
    }
    /// Player at the origin facing Keeper 1, `gap` away, with nothing else near.
    fn duel(gap: f32, gear: &[&str]) -> Server {
        let mut s = Server::grounds(35);
        for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
            a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
        }
        s.state.actors[1].at = Vec2::X * gap;
        s.state.play.as_mut().unwrap().fighters[1].gear = Gear::default();
        for id in gear {
            s.equip(0, id);
        }
        s
    }
    fn act(action: Action) -> Pad {
        Pad {
            aim: Vec2::X * 5.,
            ground: Vec2::X * 5.,
            action: Some(action),
            ..Default::default()
        }
    }
    fn hurt(s: &Server) -> f32 {
        100. - s.state.actors[1].hp
    }
    fn fighter(s: &Server) -> &Fighter {
        &s.state.play.as_ref().unwrap().fighters[0]
    }

    #[test]
    fn bow_draw_sets_speed_and_damage_and_arrows_hit_keepers() {
        let mut last = (0., 0.);
        for hold in [14, 24, 60] {
            let mut s = duel(5., &["C01", "D01"]);
            run(&mut s, act(Action::Bow), hold);
            assert!(s.state.play.as_ref().unwrap().arrows.is_empty());
            let draw = fighter(&s).draw;
            run(
                &mut s,
                Pad {
                    action: None,
                    ..act(Action::Bow)
                },
                1,
            );
            let speed = s.state.play.as_ref().unwrap().arrows[0].velocity.length();
            assert_eq!(fighter(&s).draw, 0.);
            run(&mut s, Pad::default(), 60);
            assert!(speed > last.0 && hurt(&s) > last.1, "{hold} {draw} {speed}");
            last = (speed, hurt(&s));
        }
        assert!((last.1 - 28.).abs() < 0.01);
        // Better bows and heads hit harder; armor softens it a little.
        let shot = |gear: &[&str], armor: &[&str]| {
            let mut s = duel(5., gear);
            for id in armor {
                s.equip(1, id);
            }
            run(&mut s, act(Action::Bow), 60);
            run(
                &mut s,
                Pad {
                    action: None,
                    ..act(Action::Bow)
                },
                60,
            );
            hurt(&s)
        };
        assert!(shot(&["C03", "D05"], &[]) > last.1 * 1.5);
        let armored = shot(&["C01", "D01"], &["J05", "K05", "L05"]);
        assert!(armored < last.1 && armored > last.1 * 0.66);
    }
    #[test]
    fn arrows_fall_and_stick_in_ground_trees_and_rocks() {
        for (kind, x) in [(None, 0.), (Some(Body::Post), 5.), (Some(Body::Rock), 5.)] {
            let mut s = duel(-9., &["C01", "D02"]);
            let id = 6;
            if let Some(kind) = kind {
                s.state.actors[id].kind = kind;
                s.state.actors[id].at = Vec2::X * x;
            }
            run(&mut s, act(Action::Bow), 60);
            run(
                &mut s,
                Pad {
                    action: None,
                    ..act(Action::Bow)
                },
                1,
            );
            let rise = |s: &Server| s.state.play.as_ref().unwrap().arrows[0].velocity.y;
            let first = rise(&s);
            run(&mut s, Pad::default(), 6);
            assert!(rise(&s) < first - 0.9);
            run(&mut s, Pad::default(), 90);
            let arrow = s.state.play.as_ref().unwrap().arrows[0];
            match kind {
                None => {
                    assert_eq!(arrow.rest, Some(arrow::Rest::Ground));
                    assert!(arrow.at.y < 0.05 && arrow.at.x > 5., "{arrow:?}");
                }
                Some(_) => {
                    assert_eq!(arrow.rest, Some(arrow::Rest::Body(id)));
                    // The trunk is thinner than the circle Keepers walk around.
                    let r = if kind == Some(Body::Post) { 0.27 } else { 0.91 };
                    assert!((x - arrow.at.x - r).abs() < 0.12, "{arrow:?}");
                }
            }
            run(&mut s, Pad::default(), 30);
            assert_eq!(s.state.play.as_ref().unwrap().arrows[0].at, arrow.at);
        }
    }
    #[test]
    fn roll_swap_knockdown_and_missing_arrows_cancel_a_draw() {
        let idle = Pad::default();
        for case in 0..4 {
            let mut s = duel(5., if case == 3 { &["C01"] } else { &["C01", "D01"] });
            let hold = act(Action::Bow);
            run(&mut s, hold, 30);
            assert_eq!(fighter(&s).draw > 0., case != 3);
            match case {
                0 => run(&mut s, Pad { roll: true, ..hold }, 1),
                1 => {
                    let item = Loose {
                        item: 0,
                        at: Vec2::ZERO,
                    };
                    s.state.play.as_mut().unwrap().items.push(item);
                    run(
                        &mut s,
                        Pad {
                            pickup: true,
                            ..hold
                        },
                        1,
                    );
                }
                2 => {
                    s.state.play.as_mut().unwrap().fighters[0].impulse = Vec3::X * 200.;
                    run(&mut s, hold, 1);
                }
                _ => {}
            }
            run(&mut s, idle, 30);
            assert_eq!(fighter(&s).draw, 0.);
            assert!(s.state.play.as_ref().unwrap().arrows.is_empty(), "{case}");
            assert_eq!(hurt(&s), 0.);
        }
    }
    #[test]
    fn knives_alternate_thrust_and_slash_in_either_hand() {
        for (gear, off, lead) in [
            (&["B01"][..], false, 1),
            (&["A01", "B01"][..], true, 0),
            (&["B01", "B01"][..], false, 1),
            (&["B01", "B01"][..], true, 0),
        ] {
            let mut s = duel(1.3, gear);
            let stab = Pad {
                off,
                ..act(Action::Knife)
            };
            run(&mut s, stab, 4);
            assert_eq!(hurt(&s), 14.);
            assert_eq!(
                (fighter(&s).gesture.lead(), fighter(&s).gesture.step),
                (lead, 0)
            );
            s.state.actors[1].at = Vec2::X * 1.2;
            run(&mut s, stab, 11);
            assert_eq!(hurt(&s), 28.);
            assert_eq!(
                (fighter(&s).gesture.lead(), fighter(&s).gesture.step),
                (lead, 1)
            );
            run(&mut s, stab, 9);
            assert_eq!(fighter(&s).gesture.step, 0);
        }
    }
    #[test]
    fn melee_follows_the_equipped_item_and_its_tier() {
        for (gear, action, damage) in [
            (&[][..], Action::Punch, 5.),
            (&["A01"][..], Action::Sword, 24.),
            (&["A05"][..], Action::Sword, 24. * 1.6),
            (&["E01"][..], Action::Staff, 18.),
            (&["F01"][..], Action::Wand, 8.),
            (&["I01"][..], Action::Axe, 19.),
        ] {
            let mut s = duel(1.2, gear);
            assert_eq!(fighter(&s).gear.action(0), Some(action));
            run(&mut s, act(action), 1);
            run(&mut s, Pad::default(), 24);
            assert!((hurt(&s) - damage).abs() < 0.001, "{action:?} {}", hurt(&s));
            // The simulation refuses a weapon nobody holds.
            let mut s = duel(1.2, &[]);
            run(&mut s, act(action), 24);
            assert_eq!(hurt(&s) > 0., action == Action::Punch);
        }
    }
    #[test]
    fn a_shield_blocks_the_front_only() {
        for facing in [Vec2::NEG_X, Vec2::X] {
            for attack in [Action::Sword, Action::Bow, Action::Cast(Orb)] {
                let bow = attack == Action::Bow;
                let gear: &[&str] = if bow { &["C01", "D01"] } else { &["A01"] };
                let mut s = duel(if bow { 5. } else { 1.4 }, gear);
                s.equip(1, "H02");
                let mut guard = act(Action::Block);
                guard.aim = s.state.actors[1].at + facing * 5.;
                for t in 0..90 {
                    let on = t > 6 && if bow { t < 50 } else { t < 10 };
                    let mut pad = act(attack);
                    pad.action = on.then_some(attack);
                    s.play_step([pad, guard]);
                }
                let full = match attack {
                    Action::Cast(_) => 9.,
                    Action::Sword => 24.,
                    _ => hurt(&s).max(20.),
                };
                let expected = match (facing == Vec2::NEG_X, attack) {
                    (true, Action::Cast(_)) => full * (1. - BLOCK_SPELL),
                    (true, _) => 0.,
                    _ => full,
                };
                assert!((hurt(&s) - expected).abs() < 0.01, "{attack:?} {facing}");
            }
        }
    }
    #[test]
    fn every_item_can_be_reached_and_taken_on_any_seed() {
        for seed in [0, 7, 35, 36, 99, 1234] {
            let s = Server::grounds(seed);
            let play = s.state.play.as_ref().unwrap();
            assert_eq!(play.items.len(), items::ITEMS.len());
            assert!(fighter(&s).gear == Gear::default());
            for l in &play.items {
                assert!(items::clear(l.at, &s.state.actors), "{seed} {l:?}");
                // Standing room at the item itself, clear of trunks and stone.
                assert!(
                    s.state.actors.iter().skip(1).all(|a| {
                        a.at.distance(l.at) >= a.radius() + s.state.actors[0].radius()
                    })
                );
            }
        }
        let mut s = Server::grounds(35);
        for (n, l) in items::layout().into_iter().enumerate() {
            s.state.actors[0].at = l.at;
            run(
                &mut s,
                Pad {
                    pickup: true,
                    ..Default::default()
                },
                1,
            );
            let play = s.state.play.as_ref().unwrap();
            let gear = &play.fighters[0].gear;
            let worn = gear.worn.contains(&Some(l.item));
            assert!(worn || gear.count(l.item) == 1, "{n} {l:?}");
            for (i, a) in play.items.iter().enumerate() {
                assert!(
                    play.items[..i]
                        .iter()
                        .all(|b| b.at.distance(a.at) >= items::ITEM_GAP)
                );
            }
        }
    }
    #[test]
    fn swaps_drops_and_potions() {
        let mut s = duel(9., &["A01", "H01"]);
        let ground = |s: &Server, id: &str| {
            let item = items::index(id).unwrap();
            let play = s.state.play.as_ref().unwrap();
            play.items.iter().filter(|l| l.item == item).count()
        };
        s.state.play.as_mut().unwrap().items.clear();
        let bow = Loose {
            item: items::index("C02").unwrap(),
            at: Vec2::X * 0.5,
        };
        s.state.play.as_mut().unwrap().items.push(bow);
        run(
            &mut s,
            Pad {
                pickup: true,
                ..Default::default()
            },
            1,
        );
        assert!(fighter(&s).gear.two_handed() && fighter(&s).reaching > 0);
        assert_eq!(fighter(&s).notice.unwrap().item, bow.item);
        assert_eq!(
            [ground(&s, "A01"), ground(&s, "H01"), ground(&s, "C02")],
            [1, 1, 0]
        );
        run(
            &mut s,
            Pad {
                drop: true,
                ..Default::default()
            },
            1,
        );
        assert_eq!(fighter(&s).gear, Gear::default());
        assert_eq!(ground(&s, "C02"), 1);

        for id in ["T01", "T02"] {
            s.equip(0, id);
        }
        s.state.actors[0].hp = 30.;
        s.state.play.as_mut().unwrap().fighters[0].blink_cd = 70;
        let sip = Pad {
            quaff: true,
            ..Default::default()
        };
        run(&mut s, sip, 1);
        assert_eq!(s.state.actors[0].hp, 30. + POTION_HEAL);
        assert_eq!(fighter(&s).haste, 0);
        run(&mut s, sip, 1);
        assert!(fighter(&s).haste > 0 && fighter(&s).blink_cd == 0);
        assert!(fighter(&s).gear.pack.is_empty());
        run(&mut s, sip, 1);
        assert_eq!(s.state.actors[0].hp, 30. + POTION_HEAL);
    }

    #[test]
    fn chosen_items_are_dropped_or_drunk() {
        use items::{CHEST, FEET, MAIN, Pick};
        let index = |id: &str| items::index(id).unwrap();
        let mut s = duel(9., &["C01", "D01", "K03", "R01", "R01", "T01", "T02"]);
        s.state.play.as_mut().unwrap().items.clear();
        let pick = |s: &mut Server, pick| {
            let pad = Pad {
                pick: Some(pick),
                ..Default::default()
            };
            run(s, pad, 1);
            let play = s.state.play.as_ref().unwrap();
            play.items.iter().map(|l| l.item).collect::<Vec<_>>()
        };
        assert_eq!(pick(&mut s, Pick::DropWorn(CHEST)), [index("K03")]);
        assert!(fighter(&s).gear.item(CHEST).is_none());
        assert_eq!(fighter(&s).notice.unwrap().item, index("K03"));
        // An empty or unknown slot does nothing.
        assert_eq!(pick(&mut s, Pick::DropWorn(FEET)).len(), 1);
        assert_eq!(pick(&mut s, Pick::DropWorn(99)).len(), 1);
        // A two-handed item leaves both hands, from either slot.
        assert_eq!(pick(&mut s, Pick::DropWorn(items::OFF))[1], index("C01"));
        assert!(fighter(&s).gear.worn[MAIN].is_none());
        assert_eq!(pick(&mut s, Pick::DropPack(index("R01")))[2], index("R01"));
        assert_eq!(fighter(&s).gear.count(index("R01")), 1);
        assert_eq!(pick(&mut s, Pick::DropPack(index("K03"))).len(), 3);
        // Health potions are kept at full health. Only potions can be drunk.
        for id in ["T01", "R01", "D01"] {
            pick(&mut s, Pick::Drink(index(id)));
        }
        assert_eq!(fighter(&s).gear.pack.len(), 3);
        s.state.actors[0].hp = 30.;
        pick(&mut s, Pick::Drink(index("T02")));
        assert!(fighter(&s).haste > 0 && s.state.actors[0].hp == 30.);
        pick(&mut s, Pick::Drink(index("T01")));
        assert_eq!(s.state.actors[0].hp, 30. + POTION_HEAL);
        assert_eq!(fighter(&s).gear.pack, [(index("R01"), 1)]);
    }
    #[test]
    fn only_the_worn_blink_ring_blinks_from_its_own_slot() {
        let press = |s: &mut Server, ring| {
            let from = s.state.actors[0].at;
            let pad = Pad {
                ring: Some(ring),
                ground: from + Vec2::Y * 3.,
                ..Default::default()
            };
            run(s, pad, 1);
            s.state.actors[0].at.distance(from) > 1.
        };
        for (rings, works) in [
            (&[] as &[&str], [false, false]),
            (&["P01", "P02"], [false, false]),
            (&["P08"], [true, false]),
            (&["P08", "P01"], [true, false]),
            (&["P01", "P08"], [false, true]),
        ] {
            for (ring, works) in works.into_iter().enumerate() {
                let mut s = duel(9., rings);
                assert_eq!(press(&mut s, ring), works, "{rings:?} {ring}");
                assert_eq!(fighter(&s).blink_cd, if works { 78 } else { 0 });
            }
            assert!(!press(&mut duel(9., rings), 2));
        }
        // Both slots share one recovery, so moving the ring does not help.
        let mut s = duel(9., &["P08"]);
        assert!(press(&mut s, 0));
        let gear = &mut s.state.play.as_mut().unwrap().fighters[0].gear;
        gear.worn[items::RING2] = gear.worn[items::RING].take();
        assert!(!press(&mut s, 1));
        run(&mut s, Pad::default(), 77);
        assert!(press(&mut s, 1));
    }

    #[test]
    fn a_rise_carries_the_power_of_its_revive() {
        for power in 1..=3 {
            let mut s = duel(1.5, &[]);
            s.state.actors[1].hp = 0.;
            let mut seen = vec![];
            for t in 0..90 {
                let mut pad = act(Action::Cast(Revive));
                pad.action = pad.action.filter(|_| t == 0);
                pad.power = power;
                s.play_step([pad, Pad::default()]);
                let play = s.state.play.as_ref().unwrap();
                seen.extend(play.cues.iter().filter_map(|c| match c.kind {
                    CueKind::Rise(n) if c.age == 0 => Some((c.owner, n)),
                    _ => None,
                }));
                if !seen.is_empty() {
                    let a = &s.state.actors[1];
                    assert_eq!((a.heal_power, a.heal_start), (power, s.state.tick));
                    break;
                }
            }
            assert_eq!(seen, [(1, power)]);
        }
    }
    #[test]
    fn heals_record_power_and_start_until_the_glow_fades() {
        let glow = |s: &Server, id: usize| {
            let a = &s.state.actors[id];
            (a.heal > 0., a.heal_power, a.heal_start)
        };
        for spell in [Link, Mend] {
            let mut s = duel(1.5, &[]);
            s.state.actors[1].hp = 1.;
            let mut start = 0;
            let mut held = 0;
            for t in 0..100 {
                let mut pad = act(Action::Cast(spell));
                pad.action = pad.action.filter(|_| spell == Link || t == 0);
                pad.power = 2;
                s.play_step([pad, Pad::default()]);
                let (on, power, since) = glow(&s, 1);
                if on {
                    if start == 0 {
                        start = s.state.tick;
                    }
                    held += 1;
                    assert_eq!((power, since), (2, start), "{spell:?} {t}");
                }
            }
            assert!(start > 0 && held > 45, "{spell:?} {held}");
            run(&mut s, Pad::default(), 120);
            assert_eq!(glow(&s, 1), (false, 0, start));
            // A heal after the glow has gone starts again, with its own power.
            let mut pad = act(Action::Cast(spell));
            pad.power = 3;
            for _ in 0..60 {
                s.play_step([pad, Pad::default()]);
                if glow(&s, 1).0 {
                    break;
                }
            }
            assert_eq!(glow(&s, 1), (true, 3, s.state.tick), "{spell:?}");
        }

        let mut s = duel(9., &["T01", "T01"]);
        s.state.actors[0].hp = 5.;
        let sip = Pad {
            quaff: true,
            ..Default::default()
        };
        run(&mut s, sip, 1);
        let start = s.state.tick;
        assert_eq!(glow(&s, 0), (true, 1, start));
        run(&mut s, Pad::default(), 10);
        run(&mut s, sip, 1);
        assert_eq!(glow(&s, 0), (true, 1, start));
        assert_eq!(s.state.actors[0].hp, 5. + 2. * POTION_HEAL);
        run(&mut s, Pad::default(), 40);
        assert_eq!(glow(&s, 0), (false, 0, start));
    }
}
