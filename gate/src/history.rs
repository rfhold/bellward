use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Asked,
    Failed,
    Died,
    Risen,
    Hurt,
    SpokenTo,
    Won,
    /// Somebody of its party took it along to another place.
    Taken,
    Quiet,
    Heard,
    Said,
    Printed,
    /// A skill has reached a new level, or it knows something new.
    Learned,
}

impl Kind {
    pub const WAKING: [Kind; 9] = [
        Kind::Asked,
        Kind::Failed,
        Kind::Died,
        Kind::Risen,
        Kind::Hurt,
        Kind::SpokenTo,
        Kind::Won,
        Kind::Taken,
        Kind::Quiet,
    ];
    pub(crate) const QUIET_ONES: [Kind; 4] =
        [Kind::Heard, Kind::Said, Kind::Printed, Kind::Learned];

    pub(crate) fn urgent(self) -> bool {
        matches!(self, Kind::Asked | Kind::Failed)
    }
    /// The text was said by another character.
    pub(crate) fn words_of_others(self) -> bool {
        matches!(self, Kind::SpokenTo | Kind::Heard)
    }
}

/// Something that happened to one character.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Happening {
    pub kind: Kind,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Of a text: whether it went to the party, or else to whoever was near.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
    /// Whether it may wake the author.
    pub wakes: bool,
}

impl Happening {
    pub fn new(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            by: None,
            party: None,
            detail: None,
            wakes: Kind::WAKING.contains(&kind),
        }
    }
    /// Wakes the author only at the first of its kind (`count` 1).
    pub fn failed(failure: &Failure) -> Self {
        Self {
            detail: serde_json::to_value(failure).ok(),
            wakes: failure.count <= 1,
            ..Self::new(
                Kind::Failed,
                format!(
                    "version {}, line {}: {}",
                    failure.version, failure.line, failure.message
                ),
            )
        }
    }
    pub fn by(mut self, who: impl Into<String>) -> Self {
        self.by = Some(who.into());
        self
    }
    pub fn to_party(mut self, party: bool) -> Self {
        self.party = Some(party);
        self
    }
    /// In the words of the tool `say`.
    pub(crate) fn to(&self) -> Option<&'static str> {
        self.party.map(|p| if p { "party" } else { "near" })
    }
    pub fn detail(mut self, detail: Value) -> Self {
        self.detail = Some(detail);
        self
    }
    /// Kept in the history, wakes nobody.
    pub fn without_waking(mut self) -> Self {
        self.wakes = false;
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Failure {
    pub version: u32,
    pub line: u32,
    pub message: String,
    pub trace: Vec<String>,
    pub view: Value,
    pub last_orders: Value,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Counts up from 1 for each character and never repeats. It is the cursor.
    pub id: u64,
    /// Milliseconds since 1970.
    pub at: u64,
    #[serde(flatten)]
    pub what: Happening,
}

/// Up to which entry the author was woken, and when the last wakings were.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaceMark {
    pub upto: u64,
    pub times: Vec<u64>,
}

/// Where happenings are kept. Implement it to save them. Every call must be
/// quick: some come from the thread that serves all clients.
pub trait History: Send + Sync {
    /// Adds an entry and returns its id.
    fn append(&self, who: &str, at: u64, what: Happening) -> u64;
    /// Entries with an id above `id`, oldest first.
    fn after(&self, who: &str, id: u64, limit: usize) -> Vec<Arc<Entry>>;
    /// The newest id, 0 when there is none.
    fn newest(&self, who: &str) -> u64;
    /// Up to which id waking entries have been thrown away, 0 for none.
    fn lost(&self, who: &str) -> u64;
    fn pace(&self, who: &str) -> PaceMark;
    fn set_pace(&self, who: &str, pace: PaceMark);
}

/// Everything kept for one character; save it as it is.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Diary {
    pub entries: VecDeque<Arc<Entry>>,
    pub newest: u64,
    pub lost: u64,
    pub pace: PaceMark,
}

/// History in memory, 1000 entries for each character.
#[derive(Default)]
pub struct Memory(Mutex<HashMap<String, Diary>>);

const KEPT: usize = 1000;
/// Talk and prints make room first, so that they cannot push out a failure.
const KEPT_TALK: usize = 500;

impl Memory {
    pub fn export(&self, who: &str) -> Option<Diary> {
        self.all().get(who).cloned()
    }
    pub fn import(&self, who: &str, diary: Diary) {
        self.all().insert(who.into(), diary);
    }
    fn all(&self) -> std::sync::MutexGuard<'_, HashMap<String, Diary>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl History for Memory {
    fn append(&self, who: &str, at: u64, what: Happening) -> u64 {
        let mut all = self.all();
        let d = all.entry(who.into()).or_default();
        d.newest += 1;
        let talk = !what.wakes;
        d.entries.push_back(Arc::new(Entry {
            id: d.newest,
            at,
            what,
        }));
        if talk && d.entries.iter().filter(|e| !e.what.wakes).count() > KEPT_TALK {
            let first = d.entries.iter().position(|e| !e.what.wakes);
            first.and_then(|i| d.entries.remove(i));
        }
        if d.entries.len() > KEPT
            && let Some(old) = d.entries.pop_front()
            && old.what.wakes
        {
            d.lost = old.id;
        }
        d.newest
    }
    fn after(&self, who: &str, id: u64, limit: usize) -> Vec<Arc<Entry>> {
        let all = self.all();
        let Some(d) = all.get(who) else {
            return Vec::new();
        };
        let start = d.entries.partition_point(|e| e.id <= id);
        d.entries.iter().skip(start).take(limit).cloned().collect()
    }
    fn newest(&self, who: &str) -> u64 {
        self.all().get(who).map_or(0, |d| d.newest)
    }
    fn lost(&self, who: &str) -> u64 {
        self.all().get(who).map_or(0, |d| d.lost)
    }
    fn pace(&self, who: &str) -> PaceMark {
        self.all()
            .get(who)
            .map(|d| d.pace.clone())
            .unwrap_or_default()
    }
    fn set_pace(&self, who: &str, pace: PaceMark) {
        self.all().entry(who.into()).or_default().pace = pace;
    }
}
