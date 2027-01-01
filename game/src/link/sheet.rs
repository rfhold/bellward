//! What is kept of a world on disk.
//!
//! A file is written beside the old one and then renamed, and the old one stays as `.old`. What
//! cannot be read is put aside under a name of its own and never deleted.
use super::{
    moment::{Body, Country, Moment},
    race::Race,
};
use crate::{
    bots::{Friends, Parties, point},
    sim::items,
};
use bellward_gate::{Diary, Kept, Notes, TokenRow};
use bellward_mind::Saved;
use glam::Vec2;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Seek, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

/// The form of the files. A higher one is from a newer game and is left alone.
/// 1: without a `Moment`. 2: the world file holds everything with a place. 3: friends and
/// parties in place of ties and teams. 4: the River road in place of the small field, and heights.
/// 5: scripts and memories in files of their own.
const FORM: u32 = 5;
mod files;
/// Whoever plays at the window was called so before they had a name.
pub const PLAYER: &str = "player";
/// Their name in a new world. To the others it is one like any other.
pub const NEWCOMER: &str = "Bram";

/// A letter, then letters, digits or `-`, at most 24.
pub fn good_name(name: &str) -> bool {
    name.len() <= 24
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && (name.chars()).all(|c| c.is_ascii_alphanumeric() || c == '-')
}
/// A number from a name, the same one every time.
pub fn seed(name: &str) -> u32 {
    (name.bytes()).fold(0x811c_9dc5, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}
/// Milliseconds since 1970.
pub fn clock() -> u64 {
    (SystemTime::now().duration_since(UNIX_EPOCH)).map_or(0, |d| d.as_millis() as u64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum School {
    /// The first character of its player, for whom soul runes wait at the end.
    First,
    Later,
}

/// What belongs to the author of a character. Its body is in the `Moment` of the world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sheet {
    pub form: u32,
    pub name: String,
    pub human: usize,
    /// A window can join with this character. Its token never opens the script editor.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub window: bool,
    /// One of the people of the game: see `link::folk`. Nobody writes its script.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub planted: bool,
    /// It begins as a pupil on the island in the sky. This counts only until it has come into the world.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub school: Option<School>,
    #[serde(default)]
    pub friends: Friends,
    /// The land that its author knows of.
    #[serde(default)]
    pub country: Country,
    /// Where it first comes into the world, if not at the start.
    #[serde(
        default,
        with = "point::maybe",
        skip_serializing_if = "Option::is_none"
    )]
    pub start: Option<Vec2>,
    /// Catalog IDs that it wears when it first comes into the world.
    pub kit: Vec<String>,
    pub token: Option<TokenRow>,
    #[serde(default)]
    pub script: Option<Saved>,
    #[serde(default)]
    pub notes: Notes,
    /// Lessons, attention and the last spars.
    #[serde(default)]
    pub kept: Kept,
    /// The history, and up to where the author has been woken.
    #[serde(default)]
    pub diary: Option<Diary>,
    #[serde(default)]
    pub met: BTreeMap<String, Met>,
    /// Ids of what it has made at least once.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub made: BTreeSet<String>,
    /// Only of somebody who was removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    /// Fields this game does not know. They are written back as they were.
    #[serde(flatten)]
    pub more: Map<String, Value>,
    #[serde(skip)]
    pub script_more: Map<String, Value>,
    #[serde(skip)]
    pub diary_more: Map<String, Value>,
}
/// Somebody whom a character has seen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Met {
    pub first: u64,
    pub last: u64,
    pub fights: u32,
    pub words: u32,
}
/// The world itself.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ground {
    pub form: u32,
    pub seed: u32,
    /// The name of whoever plays at the window.
    #[serde(default = "unnamed")]
    pub player: String,
    /// Seconds it has run in all.
    pub clock: f64,
    /// `None`: nobody has been there yet.
    #[serde(default)]
    pub moment: Option<Moment>,
    #[serde(default)]
    pub parties: Parties,
    /// Those of the player, who has no file.
    #[serde(default)]
    pub friends: Friends,
    /// Who has the mark of this world, by name. See `sim::possess`.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub admins: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race: Option<Race>,
    /// Who still awaits the raven. A world from before the move has no list yet.
    #[serde(default)]
    pub ore_news: Option<BTreeSet<String>>,
    #[serde(flatten)]
    pub more: Map<String, Value>,
}
fn unnamed() -> String {
    PLAYER.into()
}
impl Ground {
    /// Everybody whose name is taken: whoever plays, all with a file, and whoever only comes to
    /// play and left something here.
    pub fn names<'a>(&'a self, sheets: &'a [Sheet]) -> impl Iterator<Item = &'a String> {
        let bodies = self.moment.iter().flat_map(|m| m.people.keys());
        let files = sheets.iter().map(|s| &s.name);
        files.chain([&self.player]).chain(bodies)
    }
}
impl Default for Ground {
    fn default() -> Self {
        Self {
            form: FORM,
            seed: 0,
            player: NEWCOMER.into(),
            clock: 0.,
            moment: None,
            parties: Parties::default(),
            friends: Friends::default(),
            admins: BTreeSet::new(),
            race: None,
            ore_news: Some(BTreeSet::new()),
            more: Map::default(),
        }
    }
}
impl Sheet {
    pub fn check(&self) -> Result<(), String> {
        if !good_name(&self.name) {
            return Err("the name is not allowed".into());
        }
        match self.kit.iter().find(|id| items::index(id).is_none()) {
            Some(id) => Err(format!("there is no item {id:?}")),
            None => Ok(()),
        }
    }
}

/// The folder of all worlds.
pub fn home() -> io::Result<PathBuf> {
    let set = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    set("XDG_DATA_HOME")
        .or_else(|| Some(set("HOME")?.join(".local/share")))
        .map(|p| p.join("bellward/worlds"))
        .ok_or(io::Error::other(
            "neither XDG_DATA_HOME nor HOME names a folder",
        ))
}

/// The folder of one world. Nobody else can open it while this lives.
pub struct Folder {
    pub path: PathBuf,
    _lock: File,
    ready: Mutex<bool>,
}
fn private() -> OpenOptions {
    let mut o = OpenOptions::new();
    o.write(true).create(true).mode(0o600);
    o
}
impl Folder {
    /// `what` tells the next one who is here. A world that does not exist is only made with `make`.
    pub fn open(name: &str, what: &str, make: bool) -> io::Result<Self> {
        if !good_name(name) {
            return Err(io::Error::other(
                "a name is a letter, then letters, digits or -, at most 24",
            ));
        }
        let path = home()?.join(name);
        if !make && !path.is_dir() {
            return Err(io::Error::other(format!(
                "there is no world {name}. `world add {name} CHARACTER` makes it"
            )));
        }
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&path)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
        let mut lock = private().read(true).open(path.join("lock"))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                let mut who = String::new();
                lock.take(200).read_to_string(&mut who)?;
                let who = who.trim();
                return Err(io::Error::other(format!("{name} is held by {who}")));
            }
            Err(TryLockError::Error(e)) => return Err(e),
        }
        lock.set_len(0)?;
        lock.rewind()?;
        writeln!(lock, "process {} ({what})", std::process::id())?;
        Ok(Self {
            path,
            _lock: lock,
            ready: Mutex::new(false),
        })
    }
    /// The world and its characters, and what to tell about files that could not be read.
    pub fn load(&self) -> io::Result<(Option<Ground>, Vec<Sheet>, Vec<String>)> {
        let mut ready = self.ready.lock().unwrap();
        let loaded = files::load(&self.path)?;
        *ready = true;
        Ok(loaded)
    }
    fn prepare(&self) -> io::Result<()> {
        let mut ready = self.ready.lock().unwrap();
        if !*ready {
            files::load(&self.path)?;
            *ready = true;
        }
        Ok(())
    }
    pub fn save_ground(&self, ground: &Ground) -> io::Result<()> {
        self.prepare()?;
        files::save_ground(&self.path, ground)
    }
    pub fn save(&self, sheet: &Sheet) -> io::Result<()> {
        self.save_owned(sheet.clone())
    }
    pub(super) fn save_owned(&self, sheet: Sheet) -> io::Result<()> {
        self.prepare()?;
        files::save(&self.path, sheet)
    }
    /// Nothing is deleted: the file goes to `removed` with the body or grave, without the hash
    /// of its token.
    pub fn remove(&self, sheet: Sheet, ground: Option<Ground>) -> io::Result<PathBuf> {
        self.prepare()?;
        sheet.check().map_err(io::Error::other)?;
        let mut ground = ground;
        let people = (ground.as_mut()).and_then(|g| Some(&mut g.moment.as_mut()?.people));
        let body = people.and_then(|p| p.remove(&sheet.name));
        let folder = self.path.join("removed");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)?;
        let to = files::unique(&folder, &format!("{}-{}", sheet.name, clock()), ".json")?;
        write(
            &to,
            &text(&Sheet {
                token: None,
                body,
                ..sheet.clone()
            })?,
        )?;
        // In this order a crash leaves everything in at least one place.
        if let Some(ground) = &mut ground {
            ground.parties.leave(&sheet.name);
            self.save_ground(ground)?;
        }
        let [main, script, diary] = files::parts(&self.path, &sheet.name);
        for file in [&main, &script, &diary, &self.token(&sheet.name)] {
            for path in [&old(file), file] {
                match fs::remove_file(path) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                    _ => {}
                }
            }
            // After this point a crash can only leave files without an owner.
            if file == &main {
                File::open(&self.path)?.sync_all()?;
            }
        }
        File::open(&self.path)?.sync_all()?;
        Ok(to)
    }
    fn token(&self, name: &str) -> PathBuf {
        self.path.join(format!("{name}.token"))
    }
    pub fn save_token(&self, name: &str, token: &str) -> io::Result<PathBuf> {
        if !good_name(name) {
            return Err(io::Error::other("the name is not allowed"));
        }
        self.prepare()?;
        let path = self.token(name);
        write(&path, format!("{token}\n").as_bytes())?;
        // `write` keeps the last one, which nobody needs here.
        let _ = fs::remove_file(old(&path));
        Ok(path)
    }
}
pub fn text(sheet: &Sheet) -> io::Result<Vec<u8>> {
    let mut archive = serde_json::to_value(sheet)?;
    for (name, more) in [
        ("script_fields", &sheet.script_more),
        ("diary_fields", &sheet.diary_more),
    ] {
        if !more.is_empty() {
            let mut key = name.to_owned();
            while archive.get(&key).is_some() {
                key.push('_');
            }
            archive[key] = Value::Object(more.clone());
        }
    }
    let text = serde_json::to_vec(&archive)?;
    // What cannot be read again must not take the place of a good file.
    serde_json::from_slice::<Sheet>(&text)?;
    Ok(text)
}
impl Sheet {
    pub fn new(name: &str, human: usize, kit: Vec<String>) -> Self {
        Self {
            form: FORM,
            name: name.into(),
            human,
            country: Country::RiverRoad,
            kit,
            ..Self::default()
        }
    }
}

/// The world file of a world that may be running, as it was saved last.
pub fn peek_ground(name: &str) -> io::Result<Option<Ground>> {
    let path = home()?.join(name);
    if !good_name(name) || !path.is_dir() {
        return Err(io::Error::other(format!("there is no world {name}")));
    }
    files::ground(&path, &mut vec![])
}
/// The characters of a world that may be running. Nothing is put aside or repaired.
pub fn peek(name: &str) -> io::Result<Vec<Sheet>> {
    let path = home()?.join(name);
    if !good_name(name) || !path.is_dir() {
        return Err(io::Error::other(format!("there is no world {name}")));
    }
    let mut sheets = files::sheets(&path, &mut vec![])?;
    leave_teams(&mut sheets);
    Ok(sheets)
}
/// Before form 3 a character had a team and ties by name. Allies become friends, foes are
/// dropped, and a team that two or more share comes back as a party.
fn leave_teams(sheets: &mut [Sheet]) -> Vec<Vec<String>> {
    let mut teams: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for s in sheets {
        if s.form >= 3 {
            continue;
        }
        let team = s.more.remove("team").and_then(|t| t.as_u64());
        if let Some(team) = team.filter(|t| *t > 0) {
            teams.entry(team).or_default().push(s.name.clone());
        }
        let ties = s.more.remove("ties");
        for tie in ties.iter().filter_map(Value::as_array).flatten() {
            if tie["kind"] == "ally" {
                s.friends.add(tie["name"].as_str().unwrap_or_default());
            }
        }
    }
    teams.into_values().filter(|t| t.len() > 1).collect()
}
/// Names of the characters, in the order of the alphabet.
fn names(folder: &Path) -> io::Result<Vec<String>> {
    let mut names = BTreeSet::new();
    for e in fs::read_dir(folder)? {
        let file = e?.file_name();
        let Some(file) = file.to_str() else { continue };
        let file = file.strip_suffix(".old").unwrap_or(file);
        if let Some(name) = file
            .strip_suffix(".character.json")
            .filter(|n| good_name(n))
        {
            names.insert(name.to_owned());
        }
    }
    Ok(names.into_iter().collect())
}
fn old(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".old");
    name.into()
}
/// There is a whole file at `path` or at its `.old` in every moment, whatever happens to this process.
fn write(path: &Path, text: &[u8]) -> io::Result<()> {
    match fs::read(path) {
        Ok(previous) if previous == text => return Ok(()),
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    let new = PathBuf::from(new);
    let _ = fs::remove_file(&new);
    let mut file = private().create_new(true).open(&new)?;
    file.write_all(text)?;
    file.sync_all()?;
    if path.exists() {
        let old = old(path);
        let _ = fs::remove_file(&old);
        fs::hard_link(path, &old)?;
    }
    fs::rename(&new, path)?;
    File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()
}
