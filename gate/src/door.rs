use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

/// One ask from one character's author.
#[derive(Debug)]
pub struct Asked {
    pub who: String,
    pub ask: Ask,
}

#[derive(Debug)]
pub enum Ask {
    /// An object as `Settings::look` describes it.
    Look(Reply<Value>),
    /// `None` is the running version.
    ReadScript(Option<u32>, Reply<Script>),
    /// The newest versions, newest first, at most `limit`.
    Versions {
        limit: usize,
        reply: Reply<Vec<VersionInfo>>,
    },
    /// Refuse with `Stale` unless `based_on` is the current version (0 for no
    /// script yet). Answers with the new version.
    WriteScript {
        text: String,
        based_on: u32,
        why: String,
        reply: Reply<u32>,
    },
    /// Answers with the names of those who heard it.
    Say {
        text: String,
        /// Only to its party, at any distance. Otherwise to whoever is near.
        party: bool,
        reply: Reply<Vec<String>>,
    },
    /// A whole shelf, or one thing on it by its name. Refuse with `NotFound`.
    Shelf {
        shelf: String,
        name: Option<String>,
        reply: Reply<Value>,
    },
    Notes(Reply<Notes>),
    /// Same rule for `based_on` as with scripts.
    WriteNotes {
        text: String,
        based_on: u32,
        reply: Reply<u32>,
    },
    /// Slow: move the reply to another thread and answer when done.
    Spar {
        script: ScriptChoice,
        against: Against,
        fights: u32,
        reply: Reply<SparResult>,
    },
}

impl Ask {
    fn gone(&self) -> bool {
        match self {
            Ask::Look(r) => r.gone(),
            Ask::ReadScript(_, r) => r.gone(),
            Ask::Versions { reply, .. } => reply.gone(),
            Ask::WriteScript { reply, .. } => reply.gone(),
            Ask::Say { reply, .. } => reply.gone(),
            Ask::Shelf { reply, .. } => reply.gone(),
            Ask::Notes(r) => r.gone(),
            Ask::WriteNotes { reply, .. } => reply.gone(),
            Ask::Spar { reply, .. } => reply.gone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Script {
    /// The version of `text`.
    pub version: u32,
    /// The running version.
    pub current: u32,
    pub text: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version: u32,
    pub why: String,
    pub lines: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Notes {
    pub version: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScriptChoice {
    Current,
    Version(u32),
    Draft(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Against {
    Yardstick(String),
    MyVersion(u32),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SparResult {
    pub fights: u32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    /// How fights ended and how often, most frequent first.
    pub endings: Vec<(String, u32)>,
    /// What cost the most health, worst first.
    pub hurt_most: Vec<(String, f32)>,
    /// One line each, with the line number of the script.
    pub failures: Vec<String>,
    /// The course of the worst fight, in whatever form the world likes.
    #[serde(default)]
    pub worst: Value,
}

/// Why the world said no.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    Stale { current: u32 },
    DoesNotCompile { line: u32, message: String },
    NotFound(String),
    No(String),
}

/// Where an answer goes. Dropping it unanswered gives the asker an error.
pub struct Reply<T>(oneshot::Sender<Result<T, Refusal>>);

impl<T> std::fmt::Debug for Reply<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Reply")
    }
}

impl<T> Reply<T> {
    pub(crate) fn new() -> (Self, oneshot::Receiver<Result<T, Refusal>>) {
        let (tx, rx) = oneshot::channel();
        (Self(tx), rx)
    }
    /// False when the asker is no longer there.
    pub fn ok(self, value: T) -> bool {
        self.0.send(Ok(value)).is_ok()
    }
    pub fn refuse(self, why: Refusal) -> bool {
        self.0.send(Err(why)).is_ok()
    }
    /// True once the asker gave up; slow work can stop.
    pub fn gone(&self) -> bool {
        self.0.is_closed()
    }
}

/// The game's end. Dropping it closes the world for all askers.
#[derive(Debug)]
pub struct Door(mpsc::Receiver<Asked>);

impl Door {
    pub(crate) fn new(room: usize) -> (mpsc::Sender<Asked>, Self) {
        let (tx, rx) = mpsc::channel(room);
        (tx, Self(rx))
    }
    /// Asks waiting now, at most `most`. Never blocks. Asks whose asker gave
    /// up are left out, so that a write reported as failed is not done later.
    pub fn take(&mut self, most: usize) -> Vec<Asked> {
        let mut out = Vec::new();
        while out.len() < most {
            match self.0.try_recv() {
                Ok(a) if a.ask.gone() => {}
                Ok(a) => out.push(a),
                Err(_) => break,
            }
        }
        out
    }
}
