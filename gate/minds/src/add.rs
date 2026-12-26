use crate::{Done, Fault, Minds, clean::*, state::*, watch::LOOKS};
use bellward_gate::{Mind as Who, TASK_MOST, Token, client_config, write_client_config};
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

/// What `add` was told. What is left out stays as it was.
#[derive(Default)]
pub struct Wish {
    pub ideal: Option<String>,
    pub task: Option<String>,
    pub token: Option<Token>,
    pub model: Option<String>,
    pub url: Option<String>,
}

impl Minds<'_> {
    pub fn add(&self, name: &str, wish: Wish) -> Done {
        self.set_up(name, wish, LOOKS)
    }

    /// Waits `looks` steps for the game to be reachable.
    pub(crate) fn set_up(&self, name: &str, wish: Wish, looks: usize) -> Done {
        good_name(name)?;
        let mut state = self.store.load()?;
        let folder = self.store.of(name);
        if !state.minds.contains_key(name) {
            if wish.ideal.is_none() || wish.token.is_none() {
                return Err(format!("{name} is new. Give --ideal and --token-file."));
            }
            if fs::symlink_metadata(&folder).is_ok() {
                let folder = folder.display();
                return Err(format!("{folder} is there, but not made by this command."));
            }
        }
        let mut one = match state.minds.get(name) {
            Some(one) => one.clone(),
            None => Mind {
                first: Some(new_message_id()?),
                ..Mind::default()
            },
        };
        let usual = Who::default().model;
        one.ideal = wish.ideal.unwrap_or(one.ideal);
        if let Some(task) = wish.task {
            let long = task.chars().count();
            if long > TASK_MOST {
                return Err(format!(
                    "A task has up to {TASK_MOST} letters, this one {long}."
                ));
            }
            one.task = task;
        }
        one.model = wish.model.unwrap_or(pick(one.model, &usual));
        one.url = wish
            .url
            .unwrap_or(pick(one.url, "http://127.0.0.1:46250/mcp"));
        good_url(&one.url)?;
        let model = model(&one.model)?;
        let token = match wish.token {
            Some(t) => t,
            None => old_token(&folder).ok_or("The token is lost. Give --token-file.")?,
        };
        state.minds.insert(name.into(), one.clone());
        self.store.save(&state)?;

        if !folder.exists() {
            self.forget(name);
        }
        write_config(&folder, name, &one, &token)?;
        let mut did = Vec::new();
        if write_plugin(&folder)? {
            did.push("plugin clean.js".to_string());
        }
        let said = self.count(&mut state);
        if let Some(fault) = said[name].faults.first() {
            return Err(fault.clone());
        }
        self.store.save(&state)?;

        for (agent, there) in [("mind", &said[name].mind), ("warden", &said[name].warden)] {
            if let Some(info) = there {
                if !same_model(&info["model"], &model) {
                    let path = format!("/api/session/{}/model", id_of(info)?);
                    self.api
                        .call("POST", &path, Some(&json!({ "model": model })))?;
                    did.push(format!("model of {agent} changed"));
                }
                continue;
            }
            let id = new_session_id()?;
            let one = state.minds.get_mut(name).expect("just put in");
            let place = if agent == "mind" {
                &mut one.mind
            } else {
                &mut one.warden
            };
            let old = place.replace(id.clone());
            if agent == "mind" && one.first.is_some() {
                // The old id may be used up in the session that is gone.
                one.first = Some(new_message_id()?);
            }
            if let Some(old) = old {
                state.seen.remove(&old);
            }
            // Saved first: OpenCode takes our id, so nothing can get lost.
            self.store.save(&state)?;
            let title = match agent {
                "mind" => format!("{name}, a mind in Bellward"),
                _ => format!("{name}, the watch that wakes it"),
            };
            let body = json!({
                "id": id, "title": title, "agent": agent, "model": model,
                "location": { "directory": folder },
            });
            self.api.call("POST", "/api/session", Some(&body))?;
            did.push(format!("session {agent} {id}"));
        }
        self.reconnect(name);
        did.extend(self.ensure_watch(name, &mut state, looks)?);
        let now = self.count(&mut state).remove(name).unwrap_or_default();
        if let Some(wrong) = self.unclean(name, &now).first() {
            return Err(format!("{name} is set up, but {wrong}"));
        }
        did.extend(self.first_round(name, &mut state, looks)?);
        if did.is_empty() {
            return Ok(format!("{name}: everything was there already."));
        }
        Ok(format!("{name}: {}.", did.join(", ")))
    }
}

fn pick(old: String, usual: &str) -> String {
    if old.is_empty() { usual.into() } else { old }
}

pub(crate) fn id_of(info: &Value) -> Done<&str> {
    info["id"]
        .as_str()
        .filter(|id| id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        .ok_or_else(|| "OpenCode gave no id".into())
}

pub(crate) fn good_name(name: &str) -> Done<()> {
    let fits = name.len() <= 40
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
    fits.then_some(())
        .ok_or_else(|| "A name has up to 40 letters, digits, - and _, a letter first.".into())
}

/// The token goes nowhere but to this machine.
fn good_url(url: &str) -> Done<()> {
    let fits = url
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(port, path)| {
            port.parse::<u16>().is_ok_and(|p| p > 0)
                && port.bytes().all(|b| b.is_ascii_digit())
                && path.bytes().all(|b| b.is_ascii_alphanumeric())
        });
    fits.then_some(())
        .ok_or_else(|| "The address must be like http://127.0.0.1:46250/mcp.".into())
}

fn model(text: &str) -> Done<Value> {
    let (provider, rest) = text
        .split_once('/')
        .filter(|(p, r)| !p.is_empty() && !r.is_empty() && !p.contains('#'))
        .ok_or("The model must be like openai/gpt-6-luna.")?;
    Ok(match rest.split_once('#') {
        Some((id, variant)) => json!({ "id": id, "providerID": provider, "variant": variant }),
        None => json!({ "id": rest, "providerID": provider }),
    })
}

/// OpenCode names the usual variant, we leave it out.
fn same_model(a: &Value, b: &Value) -> bool {
    let variant = |m: &Value| m["variant"].as_str().unwrap_or("default").to_string();
    a["id"] == b["id"] && a["providerID"] == b["providerID"] && variant(a) == variant(b)
}

fn read_config(folder: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(folder.join("opencode.json")).ok()?).ok()
}

fn old_token(folder: &Path) -> Option<Token> {
    let file = read_config(folder)?;
    let header = file["mcp"]["servers"]["bellward"]["headers"]["Authorization"].as_str()?;
    Token::read(header.strip_prefix("Bearer ")?)
}

/// Leaves a file alone that is right already, so that OpenCode does not load
/// the folder anew.
fn write_config(folder: &Path, name: &str, one: &Mind, token: &Token) -> Done<()> {
    let who = Who {
        name: name.into(),
        ideal: one.ideal.clone(),
        task: one.task.clone(),
        model: one.model.clone(),
        ..Who::default()
    };
    let private = |path: &Path, mode| {
        fs::symlink_metadata(path).is_ok_and(|m| m.permissions().mode() & 0o777 == mode)
    };
    let file = folder.join("opencode.json");
    let write = || {
        private_folder(folder)?;
        if !private(folder, 0o700) {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
        }
        if read_config(folder) != Some(client_config(&one.url, token, &who))
            || !private(&file, 0o600)
        {
            write_client_config(folder, &one.url, token, &who)?;
        }
        Ok(())
    };
    write().map_err(|e: std::io::Error| format!("{}: {e}", folder.display()))
}

/// Ids in the form of OpenCode's own: time, then chance. Sessions count down.
pub(crate) fn new_session_id() -> Done {
    new_id("ses", |time| !time)
}
pub(crate) fn new_message_id() -> Done {
    new_id("msg", |time| time)
}

fn new_id(kind: &str, order: fn(u64) -> u64) -> Done {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "The clock is wrong")?
        .as_millis() as u64;
    let time = order(ms << 12) & 0xffff_ffff_ffff;
    let mut raw = [0u8; 14];
    getrandom::fill(&mut raw).map_err(|_| "No random bytes")?;
    let signs = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let chance: String = raw
        .iter()
        .map(|b| signs[*b as usize % 62] as char)
        .collect();
    Ok(format!("{kind}_{time:012x}{chance}"))
}

impl Minds<'_> {
    /// Deleting twice is as good as once.
    pub(crate) fn delete(&self, path: &str) -> Done<bool> {
        match self.api.call("DELETE", path, None) {
            Ok(_) => Ok(true),
            Err(Fault::Missing) => Ok(false),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_machine_gets_the_token() {
        assert!(good_url("http://127.0.0.1:46250/mcp").is_ok());
        for bad in [
            "https://127.0.0.1:46250/mcp",
            "http://127.0.0.1:1@evil.example/mcp",
            "http://127.0.0.1.evil.example:80/mcp",
            "http://127.0.0.1:+80/mcp",
            "http://127.0.0.1:0/mcp",
            "http://127.0.0.1:46250",
        ] {
            assert!(good_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn names_stay_in_their_folder() {
        assert!(good_name("Ash-2").is_ok());
        for bad in ["", "..", "a/b", ".lock", "minds.json", "-x", "a b"] {
            assert!(good_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn models_and_ids() {
        assert_eq!(
            model("openai/gpt-6-luna#low").unwrap(),
            json!({ "providerID": "openai", "id": "gpt-6-luna", "variant": "low" })
        );
        assert!(model("luna").is_err());
        let id = new_session_id().unwrap();
        assert_eq!(id.len(), 30);
        assert_ne!(id, new_session_id().unwrap());
    }
}
