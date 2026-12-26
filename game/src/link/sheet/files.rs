use super::*;

const SCRIPT: &[&str] = &["script"];
const DIARY: &[&str] = &["diary", "kept", "notes", "met"];

pub(super) fn parts(folder: &Path, name: &str) -> [PathBuf; 3] {
    ["character", "script", "diary"].map(|part| folder.join(format!("{name}.{part}.json")))
}

fn version(form: u64, path: &Path) -> io::Result<()> {
    if form > u64::from(FORM) {
        return Err(io::Error::other(format!(
            "{} is from a newer game",
            path.display()
        )));
    }
    Ok(())
}

pub(super) fn save_ground(folder: &Path, ground: &Ground) -> io::Result<()> {
    let path = folder.join("world.json");
    version(ground.form.into(), &path)?;
    let text = if ground.form == FORM {
        serde_json::to_vec(ground)?
    } else {
        serde_json::to_vec(&Ground {
            form: FORM,
            ..ground.clone()
        })?
    };
    serde_json::from_slice::<Ground>(&text)?;
    write(&path, &text)
}

pub(super) fn save(folder: &Path, mut sheet: Sheet) -> io::Result<()> {
    sheet.check().map_err(io::Error::other)?;
    let [main, script, diary] = parts(folder, &sheet.name);
    version(sheet.form.into(), &main)?;
    sheet.form = FORM;
    let code = Code {
        script: sheet.script.take(),
        more: std::mem::take(&mut sheet.script_more),
    };
    let memory = History {
        diary: sheet.diary.take(),
        kept: std::mem::take(&mut sheet.kept),
        notes: std::mem::take(&mut sheet.notes),
        met: std::mem::take(&mut sheet.met),
        more: std::mem::take(&mut sheet.diary_more),
    };
    let mut core = serde_json::to_value(&sheet)?;
    for &key in SCRIPT.iter().chain(DIARY) {
        core.as_object_mut().unwrap().remove(key);
    }
    let text = serde_json::to_vec(&core)?;
    let code = encode(&sheet.name, code)?;
    let memory = encode(&sheet.name, memory)?;
    serde_json::from_slice::<Sheet>(&text)?;
    write(&script, &code)?;
    write(&diary, &memory)?;
    // The name appears last. Until then an old character is still complete on its own.
    if !main.try_exists()? && !old(&main).try_exists()? {
        // A lean character can go its whole life without another write.
        write(&old(&main), &text)?;
    }
    write(&main, &text)
}

fn encode<T: Serialize + DeserializeOwned>(name: &str, data: T) -> io::Result<Vec<u8>> {
    #[derive(Serialize)]
    struct Part<'a, T> {
        form: u32,
        name: &'a str,
        #[serde(flatten)]
        data: T,
    }
    let text = serde_json::to_vec(&Part {
        form: FORM,
        name,
        data,
    })?;
    serde_json::from_slice::<T>(&text)?;
    Ok(text)
}

#[derive(Serialize, Deserialize)]
struct Code {
    script: Option<Saved>,
    #[serde(flatten)]
    more: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
struct History {
    diary: Option<Diary>,
    notes: Notes,
    kept: Kept,
    met: BTreeMap<String, Met>,
    #[serde(flatten)]
    more: Map<String, Value>,
}

pub(super) struct Repair {
    path: PathBuf,
    why: Option<String>,
}

/// Defer repairs until the whole world has passed the version checks and been copied.
fn read<T>(
    path: &Path,
    repairs: &mut Vec<Repair>,
    decode: impl Fn(Value) -> Result<T, String>,
) -> io::Result<Option<T>> {
    let mut why = None;
    for candidate in [path.to_owned(), old(path)] {
        let bytes = match fs::read(&candidate) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        let value = serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string());
        if let Some(form) = value.as_ref().ok().and_then(|v| v["form"].as_u64()) {
            version(form, &candidate)?;
        }
        match value.and_then(&decode) {
            Ok(t) => {
                if candidate != path {
                    repairs.push(Repair {
                        path: path.to_owned(),
                        why,
                    });
                }
                return Ok(Some(t));
            }
            Err(e) => why = Some(format!("{}: {e}", candidate.display())),
        }
    }
    match why {
        Some(why) => Err(io::Error::other(format!("Cannot recover {why}"))),
        None => Ok(None),
    }
}

fn decode<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

pub(super) fn ground(folder: &Path, repairs: &mut Vec<Repair>) -> io::Result<Option<Ground>> {
    read(&folder.join("world.json"), repairs, decode)
}

fn side<T: DeserializeOwned>(
    path: &Path,
    repairs: &mut Vec<Repair>,
    name: &str,
    keys: &[&str],
    required: bool,
) -> io::Result<Option<T>> {
    let part = read(path, repairs, |mut v| {
        if v["form"] != FORM || v["name"] != name || keys.iter().any(|&k| v.get(k).is_none()) {
            return Err(format!("expected {} for {name}", keys[0]));
        }
        let data = v.as_object_mut().unwrap();
        data.remove("name");
        data.remove("form");
        decode(v)
    })?;
    if required && part.is_none() {
        return Err(io::Error::other(format!("Missing {}", path.display())));
    }
    Ok(part)
}

pub(super) fn sheets(folder: &Path, repairs: &mut Vec<Repair>) -> io::Result<Vec<Sheet>> {
    let mut sheets = vec![];
    for name in names(folder)? {
        let [main, script, diary] = parts(folder, &name);
        let before = repairs.len();
        let mut sheet = read(&main, repairs, |v| {
            if v["form"] == FORM && SCRIPT.iter().chain(DIARY).any(|&key| v.get(key).is_some()) {
                return Err("a form 5 character has separate files".into());
            }
            let s: Sheet = decode(v)?;
            if s.name != name {
                return Err("it belongs to somebody else".into());
            }
            s.check()?;
            Ok(s)
        })?
        .ok_or_else(|| io::Error::other(format!("Missing {}", main.display())))?;
        let split = sheet.form == FORM;
        let recovering = repairs.len() != before;
        if let Some(code) = side::<Code>(&script, repairs, &name, SCRIPT, split)? {
            if !split && !recovering && sheet.script != code.script {
                return Err(io::Error::other(format!("Conflicting scripts for {name}")));
            }
            sheet.script = code.script;
            sheet.script_more = code.more;
        }
        if let Some(memory) = side::<History>(&diary, repairs, &name, DIARY, split)? {
            if !split
                && !recovering
                && (sheet.notes != memory.notes
                    || sheet.kept != memory.kept
                    || sheet.met != memory.met
                    || serde_json::to_value(&sheet.diary)? != serde_json::to_value(&memory.diary)?)
            {
                return Err(io::Error::other(format!("Conflicting diaries for {name}")));
            }
            sheet.notes = memory.notes;
            sheet.kept = memory.kept;
            sheet.met = memory.met;
            sheet.diary = memory.diary;
            sheet.diary_more = memory.more;
        }
        sheets.push(sheet);
    }
    Ok(sheets)
}

pub(super) fn unique(folder: &Path, stem: &str, suffix: &str) -> io::Result<PathBuf> {
    let mut path = folder.join(format!("{stem}{suffix}"));
    for i in 1.. {
        if !path.try_exists()? {
            break;
        }
        path = folder.join(format!("{stem}-{i}{suffix}"));
    }
    Ok(path)
}

fn copy_files(from: &Path, to: &Path, root: bool) -> io::Result<()> {
    fs::DirBuilder::new().mode(0o700).create(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if root
            && (name == "lock"
                || kind.is_dir() && name.to_string_lossy().starts_with("before-form-5"))
        {
            continue;
        }
        let dest = to.join(name);
        if kind.is_dir() {
            copy_files(&entry.path(), &dest, false)?;
        } else if kind.is_file() {
            let mut out = private().create_new(true).open(dest)?;
            io::copy(&mut File::open(entry.path())?, &mut out)?;
            out.sync_all()?;
        } else {
            return Err(io::Error::other(format!(
                "Cannot copy {}",
                entry.path().display()
            )));
        }
    }
    File::open(to)?.sync_all()
}

fn backup(folder: &Path) -> io::Result<()> {
    let dest = unique(folder, "before-form-5", "")?;
    let temp = unique(folder, "before-form-5", ".new")?;
    copy_files(folder, &temp, true)?;
    fs::rename(temp, dest)?;
    File::open(folder)?.sync_all()
}

/// An interrupted add or removal can leave a part without an owner. Never reuse it for a
/// different character. A subsequent write also replaces `.old`, so check its form too.
fn check_files(folder: &Path, sheets: &[Sheet]) -> io::Result<Vec<PathBuf>> {
    #[derive(Deserialize)]
    struct Header {
        form: u64,
    }
    let mut orphans = vec![];
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let file = entry.file_name();
        let Some(file) = file.to_str() else { continue };
        let base = file.strip_suffix(".old").unwrap_or(file);
        let side = base
            .strip_suffix(".script.json")
            .or_else(|| base.strip_suffix(".diary.json"));
        let orphan = side
            .or_else(|| base.strip_suffix(".token"))
            .filter(|n| good_name(n))
            .is_some_and(|name| {
                sheets
                    .binary_search_by_key(&name, |s| s.name.as_str())
                    .is_err()
            });
        if orphan {
            if !entry.file_type()?.is_file() {
                return Err(io::Error::other(format!("{file} is not a regular file")));
            }
            orphans.push(entry.path());
        }
        if (base != file || orphan)
            && (base == "world.json" || base.ends_with(".character.json") || side.is_some())
            && let Ok(header) = serde_json::from_slice::<Header>(&fs::read(entry.path())?)
        {
            version(header.form, &entry.path())?;
        }
    }
    Ok(orphans)
}

pub(super) fn load(folder: &Path) -> io::Result<(Option<Ground>, Vec<Sheet>, Vec<String>)> {
    let mut repairs = vec![];
    let mut ground = ground(folder, &mut repairs)?;
    let mut sheets = sheets(folder, &mut repairs)?;
    let orphans = check_files(folder, &sheets)?;
    let legacy = ground.iter().any(|g| g.form < FORM) || sheets.iter().any(|s| s.form < FORM);
    if legacy {
        backup(folder)?;
    }
    let mut news = vec![];
    if !orphans.is_empty() {
        let aside = unique(folder, "orphaned", "")?;
        fs::DirBuilder::new().mode(0o700).create(&aside)?;
        File::open(folder)?.sync_all()?;
        for path in orphans {
            fs::rename(&path, aside.join(path.file_name().unwrap()))?;
        }
        File::open(&aside)?.sync_all()?;
        File::open(folder)?.sync_all()?;
        news.push(format!(
            "Files without a character kept in {}",
            aside.display()
        ));
    }
    for Repair { path, why } in repairs {
        let name = path.file_name().unwrap().to_string_lossy();
        if let Some(why) = why {
            let aside = unique(folder, &format!("{name}.broken-{}", clock()), "")?;
            fs::rename(&path, &aside)?;
            news.push(format!("{why}. It is kept as {}", aside.display()));
        } else {
            news.push(format!("Restored {name} from {name}.old"));
        }
        write(&path, &fs::read(old(&path))?)?;
    }
    if legacy {
        let teams = sheets
            .iter()
            .any(|s| s.form < 3 && s.more.contains_key("team"));
        let parties = leave_teams(&mut sheets);
        if teams {
            let world = ground.get_or_insert_with(|| Ground {
                seed: seed(&folder.file_name().unwrap_or_default().to_string_lossy()),
                ..Ground::default()
            });
            parties.into_iter().for_each(|p| world.parties.gather(p));
        }
        // Keep parties before dropping the old teams from any character.
        if let Some(world) = &mut ground {
            world.form = FORM;
            save_ground(folder, world)?;
        }
        for s in sheets.iter_mut().filter(|s| s.form < FORM) {
            s.form = FORM;
            save(folder, s.clone())?;
        }
    }
    Ok((ground, sheets, news))
}
