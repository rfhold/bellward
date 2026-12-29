//! Private editor: only completed trade operations leave the panel.
use super::page::*;
use crate::{grounds::Session, keys::Act};
use bellward_effects::{
    Range,
    sim::{
        Body, Fighter, Snapshot,
        duel::Rules,
        items::{self, ITEMS, Thing},
        trade::{Command, Op, Side, at_chest, stable},
    },
};
use bevy::input::keyboard::{Key, KeyboardInput};

#[derive(Default)]
pub struct Panel {
    text: String,
    error: &'static str,
    page: usize,
    find: Option<String>,
    draft: Option<(u32, Vec<Thing>)>,
}

pub(super) fn nearby(s: &Snapshot, who: usize) -> bool {
    let me = s.you();
    let Some(other) = s.actors.get(who) else {
        return false;
    };
    who != me
        && s.actors[me].hp > 0.
        && other.hp > 0.
        && other.kind == Body::Person
        && other.at.distance(s.actors[me].at) <= 4.
        && (other.lift - s.actors[me].lift).abs() < 1.5
        && s.play.as_ref().is_some_and(|p| {
            p.fighters.get(who).is_some_and(|f| {
                f.beast.is_none()
                    && f.wisp.is_none()
                    && f.ghost.is_none()
                    && f.trance.is_none()
                    && f.ridden.is_none()
            })
        })
        && bellward_effects::bots::sees(s, me, who)
        && bellward_effects::bots::sees(s, who, me)
}

fn command(s: &Snapshot, text: &str) -> Result<Command, &'static str> {
    let f = s.controlled();
    let t = &f.trade;
    let revision = t.revision;
    let words: Vec<_> = text.split_whitespace().collect();
    let stack = |all: &[Thing], slot: &str, count: &str, remove: bool| {
        let slot = slot.parse::<usize>().map_err(|_| "Use a slot number.")?;
        let count = count
            .parse::<u16>()
            .map_err(|_| "Use a whole count up to 65535.")?;
        if count == 0 && remove {
            return Ok((slot, count));
        }
        let thing = all.get(slot).ok_or("No such slot.")?;
        if count == 0 || count > thing.count {
            return Err("Choose a positive count within that stack.");
        }
        Ok((slot, count))
    };
    let op = match words.as_slice() {
        ["invite", who] if t.deal.is_none() => {
            let who = who.parse().map_err(|_| "Use the number beside a name.")?;
            if !nearby(s, who) {
                return Err("Choose a visible person within 4 m.");
            }
            Op::Invite {
                who,
                life: s.play.as_ref().unwrap().fighters[who].life,
            }
        }
        ["cancel"] if t.deal.is_some() => Op::Cancel,
        ["accept"] if t.deal.as_ref().is_some_and(|d| d.incoming && !d.active) => Op::Accept,
        ["deposit" | "withdraw", slot, count] if t.deal.is_none() => {
            if !at_chest(s.actors[s.you()].at, s.actors[s.you()].lift) {
                return Err("Stand at a chest.");
            }
            if words[0] == "deposit" {
                let (slot, count) = stack(&f.gear.pack, slot, count, false)?;
                Op::Deposit { slot, count }
            } else {
                let (slot, count) = stack(&t.chest, slot, count, false)?;
                Op::Withdraw { slot, count }
            }
        }
        _ if !t.deal.as_ref().is_some_and(|d| d.active) => {
            return Err("Use a command shown above.");
        }
        ["reveal"] => Op::Reveal,
        ["confirm", n] if n.parse() == Ok(revision) => Op::Confirm,
        ["confirm", ..] => {
            return Err("Review both sides and type the current confirmation number.");
        }
        ["duel"] => Op::Terms {
            rules: Some(Rules::default()),
        },
        ["duel", "off"] => Op::Terms { rules: None },
        ["agree", n] if n.parse() == Ok(revision) => Op::Duel,
        ["agree", ..] => {
            return Err("Review the stakes and rules and type the current number.");
        }
        ["offer", slot, count] => {
            let (slot, count) = stack(&f.gear.pack, slot, count, true)?;
            Op::Offer { slot, count }
        }
        ["request", id, count] => Op::Request {
            item: items::index(&id.to_ascii_uppercase()).ok_or("Use an item ID from find.")?,
            count: count
                .parse()
                .map_err(|_| "Use a whole count up to 65535.")?,
        },
        _ => return Err("Use a command shown above."),
    };
    Ok(Command { revision, op })
}

impl Panel {
    fn submit(&mut self, s: &Snapshot, out: &mut Option<Command>) -> Result<(), &'static str> {
        let text = std::mem::take(&mut self.text);
        let draft = self.draft.take();
        let text = text.trim();
        if text.is_empty() {
            return Ok(());
        }
        if text == "pack" || text == "find" || text.starts_with("find ") {
            self.find = text.strip_prefix("find").map(|q| q.trim().to_string());
            self.page = 0;
            return Ok(());
        }
        let f = s.controlled();
        if draft.is_some_and(|(revision, pack)| {
            revision != f.trade.revision
                || pack.len() != f.gear.pack.len()
                || !pack
                    .iter()
                    .zip(&f.gear.pack)
                    .all(|(old, now)| stable(old, now))
        }) {
            return Err("Things changed as you typed. Check the current terms and try again.");
        }
        if out.is_some() {
            return Err("Wait for your last command.");
        }
        *out = Some(command(s, text)?);
        self.page = 0;
        Ok(())
    }

    pub fn keys<'a>(
        &mut self,
        g: &Range,
        keys: impl Iterator<Item = &'a KeyboardInput>,
        out: &mut Option<Command>,
    ) -> bool {
        let s = g.server.snapshot();
        let f = s.controlled();
        let mut close = false;
        for k in keys.filter(|k| k.state.is_pressed()) {
            if close || (k.repeat && k.logical_key != Key::Backspace) {
                continue;
            }
            match k.logical_key {
                Key::Escape => close = true,
                Key::Enter => self.error = self.submit(s, out).err().unwrap_or(""),
                Key::PageDown | Key::PageUp => {
                    let last = pages(&columns(s, f, self)) - 1;
                    self.page = if k.logical_key == Key::PageDown {
                        (self.page + 1).min(last)
                    } else {
                        self.page.min(last).saturating_sub(1)
                    };
                }
                Key::Home => self.page = 0,
                Key::Backspace => {
                    self.text.pop();
                }
                _ => {
                    if self.text.is_empty() {
                        self.draft = Some((f.trade.revision, f.gear.pack.clone()));
                    }
                    let chars = k
                        .text
                        .iter()
                        .flat_map(|t| t.chars())
                        .filter(|c| (' '..='~').contains(c));
                    self.text.extend(
                        chars
                            .take(60 - self.text.len())
                            .map(|c| c.to_ascii_lowercase()),
                    );
                }
            }
        }
        close
    }
}

type Lines = Vec<(String, u32)>;

fn thing(lines: &mut Lines, label: &str, slot: usize, t: &Thing) {
    let i = t.info();
    lines.push((
        format!("{label}{slot}:  {} x {}  [{}]", t.count, i.name, i.id),
        CREAM,
    ));
    if t.uses > 0 {
        lines.push((format!("    {} uses", t.uses), MUTED));
    }
    for page in &t.pages {
        lines.push((
            format!(
                "    {} ({} uses)",
                ITEMS[page.item as usize].name, page.uses
            ),
            MUTED,
        ));
    }
    if t.runes != [0; 7] {
        lines.push((format!("    Runes: {:?}", t.runes), MUTED));
    }
}

fn inventory(lines: &mut Lines, pack: &[Thing]) {
    if pack.is_empty() {
        lines.push(("Empty".into(), MUTED));
    }
    for (slot, t) in pack.iter().enumerate() {
        thing(lines, "Slot ", slot, t);
    }
}

fn side(lines: &mut Lines, name: &str, side: &Side) {
    let (state, tone) = if side.agreed {
        ("agrees to the duel", GOOD)
    } else if side.confirmed {
        ("confirmed", GOOD)
    } else {
        ("unconfirmed", BRASS)
    };
    lines.push((format!("{name}  /  {state}"), tone));
    lines.push(("Offer".into(), PARTY));
    if side.offer.is_empty() {
        lines.push(("Nothing".into(), MUTED));
    }
    for (slot, t) in &side.offer {
        thing(lines, "Offer ", *slot, t);
    }
    lines.push(("Requests".into(), PARTY));
    if side.wants.is_empty() {
        lines.push(("Nothing".into(), MUTED));
    }
    for &(item, count) in &side.wants {
        let i = ITEMS[item as usize];
        lines.push((format!("Wants {count} x {}  [{}]", i.name, i.id), CREAM));
    }
    if let Some(worn) = &side.worn {
        lines.push(("Would fight in".into(), PARTY));
        for i in worn.iter().flatten() {
            lines.push((ITEMS[usize::from(*i)].name.into(), CREAM));
        }
    }
    if let Some(pack) = &side.revealed {
        lines.push(("Shared pack".into(), PARTY));
        inventory(lines, pack);
    } else {
        lines.push(("Pack private".into(), MUTED));
    }
}

fn columns(s: &Snapshot, f: &Fighter, panel: &Panel) -> [Lines; 3] {
    let mut cols = [vec![], vec![], vec![]];
    let [pack, mine, theirs] = &mut cols;
    if let Some(q) = &panel.find {
        pack.push((format!("Catalog: {q}"), BRASS));
        for i in ITEMS.iter().filter(|i| {
            i.name.to_ascii_lowercase().contains(q) || i.id.to_ascii_lowercase().contains(q)
        }) {
            pack.push((format!("{}  {}", i.id, i.name), CREAM));
        }
    } else {
        pack.push(("Your pack  /  slot: count x item [ID]".into(), BRASS));
        inventory(pack, &f.gear.pack);
    }
    if let Some(d) = &f.trade.deal {
        side(mine, "You", &d.mine);
        side(theirs, &d.name, &d.theirs);
    } else {
        mine.push(("Within 4 m  /  number: name".into(), BRASS));
        for (i, other) in s.play.as_ref().unwrap().fighters.iter().enumerate() {
            if nearby(s, i) {
                let name = if other.name.is_empty() {
                    crate::grounds::HUMANS[other.human]
                } else {
                    &other.name
                };
                mine.push((format!("{i}:  {name}"), CREAM));
            }
        }
        if mine.len() == 1 {
            mine.push(("Nobody in reach".into(), MUTED));
        }
        theirs.push(("Personal chest".into(), BRASS));
        if at_chest(s.actors[s.you()].at, s.actors[s.you()].lift) {
            inventory(theirs, &f.trade.chest);
        } else {
            theirs.push(("Stand at a chest.".into(), MUTED));
        }
    }
    cols
}

const ROWS: usize = 23;
fn pages(cols: &[Lines; 3]) -> usize {
    cols.iter()
        .map(|c| c.len().div_ceil(ROWS))
        .max()
        .unwrap()
        .max(1)
}

pub fn paint(o: &mut Page, p: &Session, g: &Range) {
    let s = g.server.snapshot();
    if s.local != s.you() {
        return;
    }
    let f = s.controlled();
    let t = &f.trade;
    let Some(panel) = &p.trade else {
        if let Some(d) = t
            .deal
            .as_ref()
            .filter(|_| p.shop.is_none() && p.stake.is_none())
        {
            let action = if d.incoming && !d.active {
                "Trade invitation from"
            } else {
                "Trade with"
            };
            let key = p
                .keys
                .name(Act::Trade)
                .unwrap_or_else(|| "Bind Trade in Keys".into());
            o.rimmed(
                o.w * 0.5,
                86.,
                &format!("{action} {}  [{key}]", d.name),
                SMALL,
                BRASS,
            );
        }
        return;
    };
    let r = Rect::new((o.w - 1050.) * 0.5, (o.h - 600.) * 0.5, 1050., 600.);
    o.sheet(r);
    let (x, y) = (r.x + 16., r.y + 24.);
    let (title, help) = match &t.deal {
        Some(d) if let Some(rules) = d.terms => (
            format!(
                "Duel with {}: {}   /   agree {}",
                d.name,
                rules.text(),
                t.revision
            ),
            "The winner gets both offers.    offer SLOT COUNT    agree NUMBER agrees to these stakes and rules.    duel off: an ordinary trade again    cancel",
        ),
        Some(d) if d.active => (
            format!("Trade with {}   /   confirm {}", d.name, t.revision),
            "offer SLOT COUNT    request ID COUNT    0 removes a line.    reveal shares your pack.    confirm NUMBER agrees.    duel: fight for it, at the Oath Ring    cancel",
        ),
        Some(d) if d.incoming => (
            format!("{} invites you to trade", d.name),
            "accept to start trading    cancel to decline",
        ),
        Some(d) => (
            format!("Waiting for {}", d.name),
            "cancel to withdraw your invitation",
        ),
        None => (
            "Trade and personal chest".into(),
            "invite NUMBER    deposit PACK_SLOT COUNT    withdraw CHEST_SLOT COUNT",
        ),
    };
    o.text(x, y, &title, SMALL, BRASS);
    o.text(x, y + 23., help, SMALL, CREAM);
    o.text(x, y + 44., "find NAME searches item IDs and names.    pack returns to your items.    PgUp / PgDn: pages    Home: first page    Esc: close without cancelling", SMALL, MUTED);
    o.rule(x, y + 58., 1018.);
    let cols = columns(s, f, panel);
    let pages = pages(&cols);
    let page = panel.page.min(pages - 1);
    o.right(
        x + 1018.,
        y,
        &format!("Page {} / {pages}", page + 1),
        SMALL,
        PARTY,
    );
    for (i, col) in cols.iter().enumerate() {
        let start = page.min(col.len().saturating_sub(1) / ROWS) * ROWS;
        for (j, (line, tone)) in col.iter().skip(start).take(ROWS).enumerate() {
            o.text(
                x + 342. * i as f32,
                y + 81. + 18. * j as f32,
                line,
                Page::fit(line, 335.),
                *tone,
            );
        }
    }
    o.rule(x, y + 492., 1018.);
    o.text(x, y + 513., &t.note, SMALL, GOOD);
    o.text(x, y + 532., panel.error, SMALL, BAD);
    o.text(
        x,
        y + 555.,
        &format!("Private command  >  {}_", panel.text),
        SMALL,
        CREAM,
    );
    o.right(x + 1018., y + 555., "Enter: submit", SMALL, BRASS);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::sim::{
        Server,
        trade::{CHESTS, Deal},
    };

    #[test]
    fn trade_terms_are_private_and_bound_to_the_revision() {
        let mut server = Server::sandbox(35);
        let coin = items::index("Z49").unwrap();
        let f = &mut server.stage().1.fighters[0];
        f.gear.pack = vec![Thing {
            count: 8,
            ..Thing::new(coin)
        }];
        f.trade.revision = 9;
        f.trade.deal = Some(Deal {
            who: 2,
            life: 17,
            name: "Fern".into(),
            incoming: true,
            active: false,
            mine: Side::default(),
            theirs: Side::default(),
            ..Deal::default()
        });
        assert_eq!(command(server.snapshot(), "accept").unwrap().op, Op::Accept);
        assert!(command(server.snapshot(), "reveal").is_err());
        let deal = server.stage().1.fighters[0].trade.deal.as_mut().unwrap();
        deal.active = true;
        deal.theirs.offer.push((2, Thing::new(coin)));
        deal.mine.wants.push((coin, 3));
        let s = server.snapshot();
        let op = |text| command(s, text).unwrap().op;
        assert_eq!(op("offer 0 8"), Op::Offer { slot: 0, count: 8 });
        assert_eq!(op("offer 0 0"), Op::Offer { slot: 0, count: 0 });
        assert!(command(s, "offer 0 9").is_err());
        assert_eq!(
            op("request z49 0"),
            Op::Request {
                item: coin,
                count: 0
            }
        );
        assert_eq!(op("reveal"), Op::Reveal);
        assert_eq!(op("cancel"), Op::Cancel);
        assert!(command(s, "confirm 8").is_err());
        assert_eq!(
            command(s, "confirm 9").unwrap(),
            Command {
                revision: 9,
                op: Op::Confirm
            }
        );
        assert!(command(s, "agree 8").is_err());
        assert_eq!(op("agree 9"), Op::Duel);
        assert_eq!(op("duel off"), Op::Terms { rules: None });
        let mut panel = Panel {
            text: "confirm 9".into(),
            draft: Some((8, s.controlled().gear.pack.clone())),
            ..Panel::default()
        };
        let mut out = None;
        assert!(panel.submit(s, &mut out).is_err());
        assert!(out.is_none());
        let [_, mine, theirs] = columns(s, s.controlled(), &panel);
        assert!(mine.iter().any(|l| l.0.starts_with("Wants 3")));
        assert!(theirs.iter().any(|l| l.0.starts_with("Offer 2")));
        assert!(theirs.iter().any(|l| l.0 == "Pack private"));
    }

    #[test]
    fn chest_uses_distinct_zero_based_slot_lists() {
        let mut server = Server::sandbox(35);
        let (actors, play) = server.stage();
        actors[0].at = CHESTS[0] + glam::Vec2::Y * 1.5;
        let coin = Thing::new(items::index("Z49").unwrap());
        play.fighters[0].gear.pack = vec![coin.clone()];
        play.fighters[0].trade.chest = vec![coin.clone(), coin];
        let s = server.snapshot();
        assert_eq!(
            command(s, "deposit 0 1").unwrap().op,
            Op::Deposit { slot: 0, count: 1 }
        );
        assert_eq!(
            command(s, "withdraw 1 1").unwrap().op,
            Op::Withdraw { slot: 1, count: 1 }
        );
        assert!(command(s, "deposit 1 1").is_err());
        assert!(command(s, "withdraw 1 0").is_err());
        server.stage().0[0].at += glam::Vec2::splat(10.);
        assert!(command(server.snapshot(), "withdraw 1 1").is_err());
    }
}
