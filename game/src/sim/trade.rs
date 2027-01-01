//! Nearby barter and personal storage.
use super::{
    Fighter, Pad, Snapshot,
    bell::Step,
    duel::{self, Rules},
    items::{self, Gear, ItemIndex, Kind, Thing},
};
use crate::terrain::{Landmark, Site, TERRAIN};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Invite {
        who: usize,
        life: u32,
    },
    Accept,
    Cancel,
    Reveal,
    Offer {
        slot: usize,
        count: u16,
    },
    Request {
        #[serde(with = "catalog")]
        item: ItemIndex,
        count: u16,
    },
    Confirm,
    /// Fight for what lies in the trade, by these rules. None: an ordinary trade again.
    Terms {
        rules: Option<Rules>,
    },
    /// Agree to that fight.
    Duel,
    Deposit {
        slot: usize,
        count: u16,
    },
    Withdraw {
        slot: usize,
        count: u16,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Command {
    pub revision: u32,
    pub op: Op,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Side {
    pub offer: Vec<(usize, Thing)>,
    pub wants: Vec<(ItemIndex, u16)>,
    pub revealed: Option<Vec<Thing>>,
    pub confirmed: bool,
    /// To a duel.
    #[serde(default)]
    pub agreed: bool,
    /// What it would fight in, as soon as there are terms.
    #[serde(default)]
    pub worn: Option<[Option<ItemIndex>; 12]>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deal {
    pub who: usize,
    pub life: u32,
    pub name: String,
    pub incoming: bool,
    pub active: bool,
    pub mine: Side,
    pub theirs: Side,
    /// They would fight for it by these rules.
    #[serde(default)]
    pub terms: Option<Rules>,
    /// The tick from which on somebody can agree to them.
    #[serde(default)]
    pub ready: u32,
}
impl Deal {
    /// Something changed, so nobody has agreed to anything.
    fn reopen(&mut self, tick: u32, mine: &Gear, theirs: &Gear) {
        for (side, gear) in [(&mut self.mine, mine), (&mut self.theirs, theirs)] {
            (side.confirmed, side.agreed) = (false, false);
            side.worn = self.terms.map(|_| gear.worn);
        }
        self.ready = tick.saturating_add(duel::READ);
    }
    /// The same deal as the other one sees it.
    fn mirror(&self, peer: &mut Self) {
        peer.mine = self.theirs.clone();
        peer.theirs = self.mine.clone();
        (peer.terms, peer.ready) = (self.terms, self.ready);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trade {
    pub revision: u32,
    pub deal: Option<Deal>,
    pub note: String,
    pub chest: Vec<Thing>,
    /// What the steward of the Oath Ring keeps until there is room in the pack.
    #[serde(default)]
    pub owed: Vec<Thing>,
    #[serde(skip)]
    pub(crate) pack: Vec<Thing>,
    #[serde(skip)]
    pub(crate) until: u32,
}

mod catalog {
    use super::*;
    pub fn serialize<S: serde::Serializer>(item: &ItemIndex, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(
            items::ITEMS
                .get(*item as usize)
                .ok_or_else(|| serde::ser::Error::custom("unknown item"))?
                .id,
        )
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ItemIndex, D::Error> {
        items::index(&String::deserialize(d)?)
            .ok_or_else(|| serde::de::Error::custom("unknown item"))
    }
}

/// Every chest of the world. Each opens on the things of whoever stands there.
pub static CHESTS: LazyLock<Vec<Vec2>> = LazyLock::new(|| {
    let chest = |m: &&Landmark| match m.site {
        Site::Local(i, _) => TERRAIN.models[i].name == "town-chest",
        _ => false,
    };
    TERRAIN
        .landmarks
        .iter()
        .filter(chest)
        .map(|m| m.at)
        .collect()
});
/// Metres from the middle of a chest to whoever uses it, and up or down to its floor.
const REACH: f32 = 2.6;
const LEVEL: f32 = 1.;

/// The chest within reach.
pub fn chest(at: Vec2, lift: f32) -> Option<Vec2> {
    let near = |c: &Vec2| c.distance(at) < REACH && lift.abs() < LEVEL;
    CHESTS.iter().copied().find(near)
}
pub fn at_chest(at: Vec2, lift: f32) -> bool {
    chest(at, lift).is_some()
}

type ResultOf<T> = Result<T, &'static str>;

/// Whether this one may give these places of its pack away, but for what a lesson has lent.
fn unlent(f: &Fighter, offer: &[(usize, u16)], but: &[Step]) -> ResultOf<()> {
    let Some(pupil) = f.pupil else {
        return Ok(());
    };
    let mut rest = f.gear.clone();
    let mut offer = offer.to_vec();
    offer.sort_unstable();
    for (slot, count) in offer.into_iter().rev() {
        part(&rest.pack, slot, count)?;
        remove(&mut rest.pack, slot, count);
    }
    match pupil.keeps(&f.gear, &rest, but) {
        Some(_) => Err("Lent to you for a lesson"),
        None => Ok(()),
    }
}
/// The same for a deal. A teacher takes what is lent for trading.
fn may_give(f: &Fighter, side: &Side, to: &Fighter) -> ResultOf<()> {
    let offer: Vec<_> = side.offer.iter().map(|(i, t)| (*i, t.count)).collect();
    let but: &[Step] = if to.keeper { &[Step::Trade] } else { &[] };
    unlent(f, &offer, but)
}

fn part(pack: &[Thing], slot: usize, count: u16) -> ResultOf<Thing> {
    let mut t = pack.get(slot).ok_or("No such slot")?.clone();
    if count == 0 || count > t.count {
        return Err("Check quantity");
    }
    if t.info().kind == Kind::Relic {
        return Err("Bound to you");
    }
    t.count = count;
    Ok(t)
}

fn remove(pack: &mut Vec<Thing>, slot: usize, count: u16) {
    pack[slot].count -= count;
    if pack[slot].count == 0 {
        pack.remove(slot);
    }
}

pub(super) fn put(pack: &mut Vec<Thing>, t: Thing) -> ResultOf<()> {
    if t.info().kind.counted()
        && let Some(old) = pack.iter_mut().find(|v| v.item == t.item)
    {
        old.count = old.count.checked_add(t.count).ok_or("Stack full")?;
        return Ok(());
    }
    if pack.len() >= items::PACK_SLOTS {
        return Err("No room");
    }
    pack.push(t);
    Ok(())
}

/// A ticking ring cooldown leaves the negotiated item unchanged.
pub fn stable(old: &Thing, current: &Thing) -> bool {
    old.item == current.item
        && old.count == current.count
        && old.uses == current.uses
        && old.pages == current.pages
        && old.runes == current.runes
        && current.rest <= old.rest
}

/// What stays in a pack without the offer, and the offer itself.
fn give(pack: &[Thing], mine: &Side, other: &Side) -> ResultOf<(Vec<Thing>, Vec<Thing>)> {
    let mut next = pack.to_vec();
    for &(item, count) in &other.wants {
        let offered: u32 = mine
            .offer
            .iter()
            .filter(|(_, t)| t.item == item)
            .map(|(_, t)| u32::from(t.count))
            .sum();
        if offered < count.into() {
            return Err("Request not met");
        }
    }
    let mut given = Vec::new();
    for (slot, t) in mine.offer.iter().rev() {
        let thing = part(&next, *slot, t.count)?;
        if !stable(t, &thing) {
            return Err("Offer changed");
        }
        given.push(thing);
        remove(&mut next, *slot, t.count);
    }
    Ok((next, given))
}
fn exchange(pack: &[Thing], mine: &Side, other: &Side, peer: &[Thing]) -> ResultOf<Vec<Thing>> {
    let (mut next, _) = give(pack, mine, other)?;
    for (slot, t) in &other.offer {
        put(&mut next, part(peer, *slot, t.count)?)?;
    }
    Ok(next)
}

impl Trade {
    fn update(&mut self, note: &str) {
        self.revision = self.revision.wrapping_add(1);
        self.note = note.to_owned();
    }
    fn close(&mut self, note: &str) {
        self.deal = None;
        self.update(note);
    }
    fn points_to(&self, who: usize, life: u32) -> bool {
        self.deal
            .as_ref()
            .is_some_and(|d| d.who == who && d.life == life)
    }
    #[cfg(feature = "minds")]
    pub(crate) fn view(&self, gear: &Gear, at: Vec2, lift: f32) -> serde_json::Value {
        use serde_json::json;
        let line = |slot: usize, t: &Thing| {
            json!({"slot":slot,"id":t.info().id,"count":t.count,
            "uses":t.uses, "pages":t.pages, "runes":t.runes,"rest":t.rest})
        };
        let list = |v: &[Thing]| {
            v.iter()
                .enumerate()
                .map(|(s, t)| line(s, t))
                .collect::<Vec<_>>()
        };
        let side = |s: &Side| {
            json!({
            "offer":s.offer.iter().map(|(slot,t)| line(*slot,t)).collect::<Vec<_>>(),
            "wants":s.wants.iter().map(|(i,n)|json!({"id":items::ITEMS[*i as usize].id,"count":n})).collect::<Vec<_>>(),
            "revealed":s.revealed.as_deref().map(list),"confirmed":s.confirmed,"agreed":s.agreed,
            "worn":s.worn.map(|w| w.iter().flatten().map(|i| items::ITEMS[usize::from(*i)].id).collect::<Vec<_>>())})
        };
        json!({"revision":self.revision,"note":self.note,"at_chest":at_chest(at, lift),
            "nearest_chest":CHESTS.iter().filter(|c| TERRAIN.sky(**c) == TERRAIN.sky(at)).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).map(|c| json!({"x":c.x,"y":c.y})),
            "at_table":duel::at_table(at, lift),"owed":list(&self.owed),
            "chest":list(&self.chest),"pack":list(&gear.pack),
            "deal":self.deal.as_ref().map(|d|json!({"who":d.who,"life":d.life,"name":d.name,
                "incoming":d.incoming,"active":d.active,"terms":d.terms,
                "mine":side(&d.mine),"theirs":side(&d.theirs)}))})
    }
}

fn eligible(s: &Snapshot, id: usize) -> bool {
    let Some(f) = s.play.as_ref().and_then(|p| p.fighters.get(id)) else {
        return false;
    };
    let a = &s.actors[id];
    a.hp > 0.
        && a.kind == super::Body::Person
        && !super::stay::empty(a, f)
        && f.beast.is_none()
        && f.ghost.is_none()
        && f.wisp.is_none()
        && f.ridden.is_none()
        && f.trance.is_none()
}

fn nearby(s: &Snapshot, a: usize, b: usize) -> bool {
    a != b
        && eligible(s, a)
        && eligible(s, b)
        && s.actors[a].at.distance(s.actors[b].at) <= 4.
        && (s.actors[a].lift - s.actors[b].lift).abs() < 1.5
        && crate::bots::sees(s, a, b)
        && crate::bots::sees(s, b, a)
}

fn pair(s: &mut Snapshot, a: usize, b: usize) -> (&mut Fighter, &mut Fighter) {
    let [x, y] = s
        .play
        .as_mut()
        .unwrap()
        .fighters
        .get_disjoint_mut([a, b])
        .unwrap();
    (x, y)
}

fn invite(s: &mut Snapshot, id: usize, who: usize, life: u32) -> ResultOf<()> {
    if !nearby(s, id, who) {
        return Err("Choose somebody nearby");
    }
    let until = s.tick.saturating_add(3600);
    let (a, b) = pair(s, id, who);
    if b.life != life || a.trade.deal.is_some() || b.trade.deal.is_some() {
        return Err("Trade unavailable");
    }
    let deal = |who, f: &Fighter, incoming| Deal {
        who,
        life: f.life,
        name: f.name.clone(),
        incoming,
        active: false,
        mine: Side::default(),
        theirs: Side::default(),
        terms: None,
        ready: 0,
    };
    a.trade.deal = Some(deal(who, b, false));
    b.trade.deal = Some(deal(id, a, true));
    for f in [a, b] {
        f.trade.until = until;
        f.trade.update("Trade invitation");
    }
    Ok(())
}

fn command(s: &mut Snapshot, id: usize, op: Op) -> ResultOf<()> {
    if !eligible(s, id) {
        return Err("Trade unavailable");
    }
    if let Op::Invite { who, life } = op {
        return invite(s, id, who, life);
    }
    let me = &mut s.play.as_mut().unwrap().fighters[id];
    if let Op::Deposit { slot, count } | Op::Withdraw { slot, count } = op {
        if !at_chest(s.actors[id].at, s.actors[id].lift) || me.trade.deal.is_some() {
            return Err("Close trade and stand at a chest");
        }
        if matches!(op, Op::Deposit { .. }) {
            unlent(me, &[(slot, count)], &[Step::Store])?;
        }
        let (from, to) = if matches!(op, Op::Deposit { .. }) {
            (&mut me.gear.pack, &mut me.trade.chest)
        } else {
            (&mut me.trade.chest, &mut me.gear.pack)
        };
        put(to, part(from, slot, count)?)?;
        remove(from, slot, count);
        me.trade.update("Transferred");
        if matches!(op, Op::Deposit { .. })
            && let Some(p) = &mut me.pupil
        {
            p.note(Step::Store);
        }
        return Ok(());
    }
    let mut d = me.trade.deal.clone().ok_or("No trade")?;
    let (tick, until) = (s.tick, s.tick.saturating_add(3600));
    let (desk, ring) = (
        duel::at_table(s.actors[id].at, s.actors[id].lift),
        duel::open(s, [id, d.who]),
    );
    let (a, b) = pair(s, id, d.who);
    let mut peer = b.trade.deal.clone().ok_or("Trade closed")?;
    if op == Op::Cancel {
        for f in [a, b] {
            f.trade.close("Trade cancelled");
        }
        return Ok(());
    }
    if !d.active {
        if op != Op::Accept || !d.incoming {
            return Err("Await acceptance");
        }
        d.active = true;
        peer.active = true;
    } else if op == Op::Duel {
        let rules = d.terms.ok_or("Choose the rules of the duel first")?;
        ring?;
        if tick < d.ready {
            return Err("Something changed. Read it for a moment");
        }
        let (left, mine) = give(&a.gear.pack, &d.mine, &d.theirs)?;
        let (right, theirs) = give(&b.gear.pack, &d.theirs, &d.mine)?;
        if d.theirs.agreed {
            (a.gear.pack, b.gear.pack) = (left, right);
            for f in [a, b] {
                f.trade.close("The duel begins");
                f.trade.pack.clone_from(&f.gear.pack);
            }
            // Whoever agreed first stands on the red mark.
            duel::begin(s, [d.who, id], rules, [theirs, mine]);
            return Ok(());
        }
        d.mine.agreed = true;
    } else if op == Op::Confirm {
        if d.terms.is_some() {
            return Err("This is a duel. Agree to it or drop its rules");
        }
        if d.mine.offer.is_empty() && d.theirs.offer.is_empty() {
            return Err("Empty trade");
        }
        may_give(a, &d.mine, b)?;
        may_give(b, &d.theirs, a)?;
        let left = exchange(&a.gear.pack, &d.mine, &d.theirs, &b.gear.pack)?;
        let right = exchange(&b.gear.pack, &d.theirs, &d.mine, &a.gear.pack)?;
        if d.theirs.confirmed {
            a.gear.pack = left;
            b.gear.pack = right;
            for f in [a, b] {
                f.trade.close("Trade completed");
                if let Some(p) = &mut f.pupil {
                    p.note(Step::Trade);
                }
                f.trade.pack.clone_from(&f.gear.pack);
            }
            return Ok(());
        }
        d.mine.confirmed = true;
    } else {
        match op {
            Op::Reveal => d.mine.revealed = Some(a.gear.pack.clone()),
            Op::Offer { slot, count } => {
                d.mine.offer.retain(|(i, _)| *i != slot);
                if count > 0 {
                    d.mine.offer.push((slot, part(&a.gear.pack, slot, count)?));
                    d.mine.offer.sort_by_key(|(s, _)| *s);
                    may_give(a, &d.mine, b)?;
                }
            }
            Op::Request { item, count } => {
                if item as usize >= items::ITEMS.len() {
                    return Err("Unknown item");
                }
                d.mine.wants.retain(|(i, _)| *i != item);
                if count > 0 {
                    if d.mine.wants.len() >= items::PACK_SLOTS {
                        return Err("Too many requests");
                    }
                    d.mine.wants.push((item, count));
                }
            }
            Op::Terms { rules } => {
                if rules.is_some() && !desk {
                    return Err("Stand at the steward's table by the Oath Ring");
                }
                if rules.is_some_and(|r| !r.good()) {
                    return Err("Choose 1 to 10 minutes");
                }
                d.terms = rules;
            }
            _ => return Err("Invalid trade action"),
        }
        d.reopen(tick, &a.gear, &b.gear);
    }
    d.mirror(&mut peer);
    a.trade.deal = Some(d);
    b.trade.deal = Some(peer);
    for f in [a, b] {
        f.trade.until = until;
        f.trade.update("Trade updated");
    }
    Ok(())
}

pub(super) fn step(s: &mut Snapshot, pads: &mut [Pad]) {
    for id in process(s, pads) {
        if let Some(p) = pads.get_mut(id) {
            p.pick = None;
            p.drop = false;
            p.quaff = false;
            p.make = None;
        }
    }
    duel::bridle(s, pads);
}

/// Whether both saying this ends the deal.
fn settles(op: Op) -> bool {
    matches!(op, Op::Confirm | Op::Duel)
}
fn process(s: &mut Snapshot, pads: &[Pad]) -> Vec<usize> {
    let mut affected = Vec::new();
    let Some(play) = &s.play else { return affected };
    let n = play.fighters.len();
    for i in 0..n {
        let f = &s.play.as_ref().unwrap().fighters[i];
        if f.beast.is_some() {
            continue;
        }
        let changed = f.trade.pack.len() != f.gear.pack.len()
            || !f
                .trade
                .pack
                .iter()
                .zip(&f.gear.pack)
                .all(|(old, now)| stable(old, now));
        if let Some(d) = &f.trade.deal {
            let j = d.who;
            let Some(other) = s.play.as_ref().unwrap().fighters.get(j) else {
                s.play.as_mut().unwrap().fighters[i]
                    .trade
                    .close("Trader left");
                continue;
            };
            let paired = other.life == d.life && other.trade.points_to(i, f.life);
            if !paired || changed || s.tick >= f.trade.until || !nearby(s, i, j) {
                let (a, b) = pair(s, i, j);
                a.trade.close("Trade expired or inventory changed");
                if paired {
                    b.trade.close("Trade expired or inventory changed");
                }
            } else if d.terms.is_some() && d.mine.worn != Some(f.gear.worn) {
                // Nobody agrees to fight somebody who then puts on something else.
                let tick = s.tick;
                let (a, b) = pair(s, i, j);
                let mut mine = a.trade.deal.take().unwrap();
                mine.reopen(tick, &a.gear, &b.gear);
                mine.mirror(b.trade.deal.as_mut().unwrap());
                a.trade.deal = Some(mine);
                for f in [a, b] {
                    f.trade.update("Somebody changed what they wear");
                }
            }
        }
        if changed {
            let f = &mut s.play.as_mut().unwrap().fighters[i];
            f.trade.pack.clone_from(&f.gear.pack);
            f.trade.update("");
        }
    }
    // A cancellation or amendment submitted on this tick wins over confirmation.
    let commands = pads
        .iter()
        .take(n)
        .enumerate()
        .filter_map(|(i, p)| Some((i, p.trade?)));
    let (confirm, edits) = (
        commands.clone().filter(|(_, c)| settles(c.op)),
        commands.filter(|(_, c)| !settles(c.op)),
    );
    for (i, c) in edits.chain(confirm) {
        let trade = &s.play.as_ref().unwrap().fighters[i].trade;
        if c.revision != trade.revision {
            continue;
        }
        let peer = trade
            .deal
            .as_ref()
            .filter(|d| d.theirs.confirmed || d.theirs.agreed)
            .map(|d| d.who);
        if let Err(why) = command(s, i, c.op) {
            s.play.as_mut().unwrap().fighters[i].trade.update(why);
        } else {
            match (c.op, peer) {
                (Op::Confirm | Op::Duel, Some(j)) => affected.extend([i, j]),
                (Op::Deposit { .. } | Op::Withdraw { .. }, _) => affected.push(i),
                _ => {}
            }
        }
        let f = &mut s.play.as_mut().unwrap().fighters[i];
        f.trade.pack.clone_from(&f.gear.pack);
    }
    affected
}

#[cfg(test)]
mod tests {
    use super::super::Server;
    use super::*;

    fn stock(id: &str, count: u16) -> Thing {
        Thing {
            count,
            ..Thing::new(items::index(id).unwrap())
        }
    }
    fn market() -> Snapshot {
        let mut s = Server::sandbox(7).snapshot().clone();
        s.actors[1].at = Vec2::X;
        let (a, b) = pair(&mut s, 0, 1);
        a.gear.pack = vec![stock("Z49", 10)];
        b.gear.pack = vec![stock("T01", 3)];
        process(&mut s, &[]);
        s
    }
    fn send(s: &mut Snapshot, id: usize, op: Op) {
        let revision = s.play.as_ref().unwrap().fighters[id].trade.revision;
        let mut pads = [Pad::default(); 2];
        pads[id].trade = Some(Command { op, revision });
        process(s, &pads);
    }
    fn begin(s: &mut Snapshot) {
        let life = s.play.as_ref().unwrap().fighters[1].life;
        send(s, 0, Op::Invite { who: 1, life });
        send(s, 1, Op::Accept);
        send(s, 0, Op::Offer { slot: 0, count: 4 });
        send(s, 1, Op::Offer { slot: 0, count: 1 });
        assert!(pair(s, 0, 1).0.trade.deal.as_ref().unwrap().active);
    }
    #[test]
    fn confirmation_supersedes_a_peers_pending_slot_action() {
        let mut s = market();
        let (a, _) = pair(&mut s, 0, 1);
        let mut ring = stock("P08", 1);
        ring.rest = 100;
        a.gear.pack.push(ring);
        process(&mut s, &[]);
        begin(&mut s);
        send(&mut s, 0, Op::Offer { slot: 1, count: 1 });
        send(&mut s, 0, Op::Confirm);
        let (a, b) = pair(&mut s, 0, 1);
        a.gear.pack[1].rest = 89;
        let mut pads = [Pad::default(); 2];
        pads[0].pick = Some(items::Pick::DropSome { place: 1, count: 1 });
        pads[1].trade = Some(Command {
            revision: b.trade.revision,
            op: Op::Confirm,
        });
        step(&mut s, &mut pads);
        assert!(pads[0].pick.is_none());
        let (a, b) = pair(&mut s, 0, 1);
        assert_eq!(b.gear.pack.last().unwrap().rest, 89);
        assert_eq!(a.gear.pack[1].info().id, "T01");
    }
    #[test]
    fn the_seal_of_the_watch_is_neither_dealt_nor_stored_nor_staked() {
        let mut s = market();
        let (a, _) = pair(&mut s, 0, 1);
        a.gear.pack.insert(0, stock(items::SEAL, 1));
        process(&mut s, &[]);
        begin(&mut s);
        let (a, b) = pair(&mut s, 0, 1);
        let offers = |f: &Fighter| f.trade.deal.as_ref().unwrap().mine.offer.len();
        assert_eq!((offers(a), offers(b)), (0, 1));
        assert!(part(&a.gear.pack, 0, 1).is_err());
        assert_eq!(a.gear.pack[0].info().id, items::SEAL);
    }
    #[test]
    fn revisions_and_atomic_settlement() {
        let mut s = market();
        begin(&mut s);
        send(&mut s, 0, Op::Confirm);
        let old = pair(&mut s, 0, 1).1.trade.revision;
        send(
            &mut s,
            1,
            Op::Request {
                item: items::index("Z49").unwrap(),
                count: 5,
            },
        );
        process(
            &mut s,
            &[
                Pad::default(),
                Pad {
                    trade: Some(Command {
                        revision: old,
                        op: Op::Confirm,
                    }),
                    ..Default::default()
                },
            ],
        );
        send(&mut s, 1, Op::Confirm);
        let (a, b) = pair(&mut s, 0, 1);
        assert_eq!(b.trade.note, "Request not met");
        assert!(!a.trade.deal.as_ref().unwrap().mine.confirmed);
        send(&mut s, 0, Op::Offer { slot: 0, count: 5 });
        send(&mut s, 1, Op::Confirm);
        assert_eq!(pair(&mut s, 0, 1).0.gear.pack, vec![stock("Z49", 10)]);
        send(&mut s, 0, Op::Confirm);
        let (a, b) = pair(&mut s, 0, 1);
        assert!(a.trade.deal.is_none() && b.trade.deal.is_none());
        assert_eq!(a.gear.pack, vec![stock("Z49", 5), stock("T01", 1)]);
        assert_eq!(b.gear.pack, vec![stock("T01", 2), stock("Z49", 5)]);
    }
    #[test]
    fn disclosure_is_explicit_and_invalidated() {
        let mut s = market();
        begin(&mut s);
        assert!(
            pair(&mut s, 0, 1)
                .0
                .trade
                .deal
                .as_ref()
                .unwrap()
                .theirs
                .revealed
                .is_none()
        );
        send(&mut s, 1, Op::Reveal);
        let (a, b) = pair(&mut s, 0, 1);
        assert_eq!(
            a.trade.deal.as_ref().unwrap().theirs.revealed.as_ref(),
            Some(&b.gear.pack)
        );
        b.gear.pack.clear();
        send(&mut s, 0, Op::Confirm);
        let (a, b) = pair(&mut s, 0, 1);
        assert!(a.trade.deal.is_none() && b.trade.deal.is_none());
        assert_eq!(a.gear.pack, vec![stock("Z49", 10)]);
    }
    #[test]
    fn every_chest_opens_on_ones_own_things() {
        let mut s = market();
        s.actors[0].at = CHESTS[0] + Vec2::Y * 1.5;
        send(&mut s, 0, Op::Deposit { slot: 0, count: 7 });
        process(&mut s, &[]);
        let (a, b) = pair(&mut s, 0, 1);
        assert_eq!(a.trade.chest, vec![stock("Z49", 7)]);
        assert!(b.trade.chest.is_empty());
        // Below the chest, as in a cave, it is out of reach.
        s.actors[0].at = CHESTS[1] + Vec2::Y * 1.5;
        s.actors[0].lift = -3.;
        send(&mut s, 0, Op::Withdraw { slot: 0, count: 7 });
        assert_eq!(pair(&mut s, 0, 1).0.gear.pack, vec![stock("Z49", 3)]);
        s.actors[0].lift = 0.;
        send(&mut s, 0, Op::Withdraw { slot: 0, count: 7 });
        assert_eq!(pair(&mut s, 0, 1).0.gear.pack, vec![stock("Z49", 10)]);
    }
}
