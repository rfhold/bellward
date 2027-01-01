use super::{
    ails::{Ail, Ails},
    arrow::{self, Arrow},
    beasts::{self, Animal, Button, Herd, Limb, Shout, drive},
    doll::Doll,
    items::{self, Gear, Loose, MAIN, OFF, Thing},
    land::{Land, depth, depth_at},
    rules::{self, Blow, Event, Refusal},
    solid::reaches,
    stay::empty,
    teleport::Travel,
    webs::Web,
    *,
};
use crate::sim::items::ItemIndex;
use crate::{draw::pos, stance};
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::{collections::VecDeque, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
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
    /// A blow of a mob with its own body.
    #[serde(untagged)]
    Natural(Natural),
    /// Written as the name of the spell.
    #[serde(untagged)]
    Cast(Spell),
}
/// What a mob strikes with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Natural {
    Butt,
    Kick,
    Bite,
    Peck,
    Tail,
    Slam,
    /// The threads of a spider.
    Web,
    Spit,
    Pincers,
    Talons,
    Paw,
    Roar,
    Sting,
    Stab,
    Club,
    Claw,
    Grab,
    ColdTouch,
    Drink,
    FireBurst,
    ThrownKnife,
    Boulder,
    FireDart,
    Wail,
}
/// Reach, facing cosine and push of one melee hit.
pub(super) struct Melee {
    pub range: f32,
    pub cos: f32,
    pub push: f32,
    /// Hits everyone in the arc instead of the nearest.
    pub sweep: bool,
}
const BLOCK_ARC: f32 = 0.4;
pub const PICKUP_TICKS: u32 = 22;
/// Getting up from a fall. The character can already act; only the pose takes this long.
const RISE_TICKS: u32 = 34;

pub const CHOP_CONTACT: u32 = 17;
pub const CHOP_PERIOD: u32 = 37;

impl Spell {
    pub fn braced(self) -> bool {
        matches!(
            self,
            Beam | Fire
                | Breath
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

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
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
    /// Age at which a cast takes effect. `GATHERING` while a Push is held.
    pub due: u32,
    /// Age at which an Inferno or a Push is full.
    pub full: u32,
    /// How full a Push was when it was let go.
    pub gather: f32,
    /// Ticks until a held spell pays again.
    pub bill: u32,
    /// Where a Strike will hit, and the height of the ground there. Fixed at the press.
    pub mark: Option<(Vec2, f32)>,
}
const GATHERING: u32 = u32::MAX;
impl Hand {
    /// The place that a Strike in the making warns, and how far it is, 0 to 1.
    pub fn warns(&self) -> Option<(Vec2, f32, f32)> {
        let (at, lift) = self.mark?;
        let waits = self.release == 0 && self.age < self.due;
        waits.then(|| (at, lift, self.age as f32 / self.due as f32))
    }
    /// The same hand with the age its pose has. A slow cast waits drawn back until just
    /// before the shot, and a held area spell keeps its arms out.
    pub(crate) fn posed(mut self) -> Self {
        let Some(action @ Action::Cast(spell)) = self.action else {
            return self;
        };
        if self.due == 0 || action.channel() {
            return self;
        }
        let ready = action.delay();
        if self.due != GATHERING && self.age + ready > self.due + 2 {
            self.age = self.age + ready - self.due;
            if spell.lasting() && self.age > ready + 3 {
                self.age = ready + 3;
            }
        } else {
            self.age = self.age.min(2);
        }
        self
    }
    /// Arm that leads the action: 0 left, 1 right.
    pub fn lead(self) -> usize {
        match self.action {
            Some(Action::Cast(_)) | None => self.action.map_or(0, Action::lead),
            Some(Action::Block) => 0,
            _ => usize::from(!self.off),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Took,
    Dropped,
    Drank,
    Ate,
}
/// The last item handled, for the HUD.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Notice {
    pub deed: Deed,
    pub item: ItemIndex,
    pub age: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Fighter {
    /// It still learns on the island. See `sim::bell`.
    pub pupil: Option<super::bell::Pupil>,
    /// One of the people of the game whom nobody can hurt.
    pub keeper: bool,
    /// Where a pupil used the tablet of the island. Its next jump ends there.
    pub(crate) back: Option<(Vec2, f32)>,
    /// The skeleton that a pupil has to beat, see `sim::foe`.
    pub(crate) trial: Option<super::foe::Trial>,
    /// Its red mark never fades, and all in its pack falls with it.
    pub outlaw: bool,
    /// Negative is red, positive is protective. One ground symbol per level.
    pub reputation: i8,
    pub mount: Option<Box<mounts::Mount>>,
    pub wary: u32,
    pub rope: Option<mounts::Rope>,
    pub saddle: Option<usize>,
    pub(crate) seat: Option<Vec3>,
    pub mount_note: Option<(&'static str, u32)>,
    pub(crate) mount_reply: (u32, Option<&'static str>),
    pub(crate) powers: rare::Powers,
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
    /// Ticks until the ring used last works again. The full count marks the tick of a blink.
    /// `ring_cooldown` tells each ring apart.
    pub blink_cd: u32,
    pub roll_cd: u32,
    pub human: usize,
    /// For authors and speech. Empty for the usual six.
    pub name: String,
    pub chop_reach: f32,
    pub start_pose: Option<[Vec3; 17]>,
    /// Where the feet stood when the body fell, and how high.
    pub fell: (Vec2, f32),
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
    pub trade: super::trade::Trade,
    /// Bow draw, 0 to 1. Zero unless a bow is being drawn.
    pub draw: f32,
    /// Counts up to `PICKUP_TICKS` while reaching for an item.
    pub reaching: u32,
    /// Ticks left of doubled stamina return.
    pub haste: u32,
    pub meal: food::Meal,
    pub gathering: Option<food::Gathering>,
    /// Ticks left of an Endurance potion.
    pub endurance: u32,
    pub notice: Option<Notice>,
    /// 0 to `Balance::stamina`.
    pub stamina: f32,
    /// Seconds until stamina returns.
    pub winded: f32,
    /// Tick of a dash, 0 when none.
    pub dash: u32,
    /// The guard gave way and needs `Stamina::again` first.
    pub broken: bool,
    /// Ticks left of the stagger after a broken guard.
    pub stagger: u32,
    /// Sprinted to zero. Needs `Stamina::again` first.
    pub tired: bool,
    /// Never runs out of runes or pages.
    pub endless: bool,
    /// What happened in the last tick.
    pub events: Vec<Event>,
    /// A refused wish, until it is let go.
    pub(crate) denied: Option<Action>,
    pub(crate) toll: u32,
    /// A spell hurt this body in this tick, even if healing hides it.
    pub(crate) hurt: bool,
    pub(crate) self_cd: u32,
    pub(crate) sprinting: bool,
    /// The bar ran empty. The sprint key has to come up first.
    pub spent: bool,
    /// Ticks the sprint key has been down.
    pub(crate) shift: u32,
    /// Speed at the start of a roll and the speed it runs out into.
    pub(crate) enter: f32,
    pub(crate) leave: f32,
    /// Ticks for which an early roll or dash is still remembered.
    pub(crate) soon: [u32; 2],
    /// Action pressed during a roll or dash, and the one that was already down when it began.
    pub(crate) later: Option<Later>,
    pub(crate) stale: Option<Action>,
    /// The body still turns back from the way it ran.
    pub(crate) veer: bool,
    /// Smoothed change of pace, 1 at the full rate. The body leans with it.
    pub(crate) surge: Vec2,
    /// How fast free hands turn the body, 0 to 1. The feet hop along.
    pub(crate) spin: f32,
    /// Joints and pitch of the head between two ticks. Only in pictures.
    pub(crate) shown: Option<([Vec3; 17], f32)>,
    /// A window knows a body's full health without knowing its skills or last meal.
    pub(crate) shown_health: Option<f32>,
    /// Somebody plays this one, so it goes on as a ghost.
    pub led: bool,
    /// The number of this stay in the world. A place in the list goes to the next one some time
    /// after somebody left, but this number never comes again. 0 for a place that nobody has.
    pub life: u32,
    pub ghost: Option<Ghost>,
    pub skills: Skills,
    /// Work at a tree, a rock or a plant, for as long as the key is down.
    pub toil: Option<Toil>,
    /// Work at a station.
    pub making: Option<Making>,
    /// The tool of the belt that is in the hands for either. What they held is on the back meanwhile.
    pub tool: Option<ItemIndex>,
    /// The key is down and nothing has come of it yet.
    pub(crate) eager: bool,
    /// The spot that was named for it.
    pub(crate) wish: Option<Vec2>,
    /// How fast the metal of the tool makes the strokes, and what that has gathered of a tick.
    pub(crate) haste_of_tool: f32,
    pub(crate) over: f32,
    /// The last thing that this tool or level could do nothing to.
    pub(crate) balked: Option<usize>,
    /// Skills whose level for two and for three runes was already told, a bit for each.
    pub(crate) hinted: u8,
    /// A teleport while it is cast.
    pub travel: Option<Travel>,
    /// On the way down from the island in the sky.
    pub leap: Option<super::isle::Leap>,
    /// How often this body went over the edge of the island in the sky.
    pub jumps: u32,
    /// The teleport circles it has stood in, a bit for each. See `knows`.
    pub circles: u32,
    /// Its party by number, 0 for none. Only the world says this.
    pub party: u32,
    /// The mark of the world, for the few things that ask for it. Only the world says this too.
    pub admin: bool,
    /// Whom it leads while the own body stands in a trance, and who leads this one. See `possess`.
    pub trance: Option<usize>,
    pub ridden: Option<usize>,
    /// The last tick belongs to the leader even when a blow ended the trance.
    pub(crate) was_ridden: bool,
    /// It flies about as a light.
    pub wisp: Option<Wisp>,
    /// The body of an animal instead of a person's.
    pub beast: Option<Box<Animal>>,
    /// Poison, and what holds it.
    pub ails: Ails,
    /// The roll key was down in the last tick.
    pub(crate) tugged: bool,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Later {
    action: Action,
    off: bool,
    power: u8,
}
/// How fast somebody sinks into water, in metres a second.
const SINK: f32 = 5.;
/// Depth of water from which on hands can only cast.
pub(crate) const CHEST: f32 = 1.04;
/// Longest press of the sprint key that counts as a dash: 0.18 seconds.
pub const DASH_TAP: u32 = 11;
/// How early a roll or dash can be pressed: 0.2 seconds.
const EARLY: u32 = 12;
/// Turn of the body into and out of a sprint, radians per tick.
pub(crate) const VEER: f32 = 0.3;
/// The one character a held Heal follows, and how long they have been out of reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tether {
    pub target: usize,
    pub lost: u32,
}
pub const TETHER_GRACE: u32 = 20;
pub const HEAL_REACH: f32 = 12.;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum CueKind {
    Blink,
    /// The start of a dash. `end` is its direction.
    Dash,
    Slash(Action),
    Hit,
    /// A raised shield stopped a hit: `at` is the contact, `end` its source.
    Block,
    /// A guard gave way.
    Break,
    /// An element cast on oneself, with its level.
    Own(u8, u8),
    Splash,
    Drip,
    Shock,
    Dry,
    Freeze,
    Thaw,
    /// Raised from the dead by a Revive of this rune power, 1 to 3.
    Rise(u8),
    /// Gave up: a grave stands at `at` now.
    Grave,
    /// Rose at the own grave, which lay at `end`.
    Back,
    /// Came to this circle from `end`, where the floor was at `height`. `amount`: radius of the light
    /// that the cast left there, 0 for those who were taken along.
    Teleport(u8),
    /// The cast to this circle ended when `shown` of it was done. `amount`: radius of its light.
    TeleportBroke(u8),
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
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
    /// Above `lift`, the floor where it happened.
    pub height: f32,
    pub lift: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Play {
    pub(super) incidents: super::reputation::Incidents,
    /// In the Oath Ring.
    pub duel: Option<super::duel::Duel>,
    pub verdict: Option<super::duel::Verdict>,
    /// People can hurt each other in the ring without an oath. Only a fight that somebody chose on
    /// the start screen says so, never a saved or a joined world.
    pub(crate) open_ring: bool,
    pub(crate) judgments: Vec<super::reputation::Judgment>,
    pub(crate) reflected: Vec<(usize, usize, f32)>,
    pub(crate) embers: Vec<rare::Ember>,
    pub fighters: Vec<Fighter>,
    pub land: Land,
    pub cues: Vec<Cue>,
    /// Items lying on the ground.
    pub items: super::Ground<Loose>,
    pub arrows: Vec<Arrow>,
    pub graves: Vec<Grave>,
    /// Places in `fighters` that nobody has, and the tick from which somebody can take each.
    pub(crate) free: VecDeque<(usize, u32)>,
    /// How many stays there were so far, see `Fighter::life`.
    pub(crate) lives: u32,
    /// Damage and healing of the last tick, for whoever wants to know who did it.
    pub touches: Vec<Touch>,
    /// Damage through water counts as combat, but never as a direct hit.
    pub(crate) shocks: Vec<Touch>,
    pub(crate) trace: trace::Trace,
    /// Hits that shields stopped in this tick.
    pub(crate) blows: Vec<Blow>,
    /// Plants to gather from.
    pub plants: Vec<Plant>,
    /// Where the luck of the ore has got to. It only moves with a broken piece.
    pub(crate) dice: u64,
    /// Pieces that each furnace is still hot for, by place in `BENCHES`. See `Play::heat`.
    pub(crate) heat: Vec<u16>,
    pub messes: Vec<Mess>,
    pub webs: Vec<Web>,
    pub(crate) summons: Vec<beasts::boss::Summon>,
    pub missiles: Vec<beasts::Missile>,
    /// Cries of mobs that can still be heard.
    pub cries: Vec<Shout>,
    /// Where the wild mobs live.
    pub herds: Arc<Vec<Herd>>,
    /// Drawing only.
    pub(crate) memory: memory::Memory,
    /// The numbers all of this goes by.
    pub balance: Numbers,
}
/// Health that one character took from another, or gave if `amount` is below 0.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Touch {
    pub id: usize,
    pub by: usize,
    pub with: Action,
    pub amount: f32,
}
/// Something on the ground within reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Find {
    /// In `Play::items`.
    Item(usize),
    /// A fallen log or a loose stone, by place in the list of the land.
    Chunk(usize),
}

/// The closest loose item within reach on this floor.
pub fn nearest(items: &[Loose], at: Vec2, lift: f32) -> Option<usize> {
    closest(items.iter().enumerate(), at, lift)
}
fn closest<'a>(
    items: impl Iterator<Item = (usize, &'a Loose)>,
    at: Vec2,
    lift: f32,
) -> Option<usize> {
    items
        .filter(|(_, l)| level(l.lift, lift))
        .map(|(i, l)| (i, l.at.distance(at)))
        .filter(|(_, d)| *d <= items::PICKUP_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
impl Play {
    /// The closest thing that can be taken from here, on the open ground.
    pub fn within_reach(&self, at: Vec2) -> Option<Find> {
        self.reachable(at, 0.)
    }
    /// The closest thing that can be taken by someone who stands at this height.
    pub fn reachable(&self, at: Vec2, lift: f32) -> Option<Find> {
        let item = closest(self.items.nearby(at, items::PICKUP_REACH), at, lift)
            .filter(|&i| {
                reaches(
                    self.land.solid,
                    at,
                    lift,
                    self.items[i].at,
                    self.items[i].lift,
                )
            })
            .map(|i| (Find::Item(i), self.items[i].at.distance(at)));
        let chunk = self.land.nearest(at, lift);
        let chunk = chunk.map(|(i, d)| (Find::Chunk(i), d));
        item.into_iter()
            .chain(chunk)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(find, _)| find)
    }
    /// Catalog index and place of something within reach.
    pub fn found(&self, find: Find) -> (ItemIndex, Vec3) {
        match find {
            Find::Item(i) => {
                let l = &self.items[i];
                (l.item, pos(l.at, l.lift))
            }
            Find::Chunk(i) => self.land.chunk(i),
        }
    }
    /// Where the logs and stones on the ground lie.
    pub fn chunks(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.land.drops.iter().map(|d| vec2(d.at.x, d.at.z))
    }
    /// Lay something down. Logs and stones look as they did when they fell.
    pub(crate) fn lay(&mut self, thing: Thing, at: Vec2, lift: f32, actors: &[Actor]) {
        if let Some(wood) = land::chunk_kind(thing.item) {
            self.land.lay(wood, at, lift);
        } else {
            items::settle(&mut self.items, thing, at, lift, &self.land, actors);
        }
    }
    /// Something falls out of the air or off a body, to where somebody can get it.
    pub(crate) fn shed(&mut self, thing: Thing, at: Vec2, lift: f32, actors: &[Actor]) {
        let (at, lift) = self
            .land
            .solid
            .map_or((at, lift), |s| foot::landing(s, at, lift));
        self.lay(thing, at, lift, actors);
    }
    /// A carried shield stopped this much damage.
    pub(crate) fn parry(&mut self, id: usize, p: &Actor, damage: f32, by: usize) {
        self.learnt(id, super::bell::Step::Block);
        let f = &mut self.fighters[id];
        if by != id && f.wears(OFF, "H06") {
            self.reflected
                .push((id, by, damage * 0.3 * f.harm(&self.balance)));
        }
        f.learn(Skill::Defense, damage, &self.balance);
        if f.strain(damage, &self.balance) {
            self.cues
                .push(Cue::new(CueKind::Break, id, p.at, p.at + p.dir).on(p.lift));
        }
    }
    /// A weapon hit, reduced by armor.
    pub(super) fn wound(&mut self, id: usize, p: &mut Actor, damage: f32, push: Vec2) {
        self.weapon_hit(id, id, p, damage, push);
    }
    pub(super) fn weapon_hit(
        &mut self,
        by: usize,
        id: usize,
        p: &mut Actor,
        damage: f32,
        push: Vec2,
    ) {
        let n = &self.balance;
        let f = &mut self.fighters[id];
        let stops = f.gear.protection(n);
        f.learn(Skill::Defense, damage.min(p.hp) * stops, n);
        let damage = damage * (1. - stops) * f.suffers(n) * f.stone_skin();
        let firm = f.firm();
        if !firm && !self.parted(by, id, false) {
            p.velocity += push * beasts::yields(p.kind);
        }
        p.hurt(self.hostile(by, id, p.hp, damage));
        p.flinch = 0.15;
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trade: Option<super::trade::Command>,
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
    /// The same key, for as long as it is down.
    pub hold: bool,
    pub drop: bool,
    pub quaff: bool,
    /// Cast this element on yourself, at the level in `power`.
    pub own: Option<usize>,
    /// An item chosen in the pack screen.
    pub pick: Option<items::Pick>,
    /// Begin to work at the spot there and at no other, for those who name it. `hold` goes on.
    pub work: Option<Vec2>,
    /// Begin or stop to make something at a station.
    pub make: Option<Make>,
    /// A recipe checked before setting out. Only the optional recorder reads this.
    pub check_recipe: Option<ItemIndex>,
    /// The key that is down, for whoever leads a mob. See `beasts::Move`.
    pub press: Option<Button>,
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
        let near = land::around(Some(&self.land), actors.len(), p.at, q.at, 1.5);
        let blocked = !reaches(self.land.solid, p.at, p.lift, q.at, q.lift)
            || near.into_iter().any(|j| {
                let b = &actors[j];
                !b.kind.living()
                    && b.hp > 0.
                    && level(b.lift, p.lift)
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
        if self.beast.as_ref().is_some_and(|b| b.claw_up()) {
            return !self.broken && self.stagger == 0 && self.doll.is_none() && self.frozen == 0.;
        }
        let h = self.gesture;
        h.action == Some(Action::Block) && h.release == 0 && h.age >= 3 && self.doll.is_none()
    }
    /// Whether the raised shield covers a hit from `source`.
    pub(crate) fn guards(&self, p: &Actor, source: Vec2) -> bool {
        let to = source - p.at;
        self.blocking() && to.dot(p.dir) >= BLOCK_ARC * to.length()
    }
    pub(super) fn tell(&mut self, deed: Deed, item: ItemIndex) {
        self.notice = Some(Notice { deed, item, age: 0 });
    }
    /// The potion the drink key uses at this health: the one that helps now.
    pub fn next_potion(&self, hp: f32, n: &Balance) -> Option<ItemIndex> {
        let [health, stamina, endurance, antidote] =
            items::POTIONS.map(|id| items::index(id).filter(|&i| self.gear.count(i) > 0));
        let hurt = hp < self.most_health(n);
        let fresh = self.stamina >= n.stamina.all / 2.;
        antidote
            .filter(|_| self.ails.has(Ail::Poison))
            .or(health.filter(|_| hurt))
            .or(endurance.filter(|_| self.endurance == 0 && (fresh || stamina.is_none())))
            .or(stamina)
    }
    /// Drink one of a chosen potion. A health potion is kept at full health.
    fn drink(&mut self, p: &mut Actor, item: ItemIndex, tick: u32, n: &Balance) -> bool {
        let most = self.most_health(n);
        let [health, stamina, endurance, antidote] =
            items::POTIONS.map(|id| items::index(id).unwrap());
        let useful = [stamina, endurance].contains(&item)
            || item == health && p.hp < most
            || item == antidote && self.ails.has(Ail::Poison);
        if !useful || !self.gear.spend(item) {
            return false;
        }
        if item == health {
            p.hp = (p.hp + n.potions.health * self.healing()).min(most);
            p.heal_glow(1, tick);
        } else if item == endurance {
            self.endurance = n.potions.endurance;
        } else if item == antidote {
            self.ails.end(Ail::Poison);
        } else {
            self.haste = n.potions.haste;
            self.stamina = n.stamina.all;
        }
        self.tell(Deed::Drank, item);
        true
    }
    pub fn evading(&self) -> bool {
        (3..=19).contains(&self.roll) || self.in_mist()
    }
    /// Whether its hands hold what this move needs. They cannot use it in deep water.
    pub(crate) fn holds(&self, m: &beasts::Move) -> bool {
        m.needs
            .is_none_or(|a| self.depth <= CHEST && self.hand_for(a, false).is_some())
    }
    /// All mobs bring their own clips.
    pub(crate) fn clips(&self) -> Option<&Animal> {
        self.beast.as_deref().filter(|b| !b.kind.upright())
    }
    pub(super) fn clips_mut(&mut self) -> Option<&mut Animal> {
        self.beast.as_deref_mut().filter(|b| !b.kind.upright())
    }
    /// No push moves it.
    pub(crate) fn firm(&self) -> bool {
        self.wears(items::CAPE, "O05") || self.beast.as_ref().is_some_and(|b| b.firm())
    }
    /// Direction and wish to sprint before paying stamina.
    pub(super) fn walking(&self, pad: Pad, enabled: bool) -> (Vec2, bool) {
        let steady = pad.action.is_some_and(Action::held);
        let laden = self.laden();
        let moving = pad.movement.clamp_length_max(1.)
            * self.ails.pace()
            * if self.wears(items::CHEST, "K08") {
                1.
            } else {
                1. - 0.54 * self.depth.min(1.)
            }
            * if steady { 0.55 } else { 1. }
            * if laden { rules::HOLD_PACE } else { 1. }
            * if self.stagger > 0 {
                rules::STAGGER_PACE
            } else {
                1.
            };
        let run =
            pad.sprint && self.depth < 0.6 && !steady && !laden && enabled && moving != Vec2::ZERO;
        (moving, run)
    }
    /// In a roll or a dash.
    pub fn bursting(&self) -> bool {
        self.roll != 0 || self.dash != 0
    }
    pub(super) fn advance_burst(&mut self) {
        if self.roll != 0 {
            self.roll = (self.roll + 1) % (ROLL_TICKS + 1);
        }
        if self.dash != 0 {
            self.dash = (self.dash + 1) % (DASH_TICKS + 1);
        }
    }
    /// Velocity of a roll or a dash.
    pub(super) fn burst(&self) -> Option<Vec2> {
        let speed = if let Some(b) = self.clips() {
            return b.thrown().then_some(self.roll_dir * self.enter);
        } else if self.roll != 0 {
            motion::roll_speed(self.roll, self.enter, self.leave)
        } else if self.dash != 0 {
            motion::dash_speed(self.dash, self.leave)
        } else {
            return None;
        };
        Some(self.roll_dir * speed)
    }
    pub fn joints(&self, p: &Actor, tick: u32) -> [Vec3; 17] {
        if let Some((joints, _)) = self.shown {
            return joints;
        }
        if let Some(doll) = &self.doll {
            return doll.joints;
        }
        if let Some(b) = self.clips() {
            return b.model().usual(&b.limbs(p, self.depth));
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
    /// Every joint of an animal, with heights from the floor as in `joints`.
    pub(crate) fn limbs(&self, p: &Actor) -> Vec<Limb> {
        let Some(b) = self.clips() else { return vec![] };
        match (&b.shown, &self.doll) {
            (Some(limbs), _) => limbs.clone(),
            (_, Some(doll)) => b.falling(p, self.down_ticks, &doll.limbs),
            _ => b.limbs(p, self.depth),
        }
    }
    /// How high the body reaches over its floor.
    pub fn crown(&self, p: &Actor, tick: u32) -> f32 {
        match self.clips() {
            Some(b) => b.model().top(&self.limbs(p)).y.max(0.05) + 0.12,
            None => self.joints(p, tick)[4].y.max(0.05) + 0.29,
        }
    }
    fn begin_burst(&mut self, p: &Actor, pad: &Pad, aim: Vec2) {
        self.roll_dir = pad.movement.normalize_or(aim);
        self.enter = p.locomotion.dot(self.roll_dir).max(motion::ROLL_PUSH);
        self.leave = motion::pace(Command {
            sprint: pad.sprint,
            ..Command::idle(Beam, Vec2::ZERO)
        }) * pad.movement.length().min(1.);
        self.stale = pad.action;
        self.later = None;
        let h = self.gesture;
        if h.release == 0 && matches!(h.action, Some(Action::Cast(_))) && h.age < h.due {
            // Nothing left the hand and nothing was paid, so nothing has to rest.
            self.cooldown = 0;
        }
        self.cancel();
    }
    pub(super) fn cancel(&mut self) {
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
            lift: 0.,
            hand: 0,
            age: 0,
        }
    }
    /// The height of the floor where it happened.
    pub(super) fn on(mut self, lift: f32) -> Self {
        self.lift = lift;
        self
    }
}

impl Play {
    /// How far a push moves this body, against a person. Nothing moves one that stands firm.
    pub(super) fn gives(&self, j: usize, kind: Body) -> f32 {
        if self.fighters.get(j).is_some_and(Fighter::firm) {
            return 0.;
        }
        beasts::yields(kind)
    }
    pub(super) fn contact(
        &mut self,
        j: usize,
        p: &mut Actor,
        spell: Spell,
        v: Effect,
        damage: f32,
        might: f32,
    ) {
        let f = &mut self.fighters[j];
        match spell {
            Fire | Breath | Spark | Inferno | Push | Gust | Vortex => {
                if f.wet > 0. && f.dry == 0 {
                    self.cues
                        .push(Cue::new(CueKind::Dry, j, p.at, p.at).on(p.lift));
                }
                f.wet = 0.;
                f.dry = 30;
                if matches!(spell, Fire | Breath | Spark | Inferno) && f.frozen > 0. {
                    self.cues
                        .push(Cue::new(CueKind::Thaw, j, p.at, p.at).on(p.lift));
                    f.frozen = 0.;
                }
            }
            Ice | Flash | Lance if f.wet > 0. && f.frozen == 0. => {
                self.cues
                    .push(Cue::new(CueKind::Freeze, j, p.at, p.at).on(p.lift));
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
        let falloff = (1. - p.gap(v.a) / v.radius().max(0.1)).clamp(0., 1.);
        // Knockback follows its own gentler curve instead of the damage curve.
        let damage = damage / might;
        let (force, up) = match spell {
            Push => (325., 104.),
            Gust => (160. + 170. * falloff, 70. + 70. * falloff),
            Nova => (310. + 225. * falloff, 150. + 390. * falloff),
            Inferno if damage > 0. => (damage * 11., damage * 12.),
            Spark if damage > 0. => (damage * 9., damage * 4.),
            _ => return,
        };
        let (force, up) = (force * v.force(), up * v.force());
        let steady = f.firm() || beasts::yields(p.kind) < TOWERS;
        if steady && f.doll.is_none() && p.hp > damage * might {
            return;
        }
        if f.doll.is_some()
            || matches!(spell, Push | Gust) && v.wane == 0.
            || force > 390.
            || p.hp <= damage * might
        {
            f.impulse += pos(dir * force, up);
            p.velocity = Vec2::ZERO;
            // Wind takes dead bones away from each other.
            let bones = f
                .beast
                .as_mut()
                .filter(|b| b.kind == beasts::Beast::Skeleton);
            if let Some(b) = bones
                && matches!(spell, Push | Gust | Nova)
                && p.hp <= damage * might
            {
                b.bones = beasts::Bones::Scattered;
            }
        }
    }
}

/// Bodies that yield less than this to a push are never thrown over while they live.
const TOWERS: f32 = 0.2;

/// A cast that takes effect in this tick.
struct Order {
    id: usize,
    cmd: Command,
    /// Fire gathered in an Inferno, or wind in a Push.
    charge: f32,
    hand: usize,
    stack: u8,
    /// A weaker wave of a held area spell.
    echo: bool,
}
impl Order {
    fn new(id: usize, cmd: Command, hand: usize, stack: u8) -> Self {
        Self {
            id,
            cmd,
            charge: 0.,
            hand,
            stack,
            echo: false,
        }
    }
}

impl Play {
    fn drink(&mut self, id: usize, p: &mut Actor, item: ItemIndex, tick: u32) {
        let old = p.hp;
        if food::edible(item) {
            if self.fighters[id].eat(p, item, tick, &self.balance) {
                self.trace.item(id, Deed::Ate, item, 1);
                self.trace.health(id, old, p.hp, id, trace::Via::Food(item));
            }
        } else if self.fighters[id].drink(p, item, tick, &self.balance) {
            self.trace.item(id, Deed::Drank, item, 1);
            self.trace
                .health(id, old, p.hp, id, trace::Via::Potion(item));
        }
    }
    /// Take, drop, wear, sort and drink. True if the hands were busy with it.
    fn handle(&mut self, id: usize, pad: &Pad, actors: &mut [Actor], tick: u32) -> bool {
        let p = actors[id];
        let n = self.balance.clone();
        let mut ahead = p.at + (pad.aim - p.at).normalize_or(p.dir) * 0.8;
        if let Some(solid) = self.land.solid {
            ahead = solid.slide(p.at, ahead, p.lift).0;
        }
        let mut busy = false;
        if pad.pickup
            && let Some(find) = self.reachable(p.at, p.lift)
        {
            let (item, at) = self.found(find);
            let thing = match find {
                Find::Item(i) => self.items[i].thing.clone(),
                Find::Chunk(_) => Thing::new(item),
            };
            let count = thing.count;
            let f = &mut self.fighters[id];
            let was = f.lends();
            let taken = f.gear.pick_up(thing);
            if let Some(item) = f.regains(was) {
                f.events.push(Event::Refused(Refusal::Clings(item)));
            } else if let Ok(old) = taken {
                self.trace.item(id, Deed::Took, item, count);
                f.tell(Deed::Took, item);
                f.reaching = 1;
                busy = true;
                match find {
                    Find::Item(i) => {
                        let taken = self.items.remove(i);
                        self.took_skull(&taken);
                    }
                    Find::Chunk(i) => self.land.pick(i),
                }
                for old in old {
                    self.trace.item(id, Deed::Dropped, old.item, old.count);
                    self.lay(old, at.xz(), at.y, actors);
                }
            } else {
                f.events.push(Event::Refused(Refusal::PackFull));
            }
        } else if pad.drop
            && let was = self.fighters[id].lends()
            && let Some(old) = self.fighters[id].gear.drop_held()
        {
            let f = &mut self.fighters[id];
            if let Some(item) = f.regains(was) {
                f.events.push(Event::Refused(Refusal::Clings(item)));
                return false;
            }
            self.trace.item(id, Deed::Dropped, old.item, old.count);
            self.fighters[id].tell(Deed::Dropped, old.item);
            self.lay(old, ahead, p.lift, actors);
            busy = true;
        }
        let f = &mut self.fighters[id];
        if let Some(pick) = pad.pick {
            let was = f.lends();
            if let items::Pick::Drink(item) = pick {
                self.drink(id, &mut actors[id], item, tick + 1);
            } else if pick == items::Pick::Bell {
                self.ring_bell(id, &p);
            } else if let Some(item) = f.gear.clings(pick) {
                f.events.push(Event::Refused(Refusal::Clings(item)));
            } else if let Some(old) = f.gear.drop_pick(pick) {
                if let Some(item) = f.regains(was) {
                    f.events.push(Event::Refused(Refusal::Clings(item)));
                    return busy;
                }
                self.trace.item(id, Deed::Dropped, old.item, old.count);
                f.tell(Deed::Dropped, old.item);
                self.lay(old, ahead, p.lift, actors);
                busy = true;
            } else if let Some(rest) = f.gear.arrange(pick) {
                if let Some(item) = f.regains(was) {
                    f.events.push(Event::Refused(Refusal::Clings(item)));
                    return busy;
                }
                busy |= matches!(
                    pick,
                    items::Pick::Stow(_)
                        | items::Pick::Wear(_)
                        | items::Pick::Hang(_)
                        | items::Pick::Unhang(_)
                );
                for old in rest {
                    self.trace.item(id, Deed::Dropped, old.item, old.count);
                    self.fighters[id].tell(Deed::Dropped, old.item);
                    self.lay(old, ahead, p.lift, actors);
                }
            } else {
                let why = if matches!(
                    pick,
                    items::Pick::Shelve { .. } | items::Pick::Rebind { .. }
                ) {
                    Refusal::BookFull
                } else {
                    Refusal::PackFull
                };
                f.events.push(Event::Refused(why));
            }
        }
        if pad.quaff
            && let Some(item) = self.fighters[id].next_potion(actors[id].hp, &n)
        {
            // The step below advances the clock before anyone sees this.
            self.drink(id, &mut actors[id], item, tick + 1);
        }
        if busy {
            self.fighters[id].cancel();
        }
        busy
    }
}

impl Server {
    pub fn choose_human(&mut self, index: usize) {
        let fighters = &mut self.state.play.as_mut().unwrap().fighters;
        let person = |f: &Fighter| f.beast.is_none() && f.human == index;
        if let Some(i) = fighters.iter().position(person) {
            fighters[i].human = fighters[0].human;
            fighters[0].human = index;
        } else if index == super::GOBLIN {
            fighters[0].human = index;
        }
    }
    /// Give a fighter an item without taking it from the ground.
    pub fn equip(&mut self, id: usize, item: &str) {
        let item = items::index(item).expect("unknown item ID");
        self.state.play.as_mut().unwrap().fighters[id]
            .gear
            .equip(item);
    }
    /// Move the first character to a loose item, for capture scenes.
    pub fn stand_on(&mut self, item: ItemIndex) {
        let play = self.state.play.as_mut().unwrap();
        if let Some(l) = play.items.iter().find(|l| l.item == item) {
            (self.state.actors[0].at, self.state.actors[0].lift) = (l.at, l.lift);
            play.fighters[0].previous_at = l.at;
        }
    }
    /// Direct access to the characters, for capture scenes. Time moves on by one tick.
    pub fn stage(&mut self) -> (&mut Vec<Actor>, &mut Play) {
        self.state.tick += 1;
        let play = self.state.play.as_mut().unwrap();
        // Whoever asks for this moves somebody.
        play.land.crowd = None;
        (&mut self.state.actors, play)
    }
    /// Knock one character over, for capture scenes.
    pub fn shove(&mut self, id: usize, impulse: Vec3) {
        self.state.play.as_mut().unwrap().fighters[id].impulse = impulse;
    }
    /// Stop what one fighter holds without letting it go off.
    pub fn cancel_hand(&mut self, id: usize) {
        let f = &mut self.state.play.as_mut().unwrap().fighters[id];
        f.later = None;
        f.cancel();
    }
    pub fn cancel_drill(&mut self) {
        self.state.play.as_mut().unwrap().fighters[1].cancel();
    }
    /// The training grounds without costs: nobody runs out of runes or pages.
    pub fn sandbox(seed: u32) -> Self {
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
                human: i,
                depth: depth(at),
                stamina: play.balance.stamina.all,
                endless: true,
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

    /// One tick with a pad for each character from the first on. Who once had a pad and gets
    /// none stands still.
    pub fn play_step(&mut self, pads: impl AsRef<[Pad]>) {
        self.step_pads(pads.as_ref().to_vec());
    }
    fn step_pads(&mut self, mut pads: Vec<Pad>) {
        let s = &mut self.state;
        super::trade::step(s, &mut pads);
        beasts::think_all(s, &mut pads, &self.controllers);
        self.trials(&mut pads);
        let s = &mut self.state;
        let play = s
            .play
            .as_mut()
            .expect("play_step needs the training grounds");
        pads.truncate(play.fighters.len());
        if pads.len() > self.triggers.len() {
            self.triggers.resize(pads.len(), Trigger::default());
        }
        for id in pads.len()..self.triggers.len().min(play.fighters.len()) {
            pads.push(Pad::still(&s.actors[id]));
        }
        play.land.note(&s.actors);
        let n = play.balance.clone();
        play.blows.clear();
        play.touches.clear();
        play.shocks.clear();
        play.trace.clear();
        play.judgments.clear();
        play.incidents.begin(s.tick.wrapping_add(1));
        play.memory.sources.clear();
        for (id, (f, a)) in play.fighters.iter_mut().zip(&mut s.actors).enumerate() {
            f.digest(id, a, &n, &mut play.trace);
            if empty(a, f) {
                continue;
            }
            f.events.clear();
            f.hurt = false;
            f.was_ridden = f.ridden.is_some();
            f.breathe(&n);
            f.gear.rest();
        }
        play.items.rest();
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
        play.cries.retain_mut(|c| {
            c.age += 1;
            c.age < HEARD
        });
        possess::lead(s, &mut pads);
        if pads.len() > self.triggers.len() {
            self.triggers.resize(pads.len(), Trigger::default());
        }
        let play = s.play.as_mut().unwrap();
        // What somebody wanted when it died runs out. After that the pad is the ghost's alone.
        let wishes = pads.clone();
        for ((pad, p), f) in pads.iter_mut().zip(&s.actors).zip(&mut play.fighters) {
            let ghost = f.ghost.as_ref();
            let haunts = ghost.is_some_and(|g| !g.bound || g.age > ghost::LAST);
            if haunts || f.wisp.is_some() {
                f.stays(pad);
                *pad = Pad::still(p);
            }
        }
        let mut arrived = teleport::arrive(s, &mut self.physics, &mut pads);
        arrived.extend(super::isle::leaps(s, &mut self.physics, &mut pads));
        mounts::orders(s, &mut pads, &mut self.paths);
        let play = s.play.as_mut().unwrap();
        let before: Vec<_> = s.actors.iter().map(|a| (a.at, a.hp)).collect();
        let was = play.whereabouts(&s.actors);
        let tick = s.tick;
        let poses: Vec<_> = play
            .fighters
            .iter()
            .zip(&s.actors)
            .map(|(f, a)| {
                let line = (!empty(a, f)).then(|| f.outline(a, tick));
                (stance::Moment::of(a, f), line.flatten())
            })
            .collect();
        let mut commands = vec![Command::idle(Beam, Vec2::ZERO); pads.len()];
        for (id, pad) in pads.iter_mut().enumerate() {
            if empty(&s.actors[id], &play.fighters[id]) {
                continue;
            }
            if let Some(blind) = play.fighters[id].ails.get(Ail::Blind) {
                let at = s.actors[id].at;
                let turn = Vec2::from_angle((blind.left as f32 * 0.11).sin() * 1.35);
                pad.aim = at + turn.rotate(pad.aim - at);
                pad.ground = at + turn.rotate(pad.ground - at);
            }
            if play.fighters[id].clips().is_some() {
                if !Beast::asleep(&play.fighters[id]) {
                    let mut p = s.actors[id];
                    let f = &mut play.fighters[id];
                    commands[id] = drive(&mut p, f, pad, &n, &play.land, &s.actors);
                    s.actors[id] = p;
                }
                continue;
            }
            if play.fighters[id].beast.is_some() {
                if Beast::asleep(&play.fighters[id]) {
                    continue;
                }
                beasts::wield(&s.actors[id], &play.fighters[id], pad);
            }
            let tether = play.follow(&s.actors, id, pad.action);
            if let Some(t) = tether {
                pad.aim = s.actors[t.target].at;
            }
            let f = &mut play.fighters[id];
            f.tether = tether;
            f.haste = f.haste.saturating_sub(1);
            f.endurance = f.endurance.saturating_sub(1);
            f.blink_cd = f.blink_cd.saturating_sub(1);
            f.roll_cd = f.roll_cd.saturating_sub(1);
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
            f.advance_burst();
            let tapped = !pad.sprint && (1..=DASH_TAP).contains(&f.shift) && f.clips().is_none();
            f.shift = if pad.sprint { f.shift + 1 } else { 0 };
            for (soon, pressed) in f.soon.iter_mut().zip([pad.roll, tapped]) {
                *soon = if pressed { EARLY + 1 } else { *soon }.saturating_sub(1);
            }
            if pad.action.is_some() && !f.bursting() {
                f.later = None;
            }
            if !f.bursting()
                && f.cooldown == 0
                && let Some(later) = f.later.take()
            {
                pad.action = Some(later.action);
                (pad.off, pad.power) = (later.off, later.power);
            }
            if f.denied != pad.action {
                f.denied = None;
            }
            f.count_runes(pad, &n);
            let guard = matches!(pad.action, Some(Action::Block | Action::Cast(Shield)));
            if guard && f.broken && f.denied.is_none() {
                // Holding on through the break is not a new wish.
                if f.stagger == 0 && f.gesture.action != pad.action {
                    f.refuse(pad.action, Refusal::Guard);
                } else {
                    f.denied = pad.action;
                }
            }
            if f.denied.is_some() || f.stagger > 0 {
                pad.action = None;
            }
            if let Some(element) = pad.own
                && p.hp > 0.
                && f.doll.is_none()
                && f.self_cd == 0
            {
                let level = pad.power.clamp(1, MAX_STACK);
                let wet = f.wet;
                let old = s.actors[id].hp;
                match f.self_cast(&mut s.actors[id], element, level, s.tick + 1, &n) {
                    Ok(()) => {
                        let kind = CueKind::Own(element as u8, level);
                        let mut cue = Cue::new(kind, id, p.at, p.at).on(p.lift);
                        // The picture shows the water that leaves the clothes.
                        cue.amount = wet;
                        play.cues.push(cue);
                        let amount = old - s.actors[id].hp;
                        if amount < 0. {
                            play.trace
                                .health(id, old, s.actors[id].hp, id, trace::Via::SelfCast);
                            play.touches.push(Touch {
                                id,
                                by: id,
                                with: Action::Cast(Mend),
                                amount,
                            });
                        }
                    }
                    Err(why) => f.events.push(Event::Refused(why)),
                }
            }
            let enabled = p.hp > 0.
                && f.doll.is_none()
                && f.frozen == 0.
                && f.stagger == 0
                && f.trance.is_none();
            if !enabled {
                (f.dash, f.soon, f.later) = (0, [0; 2], None);
            }
            if f.ails.has(Ail::Hold) {
                // The roll key pulls at what holds, and nothing else moves the feet.
                if pad.roll && !f.tugged {
                    f.ails.pull();
                }
                (f.roll, f.dash, f.soon) = (0, 0, [0; 2]);
                (pad.movement, pad.sprint) = (Vec2::ZERO, false);
            }
            f.tugged = pad.roll;
            let aim = (pad.aim - p.at).normalize_or(p.dir);
            let ring = pad
                .ring
                .filter(|&n| f.gear.blinks(n) && f.gear.rests[n] == 0);
            if enabled
                && !f.bursting()
                && let Some(web) = f.widow(id, p, pad, aim)
            {
                play.webs.push(web);
            } else if enabled && let Some(ring) = ring {
                let dist = p.at.distance(pad.ground).clamp(0.7, 5.2);
                let dir = (pad.ground - p.at).normalize_or(aim);
                for k in (1..=24).rev() {
                    let mut to = p.at + dir * (dist * k as f32 / 24.);
                    let mut lift = p.lift;
                    if let Some(solid) = play.land.solid {
                        let Some(there) = solid.blink(p.at, to, p.lift) else {
                            continue;
                        };
                        lift = there;
                    } else {
                        let edge = Vec2::splat(super::motion::EDGE);
                        to = to.clamp(-edge, edge);
                    }
                    let near = land::around(Some(&play.land), s.actors.len(), to, to, 1.4);
                    if to.distance(p.at) > 0.45
                        && !near.into_iter().any(|j| {
                            let b = &s.actors[j];
                            j != id
                                && (b.hp > 0. || play.land.falling(j))
                                && level(b.lift, lift)
                                && b.at.distance(to) < b.radius() + p.radius()
                        })
                    {
                        (s.actors[id].at, s.actors[id].lift) = (to, lift);
                        play.land.stray(id);
                        f.previous_at = to;
                        play.cues
                            .push(Cue::new(CueKind::Blink, id, p.at, to).on(lift));
                        f.blink_cd = rules::BLINK_TICKS;
                        f.gear.rests[ring] = rules::BLINK_TICKS;
                        (f.roll, f.dash, f.soon) = (0, 0, [0; 2]);
                        f.ails.end(Ail::Hold);
                        f.start_pose = None;
                        f.recovery = 0;
                        f.cancel();
                        break;
                    }
                }
            } else if enabled && f.soon[0] > 0 && f.roll_cd == 0 && f.depth < 1.1 {
                f.soon = [0; 2];
                if !f.exert(n.stamina.roll, &n) {
                    f.events.push(Event::Refused(Refusal::Tired));
                } else {
                    f.roll = 1;
                    f.dash = 0;
                    f.roll_cd = rules::ROLL_GAP;
                    f.begin_burst(&p, pad, aim);
                }
            } else if enabled && f.soon[1] > 0 && !f.bursting() && f.depth < 0.6 {
                f.soon[1] = 0;
                if !f.exert(n.stamina.dash, &n) {
                    f.events.push(Event::Refused(Refusal::Tired));
                } else {
                    f.dash = 1;
                    f.begin_burst(&p, pad, aim);
                    play.cues
                        .push(Cue::new(CueKind::Dash, id, p.at, f.roll_dir).on(p.lift));
                }
            }
            let able = enabled && !f.bursting();
            // Both hands are at the tablet. Whoever has just arrived has to begin anew.
            let arrived = arrived.contains(&id);
            let able = !play.tablet(id, pad, &s.actors) && able && !arrived;
            let here = pad.pickup && able && play.reachable(p.at, p.lift).is_some();
            if able && play.fighters[id].depth < 1.1 && play.handle(id, pad, &mut s.actors, s.tick)
            {
                pad.action = None;
            }
            // The key means the station before anything that grows or stands beside it.
            let here = here || pad.pickup && play.bench(&p).is_some();
            if play.craft(id, pad, &mut s.actors, able) {
                play.fighters[id].gathering = None;
            } else if !play.gather_food(id, pad, &s.actors, able, here) {
                play.toil(id, pad, &mut s.actors, able, here);
            }
            let aim = (pad.aim - p.at).normalize_or(p.dir);
            let f = &mut play.fighters[id];
            if f.bursting() {
                // A new press waits for the end. One that was down before does not count.
                if pad.action != f.stale {
                    f.stale = None;
                    if let Some(action) = pad.action {
                        f.later = Some(Later {
                            action,
                            off: pad.off,
                            power: pad.power,
                        });
                    }
                }
                f.reaching = 0;
                pad.action = None;
                f.cancel();
            }
            if !enabled || arrived || f.blink_cd == rules::BLINK_TICKS {
                f.reaching = 0;
                pad.action = None;
                pad.movement = Vec2::ZERO;
                f.cancel();
                s.actors[id].locomotion = Vec2::ZERO;
                if f.doll.is_some() || f.blink_cd == rules::BLINK_TICKS {
                    s.actors[id].velocity = Vec2::ZERO;
                }
            }
            if f.depth > CHEST {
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
                match f.hand_for(act, pad.off) {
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
            f.haste_of_tool = 1.;
            if let Some(tool) = pad.action.filter(|a| a.tool()) {
                let speed = play.speed(id, tool, aim, &s.actors);
                let f = &mut play.fighters[id];
                f.haste_of_tool = speed;
                let end = p.at + aim * 3.;
                let reach = land::around(Some(&play.land), s.actors.len(), p.at, end, 1.5)
                    .into_iter()
                    .filter_map(|other| {
                        let target = &s.actors[other];
                        let delta = target.at - p.at;
                        let along = delta.dot(aim);
                        let cross = delta.perp_dot(aim).abs();
                        (other != id
                            && target.hp > 0.
                            && level(target.lift, p.lift)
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
            let f = &mut play.fighters[id];
            if pad.action == Some(Action::Cast(Shield)) && p.velocity.length() >= 0.05 {
                pad.action = None;
            }
            let stance = match pad.action {
                Some(Action::Cast(s)) => Some(s),
                _ => None,
            };
            let (moving, wish) = f.walking(*pad, enabled);
            f.spent &= pad.sprint;
            f.sprinting = wish && !f.spent && !f.tired;
            if f.bursting() {
                // The end of a roll follows what the player wants by then.
                let pace = motion::pace(Command {
                    sprint: f.sprinting,
                    ..Command::idle(Beam, Vec2::ZERO)
                });
                let want = moving.length() * pace;
                f.leave += (want - f.leave).clamp(-0.6, 0.6);
            } else if f.sprinting && !f.run(&n) {
                (f.sprinting, f.spent) = (false, true);
            }
            let spell = stance.unwrap_or(Beam);
            commands[id] = Command {
                movement: moving,
                aim: pad.aim,
                spell,
                pressed: stance.is_some(),
                sprint: f.sprinting,
            };
        }
        self.tick_range(commands, true, Some(&pads));
        self.rare_moves();
        self.fly();
        self.webs();
        self.missiles();
        self.grips();
        self.equipment();
        self.suffer();
        self.aftermath(&before);
        let fallen = self.waterfall();
        self.settle_blows(&before);
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        play.circles(&s.actors, &before);
        play.trances(&s.actors, &before);
        play.riders(&mut s.actors, &before);
        let solid = play.land.solid;
        let all = play.fighters.iter_mut().zip(&mut s.actors);
        for ((f, a), (was, old)) in all.zip(poses) {
            if empty(a, f) {
                continue;
            }
            if Beast::asleep(f) {
                continue;
            }
            let limp = f.frozen > 0. || f.ails.has(Ail::Hold);
            let (depth, stands) = (f.depth, f.doll.is_none());
            if let Some(b) = f.clips_mut() {
                b.settle(a, was.dir.angle_to(a.dir), depth, limp);
                if stands {
                    b.carry(a, solid, depth, limp);
                }
                continue;
            }
            f.settle(was, old, a, s.tick);
        }
        play.seats(&s.actors);
        self.state.play.as_mut().unwrap().teach();
        for id in fallen {
            self.bury(id);
        }
        self.ghosts(&wishes);
        self.wisps(&wishes);
        self.tend();
        let s = &mut self.state;
        s.play.as_mut().unwrap().school(&mut s.actors);
        self.referee(&was);
        let s = &mut self.state;
        s.follow();
        let land = &mut s.play.as_mut().unwrap().land;
        land.note(&s.actors);
        if land.solid.is_some() && s.tick.is_multiple_of(60) {
            self.grow_back();
        }
    }

    pub(super) fn actions(&mut self, pads: &[Pad]) {
        let state = &mut self.state;
        let play = state.play.as_mut().unwrap();
        let n = play.balance.clone();
        let mut casts = Vec::new();
        let mut swings = Vec::new();
        let mut shots = Vec::new();
        for (i, &pad) in pads.iter().enumerate() {
            let f = &mut play.fighters[i];
            if Beast::asleep(f) || empty(&state.actors[i], f) {
                continue;
            }
            let p = &mut state.actors[i];
            let planted = f.gesture.action == Some(Action::Cast(Shield))
                && f.gesture.release == 0
                && pad.action == f.gesture.action;
            let wild = Beast::wild(f);
            if let Some(b) = f.clips() {
                // An animal goes where it faces, and turns there in its own time.
                let aims = b.aims(wild);
                let goal = aims.map_or(pad.movement, |side| (pad.aim - p.at) * side);
                let able = b.free() || b.leaping() || aims.is_some();
                if f.doll.is_none() && f.frozen == 0. && p.hp > 0. && able {
                    let quick = match aims {
                        Some(_) => b.follows(pad.aim.distance(p.at), wild),
                        None => b.turn(),
                    };
                    let most = quick * DT * if b.leaping() { 0.3 } else { 1. };
                    let turn = p.dir.angle_to(goal.normalize_or(p.dir)).clamp(-most, most);
                    p.dir = Vec2::from_angle(turn).rotate(p.dir).normalize();
                }
            } else if f.bursting() {
                f.veer = true;
            } else if !planted && f.doll.is_none() && f.frozen == 0. && p.hp > 0. {
                let aim = (pad.aim - p.at).normalize_or(p.dir);
                let idle = pad.action.is_none() && f.gesture.action.is_none();
                let run = f.sprinting && idle;
                f.veer = (f.veer || run) && idle;
                if f.veer {
                    // Free hands turn with the run. An action turns back to the aim at once.
                    let goal = if run {
                        pad.movement.normalize_or(aim)
                    } else {
                        aim
                    };
                    let turn = p.dir.angle_to(goal);
                    p.dir = Vec2::from_angle(turn.clamp(-VEER, VEER))
                        .rotate(p.dir)
                        .normalize();
                    f.veer = run || turn.abs() > VEER;
                } else {
                    p.dir = aim;
                }
            }
            p.charge = 0.;
            f.draw = 0.;
            f.aim = (pad.aim - p.at).normalize_or(p.dir);
            let request = pad.action;
            let free = f.endless;
            let tr = &mut self.triggers[i];
            let hand = &mut f.gesture;
            let cd = &mut f.cooldown;
            let live = hand.action.is_some() && hand.release == 0;
            let mut cmd = Command::idle(Beam, pad.aim);
            cmd.pressed = true;
            let mut start = request != hand.action || !live || pad.off != hand.off;
            if live && start && hand.action == Some(Action::Cast(Inferno)) {
                match f.gear.settle(Inferno, hand.power, free, &n, &mut f.events) {
                    Ok(()) => {
                        cmd.spell = Inferno;
                        casts.push(Order {
                            charge: (hand.age as f32 / hand.full as f32).min(1.),
                            ..Order::new(i, cmd, 0, hand.power)
                        });
                        *cd = 11;
                    }
                    Err(why) => f.events.push(Event::Refused(why)),
                }
            }
            if live && start && hand.due == GATHERING {
                // Two more ticks for the arms to come forward.
                hand.gather = (hand.age as f32 / hand.full as f32).min(1.);
                hand.due = hand.age.max(2) + 2;
                *cd = hand.due - hand.age + 13;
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
                    .is_some_and(|a| hand.age < hand.due.max(a.delay()) && !a.channel());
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
            if start && let Action::Cast(spell) = action {
                let level = pad.power.clamp(1, MAX_STACK);
                if !free && let Err(why) = f.gear.affords(spell, level, &n) {
                    f.events.push(Event::Refused(why));
                    f.denied = Some(action);
                    if live {
                        hand.release = 1;
                    }
                    *tr = Trigger::default();
                    continue;
                }
            }
            if start {
                let repeat = hand.action == request && hand.off == pad.off;
                *hand = Hand {
                    action: Some(action),
                    off: pad.off,
                    step: if repeat { hand.step ^ 1 } else { 0 },
                    power: pad.power.clamp(1, MAX_STACK),
                    due: match action {
                        Action::Cast(Push) => GATHERING,
                        Action::Cast(spell) => n.cast_ticks(spell, pad.power),
                        _ => 0,
                    },
                    full: match action {
                        Action::Cast(Inferno) => n.holding.inferno,
                        Action::Cast(Push) => n.holding.push,
                        _ => 0,
                    },
                    mark: (action == Action::Cast(Strike))
                        .then(|| super::strike_place(play.land.solid, p, pad.ground)),
                    ..Default::default()
                };
                *tr = Trigger::default();
                *cd = match action {
                    Action::Cast(Push) => 0,
                    Action::Cast(Orb | Spark | Lance) => hand.due + n.holding.rest,
                    Action::Cast(Gust) => hand.due + 13,
                    Action::Cast(Strike) => n.holding.strike,
                    _ => action.interval(),
                };
            }
            hand.age += 1;
            if action.tool() {
                // Better metal does not hit harder, it is only sooner back up.
                f.over += (f.haste_of_tool - 1.).max(0.);
                // The tick of the impact is never left out.
                if f.over >= 1. && hand.age != action.delay() {
                    f.over -= 1.;
                    hand.age += 1;
                    *cd = cd.saturating_sub(1);
                }
            }
            let age = hand.age;
            if let Action::Cast(spell) = action {
                p.casting = spell;
                p.pose = 1.;
                if spell == Inferno {
                    p.charge = (age as f32 / hand.full as f32).min(1.);
                    continue;
                }
                let due = hand.due;
                if age < due {
                    continue;
                }
                let held = request == Some(action);
                if age > due && !held {
                    continue;
                }
                let period = if spell.stream() {
                    n.holding.stream
                } else {
                    n.holding.upkeep
                };
                hand.bill = hand.bill.saturating_sub(1);
                if age == due || hand.bill == 0 && (spell.stream() || spell.lasting()) {
                    hand.bill = period;
                    let paid = if age == due {
                        f.gear.settle(spell, hand.power, free, &n, &mut f.events)
                    } else if free || f.gear.spend_runes(spell.element(), n.rune_cost(hand.power)) {
                        Ok(())
                    } else {
                        Err(Refusal::Runes(spell.element()))
                    };
                    if let Err(why) = paid {
                        f.events.push(match why {
                            Refusal::Runes(e) if age > due => Event::RanOut(e),
                            _ => Event::Refused(why),
                        });
                        f.denied = Some(action);
                        hand.release = 1;
                        *tr = Trigger::default();
                        continue;
                    }
                }
                let echo = spell.area()
                    && spell != Vortex
                    && age > due
                    && (age - due).is_multiple_of(rules::ECHO_TICKS);
                if age == due || spell.stream() || echo {
                    cmd.spell = spell;
                    if matches!(spell, Wall | Strike | Vortex) {
                        cmd.aim = hand.mark.map_or(pad.ground, |m| m.0)
                    }
                    tr.ticks += 1;
                    tr.active = Some(spell);
                    casts.push(Order {
                        charge: hand.gather,
                        echo,
                        ..Order::new(i, cmd, action.lead(), hand.power)
                    });
                }
            } else if action == Action::Bow {
                f.draw = arrow::draw(age);
            } else if age == action.delay() && action != Action::Block {
                swings.push((i, *hand))
            }
        }
        casts.sort_by_key(|o| !o.cmd.spell.shield());
        for o in casts {
            let p = self.state.actors[o.id];
            if o.cmd.spell != Shield {
                self.state.actors[o.id].dir = (o.cmd.aim - p.at).normalize_or(p.dir);
            }
            let wane = f32::from(u8::from(o.echo));
            let play = self.state.play.as_mut().unwrap();
            play.kindle(o.id, p.at, o.cmd.aim);
            self.cast_part(o.id, o.cmd, o.charge, o.hand, o.stack, wane);
            self.state.actors[o.id].dir = p.dir;
        }
        for (id, hand) in swings {
            self.swing(id, hand)
        }
        self.mob_moves();
        for (id, aim, draw) in shots {
            let p = self.state.actors[id];
            // Low animals are aimed at, not over.
            let actors = &self.state.actors;
            let land = self.state.play.as_ref().map(|p| &p.land);
            let near = land::around(land, actors.len(), aim, aim, 0.9).into_iter();
            let near = near.map(|j| &actors[j]).filter(|a| {
                matches!(a.kind, Body::Beast(_)) && a.hp > 0. && a.closest(aim).distance(aim) < 0.9
            });
            // What flies is aimed at too.
            let ground = &crate::terrain::TERRAIN;
            let mine = ground.over(p.at, p.lift);
            let high = near.fold(1., |high: f32, a| match ground.over(a.at, a.lift) - mine {
                up if up >= 1.5 => a.waist() + up,
                _ => high.min(a.waist()),
            });
            // On a hill the ground at the cursor is higher or lower than here.
            let high = high + ground.follow(p.at, p.lift, aim) - p.lift;
            arrow::loose(self.state.play.as_mut().unwrap(), id, &p, aim, high, draw);
        }
    }

    fn swing(&mut self, id: usize, hand: Hand) {
        let Some(a) = hand.action else { return };
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let mut p = s.actors[id];
        if p.depth() > CHEST {
            return;
        }
        p.dir = play.fighters[id].aim;
        let mut hit = a.melee(hand.step);
        let weapon = play.fighters[id].held(if hand.off { OFF } else { MAIN });
        let power = weapon.filter(|_| a != Action::Punch).map(|i| i.id);
        if power == Some("E05") && a == Action::Staff {
            play.brood_staff(id, &p);
        }
        if power == Some("A07") {
            hit = Melee {
                range: 2.45,
                cos: -1.01,
                push: 6.,
                sweep: true,
            };
            play.cues.push(
                Cue::new(
                    CueKind::Slash(Action::Natural(Natural::Slam)),
                    id,
                    p.at,
                    p.at + p.dir * hit.range,
                )
                .on(p.lift),
            );
        }
        let range = hit.range;
        let n = play.balance.clone();
        let f = &play.fighters[id];
        let own = f.beast.as_ref().and_then(|b| b.kind.wields(a, &n));
        let mut damage = own.unwrap_or_else(|| {
            let metal = if a == Action::Punch {
                1.
            } else {
                weapon.map_or(1., |item| item.weapon_factor(&n))
            };
            let level = f.skills.level(Skill::Strength, &n);
            n.strike(a).unwrap_or(0.) * metal * n.sharper(level)
        });
        damage *= play.harm(id);
        if power == Some("B06") && play.in_pack(id, &s.actors) {
            damage *= 1.35;
        }
        let mut cue = Cue::new(CueKind::Slash(a), id, p.at, p.at + p.dir * range).on(p.lift);
        cue.hand = hand.lead();
        cue.height = f32::from(hand.step);
        if !a.tool() {
            play.cues.push(cue);
        }
        self.land_blow(id, &p, a, &hit, damage, cue);
    }
    /// A blow lands on the nearest who stands in its arc, or on all of them. `p` looks where it goes.
    /// Gives whom it wounded.
    pub(super) fn land_blow(
        &mut self,
        id: usize,
        p: &Actor,
        a: Action,
        hit: &Melee,
        damage: f32,
        mut cue: Cue,
    ) -> Vec<usize> {
        let mut met = vec![];
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let range = hit.range;
        // A stroke at a tree or a rock is work, no blow: whoever stands in between is spared.
        let works = a.tool() && play.fighters[id].toil.is_some();
        let wide = (range + 1.5).max(3.5);
        let mut targets: Vec<_> = land::around(Some(&play.land), s.actors.len(), p.at, p.at, wide)
            .into_iter()
            .filter(|&j| !works || !s.actors[j].kind.living())
            .filter_map(|j| {
                let b = &s.actors[j];
                let diff = b.closest(p.at) - p.at;
                (id != j
                    && b.hp > 0.
                    && diff.length() <= range + b.radius() * 0.62
                    && diff.dot(p.dir) > diff.length() * hit.cos
                    && reaches(play.land.solid, p.at, p.lift, b.at, b.lift))
                .then_some((j, diff.length()))
            })
            .collect();
        if matches!(a, Action::Natural(_)) && !hit.sweep {
            // A trunk beside the way to its foe takes no blow of a mob. One in between does.
            let foe = (targets.iter())
                .filter(|(j, _)| s.actors[*j].kind.living())
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(j, _)| s.actors[*j].at - p.at);
            if let Some(to) = foe {
                let way = to.normalize_or(p.dir);
                targets.retain(|(j, _)| {
                    let q = &s.actors[*j];
                    q.kind.living() || way.perp_dot(q.at - p.at).abs() < q.radius()
                });
            }
        }
        targets.sort_by(|a, b| a.1.total_cmp(&b.1));
        // What a body does with its whole weight goes past a tree and a shield to the next one.
        let on = hit.sweep && matches!(a, Action::Natural(_) | Action::Axe);
        let nearest = targets
            .first()
            .filter(|_| !on)
            .map_or(f32::INFINITY, |t| t.1);
        if !works && damage > 0. && play.strike_sac(id, p, hit, &s.effects, nearest) && !on {
            return met;
        }
        for (j, dist) in targets {
            let d = (s.actors[j].at - p.at).normalize_or(p.dir);
            if let Some(w) = s.effects.iter().find(|w| {
                matches!(w.kind, Ward(_))
                    && w.owner != id
                    && ward_hit(p.at, d, p.lift, **w).is_some_and(|(t, _)| t < dist)
            }) {
                play.blows.push(Blow {
                    owner: w.owner,
                    born: w.born,
                    damage,
                    at: p.at + d * ward_hit(p.at, d, p.lift, *w).map_or(dist, |(t, _)| t),
                    height: 1.1 + p.lift - w.lift,
                });
                play.learnt(w.owner, super::bell::Step::Block);
                continue;
            }
            if !s.actors[j].kind.living() {
                let hp = s.actors[j].hp;
                play.strike(id, j, a, d, &mut s.actors);
                if s.actors[j].hp < hp {
                    cue.end = s.actors[j].at - d * s.actors[j].radius() * 0.81;
                    play.cues.push(cue);
                }
                if on {
                    continue;
                }
                break;
            }
            if a != Action::Knife && play.fighters[j].evading() {
                continue;
            }
            if play.fighters[j].guards(&s.actors[j], p.at) {
                let q = &mut s.actors[j];
                play.hostile(id, j, q.hp, 0.);
                let contact = q.at - d * 0.45;
                if !play.fighters[j].wears(items::CAPE, "O05") {
                    q.velocity += d * hit.push * 0.4;
                }
                play.cues
                    .push(Cue::new(CueKind::Block, j, contact, p.at).on(q.lift));
                play.parry(j, &s.actors[j], damage, id);
                if on {
                    continue;
                }
                break;
            }
            let old = s.actors[j].hp;
            let damage = if a == Action::Natural(Natural::FireBurst) {
                damage * play.fighters[j].fire_share()
            } else {
                damage
            };
            play.weapon_hit(id, j, &mut s.actors[j], damage, d * hit.push);
            let weapon = match a {
                Action::Natural(Natural::Butt) if play.fighters[id].wears(items::HEAD, "J09") => {
                    play.fighters[id].gear.item(items::HEAD)
                }
                Action::Punch
                    if play.fighters[id].dash == DASH_TICKS && play.fighters[id].ring("P10") =>
                {
                    Some(&items::ITEMS[usize::from(items::index("P10").unwrap())])
                }
                Action::Natural(_) | Action::Punch => None,
                _ => play.fighters[id].held(if cue.hand == 0 { OFF } else { MAIN }),
            };
            play.trace.health(
                j,
                old,
                s.actors[j].hp,
                id,
                trace::Via::Blow(a, weapon.map(|i| i.name)),
            );
            let amount = old - s.actors[j].hp;
            play.touches.push(Touch {
                id: j,
                by: id,
                with: a,
                amount,
            });
            play.on_hit(id, amount);
            if let Some(item) = weapon {
                play.enchant(&mut s.actors, s.tick, id, j, item, amount);
            }
            play.memory.sources.push((j, p.at));
            met.push(j);
            if !hit.sweep {
                break;
            }
        }
        met
    }

    /// What fights and falls leave behind in a tick.
    fn aftermath(&mut self, before: &[(Vec2, f32)]) {
        let s = &mut self.state;
        let play = s.play.as_mut().unwrap();
        let n = play.balance.clone();
        play.land.step(&mut s.actors, &s.effects, s.tick, &n);
        play.stations(&s.effects, &s.fire_history, s.tick);
        let solid = play.land.solid;
        // From a dock or a bridge it strikes the water below.
        let wet = |at: Vec2, lift: f32| {
            depth_at(at, solid.map_or(lift, |solid| solid.floor(at, lift))) > 0.
        };
        let source = s.effects.iter().find_map(|v| match v.kind {
            Hit(Strike) if v.struck.is_none() && v.age == 0. && wet(v.a, v.lift) => {
                Some((v.a, v.might(&n), v.owner, Strike))
            }
            Wave(Burst) if s.tick - v.born == BURST_TICKS && wet(v.a, v.lift) => {
                Some((v.a, v.might(&n), v.owner, Burst))
            }
            Ray(Chain) if v.struck.is_none() && wet(v.b, v.lift) => {
                Some((v.b, v.might(&n), v.owner, Chain))
            }
            _ => None,
        });
        let harm = source.map_or(1., |(_, _, by, _)| play.harm(by));
        let wards = Wards::of(&s.effects);
        let mut fallen = vec![];
        for id in 0..play.fighters.len() {
            let f = &mut play.fighters[id];
            let p = &mut s.actors[id];
            if p.kind == Body::Gone || Beast::asleep(f) {
                continue;
            }
            // Save the last collision sample before ragdoll physics moves the body.
            f.previous_at = p.at;
            let (prev, hp) = before[id];
            let mut depth = p.depth();
            if play.land.solid.is_some() {
                // From a dock one sinks in within a few ticks.
                depth = f.depth + (depth - f.depth).clamp(-SINK * DT, SINK * DT);
            }
            if (depth > 0.) != (f.depth > 0.)
                || depth > 0. && p.speed > 0.1 && s.tick.is_multiple_of(16)
            {
                play.cues
                    .push(Cue::new(CueKind::Splash, id, p.at, prev).on(p.lift));
            }
            f.depth = depth;
            f.wet = (f.wet - DT).max(0.);
            if f.frozen > 0. {
                if f.ice_pose.is_none() && f.doll.is_none() {
                    f.ice_pose = Some(f.joints(p, s.tick).map(|q| q - pos(p.at, 0.)));
                    if let Some(b) = f.clips_mut() {
                        b.freeze(p, depth);
                    }
                    (f.roll, f.dash) = (0, 0);
                }
                f.frozen = (f.frozen - DT).max(0.);
                if f.frozen == 0. {
                    play.cues
                        .push(Cue::new(CueKind::Thaw, id, p.at, p.at).on(p.lift));
                }
            }
            if f.frozen == 0.
                && let Some(pose) = f.ice_pose.take()
                && f.doll.is_none()
            {
                if let Some(b) = f.clips_mut() {
                    b.thaw(p);
                } else {
                    f.start_pose = Some(pose.map(|q| q + pos(p.at, 0.)));
                    (f.recovery, f.rising) = (18, 18);
                }
            }
            f.conduct = f.conduct.saturating_sub(1);
            f.dry = f.dry.saturating_sub(1);
            if f.depth > 0. && f.dry == 0 {
                f.wet = 5.;
                p.heat = 0.;
            }
            if f.wet > 0.
                && prev.distance_squared(p.at) > 0.000001
                && wards.along(prev, p.at, 0.).any(|w| {
                    let d = (p.at - prev).normalize_or_zero();
                    [(prev, d), (p.at, -d)].into_iter().any(|(a, dir)| {
                        ward_hit(a, dir, p.lift, *w).is_some_and(|(t, _)| t <= prev.distance(p.at))
                    })
                })
            {
                play.cues
                    .push(Cue::new(CueKind::Dry, id, p.at, p.at).on(p.lift));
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
                        let mut drip = Cue::new(CueKind::Drip, id, root.xz(), velocity).on(p.lift);
                        drip.height = root.y;
                        play.cues.push(drip);
                    }
                }
            }
            if let Some((at, might, by, spell)) = source
                && f.depth > 0.
                && (solid.is_none() || at.distance(p.at) < CONDUCTS)
                && p.hp > 0.
                && f.conduct == 0
                && !s.effects.iter().any(|w| {
                    matches!(w.kind, Ward(Dome | Shield))
                        && level(w.lift, p.lift)
                        && w.roof(p.at).is_some()
                })
            {
                // The water gives its caster no more than the bare spell.
                let harm = if by == id { 1. } else { harm };
                let hurt = n.healing.water * might * f.suffers(&n) * harm;
                f.conduct = 26;
                let hurt = p.hp.min(play.hostile(by, id, p.hp, hurt));
                let old = p.hp;
                p.hurt(hurt);
                play.trace
                    .health(id, old, p.hp, by, trace::Via::Water(spell));
                play.shocks.push(Touch {
                    id,
                    by,
                    with: Action::Cast(spell),
                    amount: hurt,
                });
                p.shock = 0.34;
                p.flinch = 0.15;
                play.cues
                    .push(Cue::new(CueKind::Shock, id, p.at, at).on(p.lift));
            }
            let f = &mut play.fighters[id];
            let deaths = std::mem::take(&mut p.deaths);
            if deaths > 0 && play.land.solid.is_some() {
                fallen.extend(std::iter::repeat_n(id, deaths as usize));
            }
            let delta = hp - p.hp;
            if delta > 0.0001 {
                let height = f.crown(p, s.tick);
                let most = f.most_health(&play.balance);
                if let Some(b) = f.clips_mut() {
                    b.hurts(delta / most);
                }
                f.jolt(p, delta, s.tick, &n);
                if let Some(last) = play
                    .cues
                    .iter_mut()
                    .rev()
                    .find(|c| matches!(c.kind, CueKind::Hit) && c.owner == id && c.age < 48)
                {
                    last.amount += delta;
                    (last.at, last.lift) = (p.at, p.lift);
                    last.height += (height - last.height) * 0.24;
                    last.age = 0;
                    if delta >= 3. {
                        last.impact_age = 0;
                    }
                } else {
                    let mut cue = Cue::new(CueKind::Hit, id, p.at, prev).on(p.lift);
                    cue.amount = delta;
                    cue.shown = delta.min(1.);
                    cue.height = height;
                    play.cues.push(cue);
                }
            }
            if (p.hp <= 0. || f.impulse != Vec3::ZERO) && f.doll.is_none() {
                let mut initial = f.joints(p, s.tick);
                let mut limbs = f.limbs(p);
                if let Some(solid) = play.land.solid {
                    // A roll carries the hips ahead of the feet, maybe into a wall.
                    let hips = initial[0].xz();
                    let ahead = hips - p.at;
                    let len = ahead.length();
                    if len > 0.05
                        && let Some((t, _)) = solid.reach(p.at, ahead / len, len + 0.2, p.lift)
                    {
                        let back = pos(ahead / len * ((t - 0.2).max(0.) - len), 0.);
                        initial = initial.map(|q| q + back);
                        for l in &mut limbs {
                            l.at += back;
                        }
                    }
                }
                let physics = self
                    .physics
                    .get_or_insert_with(|| Box::new(doll::Physics::of(&play.land, &s.actors)));
                let p = &s.actors[id];
                let way = (p.locomotion + p.velocity).clamp_length_max(8.);
                let way = pos(way, 0. - p.fall);
                f.doll = Some(match f.clips_mut() {
                    Some(b) => {
                        b.topple();
                        physics.topple(id, b.kind, limbs, p.lift, way)
                    }
                    None => physics.fall(id, initial, p.lift, way),
                });
                if let Some(b) = &mut f.beast {
                    b.doing = beasts::Doing::Down;
                }
                (f.down_ticks, f.fell) = (0, (p.at, p.lift));
                (f.roll, f.dash) = (0, 0);
                f.start_pose = None;
                f.ice_pose = None;
                f.recovery = 0;
                f.cancel();
            }
        }
        for hit in &play.shocks {
            if hit.by != hit.id
                && let Some(f) = play.fighters.get_mut(hit.by)
            {
                f.learn(Skill::Arcana, hit.amount, &n);
            }
        }
        for id in fallen {
            play.forfeit(id, &s.actors);
        }
        if let Some(physics) = &mut self.physics {
            physics.step(&play.land, &s.actors, &mut play.fighters);
        }
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let p = &mut s.actors[id];
            if let Some(doll) = &mut f.doll {
                let old_lift = p.lift;
                p.at = doll.joints[0].xz();
                if let Some(solid) = play.land.solid {
                    p.at =
                        p.at.clamp(crate::terrain::TERRAIN.low, crate::terrain::TERRAIN.high);
                    // The limbs count from the floor under the hips.
                    let under = solid.fallen(p.at, p.lift, p.lift + doll.joints[0].y + 0.1);
                    for q in &mut doll.joints {
                        q.y += p.lift - under;
                    }
                    for l in &mut doll.limbs {
                        l.at.y += p.lift - under;
                    }
                    (p.lift, p.fall) = (under, 0.);
                } else if p.lift != 0. {
                    doll.joints.iter_mut().for_each(|q| q.y += p.lift);
                    doll.limbs.iter_mut().for_each(|l| l.at.y += p.lift);
                    p.lift = 0.;
                }
                p.velocity = Vec2::ZERO;
                p.locomotion = Vec2::ZERO;
                p.charge = 0.;
                f.down_ticks += 1;
                if p.hp > 0.
                    && f.frozen == 0.
                    && (before[id].1 <= 0.
                        || f.down_ticks >= 44
                            && (doll.joints[0].y < p.low()
                                || doll.resting()
                                // Draped over furniture a body may never come to rest.
                                || f.down_ticks >= LIE_TICKS))
                {
                    let mut from = doll.joints;
                    let mut limbs = std::mem::take(&mut doll.limbs);
                    if let Some(solid) = play.land.solid {
                        // Between a wall and a table there is room to lie, but not to stand.
                        // Wedged into a wall, one gets up where one fell.
                        let (at, lift) = solid
                            .beside(p.at, p.lift)
                            .map(|at| (at, solid.stand(at, p.lift)))
                            .filter(|&(at, lift)| solid.clear(before[id].0, at, old_lift.max(lift)))
                            .unwrap_or(f.fell);
                        let (at, lift) = (f.beast.as_ref())
                            .and_then(|b| beasts::back_down(b.kind, at, lift))
                            .unwrap_or((at, lift));
                        for q in &mut from {
                            // The rising pose brings the body over to its feet.
                            q.y += p.lift - lift;
                        }
                        for l in &mut limbs {
                            l.at.y += p.lift - lift;
                        }
                        (p.at, p.lift) = (at, lift);
                    }
                    let ticks = f.down_ticks;
                    if let Some(b) = f.clips_mut() {
                        if b.model().build == beasts::Build::Upright {
                            limbs = b.falling(p, ticks, &limbs);
                        }
                        p.dir = b.rise(limbs, p.dir);
                    } else {
                        f.start_pose = Some(from);
                        (f.recovery, f.rising) = (RISE_TICKS, RISE_TICKS);
                        if let Some(b) = &mut f.beast {
                            b.doing = beasts::Doing::Standing;
                        }
                    }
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

/// Ticks for which a cry can be heard. Minds listen only now and then.
const HEARD: u32 = 30;
/// Ticks after which someone gets up however the body lies.
const LIE_TICKS: u32 = 150;
/// Metres that lightning goes through water.
const CONDUCTS: f32 = 12.;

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
        let (range, cos, push, sweep) = match (self, step) {
            (Self::Knife, 0) => (1.2, 0.72, 0.6, false),
            (Self::Knife, _) => (1.07, 0.35, 0.6, false),
            (Self::Sword, _) => (1.68, 0.25, 2.3, true),
            (Self::Staff, _) => (1.95, 0.3, 4.2, true),
            (Self::Wand, _) => (1.15, 0.7, 1., false),
            (Self::Punch, _) => (1.05, 0.7, 1.3, false),
            _ => (1.48, 0.86, 2.3, false),
        };
        Melee {
            range,
            cos,
            push,
            sweep,
        }
    }
    pub fn tool(self) -> bool {
        matches!(self, Self::Axe | Self::Pick)
    }
    /// Metres a melee hit reaches, beside the body it meets.
    pub(crate) fn reach(self) -> f32 {
        self.melee(0).range
    }
    pub fn two_handed(self) -> bool {
        self.tool()
            || matches!(self, Self::Staff | Self::Bow)
            || matches!(self, Self::Cast(s) if s.braced())
    }
    pub fn channel(self) -> bool {
        matches!(
            self,
            Self::Cast(Beam | Chain | Link | Ice | Fire | Breath | Shield | Inferno) | Self::Block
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
mod tests;
