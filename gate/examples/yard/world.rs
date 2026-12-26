//! A made-up world: it keeps scripts as text and runs none of them.

use bellward_gate::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    time::Duration,
};

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Someone {
    /// Text and reason; version 1 is the first.
    pub scripts: Vec<(String, String)>,
    pub notes: Notes,
    pub health: u32,
    pub mishaps: u32,
}

#[derive(Default)]
pub struct World {
    pub people: BTreeMap<String, Someone>,
    pub ticks: u64,
    /// How long a made-up spar takes.
    pub spar: Duration,
    /// Spars running now, and the most there ever were at once.
    pub sparring: Arc<(AtomicUsize, AtomicUsize)>,
}

fn no_version(v: u32) -> Refusal {
    Refusal::NotFound(format!("version {v}"))
}

const SPELLS: [(&str, &str, u32); 3] = [
    ("bolt", "arcane", 10),
    ("ice wall", "frost", 25),
    ("mend", "life", 20),
];

/// What `look` gives, as JSON Schema.
pub fn view() -> Value {
    let (text, number) = (json!({ "type": "string" }), json!({ "type": "number" }));
    json!({ "type": "object", "properties": {
        "me": {
            "type": "object",
            "properties": {
                "name": text,
                "health": number,
                "runes": { "type": "object", "properties": { "arcane": number }, "required": ["arcane"] }
            },
            "required": ["name", "health", "runes"]
        },
        "near": { "type": "array", "items": {
            "type": "object",
            "properties": { "name": text, "distance": number },
            "required": ["name", "distance"]
        } },
        "doing": text
    } })
}

pub fn shelves() -> Vec<Shelf> {
    let text = json!({ "type": "string" });
    vec![
        Shelf {
            name: "spells".into(),
            about: "All spells and what they cost.".into(),
            listed: true,
            schema: json!({ "type": "object", "properties": { "name": text, "rune": text, "stamina": { "type": "number" } } }),
        },
        Shelf {
            name: "people".into(),
            about: "People your character has met.".into(),
            listed: false,
            schema: json!({ "type": "object", "properties": { "name": text, "is": text } }),
        },
    ]
}

fn on_shelf(shelf: &str, others: &[String]) -> Vec<Value> {
    match shelf {
        "spells" => SPELLS
            .iter()
            .map(|(name, rune, stamina)| json!({ "name": name, "rune": rune, "stamina": stamina }))
            .collect(),
        _ => others
            .iter()
            .map(|n| json!({ "name": n, "is": "human" }))
            .collect(),
    }
}

impl World {
    pub fn new(names: &[&str]) -> Self {
        let someone = |n: &&str| {
            let first = "while true do\n  wait(1)\nend\n".to_string();
            let s = Someone {
                scripts: vec![(first, "first script".into())],
                health: 100,
                ..Someone::default()
            };
            (n.to_string(), s)
        };
        Self {
            people: names.iter().map(someone).collect(),
            spar: Duration::from_millis(300),
            ..Self::default()
        }
    }

    pub fn answer(&mut self, asked: Asked, gate: &Gate) {
        let others: Vec<String> = self
            .people
            .keys()
            .filter(|n| **n != asked.who)
            .cloned()
            .collect();
        // Without an answer the asker is told that none came.
        let Some(me) = self.people.get_mut(&asked.who) else {
            return;
        };
        let current = me.scripts.len() as u32;
        match asked.ask {
            Ask::Look(reply) => {
                let near: Vec<_> = others
                    .iter()
                    .map(|n| json!({ "name": n, "distance": 4.0 }))
                    .collect();
                reply.ok(json!({
                    "me": { "name": asked.who, "health": me.health, "runes": { "arcane": 5 } },
                    "near": near,
                    "doing": "standing in the yard",
                }));
            }
            Ask::ReadScript(None, reply) if current == 0 => {
                reply.ok(Script::default());
            }
            Ask::ReadScript(version, reply) => {
                let version = version.unwrap_or(current);
                match (version as usize)
                    .checked_sub(1)
                    .and_then(|i| me.scripts.get(i))
                {
                    Some((text, why)) => reply.ok(Script {
                        version,
                        current,
                        text: text.clone(),
                        why: why.clone(),
                    }),
                    None => reply.refuse(no_version(version)),
                };
            }
            Ask::Versions { limit, reply } => {
                let all = me.scripts.iter().rev().zip((1..=current).rev());
                let infos = all.take(limit).map(|((text, why), version)| VersionInfo {
                    version,
                    why: why.clone(),
                    lines: text.lines().count() as u32,
                });
                reply.ok(infos.collect());
            }
            Ask::WriteScript {
                text,
                based_on,
                why,
                reply,
            } => {
                if based_on != current {
                    reply.refuse(Refusal::Stale { current });
                } else if let Some(i) = text.lines().position(|l| l.contains("oops")) {
                    reply.refuse(Refusal::DoesNotCompile {
                        line: i as u32 + 1,
                        message: "unexpected symbol near 'oops'".into(),
                    });
                } else {
                    me.scripts.push((text, why));
                    reply.ok(current + 1);
                }
            }
            Ask::Say { text, party, reply } => {
                gate.record(
                    &asked.who,
                    Happening::new(Kind::Said, text.clone()).to_party(party),
                );
                for other in &others {
                    let words = Happening::new(Kind::SpokenTo, text.clone()).by(&asked.who);
                    gate.record(other, words.to_party(party));
                }
                reply.ok(others);
            }
            Ask::Shelf { shelf, name, reply } => {
                let all = on_shelf(&shelf, &others);
                match name {
                    None => reply.ok(all.into()),
                    Some(name) => match all.into_iter().find(|v| v["name"] == name.as_str()) {
                        Some(one) => reply.ok(one),
                        None => reply.refuse(Refusal::NotFound(name)),
                    },
                };
            }
            Ask::Notes(reply) => {
                reply.ok(me.notes.clone());
            }
            Ask::WriteNotes {
                text,
                based_on,
                reply,
            } => {
                if based_on != me.notes.version {
                    reply.refuse(Refusal::Stale {
                        current: me.notes.version,
                    });
                } else {
                    let version = based_on + 1;
                    me.notes = Notes { version, text };
                    reply.ok(version);
                }
            }
            Ask::Spar {
                script,
                fights,
                reply,
                ..
            } => {
                if let ScriptChoice::Draft(text) = &script
                    && let Some(i) = text.lines().position(|l| l.contains("oops"))
                {
                    reply.refuse(Refusal::DoesNotCompile {
                        line: i as u32 + 1,
                        message: "unexpected symbol near 'oops'".into(),
                    });
                    return;
                }
                let (time, count) = (self.spar, self.sparring.clone());
                std::thread::spawn(move || {
                    let now = count.0.fetch_add(1, Relaxed) + 1;
                    count.1.fetch_max(now, Relaxed);
                    std::thread::sleep(time);
                    count.0.fetch_sub(1, Relaxed);
                    let wins = fights / 2;
                    reply.ok(SparResult {
                        fights,
                        wins,
                        losses: fights - wins,
                        endings: vec![("fell to a bolt".into(), fights)],
                        hurt_most: vec![("bolt".into(), 61.5)],
                        worst: json!([
                            { "second": 0, "me": 100, "other": 100 },
                            { "second": 9, "me": 0, "other": 80, "by": "bolt" }
                        ]),
                        ..SparResult::default()
                    });
                });
            }
        }
    }

    /// Now and then something goes wrong for somebody.
    #[allow(dead_code)]
    pub fn tick(&mut self, gate: &Gate, every: u64) {
        self.ticks += 1;
        if every == 0 || !self.ticks.is_multiple_of(every) {
            return;
        }
        let round = (self.ticks / every) as usize;
        let who = self.people.keys().nth(round % self.people.len()).cloned();
        self.mishap(gate, &who.expect("one of them"));
    }

    #[allow(dead_code)]
    pub fn mishap(&mut self, gate: &Gate, who: &str) {
        let Some(me) = self.people.get_mut(who) else {
            return;
        };
        me.mishaps += 1;
        me.health = 100 - me.mishaps * 7 % 60;
        gate.record(
            who,
            Happening::new(Kind::Hurt, "A thorn, 7 health").by("thorn"),
        );
        if me.scripts.is_empty() {
            return;
        }
        gate.record(
            who,
            Happening::failed(&Failure {
                version: me.scripts.len() as u32,
                line: 2,
                message: "attempt to index nil with 'health'".into(),
                trace: vec!["line 2".into(), "line 1".into()],
                view: json!({ "me": { "health": me.health } }),
                last_orders: json!([{ "wait": 1 }]),
                count: me.mishaps,
            }),
        );
    }
}

pub fn handbook() -> Handbook {
    let topic = |name: &str, about: &str, text: &str| Topic {
        name: name.into(),
        about: about.into(),
        text: text.into(),
    };
    Handbook(vec![
        topic(
            "basics",
            "What you are and what you can do. Load it before you write your first script.",
            "# Basics\n\nYou lead one character. Its script runs without you.\n",
        ),
        topic(
            "examples",
            "Whole scripts to learn from. Load it to start from one of them.",
            "# Examples\n\n```lua\nwhile true do\n  wait(1)\nend\n```\n",
        ),
    ])
}
