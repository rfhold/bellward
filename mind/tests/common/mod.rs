//! A tiny flat world in the data shape of game/src/bots, just enough to move, cast and react.
#![allow(dead_code)]
use bellward_mind::{Draft, Failure, Mind};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};

pub const DT: f64 = 1. / 60.;
/// Ticks from one think to the next.
pub const THINK: u64 = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
pub fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}
impl Point {
    pub fn far(self, b: Self) -> f64 {
        (self.x - b.x).hypot(self.y - b.y)
    }
    fn to(self, b: Self) -> Self {
        let d = self.far(b).max(1e-6);
        p((b.x - self.x) / d, (b.y - self.y) / d)
    }
    fn go(&mut self, way: Self, by: f64) {
        self.x += way.x * by;
        self.y += way.y * by;
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[default]
    Ahead,
    Who(usize),
    Place(Point),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Walk {
    #[default]
    Stay,
    To {
        at: Point,
        near: f64,
        #[serde(default)]
        height: Option<f64>,
    },
    Around {
        who: usize,
        near: f64,
        far: f64,
        turn: f64,
    },
    Way(Point),
    /// New: to the own grave, and rise there.
    Rise,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Hands {
    #[default]
    Free,
    Cast {
        spell: String,
        power: u8,
        at: Target,
        hold: f64,
        gather: f64,
    },
    Strike {
        at: Target,
        off: bool,
    },
    Block {
        at: Target,
    },
    Work {
        at: Point,
    },
    Make {
        item: String,
        count: u16,
        at: Point,
    },
    Teleport {
        to: String,
        party: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goods {
    Item(String),
    Runes(String),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Once {
    Roll(Point),
    Dash(Point),
    PickUp(String),
    Drop {
        what: Goods,
        count: u16,
    },
    Drink,
    DrinkThis(String),
    PutOn(String),
    Hang(String),
    PutPage(String),
    TakeOff(String),
    Own {
        element: String,
        power: u8,
    },
    /// New.
    GiveUp,
    StayBound,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    Party {
        text: String,
        at: Option<Point>,
    },
    Attack(usize),
    Help(Point),
    Coming(usize),
    /// New.
    Text(String),
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Change {
    pub walk: Option<Walk>,
    pub run: Option<bool>,
    pub face: Option<Target>,
    pub hands: Option<Hands>,
    pub once: Vec<Once>,
    pub say: Vec<Word>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_recipe: Option<String>,
    pub bonds: Vec<Bond>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    Befriend(String),
    Unfriend(String),
    Invite(String),
    Join(String),
    Leave,
}
#[derive(Clone, Debug, Default)]
pub struct Orders {
    pub walk: Walk,
    pub run: bool,
    pub face: Target,
    pub hands: Hands,
    pub once: Vec<Once>,
}
#[derive(Clone, Debug)]
pub struct Body {
    pub at: Point,
    pub speed: Point,
    pub facing: Point,
    pub health: f64,
    pub ghost: Option<&'static str>,
    pub body: Option<Point>,
    /// Action, seconds since it began, power.
    pub doing: Option<(String, f64, u8)>,
}
#[derive(Clone, Debug)]
pub struct Ball {
    pub at: Point,
    pub way: Point,
    pub owner: usize,
    pub left: f64,
    pub hurt: f64,
}
/// Something to gather, at which one second of work is enough.
#[derive(Clone, Debug)]
pub struct Spot {
    pub kind: &'static str,
    pub at: Point,
    pub level: u8,
    pub tool: Option<&'static str>,
    pub gives: &'static str,
    pub ripe: bool,
}
/// What the game would say about its things. A bar takes two ores, and a piece one second.
fn book(name: &str) -> Option<Json> {
    let recipe = |item: &str, name: &str, needs: Json, level: u8| {
        json!({"item": item, "name": name, "count": 1, "station": "furnace",
            "skill": "smithing", "level": level, "needs": needs, "seconds": 1.0})
    };
    let need =
        |item: &str, name: &str, count: u8| json!({"item": item, "name": name, "count": count});
    Some(match name {
        "Iron bar" | "V04" => json!({"id": "V04", "name": "Iron bar",
            "recipe": recipe("V04", "Iron bar", json!([need("Y01", "Iron ore", 2)]), 1)}),
        "Bronze bar" | "V06" => json!({"id": "V06", "name": "Bronze bar",
            "recipe": recipe("V06", "Bronze bar", json!([need("Y01", "Iron ore", 1)]), 1)}),
        "Gold bar" => json!({"id": "V02", "name": "Gold bar",
            "recipe": recipe("V02", "Gold bar", json!([need("Y01", "Iron ore", 1)]), 25)}),
        "Fire rune" => json!({"id": "R02", "name": "Fire rune", "element": "fire",
            "recipe": recipe("R02", "Fire rune", json!([need("Y01", "Iron ore", 1)]), 1)}),
        "Sun ring" => {
            let mut runes = need("R02", "Fire rune", 25);
            runes["element"] = "fire".into();
            let mut r = recipe("P01", "Sun ring", json!([runes]), 1);
            r["tool"] = "chisel".into();
            json!({"id": "P01", "name": "Sun ring", "recipe": r})
        }
        "Iron ore" | "Y01" => json!({"id": "Y01", "name": "Iron ore"}),
        "Castle teleport tablet" => json!({"id": "S01", "name": "Castle teleport tablet"}),
        "Abbey teleport tablet" => json!({"id": "S05", "name": "Abbey teleport tablet"}),
        _ => return None,
    })
}
/// Where the only furnace is.
pub const FURNACE: Point = Point { x: 0., y: -5. };
/// Where every teleport leads.
pub const CIRCLE: Point = Point { x: 40., y: 40. };

#[derive(Clone)]
pub struct World {
    pub tick: u64,
    pub bodies: Vec<Body>,
    pub balls: Vec<Ball>,
    pub items: Vec<(String, Point)>,
    pub pack: Vec<String>,
    pub worn: Vec<String>,
    /// Who talks with me. I stay for it.
    pub talking: Option<String>,
    /// Tool and item.
    pub belt: Map<String, Json>,
    pub spots: Vec<Spot>,
    /// Level of every skill, and how many runes at once it allows.
    pub level: u8,
    pub most_runes: u8,
    pub working: bool,
    /// Item, pieces asked for, made and lost.
    pub making: Option<(String, u16, u16, u16)>,
    /// This many of the next pieces go wrong.
    pub unlucky: u16,
    /// The teleport circles that I know.
    pub circles: Vec<String>,
    /// Circle, with the party, and seconds so far.
    pub teleporting: Option<(String, bool, f64)>,
    pub runes: Map<String, Json>,
    pub pages: Vec<String>,
    pub stamina: f64,
    /// Seconds left of an Endurance potion.
    pub enduring: f64,
    pub poisoned: f64,
    pub orders: Orders,
    /// `FOE` casts at me every so many seconds, 0 for never.
    pub fierce: f64,
    pub events: Vec<Json>,
    pub said: Vec<Word>,
    pub done: Vec<Once>,
    pub casts: Vec<String>,
    pub bound: bool,
    /// By name. The game keeps them.
    pub friends: Vec<String>,
    pub party: Vec<String>,
    pub invited_by: Vec<String>,
    pub invited: Vec<String>,
    /// Number, kind, place and share of health.
    pub animals: Vec<(usize, &'static str, Point, f64)>,
    /// Kind and number of one that is out of sight but did something.
    pub known: Vec<Json>,
    /// As in a practice fight.
    pub sparring: Option<usize>,
    /// Number and name of somebody who got the place of one who left.
    pub renamed: Option<(usize, &'static str)>,
    roll: f64,
    quits: f64,
    rises: f64,
    toil: f64,
}
pub const ME: usize = 0;
/// The one who casts at me if the world is fierce.
pub const FOE: usize = 1;
pub const FRIEND: usize = 2;

impl World {
    /// Me in the middle, somebody 9 m to the right, somebody 5 m to the left, some things.
    pub fn new() -> Self {
        let body = |x, y| Body {
            at: p(x, y),
            speed: p(0., 0.),
            facing: p(1., 0.),
            health: 100.,
            ghost: None,
            body: None,
            doing: None,
        };
        bellward_mind::know(book);
        let runes = ["arcane", "fire", "storm", "ward", "life", "wind", "ice"];
        Self {
            tick: 0,
            bodies: vec![body(0., 0.), body(9., 0.), body(-5., 0.)],
            balls: vec![],
            items: vec![("A03".into(), p(2., 3.)), ("B01".into(), p(-3., 4.))],
            pack: vec!["C02".into(), "I02".into()],
            worn: vec![],
            talking: None,
            belt: Map::new(),
            spots: vec![
                Spot {
                    kind: "heartleaf",
                    at: p(-3., -3.),
                    level: 1,
                    tool: None,
                    gives: "Z05",
                    ripe: true,
                },
                Spot {
                    kind: "slate",
                    at: p(-6., -3.),
                    level: 10,
                    tool: Some("pickaxe"),
                    gives: "Y01",
                    ripe: true,
                },
            ],
            level: 1,
            most_runes: 3,
            working: false,
            making: None,
            unlucky: 0,
            circles: vec![],
            teleporting: None,
            runes: runes
                .map(|r| (r.to_string(), json!(60)))
                .into_iter()
                .collect(),
            pages: vec!["revive".into(), "dome".into()],
            stamina: 100.,
            enduring: 0.,
            poisoned: 0.,
            orders: Orders::default(),
            fierce: 0.,
            events: vec![],
            said: vec![],
            done: vec![],
            casts: vec![],
            bound: false,
            friends: vec![],
            party: vec![],
            invited_by: vec![],
            invited: vec![],
            animals: vec![],
            known: vec![],
            sparring: None,
            renamed: None,
            roll: 0.,
            quits: 0.,
            rises: 0.,
            toil: 0.,
        }
    }
    pub fn now(&self) -> f64 {
        self.tick as f64 * DT
    }
    pub fn me(&mut self) -> &mut Body {
        &mut self.bodies[ME]
    }
    pub fn view(&self) -> Json {
        let doing = |b: &Body| match &b.doing {
            Some((action, since, power)) => json!({"action": action, "since": since,
                "gathered": (since / GATHER).min(1.), "power": power}),
            None => Json::Null,
        };
        let me = &self.bodies[ME];
        let others: Vec<_> = (self.bodies.iter().enumerate().skip(1))
            .filter(|(_, b)| b.at.far(me.at) < 14.)
            .map(|(id, b)| {
                let new = self.renamed.filter(|r| r.0 == id);
                let name = new.map_or(format!("p{id}"), |r| r.1.to_string());
                json!({"id": id, "name": name, "at": b.at, "height": 0., "speed": b.speed,
                    "facing": b.facing, "health": b.health, "down": b.health <= 0.,
                    "doing": doing(b), "weapons": {"main": "sword", "off": null},
                    "rolling": false, "chilled": false, "frozen": false,
                    "ghost": b.ghost, "body": b.body})
            })
            .collect();
        let spells: Vec<_> = (self.balls.iter())
            .map(|b| {
                let hits = b.owner != ME && me.ghost.is_none();
                let meets = hits.then(|| b.at.far(me.at) / BALL);
                json!({"what": "bolt", "owner": b.owner,
                    "at": b.at, "speed": p(b.way.x * BALL, b.way.y * BALL), "size": 0.2,
                    "shape": {"ball": {"left": b.left}}, "age": 0.1, "meets": meets})
            })
            .collect();
        let items: Vec<_> = self
            .items
            .iter()
            .map(|(id, at)| json!({"id": id, "at": at, "height": 0.8}))
            .collect();
        let pages: Vec<_> = self
            .pages
            .iter()
            .map(|s| json!({"spell": s, "uses": 3}))
            .collect();
        let same = |to: Json| -> Json {
            (self.runes.keys().map(|e| (e.clone(), to.clone())))
                .collect::<Map<_, _>>()
                .into()
        };
        let skills: Map<_, _> = (SKILLS.iter())
            .map(|s| (s.to_string(), json!({"level": self.level, "share": 0.5})))
            .collect();
        let spots: Vec<_> = (self.spots.iter())
            .map(|s| {
                let skill = if s.tool.is_some() {
                    "mining"
                } else {
                    "foraging"
                };
                json!({"kind": s.kind, "at": s.at, "distance": s.at.far(me.at), "radius": 0.4,
                    "ripe": s.ripe, "skill": skill, "level": s.level, "tool": s.tool,
                    "can": self.able(s)})
            })
            .collect();
        let animals: Vec<_> = (self.animals.iter())
            .map(|(id, kind, at, health)| {
                json!({"id": id, "kind": kind, "at": at, "height": 0., "speed": p(0., 0.),
                    "facing": p(1., 0.), "distance": at.far(me.at), "health": health,
                    "down": *health <= 0., "doing": if *health > 0. { "eating" } else { "down" }})
            })
            .collect();
        let mut counts = std::collections::BTreeMap::<&str, u16>::new();
        for id in &self.pack {
            *counts.entry(id).or_default() += 1;
        }
        let making = self.making.as_ref().map(|(item, count, made, lost)| {
            json!({"item": item, "count": count, "made": made, "lost": lost, "share": self.toil})
        });
        let teleporting = (self.teleporting.as_ref())
            .map(|(to, party, time)| json!({"to": to, "party": party, "share": time / 3.}));
        let tools: Vec<_> = self.belt.keys().collect();
        let mut myself = json!({"id": ME, "name": "p0", "at": me.at, "height": 0., "indoors": false, "speed": me.speed, "facing": me.facing,
                "health": me.health, "most_health": 100., "stamina": self.stamina, "enduring": self.enduring,
                "runes": self.runes, "costs": COSTS, "most_runes": same(json!(self.most_runes)),
                "skills": skills, "belt": self.belt, "working": self.working, "pages": pages,
                "making": making, "tools": tools, "talking": self.talking,
                "teleporting": teleporting, "circles": self.circles,
                "doing": doing(me), "weapons": {"main": "sword", "off": "block"},
                "pack": self.pack, "worn": self.worn, "counts": counts, "can_roll": self.stamina >= 30. && self.roll == 0.,
                "own_rest": 0., "broken": false, "rolling": self.roll > 0., "wet": false,
                "helpless": false, "ghost": me.ghost, "body": me.body});
        myself["poisoned"] = json!(self.poisoned);
        json!({"time": self.now(), "lag": 0., "animals": animals, "known": self.known,
            "me": myself,
            "others": others, "spells": spells,
            "wards": [{"spell": "wall", "owner": FOE, "at": p(8., 2.),
                "facing": p(1., 0.), "size": 1.5}],
            "items": items, "solids": [{"at": p(4., -4.), "radius": 0.6}], "spots": spots, "events": [],
            "stations": [{"kind": "furnace", "at": FURNACE, "distance": FURNACE.far(me.at),
                "height": 0., "heat": 3}],
            "friends": self.friends, "party": self.party,
            "invited_by": self.invited_by, "invited": self.invited, "sparring": self.sparring})
    }
    pub fn change(&mut self, c: Change) {
        let o = &mut self.orders;
        o.walk = c.walk.unwrap_or(o.walk);
        o.run = c.run.unwrap_or(o.run);
        o.face = c.face.unwrap_or(o.face);
        if let Some(hands) = c.hands {
            if hands == Hands::Free {
                self.bodies[ME].doing = None;
            }
            o.hands = hands;
        }
        o.once.extend(c.once);
        self.said.extend(c.say);
        for bond in c.bonds {
            match bond {
                Bond::Befriend(name) => self.friends.push(name),
                Bond::Unfriend(name) => self.friends.retain(|n| *n != name),
                Bond::Invite(name) => self.invited.push(name),
                Bond::Join(name) => {
                    self.invited_by.retain(|n| *n != name);
                    self.party = vec![name];
                }
                Bond::Leave => self.party.clear(),
            }
        }
    }
    fn able(&self, spot: &Spot) -> bool {
        self.level >= spot.level && spot.tool.is_none_or(|t| self.belt.contains_key(t))
    }
    /// The work at a spot goes on until it is over, or somebody hits me.
    fn toil(&mut self, at: Point) {
        let me = self.bodies[ME].at;
        let near = |s: &Spot| s.at == at && s.ripe && s.at.far(me) < 1.3;
        let spot = self.spots.iter().position(near);
        match spot.filter(|i| self.able(&self.spots[*i])) {
            Some(i) => {
                self.working = true;
                self.toil += DT;
                if self.toil < 1. {
                    return;
                }
                self.spots[i].ripe = false;
                let gives = self.spots[i].gives;
                self.pack.push(gives.into());
                self.events
                    .push(json!({"kind": "found", "item": gives, "count": 1, "skill": "foraging"}));
            }
            None => self.events.push(json!({"kind": "refused"})),
        }
        self.rest();
    }
    /// One second for each piece, until all are done or the ore is gone.
    fn craft(&mut self, item: String, count: u16, at: Point) {
        if self.bodies[ME].at.far(at) > 1.3 || at != FURNACE {
            self.events
                .push(json!({"kind": "refused", "why": "no furnace is in reach"}));
            return self.rest();
        }
        let each = if item == "V04" { 2 } else { 1 };
        if self.pack.iter().filter(|i| *i == "Y01").count() < each {
            self.events
                .push(json!({"kind": "refused", "why": format!("needs {each} Iron ore")}));
            return self.rest();
        }
        let now = self.making.get_or_insert((item.clone(), count, 0, 0));
        self.toil += DT;
        if self.toil < 1. {
            return;
        }
        self.toil = 0.;
        let spoiled = self.unlucky > 0;
        self.unlucky = self.unlucky.saturating_sub(1);
        if spoiled {
            now.3 += 1;
        } else {
            now.2 += 1;
        }
        let over = now.2 + now.3 >= count;
        for _ in 0..if spoiled { 1 } else { each } {
            let i = self.pack.iter().position(|i| i == "Y01").unwrap();
            self.pack.remove(i);
        }
        if spoiled {
            self.events
                .push(json!({"kind": "lost", "item": item, "lost": "Y01",
                "how": "The iron spilled, 1 Iron ore lost"}));
        } else {
            self.pack.push(item.clone());
            self.events
                .push(json!({"kind": "made", "item": item, "count": 1, "skill": "smithing"}));
        }
        if over {
            self.rest();
        }
    }
    fn rest(&mut self) {
        (self.working, self.toil, self.orders.hands) = (false, 0., Hands::Free);
        self.making = None;
    }
    /// Three seconds, and the runes go at the end.
    fn teleport(&mut self, to: String, party: bool) {
        let need = if party { 7 } else { 1 };
        let tablet = if to == "Castle" { "S01" } else { "S05" };
        let runes = ["arcane", "wind"].map(|r| self.runes[r].as_u64().unwrap());
        let wrong = if !self.pack.iter().any(|i| i == tablet) {
            Some(format!("needs a {to} teleport tablet"))
        } else if !self.circles.contains(&to) {
            Some(format!("you have never stood in the {to} circle"))
        } else if party && self.party.is_empty() {
            Some("you are in no party".into())
        } else if runes.iter().any(|r| *r < need) {
            let s = if party { "s" } else { "" };
            Some(format!(
                "needs {need} Arcane rune{s} and {need} Wind rune{s}"
            ))
        } else {
            None
        };
        if let Some(why) = wrong {
            self.events.push(json!({"kind": "refused", "why": why}));
            return self.rest();
        }
        let now = self.teleporting.get_or_insert((to.clone(), party, 0.));
        now.2 += DT;
        if now.2 < 3. {
            return;
        }
        for (rune, had) in ["arcane", "wind"].iter().zip(runes) {
            self.runes[*rune] = (had - need).into();
        }
        self.teleporting = None;
        self.bodies[ME].at = CIRCLE;
        self.events.push(json!({"kind": "teleported", "to": to}));
        self.rest();
    }
    pub fn end_teleport(&mut self, why: &str) {
        if let Some((to, ..)) = self.teleporting.take() {
            let e = json!({"kind": "teleport_broke", "to": to, "why": why});
            self.events.push(e);
            self.orders.hands = Hands::Free;
        }
    }
    pub fn hurt(&mut self, id: usize, by: usize, amount: f64) {
        let b = &mut self.bodies[id];
        if b.health <= 0. {
            return;
        }
        b.health = (b.health - amount).max(0.);
        let dead = b.health == 0.;
        if id == ME && (self.working || self.making.is_some()) {
            self.rest();
        }
        if id == ME {
            self.end_teleport("you were hit");
        }
        let b = &mut self.bodies[id];
        if dead {
            (b.ghost, b.body, b.doing) = (Some("bound"), Some(b.at), None);
        }
        match id {
            ME => {
                let e = json!({"kind": "hurt", "by": by, "with": "bolt", "amount": amount});
                self.events.push(e);
                if dead {
                    self.orders = Orders::default();
                    self.events.push(json!({"kind": "died"}));
                }
            }
            _ => {
                if by != id {
                    let e = json!({"kind": "other_hurt", "id": id, "by": by});
                    self.events.push(e);
                }
                if dead {
                    self.events.push(json!({"kind": "other_down", "id": id}));
                }
            }
        }
    }
    pub fn raise(&mut self, id: usize, health: f64, by: Option<&str>) {
        let b = &mut self.bodies[id];
        b.at = b.body.take().unwrap_or(b.at);
        (b.ghost, b.health) = (None, health);
        if id == ME {
            self.events.push(json!({"kind": "risen", "by": by}));
        }
    }
    fn place(&self, target: Target) -> Point {
        let me = &self.bodies[ME];
        match target {
            Target::Ahead => p(me.at.x + me.facing.x, me.at.y + me.facing.y),
            Target::Who(id) => {
                let animal = self.animals.iter().find(|a| a.0 == id);
                animal.map_or_else(|| self.bodies[id].at, |a| a.2)
            }
            Target::Place(at) => at,
        }
    }
    pub fn step(&mut self) {
        self.tick += 1;
        let start = self.bodies[ME].at;
        self.stamina = (self.stamina + 10. * DT).min(100.);
        self.legs();
        self.walk();
        if self.bodies[ME].at.far(start) > 0. {
            self.end_teleport("you moved");
        }
        if !matches!(self.orders.hands, Hands::Teleport { .. }) {
            self.end_teleport("you did something else");
        }
        self.hands();
        let me = &mut self.bodies[ME];
        me.speed = p((me.at.x - start.x) / DT, (me.at.y - start.y) / DT);
        self.balls();
        self.foes();
    }
    fn legs(&mut self) {
        if self.roll > 0. {
            self.roll = (self.roll - DT).max(0.);
            let way = self.bodies[ME].facing;
            self.me().at.go(way, 6. * DT);
        }
        let ghost = self.bodies[ME].ghost;
        for once in std::mem::take(&mut self.orders.once) {
            match &once {
                Once::Roll(way) | Once::Dash(way) if self.stamina >= 30. => {
                    self.stamina -= 30.;
                    self.roll = 0.4;
                    self.me().facing = *way;
                }
                Once::PickUp(id) => {
                    let me = self.bodies[ME].at;
                    if let Some(i) = self.items.iter().position(|i| i.0 == *id) {
                        let at = self.items[i].1;
                        if me.far(at) < 0.5 {
                            self.items.remove(i);
                            // Of each sort of gear one is worn, and the old one falls.
                            let same = |w: &&mut String| w[..1] == id[..1];
                            if let Some(worn) = self.worn.iter_mut().find(same) {
                                let old = std::mem::replace(worn, id.clone());
                                self.items.push((old, me));
                            } else {
                                self.pack.push(id.clone());
                            }
                        } else {
                            self.me().at.go(me.to(at), 5. * DT);
                            self.orders.once.push(once);
                            continue;
                        }
                    }
                }
                Once::Drop { what, count } => {
                    let item = match what {
                        Goods::Item(id) => id.clone(),
                        Goods::Runes(_) => "R02".into(),
                    };
                    let had = self.pack.len();
                    let mut left = *count;
                    let runes = matches!(what, Goods::Runes(_));
                    self.pack.retain(|i| {
                        let goes = *i == item && left > 0;
                        left -= u16::from(goes);
                        !goes
                    });
                    let gone = if runes {
                        usize::from(*count)
                    } else {
                        had - self.pack.len()
                    };
                    let me = self.bodies[ME].at;
                    if gone > 0 {
                        self.items.push((item.clone(), me));
                    }
                    self.events
                        .push(json!({"kind": "dropped", "item": item, "count": gone}));
                }
                Once::DrinkThis(id) => {
                    if let Some(i) = self.pack.iter().position(|i| i == id) {
                        self.pack.remove(i);
                        if id == "T03" {
                            self.enduring = 180.;
                        } else if id == "T04" {
                            self.poisoned = 0.;
                        }
                    }
                }
                Once::PutOn(id) if "ACH".contains(&id[..1]) => {
                    self.pack.retain(|i| i != id);
                    self.worn.push(id.clone());
                }
                Once::TakeOff(_) if self.pack.len() >= 28 => self
                    .events
                    .push(json!({"kind": "refused", "why": "the pack is full"})),
                Once::TakeOff(id) => {
                    self.worn.retain(|i| i != id);
                    self.belt.retain(|_, i| i != id);
                    self.pack.push(id.clone());
                }
                Once::PutPage(_) if self.pages.len() >= 3 => self
                    .events
                    .push(json!({"kind": "refused", "why": "the book is full"})),
                Once::PutPage(id) => {
                    self.pack.retain(|i| i != id);
                    self.pages.push("lance".into());
                }
                Once::Hang(id) if id == "I02" => {
                    self.pack.retain(|i| i != id);
                    self.belt.insert("pickaxe".into(), json!(id));
                }
                Once::GiveUp if ghost == Some("bound") => {
                    self.quits += DT;
                    if self.quits < 2. {
                        self.orders.once.push(once);
                        continue;
                    }
                    self.quits = 0.;
                    self.me().ghost = Some("free");
                    self.me().at = p(0., 20.);
                }
                Once::StayBound => self.bound = true,
                _ => {}
            }
            self.done.push(once);
        }
    }
    fn walk(&mut self) {
        let me = self.bodies[ME].clone();
        let mut pace = if self.orders.run { 5. } else { 3. } * DT;
        let way = match self.orders.walk {
            Walk::Stay => return,
            _ if self.talking.is_some() => return,
            Walk::Way(d) => p(0., 0.).to(d),
            // The land ends there, and nothing has a storey.
            Walk::To { at, height, .. } if at.x > 500. || height.is_some_and(|h| h > 1.) => {
                self.orders.walk = Walk::Stay;
                self.events.push(json!({"kind": "no_way"}));
                return;
            }
            Walk::To { at, near, .. } => {
                pace = pace.min(me.at.far(at));
                if me.at.far(at) <= near {
                    self.orders.walk = Walk::Stay;
                    return;
                }
                me.at.to(at)
            }
            Walk::Around {
                who,
                near,
                far,
                turn,
            } => {
                let at = self.bodies[who].at;
                let (d, to) = (me.at.far(at), me.at.to(at));
                let pull = if d > far {
                    1.
                } else if d < near {
                    -1.
                } else {
                    0.
                };
                p(to.x * pull - to.y * turn, to.y * pull + to.x * turn)
            }
            Walk::Rise => {
                let Some(grave) = me.body.filter(|_| me.ghost == Some("free")) else {
                    return;
                };
                if me.at.far(grave) < 0.5 {
                    self.rises += DT;
                    if self.rises >= 2. {
                        self.rises = 0.;
                        self.orders.walk = Walk::Stay;
                        self.raise(ME, 40., None);
                    }
                    return;
                }
                me.at.to(grave)
            }
        };
        self.me().at.go(way, pace);
        if me.ghost == Some("bound")
            && let Some(body) = me.body
            && self.bodies[ME].at.far(body) > 3.
        {
            self.me().at = me.at;
        }
    }
    fn hands(&mut self) {
        let (action, power, at, hold) = match self.orders.hands.clone() {
            _ if self.bodies[ME].ghost.is_some() => return,
            Hands::Free => {
                (self.working, self.toil) = (false, 0.);
                self.making = None;
                return;
            }
            Hands::Work { at } => return self.toil(at),
            Hands::Make { item, count, at } => return self.craft(item, count, at),
            Hands::Teleport { to, party } => return self.teleport(to, party),
            Hands::Cast {
                spell,
                power,
                at,
                hold,
                ..
            } => (spell, power, at, hold),
            Hands::Strike { at, .. } => ("sword".into(), 1, at, 0.),
            Hands::Block { .. } => ("block".into(), 1, Target::Ahead, f64::INFINITY),
        };
        let place = self.place(at);
        let me = self.me();
        me.facing = me.at.to(place);
        let from = me.at;
        let since = match &mut me.doing {
            Some((a, since, _)) if *a == action => {
                *since += DT;
                *since
            }
            _ => {
                me.doing = Some((action.clone(), 0., power));
                0.
            }
        };
        if (GATHER..GATHER + DT).contains(&since) {
            self.effect(&action, power, place, from);
        }
        if since > GATHER + hold {
            self.me().doing = None;
            self.orders.hands = Hands::Free;
        }
    }
    fn effect(&mut self, action: &str, power: u8, place: Point, from: Point) {
        self.casts.push(action.into());
        let cost = COSTS[usize::from(power.min(self.most_runes)) - 1];
        let element = match action {
            "bolt" => "fire",
            "mend" | "revive" => "life",
            "sword" | "block" => "",
            _ => "arcane",
        };
        if let Some(n) = self.runes.get_mut(element) {
            *n = json!(n.as_i64().unwrap_or(0) - cost);
        }
        match action {
            "bolt" => self.balls.push(Ball {
                at: from,
                way: from.to(place),
                owner: ME,
                left: 30.,
                hurt: 8. * f64::from(power),
            }),
            "mend" => self.me().health = (self.bodies[ME].health + 30.).min(100.),
            "sword" if from.far(self.bodies[FOE].at) < 2. => self.hurt(FOE, ME, 15.),
            "revive" => {
                let near = |b: &Body| b.body.is_some_and(|at| at.far(from) < 4.1);
                for id in [FOE, FRIEND] {
                    let b = &self.bodies[id];
                    if b.ghost == Some("bound") && near(b) {
                        self.raise(id, 50., Some("me"));
                    }
                }
            }
            _ => {}
        }
    }
    fn balls(&mut self) {
        for mut ball in std::mem::take(&mut self.balls) {
            ball.at.go(ball.way, BALL * DT);
            ball.left -= BALL * DT;
            let hit = |id: &usize| {
                let b = &self.bodies[*id];
                *id != ball.owner && b.ghost.is_none() && b.at.far(ball.at) < 0.6
            };
            if let Some(id) = (0..self.bodies.len()).find(hit) {
                self.hurt(id, ball.owner, ball.hurt);
            } else if ball.left > 0. {
                self.balls.push(ball);
            }
        }
    }
    fn foes(&mut self) {
        let every = (self.fierce / DT) as u64;
        let (foe, me) = (&self.bodies[FOE], &self.bodies[ME]);
        if every > 0 && self.tick.is_multiple_of(every) && foe.health > 0. && me.ghost.is_none() {
            self.balls.push(Ball {
                at: foe.at,
                way: foe.at.to(me.at),
                owner: FOE,
                left: 30.,
                hurt: 12.,
            });
            let e = json!({"kind": "cast_at_me", "by": FOE, "spell": "bolt"});
            self.events.push(e);
        }
    }
}
/// Seconds until a cast takes effect.
const GATHER: f64 = 0.35;
const BALL: f64 = 21.;
const COSTS: [i64; 3] = [1, 3, 7];
const SKILLS: [&str; 18] = [
    "health",
    "strength",
    "defense",
    "archery",
    "arcana",
    "devotion",
    "mining",
    "forestry",
    "foraging",
    "smithing",
    "fletching",
    "tailoring",
    "goldsmithing",
    "enchanting",
    "alchemy",
    "taming",
    "cooking",
    "fishing",
];

/// A world and the mind of `ME`.
pub struct Play {
    pub world: World,
    pub mind: Mind,
    pub failures: Vec<Failure>,
    pub asks: Vec<String>,
    pub guard: bool,
    /// Everything the mind ordered, one line for each think that did.
    pub log: Vec<String>,
}
impl Play {
    pub fn new(text: &str) -> Self {
        Self::with(World::new(), text)
    }
    pub fn with(world: World, text: &str) -> Self {
        let mut play = Self {
            world,
            mind: Mind::new(7),
            failures: vec![],
            asks: vec![],
            guard: false,
            log: vec![],
        };
        play.change(text);
        play
    }
    pub fn change(&mut self, text: &str) {
        let draft = Draft::new(text).unwrap_or_else(|p| panic!("{p}\n{text}"));
        self.mind.change(draft, "", self.world.now());
    }
    pub fn think(&mut self) {
        let events = std::mem::take(&mut self.world.events);
        let view = self.world.view();
        let t = self
            .mind
            .think::<_, _, Change>(self.world.now(), &view, &events);
        self.guard = t.guard;
        self.failures.extend(t.failures);
        self.asks.extend(t.asks);
        if let Some(c) = t.orders {
            self.log.push(format!(
                "{} {}",
                self.world.tick,
                serde_json::to_string(&c).unwrap()
            ));
            self.world.change(c);
        }
    }
    pub fn run(&mut self, seconds: f64) -> &mut Self {
        for _ in 0..(seconds / DT).round() as u64 {
            if self.world.tick.is_multiple_of(THINK) {
                self.think();
            }
            self.world.step();
        }
        self
    }
    pub fn lines(&self) -> Vec<String> {
        self.mind.lines().map(|l| l.text.clone()).collect()
    }
    /// For scripts that should not fail.
    pub fn fine(&self) -> &Self {
        if let Some(f) = self.failures.first() {
            panic!("{f}");
        }
        self
    }
}
