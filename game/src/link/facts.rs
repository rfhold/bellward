//! An optional, local record of one run. The writer sees bodies and their actions only.
use super::places;
use crate::sim::{
    Actor, Deed, Event, Fighter, Gear, Lack, Numbers, Pad, Refusal, Server, Skill, Snapshot,
    items::{self, BELT, ITEMS, ItemIndex, OFF, RUNES},
    stay,
    trace::{Change, Via},
};
use glam::Vec2;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{self, BufWriter, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

const RATE: u64 = 60;
const STOCK: u64 = RATE * 60;
const STUCK: u64 = RATE * 5;

struct Log {
    out: BufWriter<File>,
    seq: u64,
    tick: u64,
    unexplained: u64,
}

impl Log {
    fn record(&mut self, event: &str, who: Option<&str>, mut fields: Value) -> io::Result<()> {
        self.seq += 1;
        fields["seq"] = self.seq.into();
        fields["tick"] = self.tick.into();
        fields["event"] = event.into();
        if let Some(name) = who {
            fields["who"] = name.into();
        }
        serde_json::to_writer(&mut self.out, &fields)?;
        self.out.write_all(b"\n")
    }
}

fn name(item: ItemIndex) -> &'static str {
    ITEMS[usize::from(item)].name
}

fn stock(gear: &Gear) -> BTreeMap<&'static str, u32> {
    let mut counts = BTreeMap::new();
    for (i, item) in gear.worn.iter().enumerate() {
        if let Some(item) = item
            && !(i == OFF && gear.two_handed())
        {
            *counts.entry(name(*item)).or_default() += 1;
        }
    }
    for item in gear.belt.iter().flatten() {
        *counts.entry(name(*item)).or_default() += 1;
    }
    for thing in &gear.pack {
        *counts.entry(thing.info().name).or_default() += u32::from(thing.count);
        for (id, count) in RUNES.into_iter().zip(thing.runes) {
            if count != 0 {
                *counts.entry(name(items::index(id).unwrap())).or_default() += u32::from(count);
            }
        }
    }
    for page in gear
        .book
        .iter()
        .chain(gear.pack.iter().flat_map(|t| &t.pages))
    {
        *counts.entry(name(page.item)).or_default() += 1;
    }
    counts
}

fn hp(f: &Fighter, p: &Actor) -> f32 {
    f.wisp.map_or(p.hp, |w| w.health)
}

struct Body {
    revision: u32,
    reputation: i8,
    life: u32,
    who: String,
    mob: bool,
    health: f32,
    levels: [u8; Skill::ALL.len()],
    visited: HashSet<&'static str>,
    from: Vec2,
    trying: u64,
}

impl Body {
    fn join(log: &mut Log, f: &Fighter, p: &Actor, n: &Numbers) -> io::Result<Self> {
        let mob = f.beast.as_ref().map(|b| b.kind.name());
        let who = match mob {
            Some(kind) => format!("{kind}#{}", f.life),
            None => f.name.clone(),
        };
        let levels = Skill::ALL.map(|s| f.level(s, n));
        let mut known = BTreeMap::new();
        if mob.is_none() {
            for (skill, level) in Skill::ALL.into_iter().zip(levels) {
                known.insert(skill.name(), level);
            }
        }
        let health = hp(f, p);
        log.record(
            "join",
            Some(&who),
            json!({
                "mob": mob, "hp": health, "levels": known, "x": p.at.x, "z": p.at.y
            }),
        )?;
        let mut body = Self {
            revision: f.trade.revision,
            reputation: f.reputation,
            life: f.life,
            who,
            mob: mob.is_some(),
            health,
            levels,
            visited: HashSet::new(),
            from: p.at,
            trying: 0,
        };
        body.stock(log, f)?;
        body.visit(log, p.at)?;
        Ok(body)
    }
    fn stock(&self, log: &mut Log, f: &Fighter) -> io::Result<()> {
        if !self.mob {
            log.record("stock", Some(&self.who), json!({"items": stock(&f.gear)}))?;
        }
        Ok(())
    }
    fn visit(&mut self, log: &mut Log, at: Vec2) -> io::Result<()> {
        if !self.mob && self.health > 0. {
            for (spot, _) in places::near(at, 4.) {
                if self.visited.insert(spot.name) {
                    log.record(
                        "visit",
                        Some(&self.who),
                        json!({
                            "place": spot.name, "x": at.x, "z": at.y
                        }),
                    )?;
                }
            }
        }
        Ok(())
    }
    fn lack(&self, log: &mut Log, why: Lack) -> io::Result<()> {
        let (item, count) = match why {
            Lack::Item(i, count) => (name(i), count),
            Lack::Fuel => ("Log", 1),
            Lack::Tool(i) => (BELT[i].0, 1),
            _ => return Ok(()),
        };
        log.record(
            "lack",
            Some(&self.who),
            json!({"item": item, "count": count}),
        )
    }
    fn step(&mut self, log: &mut Log, f: &Fighter, p: &Actor, moving: bool) -> io::Result<()> {
        self.reconcile(log, hp(f, p), p.at)?;
        if self.mob {
            return Ok(());
        }
        for event in &f.events {
            let (what, fields) = match *event {
                Event::Level(s, level) => {
                    self.levels[s as usize] = level;
                    ("level", json!({"skill": s.name(), "level": level}))
                }
                Event::Found {
                    item, count, skill, ..
                } => (
                    "found",
                    json!({"item": item.map(name), "count": count, "skill": skill.name()}),
                ),
                Event::Made {
                    item, count, skill, ..
                } => (
                    "made",
                    json!({"item": name(item), "count": count, "skill": skill.name()}),
                ),
                Event::Lost { lost, .. } => ("lost", json!({"item": name(lost), "count": 1})),
                Event::Refused(Refusal::Lacks(why)) => {
                    self.lack(log, why)?;
                    continue;
                }
                _ => continue,
            };
            log.record(what, Some(&self.who), fields)?;
        }
        if log.tick.is_multiple_of(STOCK) {
            self.stock(log, f)?;
        }
        if log.tick.is_multiple_of(10) {
            self.visit(log, p.at)?;
        }
        if !moving || self.health <= 0. || p.at.distance(self.from) > 0.5 {
            self.trying = 0;
            self.from = p.at;
        } else {
            self.trying += 1;
            if self.trying == STUCK {
                log.record(
                    "stuck",
                    Some(&self.who),
                    json!({
                        "x": p.at.x, "z": p.at.y, "seconds": STUCK / RATE
                    }),
                )?;
            }
        }
        Ok(())
    }
    fn source(&self, via: Via) -> Value {
        use Skill::{Archery, Devotion, Strength};
        let (cause, how, weapon, skill) = match via {
            Via::Blow(action, weapon) => (json!(action), "melee", weapon, Some(Strength)),
            Via::Arrow(bow, _) => (json!("bow"), "arrow", Some(bow), Some(Archery)),
            Via::Magic(spell) => (json!(spell), "spell", None, Some(Skill::of(spell))),
            Via::Water(spell) => (json!(spell), "water", None, Some(Skill::of(spell))),
            Via::Falls(_) => (json!("waterfall"), "water", None, None),
            Via::SelfCast => (json!("mend"), "self", None, Some(Devotion)),
            Via::Roll => (json!("roll"), "grip", None, None),
            Via::Equipment(name) => (json!(name), "equipment", Some(name), None),
            Via::Poison(action) => (json!(action), "poison", None, None),
            Via::Food(item) => (json!(name(item)), "eat", None, None),
            Via::Potion(item) => (json!(name(item)), "drink", None, None),
            Via::MealFade => (json!("meal"), "fade", None, None),
            Via::Care => (json!("care"), "mount", None, Some(Skill::Taming)),
            Via::Feed => (json!("Wheat"), "feed", None, Some(Skill::Taming)),
            Via::ReviveMount => (json!("Health potion"), "revive_mount", None, None),
        };
        let skill = skill.filter(|_| !self.mob);
        let level = skill.map(|s| match via {
            Via::Arrow(_, level) => level,
            _ => self.levels[s as usize],
        });
        json!({"by": self.who, "cause": cause, "via": how, "weapon": weapon,
               "skill": skill.map(Skill::name), "level": level})
    }
    fn health(&mut self, log: &mut Log, after: f32, at: Vec2, mut source: Value) -> io::Result<()> {
        let old = self.health;
        let what = if old > after { "hurt" } else { "heal" };
        source["amount"] = (f64::from(old) - f64::from(after)).abs().into();
        source["hp"] = after.into();
        log.record(what, Some(&self.who), source.clone())?;
        if after <= 0. && old > 0. {
            source.as_object_mut().unwrap().remove("amount");
            source.as_object_mut().unwrap().remove("hp");
            source["x"] = at.x.into();
            source["z"] = at.y.into();
            log.record("death", Some(&self.who), source)?;
        } else if old <= 0. && after > 0. {
            log.record("rise", Some(&self.who), json!({"hp": after}))?;
        }
        self.health = after;
        Ok(())
    }
    /// Check both ends of every change, so a heal cannot mask a missing wound.
    fn reconcile(&mut self, log: &mut Log, now: f32, at: Vec2) -> io::Result<()> {
        if now == self.health {
            return Ok(());
        }
        if self.health <= 0. && now > 0. {
            self.health = now;
            return log.record("rise", Some(&self.who), json!({"hp": now}));
        }
        if now < self.health {
            log.unexplained += 1;
        }
        self.health(
            log,
            now,
            at,
            json!({
                "by": "unknown", "cause": "unexplained", "via": "unknown",
                "weapon": null, "skill": null, "level": null
            }),
        )
    }
}

pub struct Facts {
    log: Log,
    bodies: Vec<Option<Body>>,
}
impl Facts {
    /// Start at tick zero, refusing to replace any previous run.
    pub fn create(path: impl AsRef<Path>, server: &mut Server) -> io::Result<Self> {
        let file = File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?;
        let mut log = Log {
            out: BufWriter::new(file),
            tick: 0,
            seq: 0,
            unexplained: 0,
        };
        let places: Vec<_> = places::all().iter().map(|p| p.name).collect();
        log.record(
            "start",
            None,
            json!({"version": 1, "rate": RATE, "places": places}),
        )?;
        let mut facts = Self {
            log,
            bodies: vec![],
        };
        facts.present(server.snapshot())?;
        facts.log.out.flush()?;
        server.trace(true);
        Ok(facts)
    }
    fn present(&mut self, s: &Snapshot) -> io::Result<()> {
        let play = s.play.as_ref().unwrap();
        self.bodies.resize_with(play.fighters.len(), || None);
        for ((slot, f), p) in self.bodies.iter_mut().zip(&play.fighters).zip(&s.actors) {
            let empty = stay::empty(p, f);
            if slot.as_ref().is_some_and(|b| empty || f.life != b.life) {
                self.log
                    .record("leave", Some(&slot.take().unwrap().who), json!({}))?;
            }
            if !empty && slot.is_none() {
                *slot = Some(Body::join(&mut self.log, f, p, &play.balance)?);
            }
        }
        Ok(())
    }
    /// Run the normal simulation and write this tick before the next can clear its events.
    pub fn step(&mut self, server: &mut Server, pads: &[Pad]) -> io::Result<()> {
        self.present(server.snapshot())?;
        self.log.tick += 1;
        // A script can turn back before it ever asks a station to make anything.
        let play = server.snapshot().play.as_ref().unwrap();
        for ((pad, slot), f) in pads.iter().zip(&self.bodies).zip(&play.fighters) {
            if let (Some(item), Some(body)) = (pad.check_recipe, slot)
                && !body.mob
                && body.health > 0.
                && let Err(why) = play.requirements(f, item, None)
            {
                body.lack(&mut self.log, why)?;
            }
        }
        server.play_step(pads);
        let s = server.snapshot();
        let play = s.play.as_ref().unwrap();
        for judgment in &play.judgments {
            self.log
                .record("incident", None, json!({"resolution": judgment}))?;
        }
        for (slot, f) in self.bodies.iter_mut().zip(&play.fighters) {
            let Some(body) = slot.as_mut().filter(|b| !b.mob && b.life == f.life) else {
                continue;
            };
            if body.reputation != f.reputation {
                self.log.record(
                    "reputation",
                    Some(&body.who),
                    json!({
                        "before":body.reputation,"after":f.reputation
                    }),
                )?;
                body.reputation = f.reputation;
            }
            if body.revision != f.trade.revision {
                body.revision = f.trade.revision;
                if !f.trade.note.is_empty() {
                    self.log.record(
                        "trade",
                        Some(&body.who),
                        json!({
                            "revision":body.revision,"note":f.trade.note,
                            "peer":f.trade.deal.as_ref().map(|d|&d.name)
                        }),
                    )?;
                }
            }
        }
        for &change in play.trace.changes() {
            match change {
                Change::Health {
                    id,
                    before,
                    after,
                    by,
                    via,
                } => {
                    let Some(source) = self.bodies.get(by).and_then(Option::as_ref) else {
                        return Err(io::Error::other(format!(
                            "missing source of health change: {by}"
                        )));
                    };
                    let source = source.source(via);
                    let Some(body) = self.bodies.get_mut(id).and_then(Option::as_mut) else {
                        return Err(io::Error::other(format!(
                            "missing recipient of health change: {id}"
                        )));
                    };
                    let at = match via {
                        Via::Falls(at) => at,
                        _ => s.actors[id].at,
                    };
                    body.reconcile(&mut self.log, before, at)?;
                    body.health(&mut self.log, after, at, source)?;
                }
                Change::Item {
                    id,
                    deed,
                    item,
                    count,
                } => {
                    let what = match deed {
                        Deed::Took => "took",
                        Deed::Dropped => "dropped",
                        Deed::Ate => "ate",
                        Deed::Drank => "drank",
                    };
                    let Some(body) = self.bodies.get(id).and_then(Option::as_ref) else {
                        return Err(io::Error::other(format!("missing owner of item: {id}")));
                    };
                    self.log.record(
                        what,
                        Some(&body.who),
                        json!({"item": name(item), "count": count}),
                    )?;
                }
            }
        }
        self.present(s)?;
        for (i, slot) in self.bodies.iter_mut().enumerate() {
            let Some(body) = slot else { continue };
            let f = &play.fighters[i];
            let controls = f.ridden.unwrap_or(i);
            let tries =
                f.trance.is_none() && pads.get(controls).is_some_and(|p| p.movement != Vec2::ZERO);
            body.step(&mut self.log, f, &s.actors[i], tries)?;
        }
        if self.log.tick.is_multiple_of(RATE) {
            self.log.out.flush()?;
        }
        Ok(())
    }
    pub fn finish(mut self, server: &mut Server) -> io::Result<()> {
        server.trace(false);
        let s = server.snapshot();
        self.present(s)?;
        for ((slot, f), p) in self
            .bodies
            .iter_mut()
            .zip(&s.play.as_ref().unwrap().fighters)
            .zip(&s.actors)
        {
            if let Some(body) = slot {
                body.reconcile(&mut self.log, hp(f, p), p.at)?;
                body.stock(&mut self.log, f)?;
            }
        }
        self.log
            .record("finish", None, json!({"unexplained": self.log.unexplained}))?;
        self.log.out.flush()?;
        self.log.out.get_ref().sync_all()
    }
}
