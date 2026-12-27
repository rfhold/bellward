use crate::{
    bots::Bond,
    link::sheet::good_name,
    sim::{
        Action, MAX_STACK, Make, Pad, Snapshot, craft,
        items::{BELT, BOOKS, ITEMS, ItemIndex, PACK_SLOTS, Pick, RINGS, RUNES, Shelf},
        mounts::Order,
    },
};
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Only controls cross this way. An old press can't be applied to a new body.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Keys {
    pub seq: u64,
    pub turn: u32,
    pub seen: u32,
    pub pad: Pad,
    pub target_life: Option<u32>,
    pub bond: Option<Bond>,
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
        Mount(_) | Possess(_) | Wisp { .. } => true,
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
        }
    }

    /// A held sample already applied while the stream was catching up.
    pub fn repeats(&self, previous: Pad) -> bool {
        let p = self.pad;
        self.bond.is_none()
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
            && p.movement == previous.movement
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

    pub fn checked(&self, s: &Snapshot, player: usize) -> Pad {
        let mut p = self.pad;
        p.movement = p.movement.clamp_length_max(1.);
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
