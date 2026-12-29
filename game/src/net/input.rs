use crate::{
    bots::Bond,
    link::sheet::good_name,
    sim::{
        Action, MAX_STACK, Make, Pad, Snapshot, craft,
        items::{
            BELT, BOOKS, ITEMS, ItemIndex, MAIN, OFF, PACK_SLOTS, Pick, RINGS, RUNES, Shelf, Thing,
        },
        mounts::Order,
    },
};
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Only controls cross this way. An old press can't be applied to a new body.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Keys {
    pub seq: u64,
    pub turn: u32,
    pub seen: u32,
    pub pad: Pad,
    pub target_life: Option<u32>,
    pub bond: Option<Bond>,
    pub cancel: bool,
    pub fresh: bool,
    pub selected: Vec<Thing>,
}

fn item(i: ItemIndex) -> bool {
    usize::from(i) < ITEMS.len()
}

fn point(p: Vec2) -> bool {
    p.is_finite() && p.abs().max_element() <= 4096.
}

fn choice(pick: Pick) -> bool {
    use Pick::*;
    let book = |s| matches!(s, Shelf::Held) || matches!(s, Shelf::Packed(i) if i < PACK_SLOTS);
    let in_book = |i| BOOKS.iter().any(|&(_, max)| i < max);
    match pick {
        Mount(Order::Load(_, slot) | Order::Unload(_, slot)) => slot < PACK_SLOTS,
        Mount(_) | Possess(_) | Wisp { .. } | Bell | SkipSchool => true,
        DropWorn(i) | Stow(i) => i < 12,
        DropPack(i) | DropStack(i) | Wear(i) | Hang(i) => i < PACK_SLOTS,
        DropSome { place, count } => place < PACK_SLOTS && count > 0,
        DropBelt(i) | Unhang(i) => i < BELT.len(),
        DropRunes(i) => i < RUNES.len(),
        DropSomeRunes { element, count } => element < RUNES.len() && count > 0,
        Travel { tablet, .. } | Caravan(tablet) | Drink(tablet) => item(tablet),
        Shelve { place, into } => place < PACK_SLOTS && book(into),
        Unshelve { from, page } | DropPage { from, page } => book(from) && in_book(page),
        Rebind { from, page, into } => book(from) && book(into) && in_book(page),
    }
}

fn target(pad: Pad) -> Option<usize> {
    use Order::*;
    match pad.pick? {
        Pick::Possess(id) => id,
        Pick::Mount(
            Lasso(j) | Ride(j) | Care(j) | Feed(j) | Revive(j) | Load(j, _) | Unload(j, _),
        ) => Some(j),
        _ => None,
    }
}

/// A place in a pack or a book can change between the click and its turn in the world.
fn selected(s: &Snapshot, id: usize, pad: Pad) -> Option<Vec<Thing>> {
    use Pick::*;
    let play = s.play.as_ref()?;
    let gear = &play.fighters[id].gear;
    let worn = |i: usize| {
        let mut thing = Thing::new(gear.worn.get(i).copied().flatten()?);
        if i == OFF {
            thing.pages.clone_from(&gear.book);
        }
        Some(thing)
    };
    let book = |place| match place {
        Shelf::Held => worn(OFF),
        Shelf::Packed(i) => gear.pack.get(i).cloned(),
    };
    let mut chosen = match pad.pick {
        Some(
            DropPack(i)
            | DropStack(i)
            | DropSome { place: i, .. }
            | Wear(i)
            | Hang(i)
            | Mount(Order::Load(_, i)),
        ) => vec![gear.pack.get(i)?.clone()],
        Some(Mount(Order::Unload(j, i))) => {
            vec![play.fighters.get(j)?.mount.as_ref()?.pack.get(i)?.clone()]
        }
        Some(DropWorn(i) | Stow(i)) => vec![worn(i)?],
        Some(DropBelt(i) | Unhang(i)) => vec![Thing::new(gear.belt.get(i).copied().flatten()?)],
        Some(Shelve { place, into }) => vec![gear.pack.get(place)?.clone(), book(into)?],
        Some(DropPage { from, .. } | Unshelve { from, .. }) => vec![book(from)?],
        Some(Rebind { from, into, .. }) => vec![book(from)?, book(into)?],
        _ => Vec::new(),
    };
    if pad.drop
        && let Some(thing) = worn(MAIN).or_else(|| worn(OFF))
    {
        chosen.push(thing);
    }
    for thing in &mut chosen {
        thing.rest = 0;
    }
    Some(chosen)
}

pub fn same_choice(before: &Snapshot, now: &Snapshot, pick: Pick) -> bool {
    let pad = Pad {
        pick: Some(pick),
        ..Default::default()
    };
    let life =
        |s: &Snapshot| target(pad).and_then(|j| Some(s.play.as_ref()?.fighters.get(j)?.life));
    life(before) == life(now)
        && selected(before, before.you(), pad) == selected(now, now.you(), pad)
}

impl Keys {
    pub fn new(
        seq: u64,
        turn: u32,
        seen: u32,
        s: &Snapshot,
        mut pad: Pad,
        bond: Option<Bond>,
    ) -> Self {
        pad.movement = pad.movement.clamp_length_max(1.);
        let target_life = target(pad).and_then(|j| Some(s.play.as_ref()?.fighters.get(j)?.life));
        Self {
            seq,
            turn,
            seen,
            pad,
            target_life,
            bond,
            selected: selected(s, s.you(), pad).unwrap_or_default(),
            ..Self::default()
        }
    }

    /// Nothing but the feet and the aim differ. Such a sample can give way to the next one.
    pub fn continues(&self, previous: Pad) -> bool {
        let p = self.pad;
        self.bond.is_none()
            && p.trade.is_none()
            && previous.trade.is_none()
            && !self.cancel
            && !self.fresh
            && !p.roll
            && p.ring.is_none()
            && !p.pickup
            && !p.drop
            && !p.quaff
            && p.own.is_none()
            && p.pick.is_none()
            && previous.pick.is_none()
            && p.work.is_none()
            && p.make.is_none()
            && p.check_recipe.is_none()
            && p.sprint == previous.sprint
            && p.hold == previous.hold
            && p.action == previous.action
            && p.press == previous.press
            && p.off == previous.off
            && p.power == previous.power
    }

    pub fn valid(&self) -> bool {
        let p = self.pad;
        point(p.aim)
            && point(p.ground)
            && p.work.is_none_or(point)
            && p.movement.is_finite()
            && p.movement.length_squared() <= 1.00001
            && p.power <= MAX_STACK
            && p.own.is_none_or(|i| i < RUNES.len())
            && p.ring.is_none_or(|i| i < RINGS.len())
            && !matches!(p.action, Some(Action::Natural(_)))
            && p.pick.is_none_or(choice)
            && p.check_recipe.is_none_or(item)
            && p.make.is_none_or(|m| match m {
                Make::Begin { item: i, count, at } => item(i) && count <= craft::MOST && point(at),
                Make::Stop => true,
            })
            && self.bond.as_ref().is_none_or(|b| match b {
                Bond::Befriend(n) | Bond::Unfriend(n) | Bond::Invite(n) | Bond::Join(n) => {
                    good_name(n)
                }
                Bond::Leave => true,
            })
    }

    pub fn checked(&self, s: &Snapshot, player: usize, reply: &mut Option<String>) -> Pad {
        let mut p = self.pad;
        p.movement = p.movement.clamp_length_max(1.);
        let id = s.leads(player);
        if (p.pick.is_some() || p.drop) && selected(s, id, p).as_ref() != Some(&self.selected) {
            p.pick = None;
            p.drop = false;
            *reply = Some("That item changed. Choose it again.".into());
        }
        if matches!(p.make, Some(Make::Stop))
            && s.play.as_ref().unwrap().fighters[id].making.is_none()
        {
            p.make = None;
        }
        if let Some(j) = target(p) {
            let play = s.play.as_ref().unwrap();
            let matches = play
                .fighters
                .get(j)
                .is_some_and(|f| self.target_life == Some(f.life));
            if !matches || !s.nearest(player, s.leads(player)).contains(&j) {
                p.pick = None;
            }
        }
        p
    }
}

/// Interpolate a missed key sample without repeating a click, throw or inventory change.
pub(super) fn held(p: Pad) -> Pad {
    Pad {
        aim: p.aim,
        ground: p.ground,
        movement: p.movement,
        sprint: p.sprint,
        action: p.action,
        off: p.off,
        power: p.power,
        hold: p.hold,
        press: p.press,
        pick: p
            .pick
            .filter(|pick| matches!(pick, Pick::Mount(Order::Lasso(_)))),
        ..Pad::default()
    }
}
