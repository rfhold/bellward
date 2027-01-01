//! What a brain says instead of pressing buttons, and the hands that turn it into a `Pad`.
use super::{
    Dice, Element, ItemId, Temper,
    spots::Circle,
    ticks,
    view::{Event, Haunt, Lying, PICTURE, Solid, View, pace},
    way::{self, Goal, Guide, Leg, Trip},
};
use crate::sim::items::ItemIndex;
use crate::sim::{
    Action, BENCHES, Bench, Button, DASH_TICKS, DT, Make, Pad,
    Spell::{self, *},
    items::{Gear, Pick, RUNES, Shelf},
    solid::level,
    teleport::CIRCLES,
};
use glam::{Vec2, Vec3Swizzles};
use serde::{Deserialize, Serialize};

/// What the hands or the eyes point to. With `Ahead` the way of walking decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[default]
    Ahead,
    Who(usize),
    Place(#[serde(with = "super::point")] Vec2),
}
impl Target {
    /// Nobody has this number any more.
    pub(crate) fn forget(&mut self, id: usize) {
        if *self == Self::Who(id) {
            *self = Self::Ahead;
        }
    }
}
/// How to move. It lasts until it is changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Walk {
    #[default]
    Stay,
    /// Ends as close as `near`.
    To {
        #[serde(with = "super::point")]
        at: Vec2,
        #[serde(default = "arm")]
        near: f32,
        /// Of the feet there. Without it on my floor, or else as low as one can stand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<f32>,
    },
    /// Stay between two distances. `turn` goes round them: -1 left, 1 right, 0 not at all.
    Around {
        who: usize,
        near: f32,
        far: f32,
        #[serde(default)]
        turn: f32,
    },
    Way(#[serde(with = "super::point")] Vec2),
    /// A ghost that gave up goes to its grave and rises there.
    Rise,
}
impl Walk {
    /// Nobody has this number any more.
    pub(crate) fn forget(&mut self, id: usize) {
        if matches!(self, Self::Around { who, .. } if *who == id) {
            *self = Self::Stay;
        }
    }
}
/// Of `once` and `say` at a time. A script may ask for more and does not get it.
const MANY: usize = 8;
fn arm() -> f32 {
    0.5
}
fn one() -> u8 {
    1
}
fn full() -> f32 {
    1.
}
/// They are free again once a cast or a strike is over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hands {
    Mount(crate::sim::mounts::Order),
    Caravan(Circle),
    #[default]
    Free,
    Cast {
        spell: Spell,
        /// 1 to 3, for 1, 3 or 7 runes.
        #[serde(default = "one")]
        power: u8,
        #[serde(default)]
        at: Target,
        /// Seconds to go on after it took effect. 0 casts one time.
        #[serde(default)]
        hold: f32,
        /// How full an Inferno or a Push gets before it goes, 0 to 1.
        #[serde(default = "full")]
        gather: f32,
    },
    /// Hit with what a hand holds. A bow is drawn and let go.
    Strike {
        #[serde(default)]
        at: Target,
        #[serde(default)]
        off: bool,
    },
    /// Raise the carried shield until the hands are told something else.
    Block {
        #[serde(default)]
        at: Target,
    },
    /// Work at the tree, rock or plant there until nothing is left, with a tool from the belt if
    /// the hands hold none.
    Work {
        #[serde(with = "super::point")]
        at: Vec2,
    },
    /// Make so many pieces of a thing at the station where one stands at `at`.
    Make {
        item: ItemId,
        #[serde(default = "piece")]
        count: u16,
        #[serde(with = "super::point")]
        at: Vec2,
    },
    /// Cast a teleport with the tablet of this circle, alone or with the party.
    Teleport {
        to: Circle,
        #[serde(default)]
        party: bool,
    },
}
fn piece() -> u16 {
    1
}
/// What can be let go.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goods {
    Item(ItemId),
    Runes(Element),
}
impl Goods {
    fn item(self) -> ItemId {
        match self {
            Self::Item(item) => item,
            Self::Runes(element) => {
                ItemId(crate::sim::items::index(RUNES[element as usize]).unwrap())
            }
        }
    }
}
/// Things done one time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Once {
    Roll(#[serde(with = "super::point")] Vec2),
    Dash(#[serde(with = "super::point")] Vec2),
    /// Walk to the nearest item of this kind and take it.
    PickUp(ItemId),
    /// The potion that the drink key would use.
    Drink,
    /// One of these potions and no more.
    DrinkThis(ItemId),
    /// Lay up to so many on the ground in front.
    Drop {
        what: Goods,
        count: u16,
    },
    /// Put on something from the pack.
    PutOn(ItemId),
    /// Hang a tool from the pack on the belt.
    Hang(ItemId),
    /// Put a page from the pack into the held book.
    PutPage(ItemId),
    /// Put something from the body or the belt into the pack.
    TakeOff(ItemId),
    /// Cast an element on myself.
    Own {
        element: Element,
        #[serde(default = "one")]
        power: u8,
    },
    /// Leave the body for good. Nobody can revive me afterwards.
    GiveUp,
    /// Do not give up by itself.
    StayBound,
    /// Ring the bell of the island in the sky.
    RingBell,
}
impl Once {
    /// The hands do this alone, also on the way to something.
    fn by_hand(self) -> bool {
        matches!(
            self,
            Self::Drink
                | Self::DrinkThis(_)
                | Self::PutOn(_)
                | Self::Hang(_)
                | Self::PutPage(_)
                | Self::TakeOff(_)
                | Self::Own { .. }
        )
    }
}
/// The calls reach everybody who can see the speaker, a text also those whom the speaker sees, or
/// else the party.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    /// Let us fight this one.
    Attack(usize),
    /// I need help here.
    Help(#[serde(with = "super::point")] Vec2),
    /// I look after this one.
    Coming(usize),
    Text(String),
    /// Heard by the whole party, wherever they are.
    Party {
        text: String,
        /// The place that it is about.
        #[serde(
            default,
            with = "super::point::maybe",
            skip_serializing_if = "Option::is_none"
        )]
        at: Option<Vec2>,
    },
}
/// The buttons of a player for one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Buttons {
    #[serde(with = "super::point")]
    pub aim: Vec2,
    #[serde(with = "super::point")]
    pub movement: Vec2,
    pub action: Option<Action>,
    pub power: u8,
    pub off: bool,
    pub sprint: bool,
    pub roll: bool,
    pub pick_up: bool,
    pub drop: bool,
    pub drink: bool,
    /// The first or the second ring.
    pub ring: Option<usize>,
    pub own: Option<Element>,
    /// One key from the mob's table of moves.
    #[serde(with = "button", skip_serializing_if = "Option::is_none")]
    pub press: Option<Button>,
}
mod button {
    use super::*;
    const KEYS: [(&str, Button); 6] = [
        ("left", Button::Left),
        ("right", Button::Right),
        ("space", Button::Space),
        ("1", Button::One),
        ("2", Button::Two),
        ("3", Button::Three),
    ];
    pub fn serialize<S: serde::Serializer>(key: &Option<Button>, s: S) -> Result<S::Ok, S::Error> {
        key.map(|key| KEYS.iter().find(|k| k.1 == key).unwrap().0)
            .serialize(s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Button>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|name| {
                KEYS.iter()
                    .find(|k| k.0 == name)
                    .map(|k| k.1)
                    .ok_or_else(|| serde::de::Error::custom("unknown mob button"))
            })
            .transpose()
    }
}
impl From<Buttons> for Pad {
    fn from(b: Buttons) -> Self {
        Self {
            aim: b.aim,
            ground: b.aim,
            movement: b.movement,
            action: b.action,
            power: b.power.clamp(1, 3),
            off: b.off,
            sprint: b.sprint,
            roll: b.roll,
            pickup: b.pick_up,
            hold: b.pick_up,
            drop: b.drop,
            quaff: b.drink,
            ring: b.ring.filter(|r| *r < 2),
            own: b.own.map(|e| e as usize),
            pick: None,
            work: None,
            make: None,
            trade: None,
            check_recipe: None,
            press: b.press,
        }
    }
}

/// All a bot wants. Verbs combine and last until they are changed or finished.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Orders {
    #[serde(skip)]
    pub response: Option<super::Response>,
    pub walk: Walk,
    pub run: bool,
    /// Where to look while the hands have no target.
    pub face: Target,
    pub hands: Hands,
    pub once: Vec<Once>,
    pub say: Vec<Word>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bonds: Vec<super::Bond>,
    /// Buttons for the next tick instead of everything above.
    pub raw: Option<Buttons>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade: Option<crate::sim::trade::Command>,
    /// A condition the script named. It ends up with the reports.
    pub ask: Option<String>,
    #[serde(skip)]
    pub check_recipe: Option<ItemId>,
    /// Goes up with every word of a script to the hands, or they would not notice the same word
    /// said twice.
    #[serde(skip)]
    pub turn: u32,
}
/// Orders as a script sends them. What is missing stays as it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Change {
    pub walk: Option<Walk>,
    pub run: Option<bool>,
    pub face: Option<Target>,
    pub hands: Option<Hands>,
    /// Added to what is still to be done.
    pub once: Vec<Once>,
    pub say: Vec<Word>,
    pub raw: Option<Buttons>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade: Option<crate::sim::trade::Command>,
    pub ask: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_recipe: Option<ItemId>,
    /// New friends, invitations and the like.
    pub bonds: Vec<super::Bond>,
}
impl Orders {
    pub fn change(&mut self, new: Change) {
        self.walk = new.walk.unwrap_or(self.walk);
        self.run = new.run.unwrap_or(self.run);
        self.face = new.face.unwrap_or(self.face);
        if let Some(hands) = new.hands {
            self.hands = hands;
            self.turn = self.turn.wrapping_add(1);
        }
        self.once.extend(new.once);
        self.once.truncate(MANY);
        self.say.extend(new.say);
        self.say.truncate(MANY);
        self.bonds.extend(new.bonds);
        self.bonds.truncate(super::BONDS);
        self.raw = new.raw.or(self.raw);
        self.trade = new.trade.or(self.trade);
        self.ask = new.ask.or(self.ask.take());
        self.check_recipe = new.check_recipe.or(self.check_recipe);
    }
    /// Somebody left, and their number is given away again. Nobody goes after the next one, looks
    /// at them or aims at them because of that.
    pub(super) fn forget(&mut self, id: usize) {
        self.walk.forget(id);
        self.face.forget(id);
        if let Hands::Cast { at, .. } | Hands::Strike { at, .. } | Hands::Block { at } = self.hands
            && at == Target::Who(id)
        {
            self.hands = Hands::Free;
        }
        (self.say).retain(|w| !matches!(w, Word::Attack(i) | Word::Coming(i) if *i == id));
    }
    pub fn stay(&mut self) {
        (self.walk, self.run) = (Walk::Stay, false);
    }
    pub fn go(&mut self, at: Vec2, near: f32, run: bool) {
        self.walk = Walk::To {
            at,
            near,
            height: None,
        };
        self.run = run;
    }
    /// The same to somebody or something on another floor.
    pub fn go_up(&mut self, at: Vec2, height: f32, near: f32, run: bool) {
        self.go(at, near, run);
        if let Walk::To { height: h, .. } = &mut self.walk {
            *h = Some(height);
        }
    }
    pub fn way(&mut self, dir: Vec2, run: bool) {
        (self.walk, self.run) = (Walk::Way(dir), run);
    }
    pub fn keep(&mut self, who: usize, near: f32, far: f32) {
        self.circle(who, near, far, 0.);
    }
    pub fn circle(&mut self, who: usize, near: f32, far: f32, turn: f32) {
        self.walk = Walk::Around {
            who,
            near,
            far,
            turn,
        };
        self.run = false;
    }
    /// Cast one time.
    pub fn cast(&mut self, spell: Spell, power: u8, at: Target) {
        self.hold(spell, power, at, 0.);
    }
    pub fn hold(&mut self, spell: Spell, power: u8, at: Target, hold: f32) {
        self.hands = Hands::Cast {
            spell,
            power,
            at,
            hold,
            gather: 1.,
        };
    }
    pub fn let_go(&mut self) {
        self.hands = Hands::Free;
    }
    pub fn strike(&mut self, at: Target, off: bool) {
        self.hands = Hands::Strike { at, off };
    }
    pub fn block(&mut self, at: Target) {
        self.hands = Hands::Block { at };
    }
    pub fn roll(&mut self, dir: Vec2) {
        self.once.push(Once::Roll(dir));
    }
    pub fn dash(&mut self, dir: Vec2) {
        self.once.push(Once::Dash(dir));
    }
    pub fn own(&mut self, element: Element, power: u8) {
        self.once.push(Once::Own { element, power });
    }
    pub fn say(&mut self, word: Word) {
        self.say.push(word);
    }
    /// The spell that the hands hold or gather.
    pub fn casting(&self) -> Option<Spell> {
        match self.hands {
            Hands::Cast { spell, .. } => Some(spell),
            _ => None,
        }
    }
}

/// The part of a bot that has fingers. It keeps what a tick cannot tell.
#[derive(Clone, Debug)]
pub(super) struct Body {
    pub(super) trial: super::Tactics,
    spacing: super::tactics::Spacing,
    seen_until: f32,
    /// Where the hand points: direction and distance.
    aim: Vec2,
    far: f32,
    /// Error of the aim now and where it drifts, as an angle and a share of the distance.
    off: Vec2,
    drift: Vec2,
    side: f32,
    /// Ticks the sprint key has been down.
    ran: u32,
    /// Ticks the current wish of the hands has lasted, and whether it was seen to begin.
    waited: u32,
    /// Ticks since it took effect.
    held: u32,
    begun: bool,
    last: Hands,
    /// The last word of the script that they heard.
    turn: u32,
    /// Ticks spent on the first entry of `once`.
    busy: u32,
    /// How many of a thing there were when the letting go or drinking began.
    had: u16,
    stuck: u32,
    trip: Trip,
    /// Where it was a tick ago.
    was: Option<Vec2>,
}
/// A shorter press of the sprint key would count as a dash.
const RUN_LEAST: u32 = 14;
/// Give up on a cast that never begins.
const PATIENCE: u32 = 75;
/// Metres in one tick that nobody goes, runs or falls.
const JUMP: f32 = 1.;

impl Body {
    pub(super) fn new(facing: Vec2) -> Self {
        Self {
            trial: super::Tactics::default(),
            spacing: Default::default(),
            seen_until: 0.,
            aim: facing.normalize_or(Vec2::X),
            far: 5.,
            off: Vec2::ZERO,
            drift: Vec2::ZERO,
            side: 0.,
            ran: 0,
            waited: 0,
            held: 0,
            begun: false,
            last: Hands::Free,
            turn: 0,
            busy: 0,
            had: 0,
            stuck: 0,
            trip: Trip::default(),
            was: None,
        }
    }
    /// Nobody has this number any more.
    pub(super) fn forget(&mut self, id: usize) {
        self.trip.seen = self.trip.seen.filter(|s| s.0 != id);
        self.spacing.forget(id);
    }
    /// The buttons for this tick.
    pub(super) fn pad(
        &mut self,
        orders: &mut Orders,
        view: &View,
        gear: Option<&Gear>,
        temper: &Temper,
        dice: &mut Dice,
        events: &mut Vec<Event>,
        mut guide: Option<Guide>,
    ) -> Pad {
        let me = &view.me;
        // Whoever has come elsewhere at once lets go of all and finds its way anew.
        let jumped = self.was.is_some_and(|was| was.distance(me.at) > JUMP);
        self.was = Some(me.at);
        if jumped && let Some(guide) = &mut guide {
            self.trip.forget(guide);
        }
        let raw = orders.raw.take();
        // A script may have divided by zero.
        if let Some(pad) = raw.filter(|p| p.aim.is_finite() && p.movement.is_finite()) {
            return pad.into();
        }
        let mut pad = Pad::default();
        pad.trade = orders.trade.take();
        self.hands(&mut pad, orders, view, events);
        // The way to a thing waits for what the hands do meanwhile, and ends with a new job for the legs.
        if let [Once::PickUp(_), next, ..] = orders.once[..] {
            if next.by_hand() {
                orders.once.swap(0, 1);
            } else {
                orders.once.remove(0);
            }
            self.busy = 0;
        }
        // Whoever bends for a thing leaves the walk for so long.
        let bends = matches!(orders.once.first(), Some(Once::PickUp(_)));
        if guide.is_none() || !bends {
            self.walk(&mut pad, orders, view, events, guide.as_mut());
        }
        self.once(&mut pad, orders, view, gear, events, guide.as_mut());
        self.point(&mut pad, orders, view, temper, dice);
        if me.ghost.is_some() {
            (pad.action, pad.pick, pad.own) = (None, None, None);
        }
        if jumped {
            pad.action = None;
        }
        if me.helpless {
            orders.let_go();
        }
        pad
    }
    fn hands(&mut self, pad: &mut Pad, orders: &mut Orders, view: &View, events: &mut Vec<Event>) {
        let me = &view.me;
        let again = self.turn != orders.turn;
        self.turn = orders.turn;
        let same = match (orders.hands, self.last) {
            (Hands::Cast { spell: a, .. }, Hands::Cast { spell: b, .. }) => a == b,
            // One press begins these, so each word needs its own.
            (Hands::Work { .. }, Hands::Work { .. })
            | (Hands::Caravan(_), Hands::Caravan(_))
            | (Hands::Mount(_), Hands::Mount(_))
            | (Hands::Make { .. }, Hands::Make { .. })
            | (Hands::Teleport { .. }, Hands::Teleport { .. }) => {
                orders.hands == self.last && !again
            }
            (a, b) => std::mem::discriminant(&a) == std::mem::discriminant(&b),
        };
        let last = std::mem::replace(&mut self.last, orders.hands);
        if !same {
            (self.waited, self.held, self.begun) = (0, 0, false);
            let makes = |h: Hands| matches!(h, Hands::Make { .. });
            let travels = |h: Hands| matches!(h, Hands::Teleport { .. } | Hands::Caravan(_));
            // From one of a kind to the next one goes without a stop between.
            if makes(last) && !makes(orders.hands) || travels(last) && !travels(orders.hands) {
                pad.make = Some(Make::Stop);
                if travels(orders.hands) {
                    // Whoever still stops something else cannot begin a cast.
                    return;
                }
            }
        }
        let (action, off, power, hold, gather) = match orders.hands {
            Hands::Free => return,
            Hands::Cast {
                spell,
                power,
                hold,
                gather,
                ..
            } => (Action::Cast(spell), false, power.clamp(1, 3), hold, gather),
            Hands::Strike { off, .. } => {
                let weapon = me.weapons.of(off).unwrap_or(Action::Punch);
                (weapon, off, 1, 0., 1.)
            }
            Hands::Block { .. } => (Action::Block, true, 1, f32::INFINITY, 1.),
            Hands::Work { at } => {
                self.toil(pad, orders, view, at);
                return;
            }
            Hands::Make { item, count, at } => {
                self.craft(pad, orders, view, (item.0, count, at));
                return;
            }
            Hands::Teleport { to, party } => {
                self.depart(pad, orders, view, (to.0, party, party));
                return;
            }
            Hands::Caravan(to) => {
                self.depart(pad, orders, view, (to.0, false, true));
                return;
            }
            Hands::Mount(order) => {
                if self.waited == 0
                    || matches!(order, crate::sim::mounts::Order::Lasso(_)) && me.rope.is_some()
                {
                    pad.pick = Some(Pick::Mount(order));
                    self.waited += 1;
                } else {
                    orders.hands = Hands::Free;
                    self.last = Hands::Free;
                }
                return;
            }
        };
        (pad.off, pad.power) = (off, power);
        self.waited += 1;
        let now = me.doing.filter(|d| d.action == action);
        // What is there at once waits until the aim has come round.
        let ready = matches!(action, Action::Cast(s) if s.radial() || s == Shield)
            || self.aimed(orders, view) < 0.2;
        if let Some(d) = now {
            self.begun = true;
            let gathers = matches!(action, Action::Cast(Inferno | Push) | Action::Bow);
            let done = if gathers {
                d.gathered >= gather.min(0.99)
            } else {
                if d.gathered >= 1. {
                    self.held += 1;
                }
                ticks(d.since) >= Self::blow(action) && self.held as f32 * DT > hold
            };
            if done {
                events.push(Event::Done { what: action });
                orders.hands = Hands::Free;
                self.last = Hands::Free;
                return;
            }
        } else if self.begun {
            events.push(Event::Broken { what: action });
            orders.hands = Hands::Free;
            self.last = Hands::Free;
            return;
        } else if self.waited > PATIENCE {
            orders.hands = Hands::Free;
            return;
        } else if !ready {
            return;
        }
        pad.action = Some(action);
    }
    /// Hold the key down at a spot. Whoever stops the work, the hands are free then.
    fn toil(&mut self, pad: &mut Pad, orders: &mut Orders, view: &View, at: Vec2) {
        self.waited += 1;
        self.begun |= view.me.working;
        let over = self.begun && !view.me.working || self.waited > PATIENCE && !self.begun;
        // For a ghost the same key gives up the body.
        if over || view.me.ghost.is_some() || !at.is_finite() {
            orders.hands = Hands::Free;
            self.last = Hands::Free;
            return;
        }
        pad.hold = true;
        pad.work = (self.waited == 1).then_some(at);
    }
    /// Begin at the station and wait. Whoever stops the work, the hands are free then.
    fn craft(
        &mut self,
        pad: &mut Pad,
        orders: &mut Orders,
        view: &View,
        make: (ItemIndex, u16, Vec2),
    ) {
        self.waited += 1;
        let busy = view.me.making.is_some();
        self.begun |= busy;
        let (item, count, at) = make;
        let over = self.begun && !busy || self.waited > PATIENCE && !self.begun;
        if over || view.me.ghost.is_some() || !at.is_finite() {
            orders.hands = Hands::Free;
            self.last = Hands::Free;
        } else if self.waited == 1 {
            // Scripts name the place for the feet, the simulation the thing itself.
            let near = |b: &&Bench| b.stands.first().is_some_and(|s| s.distance(at) < 0.5);
            let at = BENCHES.iter().find(near).map_or(at, |b| b.at.xz());
            pad.make = Some(Make::Begin { item, count, at });
        }
    }
    /// Begin the cast and wait. Whatever ends it, the hands are free then.
    fn depart(
        &mut self,
        pad: &mut Pad,
        orders: &mut Orders,
        view: &View,
        way: (usize, bool, bool),
    ) {
        self.waited += 1;
        let now = view.me.teleporting;
        let mine = now.is_some_and(|t| (t.to.0, t.party, t.mounts) == way);
        self.begun |= mine;
        // This one was refused, and nobody waits for the one before it any more.
        let old = now.is_some() && !mine && self.waited > 1;
        if old {
            pad.make = Some(Make::Stop);
        }
        let over = self.begun && !mine || self.waited > PATIENCE && !self.begun;
        if over || old || view.me.ghost.is_some() {
            orders.hands = Hands::Free;
            self.last = Hands::Free;
        } else if self.waited == 1 {
            let (to, party, mounts) = way;
            let tablet = CIRCLES[to].tablet;
            pad.pick = Some(if mounts && !party {
                Pick::Caravan(tablet)
            } else {
                Pick::Travel { tablet, party }
            });
        }
    }
    /// Ticks until a quick action has taken effect.
    fn blow(action: Action) -> u32 {
        match action {
            // It raises nobody before this, and letting go sooner wastes the runes.
            Action::Cast(Spell::Revive) => 50,
            Action::Cast(_) => 4,
            Action::Staff => 10,
            Action::Axe | Action::Pick => 17,
            _ => 6,
        }
    }
    fn walk(
        &mut self,
        pad: &mut Pad,
        orders: &mut Orders,
        view: &View,
        events: &mut Vec<Event>,
        guide: Option<&mut Guide>,
    ) {
        let me = &view.me;
        if !matches!(orders.walk, Walk::Around { .. }) {
            self.spacing.reset_band();
        }
        let goal = match orders.walk {
            Walk::Stay => None,
            Walk::To { at, .. } if guide.is_some() => Some(at),
            Walk::To { at, near, .. } => {
                if me.at.distance(at) <= near {
                    orders.walk = Walk::Stay;
                    None
                } else {
                    Some(at)
                }
            }
            Walk::Way(dir) => Some(me.at + dir * 3.),
            Walk::Rise if me.ghost != Some(Haunt::Free) => {
                orders.walk = Walk::Stay;
                None
            }
            Walk::Rise => me.body.filter(|at| {
                pad.hold = me.at.distance(*at) < 1.;
                !pad.hold
            }),
            Walk::Around {
                who,
                near,
                far,
                turn,
            } => view.person(who).and_then(|p| {
                let to = view.guess(p, 0.) - me.at;
                let (dist, dir) = (to.length(), to.normalize_or(me.facing));
                let pull = if self.trial.spacing {
                    self.spacing.pull(view, who, near, far, to)
                } else if dist > far {
                    1.
                } else if dist < near {
                    -1.
                } else {
                    0.
                };
                let turn = if self.trial.spacing && pull > 0. && turn == 0. {
                    super::tactics::spread(view, who, to)
                } else {
                    turn
                };
                let way = dir * pull + dir.perp() * turn;
                (way != Vec2::ZERO).then(|| me.at + way.normalize() * dist.clamp(1.5, 3.))
            }),
        };
        let goal = goal.filter(|g| g.is_finite());
        if self.trial.spacing
            && let Walk::To { at, near, height } = orders.walk
        {
            let to = at - me.at;
            let closing = me.speed.dot(to.normalize_or_zero()).max(0.);
            let coast = closing * closing / (2. * 74.);
            if closing > 1.
                && to.length() > near
                && to.length() <= near + coast
                && height.is_none_or(|h| level(me.height, h))
                && view.open(at, height.unwrap_or(me.height))
            {
                self.sprint(pad, false);
                return;
            }
        }
        if self.trial.spacing
            && matches!(orders.walk, Walk::To { .. } | Walk::Around { .. })
            && goal.is_some_and(|g| self.spacing.yield_to(view, g))
        {
            self.sprint(pad, false);
            return;
        }
        if let Some(guide) = guide {
            self.travel(pad, orders, view, events, guide, goal);
            return;
        }
        let Some(goal) = goal else {
            self.sprint(pad, false);
            return;
        };
        if me.ghost.is_some() {
            pad.movement = (goal - me.at).normalize_or_zero();
            self.sprint(pad, orders.run);
            return;
        }
        let solids = Self::solids(view, goal);
        pad.movement = way::step(me.at, goal, &solids, &mut self.side);
        self.stuck = if me.speed.length() < 0.4 && pad.action.is_none() {
            self.stuck + 1
        } else {
            0
        };
        if self.stuck > 40 {
            (self.side, self.stuck) = (-self.side, 0);
        }
        self.sprint(pad, orders.run && pad.action.is_none());
        // A guard rises only from standing still.
        if orders.casting() == Some(Shield) {
            pad.movement = Vec2::ZERO;
        }
    }
    /// Trees, and people and animals as obstacles too, except the one who is the goal.
    fn solids(view: &View, goal: Vec2) -> Vec<Solid> {
        let mut solids = view.solids.clone();
        let height = view.me.height;
        let near =
            |p: &&super::Person| !p.down && p.at.distance(goal) > 0.9 && level(p.height, height);
        let bodies = view.others.iter().chain(&view.bodies);
        solids.extend(bodies.filter(near).map(|p| Solid {
            at: view.guess(p, 0.),
            radius: 0.38,
            who: Some(p.id),
        }));
        solids
    }
    /// The same in the world, with its walls, floors and water. `goal` is straight ahead.
    fn travel(
        &mut self,
        pad: &mut Pad,
        orders: &mut Orders,
        view: &View,
        events: &mut Vec<Event>,
        guide: &mut Guide,
        goal: Option<Vec2>,
    ) {
        let me = &view.me;
        let run = orders.run && pad.action.is_none();
        let mut target = None;
        let mut foe = None;
        match orders.walk {
            Walk::To { at, near, height } if at.is_finite() && near.is_finite() => {
                target = Some(Goal {
                    at,
                    height: height.filter(|h| h.is_finite()),
                    near,
                    among: None,
                });
            }
            Walk::Around { who, near, far, .. } => {
                let there = |at, height, near| Goal {
                    at,
                    height: Some(height),
                    near,
                    among: None,
                };
                if let Some(p) = view.person(who) {
                    // Whoever vanishes in a door has gone on through it.
                    let on = p.at + p.speed.normalize_or_zero();
                    self.trip.seen = Some((who, on, p.height));
                    self.seen_until = view.time + 0.75;
                    let dist = me.at.distance(view.guess(p, 0.));
                    let wall = !view.open(p.at, p.height);
                    if dist > far && !Trip::open(guide, view, p.at, p.height)
                        || dist >= near && wall
                    {
                        target = Some(there(p.at, p.height, far.min(1.)));
                    } else if dist < near {
                        foe = Some(p.at);
                    }
                } else if self.trial.spacing && view.time > self.seen_until {
                    self.trip.seen = None;
                } else if let Some((_, at, height)) = self.trip.seen.filter(|s| s.0 == who) {
                    // Behind a door by now. It is followed there, or fled until it is far.
                    let dist = me.at.distance(at);
                    if dist > far || far < PICTURE.x {
                        target = Some(there(at, height, far.min(0.3)));
                    } else if dist < near.min(PICTURE.x) {
                        foe = Some(at);
                    }
                }
            }
            _ => {}
        }
        // Ghosts go through everything but cliffs.
        let ghost = me.ghost.is_some();
        if let (true, Some(at)) = (ghost, goal) {
            let around = || Goal {
                at,
                height: None,
                near: 0.5,
                among: None,
            };
            let cliff = self.trip.cliff(me.at, at);
            target = cliff.then(|| target.unwrap_or_else(around));
        }
        let off = foe.map(|foe| me.at + (me.at - foe).normalize_or(me.facing) * 3.);
        let aim = target.as_ref().map(|t| t.at).or(goal).or(off);
        let Some(aim) = aim else {
            self.trip.forget(guide);
            self.sprint(pad, false);
            return;
        };
        let solids = if ghost {
            vec![]
        } else {
            Self::solids(view, aim)
        };
        let side = &mut self.side;
        let last = self.trip.seen;
        pad.movement = match (target, foe) {
            (Some(target), _) => {
                let busy = me.helpless || orders.casting() == Some(Shield);
                match self.trip.toward(guide, view, target, &solids, side, busy) {
                    Leg::Go(dir) => {
                        if let (Some(by), Walk::To { .. }) = (self.trip.blocked, orders.walk) {
                            events.push(Event::Blocked { by });
                        }
                        dir
                    }
                    leg => {
                        if let Walk::To { at, height, .. } = orders.walk {
                            orders.walk = Walk::Stay;
                            if leg == Leg::NoWay {
                                let deep = way::deep(at, height.unwrap_or(0.));
                                events.push(Event::NoWay { deep });
                            }
                        } else if last.is_some_and(|l| view.person(l.0).is_none()) {
                            self.trip.seen = None;
                        }
                        Vec2::ZERO
                    }
                }
            }
            (None, _) if ghost => (aim - me.at).normalize_or_zero(),
            (None, Some(foe)) => self.trip.away(guide, view, (foe, aim), &solids, side),
            (None, None) => {
                self.trip.forget(guide);
                Trip::plain(guide, view, aim, &solids, side)
            }
        };
        self.sprint(pad, run && pad.movement != Vec2::ZERO);
        // A guard rises only from standing still.
        if orders.casting() == Some(Shield) {
            pad.movement = Vec2::ZERO;
        }
    }
    /// Hold the sprint key long enough that it never counts as a dash.
    fn sprint(&mut self, pad: &mut Pad, wish: bool) {
        pad.sprint = wish || (1..RUN_LEAST).contains(&self.ran);
        self.ran = if pad.sprint { self.ran + 1 } else { 0 };
    }
    fn once(
        &mut self,
        pad: &mut Pad,
        orders: &mut Orders,
        view: &View,
        gear: Option<&Gear>,
        events: &mut Vec<Event>,
        guide: Option<&mut Guide>,
    ) {
        let me = &view.me;
        let Some(&first) = orders.once.first() else {
            self.busy = 0;
            return;
        };
        self.busy += 1;
        let done = match first {
            Once::Roll(dir) => {
                pad.movement = if dir.is_finite() { dir } else { Vec2::ZERO };
                pad.roll = self.busy == 1;
                me.rolling && self.busy > 1 || self.busy > 14
            }
            Once::Dash(dir) => {
                pad.movement = if dir.is_finite() { dir } else { Vec2::ZERO };
                // Let go of a sprint first, then tap.
                pad.sprint = self.busy == RUN_LEAST.min(self.ran + 2);
                if self.busy == 1 && self.ran == 0 {
                    pad.sprint = true;
                }
                self.ran = 0;
                me.rolling && self.busy > 1 || self.busy > DASH_TICKS + RUN_LEAST
            }
            Once::PickUp(item) => {
                let lying = view.items.iter().filter(|l| l.id == item);
                let off = |l: &Lying| {
                    l.at.distance(me.at) + if level(l.height, me.height) { 0. } else { 20. }
                };
                let near = lying.min_by(|a, b| off(a).total_cmp(&off(b)));
                let at = near.map_or(me.at, |l| l.at);
                let mut there = me.at.distance(at) < 0.5;
                let mut lost = false;
                match (guide, near) {
                    (Some(guide), Some(l)) => {
                        let others = view.items.iter().filter(|o| {
                            o.at.distance(l.at) < 2.5 && level(o.height, l.height) && *o != l
                        });
                        let goal = Goal {
                            at,
                            height: Some(l.height),
                            near: 0.5,
                            among: Some(others.map(|o| o.at).collect()),
                        };
                        let solids = Self::solids(view, at);
                        let side = &mut self.side;
                        let leg = (self.trip).toward(guide, view, goal, &solids, side, me.helpless);
                        (there, lost) = (leg == Leg::There, leg == Leg::NoWay);
                        if let Leg::Go(dir) = leg {
                            pad.movement = dir;
                        }
                    }
                    _ => pad.movement = way::step(me.at, at, &view.solids, &mut self.side),
                }
                if there {
                    (pad.movement, pad.action) = (Vec2::ZERO, None);
                    pad.pickup = near.is_some();
                }
                if lost {
                    let deep = way::deep(at, near.map_or(0., |i| i.height));
                    events.push(Event::NoWay { deep });
                }
                there || lost || self.busy > 600
            }
            Once::Drink => {
                pad.quaff = true;
                true
            }
            Once::Drop { what, count } => {
                let item = what.item();
                let has = gear.map_or(0, |g| g.owned(item.0));
                if self.busy == 1 {
                    self.had = has;
                }
                let gone = self.had.saturating_sub(has);
                let left = count.saturating_sub(gone);
                pad.pick = gear
                    .filter(|_| left > 0 && me.ghost.is_none())
                    .and_then(|g| g.letting_go(item.0, left));
                // Whoever is thrown over does not get to it.
                let over = pad.pick.is_none() || self.busy > 60;
                if over {
                    pad.pick = None;
                    events.push(Event::Dropped { item, count: gone });
                }
                over
            }
            Once::DrinkThis(item) => {
                let has = gear.map_or(0, |g| g.count(item.0));
                if self.busy == 1 {
                    self.had = has;
                }
                let over = has == 0 || has < self.had || self.busy > 30;
                pad.pick = (!over).then_some(Pick::Drink(item.0));
                over
            }
            // Nobody does this while thrown over or in a roll.
            Once::PutOn(_) | Once::Hang(_) | Once::PutPage(_) | Once::TakeOff(_)
                if (me.rolling || me.helpless) && self.busy < 120 =>
            {
                false
            }
            Once::PutPage(item) => {
                let place = me.pack.iter().position(|i| *i == item);
                let into = Shelf::Held;
                pad.pick = place.map(|place| Pick::Shelve { place, into });
                true
            }
            Once::TakeOff(item) => {
                let is = |i: &Option<ItemIndex>| *i == Some(item.0);
                let worn = |g: &Gear| g.worn.iter().position(is).map(Pick::Stow);
                let hung = |g: &Gear| g.belt.iter().position(is).map(Pick::Unhang);
                pad.pick = gear.and_then(|g| worn(g).or_else(|| hung(g)));
                true
            }
            Once::PutOn(item) => {
                pad.pick = me.pack.iter().position(|i| *i == item).map(Pick::Wear);
                true
            }
            Once::Hang(item) => {
                pad.pick = me.pack.iter().position(|i| *i == item).map(Pick::Hang);
                true
            }
            Once::Own { element, power } => {
                // The level is shared with the hands, so a cast in progress keeps its own.
                pad.own = Some(element as usize);
                pad.power = power.clamp(1, 3);
                true
            }
            // The key has to come up first if it was down.
            Once::GiveUp => {
                pad.hold = me.ghost == Some(Haunt::Bound) && self.busy > 1;
                me.ghost != Some(Haunt::Bound)
            }
            Once::StayBound => true,
            Once::RingBell => {
                pad.pick = Some(Pick::Bell);
                true
            }
        };
        if done {
            orders.once.remove(0);
            self.busy = 0;
        }
    }
    /// The place the hand should point to.
    fn mark(orders: &Orders, view: &View) -> Option<Vec2> {
        let me = &view.me;
        let (target, what) = match orders.hands {
            Hands::Cast { spell, at, .. } => (at, Some(Action::Cast(spell))),
            Hands::Strike { at, off } => (at, me.weapons.of(off)),
            Hands::Block { at } => (at, None),
            Hands::Work { at } | Hands::Make { at, .. } => (Target::Place(at), None),
            Hands::Free | Hands::Teleport { .. } | Hands::Caravan(_) | Hands::Mount(_) => {
                (orders.face, None)
            }
        };
        Some(match target {
            Target::Ahead => return None,
            Target::Place(at) => at,
            Target::Who(id) => {
                let p = view.person(id)?;
                let flight = match what {
                    Some(Action::Cast(Strike)) => view.warning,
                    Some(a) if pace(a) > 0. => p.at.distance(me.at) / pace(a),
                    Some(a) if orders.response == Some(super::Response::Strike) => {
                        a.delay() as f32 * DT
                    }
                    _ => 0.,
                };
                view.guess(p, flight)
            }
        })
    }
    /// How far the hand is from its mark, as an angle.
    fn aimed(&self, orders: &Orders, view: &View) -> f32 {
        Self::mark(orders, view).map_or(0., |at| {
            self.aim
                .angle_to((at - view.me.at).normalize_or(self.aim))
                .abs()
        })
    }
    fn point(
        &mut self,
        pad: &mut Pad,
        orders: &Orders,
        view: &View,
        temper: &Temper,
        dice: &mut Dice,
    ) {
        let me = &view.me;
        if dice.roll() < 0.05 {
            self.drift = Vec2::new(dice.spread(), dice.spread()) * temper.error;
        }
        self.off = self.off.lerp(self.drift, 0.12);
        let mark = Self::mark(orders, view).filter(|m| m.is_finite());
        let mark = mark.unwrap_or_else(|| {
            let way = pad.movement.normalize_or(self.aim);
            me.at + way * 5.
        });
        let to = mark - me.at;
        let turn = self.aim.angle_to(to.normalize_or(self.aim));
        let most = temper.turn * DT;
        self.aim = Vec2::from_angle(turn.clamp(-most, most))
            .rotate(self.aim)
            .normalize();
        self.far += (to.length().max(0.6) - self.far) * 0.3;
        let far = self.far * (1. + self.off.y);
        pad.aim = me.at + Vec2::from_angle(self.off.x).rotate(self.aim) * far;
        pad.ground = pad.aim;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_given_away_was_seen_nowhere() {
        let mut body = Body::new(Vec2::X);
        body.trip.seen = Some((1, Vec2::ZERO, 0.));
        body.forget(2);
        assert!(body.trip.seen.is_some());
        body.forget(1);
        assert!(body.trip.seen.is_none());
    }
}
