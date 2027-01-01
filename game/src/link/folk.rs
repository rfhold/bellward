//! People of the game itself: shopkeepers, guards, outlaws, and who teaches on the island in the sky.
//! They live in a saved world like everybody else, but no author leads them. A script of the game
//! does, and speaks with written lines, so they cost nothing to run. Who they are stands in `assets/land/folk.txt`.
use super::{
    moment::Moment,
    sheet::{self, Folder, Ground, Sheet},
};
use crate::sim::{
    BODIES, Fighter, Numbers, Skill, Skills,
    bell::{self, Step},
    foot,
    items::{self, ITEMS, ItemIndex, Kind, PACK_SLOTS, Thing},
    rules::START_RUNES,
    start::{GROWN, START},
};
use crate::terrain::TERRAIN;
use bellward_mind::{Draft, Mind};
use glam::Vec2;
use std::{collections::BTreeMap, fmt::Write as _, io, sync::LazyLock};

/// Ticks between two deliveries, ten minutes.
pub const RESTOCK: u32 = 10 * 60 * 60;
/// Planted people heal by themselves after so many seconds without a new wound, and get so much
/// health in a second. They eat nothing, and rise from the grave with little.
const CALM: u32 = 20;
const HEAL: f32 = 2.;
/// The health of a planted one a second ago, and the seconds since it last fell.
#[derive(Default)]
pub struct Calm(f32, u32);
impl Calm {
    /// Once a second.
    pub fn heal(&mut self, hp: &mut f32, most: f32) {
        self.1 = if *hp < self.0 { 0 } else { self.1 + 1 };
        if *hp > 0. && *hp < most && self.1 >= CALM {
            *hp = (*hp + HEAL).min(most);
        }
        self.0 = *hp;
    }
}
/// Places in the pack that a new shop leaves free for what it buys.
const SPARE: usize = 8;
/// Level of a guard in all that counts in a fight.
const WATCH: u8 = 60;
/// The same of an outlaw.
const ROGUE: u8 = 36;
/// Metres in which outlaws belong to one band.
const BAND: f32 = 60.;
/// Seconds until a fallen outlaw comes back for its things.
pub const GONE: f32 = 420.;
pub const COIN: &str = "Z49";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Shop,
    Guard,
    /// Tells pupils what to do, and shows it.
    Teacher,
    /// Greets at the open gate of the Old Bell.
    Warden,
    /// Of the Oath Ring.
    Steward,
    Herald,
    /// Holds a fort. Everybody may fight it, see `Fighter::outlaw`.
    Outlaw,
}
/// So many coins for so many pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price {
    pub item: ItemIndex,
    pub coins: u16,
    pub pieces: u16,
    /// Pieces of a full shop. 0 for what it only buys.
    pub stock: u16,
}
#[derive(Clone, Debug)]
pub struct Folk {
    pub name: String,
    pub human: usize,
    pub at: Vec2,
    pub looks: Vec2,
    pub role: Role,
    pub kit: Vec<&'static str>,
    pub hello: String,
    pub sell: Vec<Price>,
    pub buy: Vec<Price>,
    /// Where a guard goes from its own place.
    pub posts: Vec<Vec2>,
    /// What a steward says, line by line.
    pub says: Vec<String>,
    /// What pupils hear, by the word of the step that they have open.
    pub lessons: Vec<(String, String)>,
    /// What each pupil gets once, how many, and how many a teacher holds.
    pub gifts: Vec<(ItemIndex, u16, u16)>,
    /// Middle and radius of the ring in which a teacher spars, or of the inside of a fort.
    pub ring: Option<(Vec2, f32)>,
    /// Coins that an outlaw takes for the road.
    pub toll: u16,
    /// A shop that also trades with murderers.
    pub open: bool,
}

pub static ALL: LazyLock<Vec<Folk>> = LazyLock::new(|| {
    read(include_str!("../../assets/land/folk.txt")).unwrap_or_else(|e| panic!("folk.txt: {e}"))
});
pub fn find(name: &str) -> Option<&'static Folk> {
    ALL.iter().find(|f| f.name == name)
}

fn read(text: &str) -> Result<Vec<Folk>, String> {
    let mut all: Vec<Folk> = vec![];
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let wrong = || format!("line {}: {line}", i + 1);
        let words: Vec<_> = line.split_whitespace().collect();
        if let ["folk", name, human, at, looks, role, ref kit @ ..] = words[..] {
            let human: usize = human.parse().map_err(|_| wrong())?;
            let known = |id: &&str| items::index(id).map(|i| ITEMS[usize::from(i)].id);
            all.push(Folk {
                name: (Some(name)
                    .filter(|n| sheet::good_name(n))
                    .ok_or_else(wrong)?)
                .into(),
                human: human
                    .checked_sub(1)
                    .filter(|h| *h < BODIES)
                    .ok_or_else(wrong)?,
                at: point(at).ok_or_else(wrong)?,
                looks: point(looks).ok_or_else(wrong)?,
                role: match role {
                    "shop" => Role::Shop,
                    "guard" => Role::Guard,
                    "teacher" => Role::Teacher,
                    "warden" => Role::Warden,
                    "steward" => Role::Steward,
                    "herald" => Role::Herald,
                    "outlaw" => Role::Outlaw,
                    _ => return Err(wrong()),
                },
                kit: kit
                    .iter()
                    .map(known)
                    .collect::<Option<_>>()
                    .ok_or_else(wrong)?,
                hello: String::new(),
                sell: vec![],
                buy: vec![],
                posts: vec![],
                says: vec![],
                lessons: vec![],
                gifts: vec![],
                ring: None,
                toll: 0,
                open: false,
            });
            continue;
        }
        let folk = all.last_mut().ok_or_else(wrong)?;
        match words[..] {
            ["hello", ..] => folk.hello = line["hello".len()..].trim().into(),
            ["say", step, _, ..] if folk.schools() => {
                let known = step == "done" || Step::named(step).is_some();
                let text = line["say".len()..].trim()[step.len()..].trim();
                folk.lessons.push((
                    Some(step).filter(|_| known).ok_or_else(wrong)?.into(),
                    text.into(),
                ));
            }
            ["say", ..] => folk.says.push(line["say".len()..].trim().into()),
            ["gift", id, each, stock] => {
                let stock = stock.strip_prefix('x').and_then(|n| n.parse().ok());
                let item = items::index(id).ok_or_else(wrong)?;
                let each = each.parse().map_err(|_| wrong())?;
                folk.gifts.push((item, each, stock.ok_or_else(wrong)?));
            }
            ["holds", id, stock] => {
                let stock = stock.strip_prefix('x').and_then(|n| n.parse().ok());
                let item = items::index(id).ok_or_else(wrong)?;
                folk.gifts.push((item, 0, stock.ok_or_else(wrong)?));
            }
            ["anybody"] => folk.open = true,
            ["toll", coins] => folk.toll = coins.parse().map_err(|_| wrong())?,
            ["ring", at, radius] => {
                let radius = radius.parse().map_err(|_| wrong())?;
                folk.ring = Some((point(at).ok_or_else(wrong)?, radius));
            }
            ["post", at] => folk.posts.push(point(at).ok_or_else(wrong)?),
            ["sell", id, cost, stock] => {
                let stock = stock.strip_prefix('x').and_then(|n| n.parse().ok());
                let price = price(id, cost, stock.ok_or_else(wrong)?);
                folk.sell.push(price.ok_or_else(wrong)?);
            }
            ["buy", id, cost] => folk.buy.push(price(id, cost, 0).ok_or_else(wrong)?),
            _ => return Err(wrong()),
        }
    }
    Ok(all)
}
fn point(text: &str) -> Option<Vec2> {
    let (x, z) = text.split_once(',')?;
    Some(Vec2::new(x.parse().ok()?, z.parse().ok()?))
}
fn price(id: &str, cost: &str, stock: u16) -> Option<Price> {
    let (coins, pieces) = cost.split_once('/').unwrap_or((cost, "1"));
    let price = Price {
        item: items::index(id)?,
        coins: coins.parse().ok()?,
        pieces: pieces.parse().ok()?,
        stock,
    };
    (price.coins > 0 && price.pieces > 0).then_some(price)
}

fn put(list: &mut Vec<Thing>, item: ItemIndex, count: u16, room: usize) -> bool {
    let kind = ITEMS[usize::from(item)].kind;
    if kind.counted() {
        if let Some(old) = list.iter_mut().find(|t| t.item == item) {
            old.count = old.count.saturating_add(count);
            return true;
        }
    }
    if list.len() >= room {
        return false;
    }
    list.push(Thing {
        count,
        ..Thing::new(item)
    });
    true
}
fn count(list: &[Thing], item: ItemIndex) -> u16 {
    let all = list.iter().filter(|t| t.item == item);
    all.fold(0, |n, t| n.saturating_add(t.count))
}

impl Folk {
    /// The goods of the first day: in the pack what fits, the rest in the chest. No coins, for only
    /// the undead bring them into the world.
    pub fn stock(&self, f: &mut Fighter) {
        for p in &self.sell {
            let counted = ITEMS[usize::from(p.item)].kind.counted();
            let (times, each) = if counted { (1, p.stock) } else { (p.stock, 1) };
            for _ in 0..times {
                let pack = put(&mut f.gear.pack, p.item, each, PACK_SLOTS - SPARE);
                if !pack {
                    put(&mut f.trade.chest, p.item, each, PACK_SLOTS);
                }
            }
        }
        self.refill(f);
    }
    /// A teacher has enough to show it to the next pupils, and an outlaw something to lose.
    fn refill(&self, f: &mut Fighter) {
        if self.role == Role::Teacher {
            // What it has made goes, and its runes come back.
            let own = |t: &Thing| self.gifts.iter().any(|g| g.0 == t.item);
            f.gear.pack.retain(own);
            for rune in items::RUNES {
                put(
                    &mut f.gear.pack,
                    items::index(rune).unwrap(),
                    START_RUNES,
                    PACK_SLOTS,
                );
            }
        }
        for &(item, _, stock) in &self.gifts {
            let less = stock.saturating_sub(count(&f.gear.pack, item));
            let counted = ITEMS[usize::from(item)].kind.counted();
            let (times, each) = if counted { (1, less) } else { (less, 1) };
            for _ in 0..times {
                if each > 0 {
                    put(&mut f.gear.pack, item, each, PACK_SLOTS);
                }
            }
        }
    }
    /// A little of all that runs low comes into the chest, where the shopkeeper has to fetch it.
    /// Half of its price goes out of the world, if the till holds that much.
    pub fn deliver(&self, f: &mut Fighter) {
        if f.trade.deal.is_some() || f.ghost.is_some() {
            return;
        }
        self.refill(f);
        let coin = items::index(COIN).unwrap();
        for p in &self.sell {
            let has = count(&f.gear.pack, p.item).saturating_add(count(&f.trade.chest, p.item));
            if has >= p.stock {
                continue;
            }
            let less = p.stock - has;
            let counted = ITEMS[usize::from(p.item)].kind.counted();
            if self.schools() && !counted {
                // Pupils wait for nothing.
                (0..less).for_each(|_| _ = put(&mut f.gear.pack, p.item, 1, PACK_SLOTS - SPARE));
                continue;
            }
            let pieces = p.pieces.min(less);
            if !put(&mut f.trade.chest, p.item, pieces, PACK_SLOTS) {
                continue;
            }
            let cost = p.coins / 2;
            if let Some(i) = (f.gear.pack.iter()).position(|t| t.item == coin && t.count >= cost) {
                f.gear.pack[i].count -= cost;
                if f.gear.pack[i].count == 0 {
                    f.gear.pack.remove(i);
                }
            }
        }
    }
    /// Nobody can hurt them. See `sim::bell`.
    pub fn keeper(&self) -> bool {
        matches!(self.role, Role::Steward | Role::Herald | Role::Warden) || self.schools()
    }
    /// They live on the island in the sky. Without these nobody could finish the lessons.
    pub fn schools(&self) -> bool {
        TERRAIN.sky(self.at)
    }
    pub fn skills(&self) -> Skills {
        let mut skills = Skills::default();
        let level = match self.role {
            Role::Guard | Role::Warden => Some(WATCH),
            Role::Outlaw => Some(ROGUE),
            _ => None,
        };
        if let Some(level) = level {
            let start = Numbers::default().levels.start(level);
            let bow = self.archer().then_some(Skill::Archery);
            for skill in [Skill::Health, Skill::Strength, Skill::Defense]
                .into_iter()
                .chain(bow)
            {
                skills.set(skill, start);
            }
        }
        skills
    }
    fn allied(&self, f: &Folk) -> bool {
        [self, f].iter().all(|f| f.role == Role::Outlaw) && f.at.distance(self.at) < BAND
    }
    /// The names of its band, which goes as one party, so that each hears what the others call.
    pub fn band(&self) -> Vec<String> {
        let all = ALL.iter().filter(|f| self.allied(f));
        all.map(|f| f.name.clone()).collect()
    }
    fn archer(&self) -> bool {
        let bow = |id: &&str| ITEMS[usize::from(items::index(id).unwrap())].kind == Kind::Bow;
        self.kit.iter().any(bow)
    }
    /// Its script with all that it knows written above it.
    pub fn script(&self) -> String {
        let mut t = String::from("local cfg = {\n");
        let place = |p: Vec2| format!("{{ x = {:.2}, y = {:.2} }}", p.x, p.y);
        let names = |which: &dyn Fn(&Folk) -> bool| {
            let all = ALL.iter().filter(|f| which(f));
            all.map(|f| format!("[{:?}] = true, ", f.name))
                .collect::<String>()
        };
        let band = |f: &Folk| self.allied(f);
        let _ = writeln!(
            t,
            "name = {:?}, hello = {:?}, coin = {COIN:?},",
            self.name, self.hello
        );
        let _ = writeln!(
            t,
            "post = {}, looks = {},",
            place(self.at),
            place(self.looks)
        );
        let posts: Vec<_> = [self.at]
            .iter()
            .chain(&self.posts)
            .map(|p| place(*p))
            .collect();
        let _ = writeln!(t, "posts = {{ {} }},", posts.join(", "));
        let _ = writeln!(t, "folk = {{ {} }},", names(&|_| true));
        let _ = writeln!(t, "guards = {{ {} }},", names(&|f| f.role == Role::Guard));
        if self.role == Role::Outlaw {
            let _ = writeln!(t, "band = {{ {} }},", names(&band));
            let takers = names(&|f| band(f) && f.toll > 0);
            let _ = writeln!(t, "takers = {{ {takers} }}, toll = {},", self.toll);
        }
        let _ = writeln!(t, "bow = {}, open = {},", self.archer(), self.open);
        let mut known = BTreeMap::new();
        let school = self.schools();
        let _ = writeln!(t, "school = {school}, lessons = {{");
        for (step, line) in &self.lessons {
            let _ = writeln!(t, "[{step:?}] = {line:?},");
        }
        let _ = writeln!(t, "}},\nsays = {{");
        for line in &self.says {
            let _ = writeln!(t, "{line:?},");
        }
        t.push_str("},\ngifts = {\n");
        for &(item, each, _) in &self.gifts {
            let item = &ITEMS[usize::from(item)];
            known.insert(item.id, item.name);
            let _ = writeln!(t, "{{ id = {:?}, count = {each} }},", item.id);
        }
        t.push_str("},\n");
        if let Some((at, radius)) = self.ring {
            let _ = writeln!(t, "ring = {}, radius = {radius},", place(at));
        }
        for (what, list) in [("sell", &self.sell), ("buy", &self.buy)] {
            let _ = writeln!(t, "{what} = {{");
            for p in list {
                let item = &ITEMS[usize::from(p.item)];
                known.insert(item.id, item.name);
                let _ = writeln!(
                    t,
                    "{{ id = {:?}, price = {}, per = {}, stock = {} }},",
                    item.id, p.coins, p.pieces, p.stock
                );
            }
            t.push_str("},\n");
        }
        t.push_str("names = {\n");
        for (id, name) in known {
            let _ = writeln!(t, "[{id:?}] = {name:?},");
        }
        t.push_str("} }\n");
        if matches!(self.role, Role::Guard | Role::Outlaw) {
            t.push_str(include_str!("folk/fight.luau"));
        }
        if self.schools() || self.role == Role::Shop {
            t.push_str(include_str!("folk/lesson.luau"));
        }
        t.push_str(match self.role {
            Role::Shop => include_str!("folk/shop.luau"),
            Role::Guard => include_str!("folk/guard.luau"),
            Role::Teacher => include_str!("folk/teacher.luau"),
            Role::Warden => include_str!("folk/warden.luau"),
            Role::Steward => include_str!("folk/steward.luau"),
            Role::Herald => include_str!("folk/herald.luau"),
            Role::Outlaw => include_str!("folk/outlaw.luau"),
        });
        t
    }
    pub fn mind(&self, seed: u64) -> Mind {
        let mut mind = Mind::new(seed);
        let draft = Draft::new(&self.script()).unwrap_or_else(|e| panic!("{}: {e}", self.name));
        mind.change(draft, "", 0.);
        mind
    }
    fn stand(&self) -> Option<Vec2> {
        let free = |p: Vec2| GROWN.iter().all(|(t, _)| t.distance(p) > 1.);
        foot::nearest(self.at, free).map(|p| p.0)
    }
    fn sheet(&self) -> Sheet {
        let kit = self.kit.iter().map(|id| id.to_string()).collect();
        let mut sheet = Sheet::new(&self.name, self.human, kit);
        sheet.start = self.stand();
        sheet.planted = true;
        sheet
    }
}

/// People of the island who lived in the Old Bell before move up once, with all they own. Pupils who
/// have not come into the world yet begin on the island. Returns who moved.
pub fn move_up(sheets: &mut [Sheet], moment: &mut Moment) -> Vec<String> {
    let mut moved = vec![];
    for s in sheets {
        let below = |p: Option<Vec2>| p.is_none_or(|p| !TERRAIN.sky(p));
        if let Some(folk) = find(&s.name).filter(|f| s.planted && f.schools()) {
            if below(s.start) {
                s.start = folk.stand();
            }
            if let Some(body) = moment.people.get_mut(&s.name).filter(|b| below(Some(b.at))) {
                body.settle(s.start.unwrap_or(folk.at));
                moved.push(s.name.clone());
            }
        } else {
            if s.school.is_some() && s.start.is_some_and(bell::inside) {
                s.start = foot::nearest(bell::WAKE, |_| true).map(|p| p.0);
            } else if s.school.is_none() && !below(s.start) {
                s.start = Some(START);
            }
            // Only teachers and pupils are up there.
            let body = moment.people.get_mut(&s.name);
            if let Some(body) = body.filter(|b| b.pupil.is_none() && !below(Some(b.at))) {
                body.settle(START);
            }
        }
    }
    moved
}

/// Whether all teachers live in a world, so that a pupil can learn everything there.
pub fn teach(sheets: &[Sheet]) -> bool {
    (ALL.iter().filter(|f| f.schools()))
        .all(|f| sheets.iter().any(|s| s.planted && s.name == f.name))
}

/// Put everybody into a world who is not there yet: who came, and what to tell about the others.
/// Whoever lives there already under one of the names keeps it.
pub fn plant(folder: &Folder, room: usize) -> io::Result<(Vec<String>, Vec<String>)> {
    let (ground, sheets, mut news) = folder.load()?;
    let new = ground.is_none();
    let ground = ground.unwrap_or_else(|| Ground {
        seed: folder
            .path
            .file_name()
            .map_or(0, |n| sheet::seed(&n.to_string_lossy())),
        ..Ground::default()
    });
    let mut came = vec![];
    for folk in ALL.iter() {
        let there = |s: &&Sheet| s.name.eq_ignore_ascii_case(&folk.name);
        if sheets.iter().find(there).is_some_and(|s| s.planted) {
            continue;
        }
        if ground
            .names(&sheets)
            .any(|n| n.eq_ignore_ascii_case(&folk.name))
        {
            news.push(format!("{} is the name of somebody else here", folk.name));
        } else if sheets.len() + came.len() >= room {
            news.push(format!("{} has no room: a world holds {room}", folk.name));
        } else {
            came.push(folk);
        }
    }
    if new {
        folder.save_ground(&ground)?;
    }
    for folk in &came {
        folder.save(&folk.sheet())?;
    }
    Ok((came.iter().map(|f| f.name.clone()).collect(), news))
}

#[cfg(test)]
mod tests;
