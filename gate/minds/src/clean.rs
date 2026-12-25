use crate::{Done, state::private_folder, tame};
use serde::Deserialize;
use serde_json::Value;
use std::{
    fs, io,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

/// Keeps everything out of a session that does not belong to the game.
const PLUGIN: &str = include_str!("clean.js");

/// What the plugin writes down just before a request goes out.
#[derive(Deserialize)]
struct Report {
    /// Milliseconds since 1970.
    at: f64,
    ok: bool,
    #[serde(default)]
    why: String,
}

/// Whether the last request of a session held only what belongs to the game.
#[derive(Debug, PartialEq)]
pub(crate) enum Sent {
    Clean,
    /// Nothing went out since the plugin is there.
    Nothing,
    Wrong(String),
}

fn file(folder: &Path) -> PathBuf {
    folder.join(".opencode/plugins/clean.js")
}

fn right(file: &Path) -> bool {
    let private = fs::symlink_metadata(file)
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o777 == 0o600);
    private && fs::read_to_string(file).is_ok_and(|text| text == PLUGIN)
}

/// Whether it had to be written. A right one is left alone, so that OpenCode
/// does not load the folder anew.
pub(crate) fn write_plugin(folder: &Path) -> Done<bool> {
    let file = file(folder);
    if right(&file) {
        return Ok(false);
    }
    let write = || -> io::Result<()> {
        let plugins = file.parent().expect("it has one");
        private_folder(plugins)?;
        // Beside the folder of plugins, or OpenCode might load the half of it.
        let new = folder.join(".clean.js.new");
        let _ = fs::remove_file(&new);
        let mut to = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&new)?;
        io::Write::write_all(&mut to, PLUGIN.as_bytes())?;
        to.sync_all()?;
        fs::rename(&new, &file)
    };
    write().map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(true)
}

/// `info` is what OpenCode says about the session of this agent.
pub(crate) fn sent(folder: &Path, agent: &str, info: &Value) -> Sent {
    let file = file(folder);
    if !right(&file) {
        return Sent::Wrong("the plugin clean.js is missing or changed, run add again".into());
    }
    let since = fs::metadata(&file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |t| t.as_millis() as f64);
    let report = fs::read_to_string(folder.join(format!("sent-{agent}.json")))
        .ok()
        .and_then(|text| serde_json::from_str::<Report>(&text).ok());
    let time = |what: &str| info["time"][what].as_f64();
    // `busy` is when the last run began, `idle` when it ended.
    let Some(busy) = time("busy") else {
        return Sent::Nothing;
    };
    match report {
        Some(r) if r.at >= busy && r.ok => Sent::Clean,
        Some(r) if r.at >= busy => {
            Sent::Wrong(format!("its last request was stopped: {}", tame(&r.why)))
        }
        // Not sent yet, or sent before there was a plugin.
        _ if time("idle").is_none_or(|idle| idle < busy) || busy < since => Sent::Nothing,
        _ => {
            Sent::Wrong("the plugin clean.js did not see its last request, restart OpenCode".into())
        }
    }
}
