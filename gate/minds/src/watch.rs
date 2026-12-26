use crate::{Done, Fault, Minds, add::id_of, state::*, tame};
use serde_json::{Value, json};
use std::thread;

const TRIES: usize = 3;
/// Looks, one every `step`, until the game's server must be connected.
pub(crate) const LOOKS: usize = 30;
const PROMPT: &str = "Something happened to your character. The event below tells what kind of thing, and since when. If it has `said`, somebody spoke to you. Thanks, a confirmation or a goodbye needs no answer: say nothing back, but if you waited for their yes, go on with what you had planned. Anything else you answer first: before you load or read anything, run only `return await tools.bellward.say({ to: \"near\", text: \"...\" })`, with `to` as in the event, short and casual, in plain words, never stiff or like a report. Then end your turn if that was all, they may go on talking. Do a whole round only if something else happened, or if what they said changes what you do.";

fn spec(name: &str, mind: &str) -> Value {
    json!({
        "name": format!("{name} is woken"),
        "trigger": { "type": "event", "server": "bellward", "event": bellward_gate::EVENT },
        "action": { "type": "prompt", "prompt": PROMPT, "to": { "session": mind } }
    })
}

fn fits(watch: &Value, spec: &Value) -> bool {
    let (t, a) = (&watch["trigger"], &watch["action"]);
    let same = |x: &Value, y: &Value, keys: &[&str]| keys.iter().all(|k| x[k] == y[k]);
    same(t, &spec["trigger"], &["type", "server", "event"])
        && t["args"].as_object().is_none_or(|a| a.is_empty())
        && same(a, &spec["action"], &["type", "prompt", "to"])
        && watch["status"] != "done"
}

impl Minds<'_> {
    pub(crate) fn owned(&self, session: &str) -> Result<Vec<Value>, Fault> {
        let path = format!("/api/experimental/automation?sessionID={session}");
        let all = self.api.call("GET", &path, None)?;
        Ok(all["data"].as_array().cloned().unwrap_or_default())
    }

    /// Exactly one right watch, held by the warden's session. A model has to
    /// make it, so the result is looked at and it may try again.
    pub(crate) fn ensure_watch(
        &self,
        name: &str,
        state: &mut State,
        looks: usize,
    ) -> Done<Vec<String>> {
        let one = &state.minds[name];
        let (mind, warden) = match (&one.mind, &one.warden) {
            (Some(m), Some(w)) => (m.clone(), w.clone()),
            _ => return Err("The sessions are missing".into()),
        };
        let spec = spec(name, &mind);
        let mut did = Vec::new();
        let mut fresh = 0;
        let watch = loop {
            let mut found = None;
            for info in self.owned(&warden)? {
                let known = found.is_some() || !fits(&info, &spec);
                if known {
                    self.delete(&format!("/api/experimental/automation/{}", id_of(&info)?))?;
                } else {
                    found = Some(info);
                }
            }
            if let Some(info) = found {
                // One that paused itself has a reason; a new one starts clean.
                let stuck = info["status"] == "paused" && state.minds[name].paused.is_none();
                if !stuck || self.wake_up(&info)? {
                    break info;
                }
                self.delete(&format!("/api/experimental/automation/{}", id_of(&info)?))?;
            }
            if fresh == TRIES {
                return Err(format!(
                    "{name}: the model did not make the watch in {TRIES} tries. Run add again."
                ));
            }
            self.reachable(name, state, looks)?;
            fresh += 1;
            self.ask_for(&warden, &spec)?;
        };
        let id = id_of(&watch)?.to_string();
        let full = state.day.stopped.is_some() || state.day.cost() >= state.limit;
        let one = state.minds.get_mut(name).expect("looked up above");
        if one.watch.as_ref() != Some(&id) {
            one.watch = Some(id.clone());
            (one.runs, one.compacted) = (0, 0);
            did.push(format!("watch {id}"));
            if fresh > 1 {
                did.push(format!("made in {fresh} tries"));
            }
        }
        // The limit may be reached, or the user paused the one before.
        if full && one.paused.is_none() {
            one.paused = Some(Paused::Limit);
        }
        let paused = one.paused;
        self.store.save(state)?;
        if let Some(by) = paused
            && watch["status"] == "active"
        {
            self.set(&id, "pause")?;
            did.push(format!("paused by {}", who(by)));
        }
        // Set-up costs too.
        self.count(state);
        self.store.save(state)?;
        Ok(did)
    }

    fn ask_for(&self, warden: &str, spec: &Value) -> Done<()> {
        // Laid out as plain JSON: small models lose a brace in dense lines.
        let text = format!(
            "Run this program with execute:\n```js\nconst spec = {spec:#}\n\nconst made = await tools.automation.create(spec)\nreturn made\n```"
        );
        let path = format!("/api/session/{warden}/prompt");
        self.api
            .call("POST", &path, Some(&json!({ "text": text })))?;
        let path = format!("/api/experimental/session/{warden}/wait");
        self.api.call("POST", &path, None)?;
        Ok(())
    }

    fn place(&self, name: &str) -> String {
        let folder = self.store.of(name);
        format!(
            "?location%5Bdirectory%5D={}",
            escape(&folder.to_string_lossy())
        )
    }

    /// OpenCode goes on with a folder it once loaded, also when it was deleted
    /// and made again, and then sees neither the server nor the plugin. This
    /// lets it load the one folder anew; without it, only that case fails.
    pub(crate) fn forget(&self, name: &str) {
        let path = format!("/api/debug/location{}", self.place(name));
        let _ = self.api.call("DELETE", &path, None);
    }

    /// OpenCode keeps the form of the events as long as its connection lives,
    /// also over a restart of the game, and drops every event with a field that
    /// it does not know. A new connection asks for the form again. Whether it
    /// came about is seen by whoever needs the game.
    pub(crate) fn reconnect(&self, name: &str) {
        let place = self.place(name);
        let path = format!("/api/experimental/mcp/bellward/connect{place}");
        let _ = self.api.call("POST", &path, None);
    }

    /// No model is asked while the game is closed.
    pub(crate) fn reachable(&self, name: &str, state: &State, looks: usize) -> Done<()> {
        let place = self.place(name);
        let path = format!("/api/mcp{place}");
        let mut last = Value::Null;
        for look in 0..looks {
            if look > 0 {
                thread::sleep(self.step);
            }
            let all = self.api.call("GET", &path, None)?;
            let servers = all["data"].as_array().cloned().unwrap_or_default();
            last = servers
                .into_iter()
                .find(|s| s["name"] == "bellward")
                .map_or(Value::Null, |s| s["status"].clone());
            if last["status"] == "connected" {
                return Ok(());
            }
            // OpenCode does not try again by itself when the world was closed.
            if look == 0 && last["status"] == "failed" {
                self.reconnect(name);
            }
        }
        let url = &state.minds[name].url;
        let why = last["error"].as_str().or(last["status"].as_str());
        let then = match (&state.minds[name].first, self.timer_runs(state)) {
            (Some(_), true) => {
                "Open the world: the timer does the rest and starts the first round.".to_string()
            }
            _ => format!("Open the world, then run add {name} again."),
        };
        Err(format!(
            "{name}: OpenCode does not reach the game at {url} ({}). {then}",
            tame(why.unwrap_or("not known"))
        ))
    }

    /// Whether it is active afterwards.
    pub(crate) fn wake_up(&self, watch: &Value) -> Done<bool> {
        let id = id_of(watch)?.to_string();
        self.set(&id, "resume")?;
        thread::sleep(self.step);
        Ok(self
            .automation(Some(&id))?
            .is_some_and(|w| w["status"] == "active"))
    }

    pub(crate) fn set(&self, id: &str, what: &str) -> Done<()> {
        let path = format!("/api/experimental/automation/{id}/{what}");
        self.api.call("POST", &path, None)?;
        Ok(())
    }
}

pub(crate) fn who(by: Paused) -> &'static str {
    match by {
        Paused::User => "you",
        Paused::Limit => "the limit",
    }
}

fn escape(text: &str) -> String {
    let keep = |b: u8| b.is_ascii_alphanumeric() || b"-._~/".contains(&b);
    text.bytes()
        .map(|b| match keep(b) {
            true => (b as char).to_string(),
            false => format!("%{b:02X}"),
        })
        .collect()
}
