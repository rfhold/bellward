//! What is kept of a world on disk: one folder, one file for each character.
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
    time::{SystemTime, UNIX_EPOCH},
};

/// The form of the files. A higher one is from a newer game and is left alone.
/// 1: without a `Moment`. 2: the world file holds everything with a place. 3: friends and
/// parties in place of ties and teams. 4: the River road in place of the small field, and heights.
const FORM: u32 = 4;
const WORLD: &str = "world";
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

/// What belongs to the author of a character. Its body is in the `Moment` of the world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Sheet {
    pub form: u32,
    pub name: String,
    pub human: usize,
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
        Ok(Self { path, _lock: lock })
    }
    fn file(&self, name: &str) -> PathBuf {
        // `world` is also a good name for a character.
        match name {
            WORLD => self.path.join("world.json"),
            name => self.path.join(format!("{name}.character.json")),
        }
    }
    /// The world and its characters, and what to tell about files that could not be read.
    pub fn load(&self) -> io::Result<(Option<Ground>, Vec<Sheet>, Vec<String>)> {
        let mut news = vec![];
        let mut ground = read(&self.file(WORLD), &mut news, |_: &Ground| Ok(()))?;
        let mut sheets = vec![];
        for name in names(&self.path)? {
            let good = |s: &Sheet| match s.name == name {
                true => s.check(),
                false => Err("it belongs to somebody else".into()),
            };
            sheets.extend(read(&self.file(&name), &mut news, good)?);
        }
        let old = sheets.iter().any(|s| s.more.contains_key("team"));
        let parties = leave_teams(&mut sheets);
        if old {
            let name = self.path.file_name().unwrap_or_default();
            let ground = ground.get_or_insert_with(|| Ground {
                seed: seed(&name.to_string_lossy()),
                ..Ground::default()
            });
            parties.into_iter().for_each(|p| ground.parties.gather(p));
            // The parties first. After a crash in between, those who are in one stay there.
            self.save_ground(ground)?;
            sheets.iter().try_for_each(|s| self.save(s))?;
        }
        Ok((ground, sheets, news))
    }
    pub fn save_ground(&self, ground: &Ground) -> io::Result<()> {
        let ground = Ground {
            form: FORM,
            ..ground.clone()
        };
        let text = serde_json::to_vec(&ground)?;
        serde_json::from_slice::<Ground>(&text)?;
        write(&self.file(WORLD), &text)
    }
    pub fn save(&self, sheet: &Sheet) -> io::Result<()> {
        self.save_text(&sheet.name, &text(sheet)?)
    }
    pub fn save_text(&self, name: &str, text: &[u8]) -> io::Result<()> {
        write(&self.file(name), text)
    }
    /// Nothing is deleted: the file goes to `removed` with the body or grave, without the hash
    /// of its token.
    pub fn remove(&self, sheet: Sheet, ground: Option<Ground>) -> io::Result<PathBuf> {
        let mut ground = ground;
        let people = (ground.as_mut()).and_then(|g| Some(&mut g.moment.as_mut()?.people));
        let body = people.and_then(|p| p.remove(&sheet.name));
        let folder = self.path.join("removed");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)?;
        let to = folder.join(format!("{}-{}.json", sheet.name, clock()));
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
        let file = self.file(&sheet.name);
        for path in [file.clone(), old(&file), self.token(&sheet.name)] {
            match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(to)
    }
    fn token(&self, name: &str) -> PathBuf {
        self.path.join(format!("{name}.token"))
    }
    pub fn save_token(&self, name: &str, token: &str) -> io::Result<PathBuf> {
        let path = self.token(name);
        write(&path, format!("{token}\n").as_bytes())?;
        // `write` keeps the last one, which nobody needs here.
        let _ = fs::remove_file(old(&path));
        Ok(path)
    }
}
pub fn text(sheet: &Sheet) -> io::Result<Vec<u8>> {
    let text = serde_json::to_vec(sheet)?;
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
    let file = path.join("world.json");
    let read = |path: PathBuf| serde_json::from_slice(&fs::read(path).ok()?).ok();
    Ok(read(file.clone()).or_else(|| read(old(&file))))
}
/// The characters of a world that may be running. Nothing is put aside or repaired.
pub fn peek(name: &str) -> io::Result<Vec<Sheet>> {
    let path = home()?.join(name);
    if !good_name(name) || !path.is_dir() {
        return Err(io::Error::other(format!("there is no world {name}")));
    }
    let names = names(&path)?;
    let read = |path: PathBuf| serde_json::from_slice(&fs::read(path).ok()?).ok();
    let mut sheets: Vec<Sheet> = (names.iter())
        .filter_map(|name| {
            let file = path.join(format!("{name}.character.json"));
            read(file.clone()).or_else(|| read(old(&file)))
        })
        .collect();
    leave_teams(&mut sheets);
    Ok(sheets)
}
/// Before form 3 a character had a team and ties by name. Allies become friends, foes are
/// dropped, and a team that two or more share comes back as a party.
fn leave_teams(sheets: &mut [Sheet]) -> Vec<Vec<String>> {
    let mut teams: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for s in sheets {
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
    let mut names: Vec<_> = fs::read_dir(folder)?
        .filter_map(|e| {
            let file = e.ok()?.file_name().into_string().ok()?;
            let file = file.strip_suffix(".old").unwrap_or(&file);
            let name = file.strip_suffix(".character.json")?;
            good_name(name).then(|| name.to_string())
        })
        .collect();
    names.sort();
    names.dedup();
    Ok(names)
}
fn old(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".old");
    name.into()
}
/// There is a whole file at `path` or at its `.old` in every moment, whatever happens to this process.
fn write(path: &Path, text: &[u8]) -> io::Result<()> {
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
/// The file, or the one before it if this one is broken. Only a newer form is an error.
fn read<T: DeserializeOwned>(
    path: &Path,
    news: &mut Vec<String>,
    good: impl Fn(&T) -> Result<(), String>,
) -> io::Result<Option<T>> {
    for path in [path.to_path_buf(), old(path)] {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        let value = serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string());
        let form = value.as_ref().ok().and_then(|v| v["form"].as_u64());
        if form.is_some_and(|f| f > u64::from(FORM)) {
            return Err(io::Error::other(format!("{name} is from a newer game")));
        }
        let whole =
            value.and_then(|v| serde_json::from_value(upgrade(v)).map_err(|e| e.to_string()));
        match whole.and_then(|t| good(&t).map(|()| t)) {
            Ok(t) => return Ok(Some(t)),
            Err(why) => {
                let aside = format!("{name}.broken-{}", clock());
                fs::rename(&path, path.with_file_name(&aside))?;
                news.push(format!(
                    "{name} could not be read ({why}). It is kept as {aside}"
                ));
            }
        }
    }
    Ok(None)
}
/// Bring a file of an older form up to this one.
fn upgrade(mut file: Value) -> Value {
    // Form 1 knew no places: the land grows anew and everybody comes in as a newcomer.
    // Form 2 had ties and teams, which `leave_teams` takes out. Up to form 3 no file names its
    // land, which makes it the small field: `Moment::wake` brings everybody over.
    if file["form"].as_u64().is_some_and(|f| f < u64::from(FORM)) {
        file["form"] = FORM.into();
    }
    file
}
