use crate::Done;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Paused {
    User,
    Limit,
}

/// One character and all that was made for it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mind {
    pub ideal: String,
    /// What its team is to do, or empty.
    pub task: String,
    pub model: String,
    pub url: String,
    /// The session that leads the character.
    pub mind: Option<String>,
    /// The session that holds the watch.
    pub warden: Option<String>,
    pub watch: Option<String>,
    pub paused: Option<Paused>,
    /// The id of the prompt for the first round, while that is still owed.
    /// Sending it twice under one id starts one round.
    pub first: Option<String>,
    /// Runs of the watch that are counted already.
    pub runs: u64,
    /// `runs` when the session was compacted last.
    pub compacted: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Share {
    pub cost: f64,
    pub wakes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub date: String,
    pub by: BTreeMap<String, Share>,
    /// Why everything stands still, if it does.
    pub stopped: Option<String>,
}

impl Day {
    pub fn cost(&self) -> f64 {
        self.by.values().map(|s| s.cost).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Steward {
    pub session: String,
    pub command: String,
    pub timer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Dollars a day for all together.
    pub limit: f64,
    pub compact_over: u64,
    pub minds: BTreeMap<String, Mind>,
    pub steward: Option<Steward>,
    pub day: Day,
    /// The cost of each session that is counted already.
    pub seen: BTreeMap<String, f64>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            limit: 30.0,
            compact_over: 20_000,
            minds: BTreeMap::new(),
            steward: None,
            day: Day::default(),
            seen: BTreeMap::new(),
        }
    }
}

/// The folder of all characters, with `minds.json` in it.
#[derive(Debug, Clone)]
pub struct Store {
    pub folder: PathBuf,
}

impl Store {
    pub fn load(&self) -> Done<State> {
        let path = self.path();
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| format!("{} is damaged, nothing was done: {e}", path.display())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(State::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Whole or not at all.
    pub fn save(&self, state: &State) -> Done<()> {
        let fresh = self.folder.join(".minds.json.new");
        let write = || -> io::Result<()> {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&fresh)?;
            file.write_all(format!("{:#}\n", serde_json::to_value(state)?).as_bytes())?;
            file.sync_all()?;
            fs::rename(&fresh, self.path())
        };
        write().map_err(|e| format!("{}: {e}", self.path().display()))
    }

    /// Only one command at a time; the lock goes with the returned file.
    /// `None` when another one still holds it after `patience`.
    pub fn lock(&self, patience: Duration) -> Done<Option<File>> {
        let say = |e: io::Error| format!("{}: {e}", self.folder.display());
        private_folder(&self.folder).map_err(say)?;
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(self.folder.join(".lock"))
            .map_err(say)?;
        let end = Instant::now() + patience;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(file)),
                Err(TryLockError::WouldBlock) if Instant::now() < end => {
                    thread::sleep(Duration::from_millis(50));
                }
                Err(TryLockError::WouldBlock) => return Ok(None),
                Err(TryLockError::Error(e)) => return Err(say(e)),
            }
        }
    }

    pub fn of(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
    fn path(&self) -> PathBuf {
        self.folder.join("minds.json")
    }
}

pub(crate) fn private_folder(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
}
