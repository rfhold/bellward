use crate::{
    Done, Minds,
    clean::*,
    ledger::Seen,
    state::*,
    tame,
    watch::{LOOKS, who},
};
use chrono::{Local, TimeZone};
use serde_json::{Value, json};

impl Minds<'_> {
    /// Counts the money, stops at the limit, starts again on the next day and
    /// shortens long sessions. The numbers given here are kept.
    pub fn check(&self, limit: Option<f64>, compact_over: Option<u64>) -> Done {
        let mut state = self.store.load()?;
        state.limit = limit.unwrap_or(state.limit);
        state.compact_over = compact_over.unwrap_or(state.compact_over);
        let said = self.count(&mut state);
        self.store.save(&state)?;
        let mut faults: Vec<String> = said.values().flat_map(|s| s.faults.clone()).collect();

        let mut did = Vec::new();
        if state.day.cost() >= state.limit {
            did.extend(self.stop(&mut state, &said, &mut faults)?);
        } else if faults.is_empty() {
            did.extend(self.start(&mut state, &mut faults)?);
            did.extend(self.shorten(&mut state, &said, &mut faults)?);
            self.store.save(&state)?;
            did.extend(self.begin(&mut faults)?);
            state = self.store.load()?;
        }
        self.store.save(&state)?;
        for (name, now) in &said {
            let wrong = self.unclean(name, now);
            faults.extend(wrong.iter().map(|w| format!("{name}: {w}")));
        }

        let wakes: u64 = state.day.by.values().map(|s| s.wakes).sum();
        let mut line = format!(
            "{}: {:.4} of {} dollars, {wakes} wakes, {} characters",
            state.day.date,
            state.day.cost(),
            state.limit,
            state.minds.len()
        );
        for what in did {
            line.push_str(&format!("; {what}"));
        }
        match faults.first() {
            None => Ok(line),
            Some(f) => Err(format!("{line}; not all is well: {}", tame(f))),
        }
    }

    fn stop(
        &self,
        state: &mut State,
        said: &std::collections::BTreeMap<String, Seen>,
        faults: &mut Vec<String>,
    ) -> Done<Vec<String>> {
        let why = format!("{} dollars a day are spent", state.limit);
        let mut did = Vec::new();
        for (name, now) in said {
            let one = state.minds.get_mut(name).expect("counted just now");
            // Those that stand still already are not ours to start tomorrow.
            let Some(id) = one.watch.clone().filter(|_| now.active()) else {
                continue;
            };
            if one.paused.is_none() {
                one.paused = Some(Paused::Limit);
            }
            // Marked first: a run cut short here pauses it next time.
            state.day.stopped = Some(why.clone());
            self.store.save(state)?;
            match self.set(&id, "pause") {
                Ok(()) => did.push(format!("{name} paused, {why}")),
                Err(e) => faults.push(e),
            }
        }
        state.day.stopped = Some(why);
        Ok(did)
    }

    fn start(&self, state: &mut State, faults: &mut Vec<String>) -> Done<Vec<String>> {
        let mut did = Vec::new();
        for (name, one) in &mut state.minds {
            if one.paused != Some(Paused::Limit) {
                continue;
            }
            if let Some(id) = &one.watch
                && let Err(e) = self.set(id, "resume")
            {
                faults.push(e);
                continue;
            }
            one.paused = None;
            did.push(format!("{name} resumed"));
        }
        state.day.stopped = None;
        self.store.save(state)?;
        Ok(did)
    }

    fn shorten(
        &self,
        state: &mut State,
        said: &std::collections::BTreeMap<String, Seen>,
        faults: &mut Vec<String>,
    ) -> Done<Vec<String>> {
        let mut did = Vec::new();
        for (name, now) in said {
            let one = state.minds.get_mut(name).expect("counted just now");
            let (Some(id), Some(_)) = (one.mind.clone(), &now.mind) else {
                continue;
            };
            // Once after each time it worked, however long the summary is.
            if one.runs == one.compacted {
                continue;
            }
            let long = self.context(&id).unwrap_or(0);
            if long <= state.compact_over {
                continue;
            }
            let active = match self.api.call("GET", "/api/session/active", None) {
                Ok(v) => v,
                Err(e) => {
                    faults.push(e.to_string());
                    continue;
                }
            };
            if !active["data"].is_object() || active["data"].get(&id).is_some() {
                continue;
            }
            one.compacted = one.runs;
            self.store.save(state)?;
            let path = format!("/api/session/{id}/compact");
            match self.api.call("POST", &path, Some(&json!({}))) {
                Ok(_) => did.push(format!("{name} compacted at {long} tokens")),
                Err(e) => faults.push(e.to_string()),
            }
        }
        Ok(did)
    }

    pub(crate) fn context(&self, session: &str) -> Option<u64> {
        let path = format!("/api/experimental/session/{session}/context/usage");
        let all = self.api.call("GET", &path, None).ok()?;
        all["data"]["estimatedTotal"].as_f64().map(|n| n as u64)
    }

    pub fn pause(&self, name: Option<&str>) -> Done {
        let mut state = self.store.load()?;
        let mut did = Vec::new();
        for name in chosen(&state, name)? {
            let one = state.minds.get_mut(&name).expect("chosen from them");
            one.paused = Some(Paused::User);
            let id = one.watch.clone();
            self.store.save(&state)?;
            match id {
                Some(id) => self.set(&id, "pause").map_err(|e| format!("{name}: {e}"))?,
                None => return Err(format!("{name} has no watch. Run add {name} again.")),
            }
            did.push(format!("{name} paused"));
        }
        Ok(lines(did))
    }

    pub fn resume(&self, name: Option<&str>) -> Done {
        let mut state = self.store.load()?;
        self.count(&mut state);
        self.store.save(&state)?;
        let mut did = Vec::new();
        for name in chosen(&state, name)? {
            let full = state.day.cost() >= state.limit;
            let one = state.minds.get_mut(&name).expect("chosen from them");
            if full {
                one.paused = Some(Paused::Limit);
                did.push(format!(
                    "{name} stays paused until tomorrow, {} dollars a day are spent",
                    state.limit
                ));
                self.store.save(&state)?;
                continue;
            }
            let info = self
                .automation(one.watch.as_ref())?
                .ok_or_else(|| format!("{name} has no watch. Run add {name} again."))?;
            if !self.wake_up(&info)? {
                return Err(format!(
                    "{name}: the watch does not start. Run add {name} again."
                ));
            }
            one.paused = None;
            self.store.save(&state)?;
            did.push(format!("{name} resumed"));
            let begun = self.first_round(&name, &mut state, LOOKS)?;
            did.extend(begun.iter().map(|what| format!("{name}: {what}")));
        }
        Ok(lines(did))
    }

    pub fn list(&self) -> Done {
        let mut state = self.store.load()?;
        let said = self.count(&mut state);
        self.store.save(&state)?;
        let mut out = format!(
            "{:<16} {:<20} {:<12} {:>5} {:>9} {:>8} {:>6}\n",
            "NAME", "WATCH", "LAST WAKE", "WAKES", "DOLLARS", "CONTEXT", "CLEAN"
        );
        for (name, one) in &state.minds {
            let now = &said[name];
            let share = state.day.by.get(name).cloned().unwrap_or_default();
            let watch = match (&now.watch, one.paused) {
                (None, _) => "missing".into(),
                (Some(w), Some(by)) if w["status"] == "paused" => format!("paused by {}", who(by)),
                (Some(w), _) => tame(w["status"].as_str().unwrap_or("unknown")),
            };
            let last = now.watch.as_ref().map_or(&Value::Null, |w| &w["lastRunAt"]);
            let context = one.mind.as_ref().and_then(|id| self.context(id));
            out.push_str(&format!(
                "{name:<16} {watch:<20} {:<12} {:>5} {:>9.4} {:>8} {:>6}\n",
                clock(last),
                share.wakes,
                share.cost,
                context.map_or("-".into(), |n| n.to_string()),
                match now
                    .mind
                    .as_ref()
                    .map(|i| sent(&self.store.of(name), "mind", i))
                {
                    Some(Sent::Clean) => "yes",
                    Some(Sent::Wrong(_)) => "no",
                    _ => "-",
                }
            ));
            if !one.task.is_empty() {
                out.push_str(&format!("    task: {}\n", start(&one.task)));
            }
            for wrong in self.wrong(name, one, now) {
                out.push_str(&format!("    {wrong}\n"));
            }
        }
        out.push_str(&format!(
            "Today {:.4} of {} dollars. {}The timer is {}.",
            state.day.cost(),
            state.limit,
            state
                .day
                .stopped
                .iter()
                .map(|w| format!("Stopped: {w}. "))
                .collect::<String>(),
            if self.timer_runs(&state) { "on" } else { "off" }
        ));
        Ok(out)
    }

    /// Why the last requests may have held texts from outside the game.
    pub(crate) fn unclean(&self, name: &str, now: &Seen) -> Vec<String> {
        let folder = self.store.of(name);
        [("mind", &now.mind), ("warden", &now.warden)]
            .into_iter()
            .filter_map(|(agent, info)| match sent(&folder, agent, info.as_ref()?) {
                Sent::Wrong(why) => Some(format!("not clean, {agent}: {why}")),
                _ => None,
            })
            .collect()
    }

    fn wrong(&self, name: &str, one: &Mind, now: &Seen) -> Vec<String> {
        if let Some(fault) = now.faults.first() {
            return vec![format!("OpenCode does not answer: {}", tame(fault))];
        }
        let mut all = self.unclean(name, now);
        for (what, there) in [
            ("the session of the mind", now.mind.is_some()),
            ("the session of the warden", now.warden.is_some()),
            ("the watch", now.watch.is_some()),
            (
                "opencode.json",
                self.store.of(name).join("opencode.json").is_file(),
            ),
        ] {
            if !there {
                all.push(format!("{what} is missing, run: add {name}"));
            }
        }
        if one.first.is_some() && one.paused.is_none() {
            all.push(format!(
                "the first round is still to come, by the next check or: add {name}"
            ));
        }
        if let Some(w) = &now.watch {
            let said = tame(w["lastOutput"].as_str().unwrap_or("no reason given"));
            match (w["status"].as_str(), one.paused) {
                (Some("active"), Some(_)) => {
                    all.push(format!("should be paused, run: pause {name}"))
                }
                (Some("active"), None) if w["lastOutcome"] == "failed" => {
                    all.push(format!("the last wake failed: {said}"));
                }
                (Some("active"), None) | (Some("paused"), Some(_)) => {}
                _ => all.push(format!(
                    "not paused by this command, run: add {name}; {said}"
                )),
            }
        }
        if now.mind.as_ref().is_some_and(|m| m["outcome"] == "failed") {
            all.push("the last round ended with an error".into());
        }
        all
    }
}

/// The first words of a task.
fn start(task: &str) -> String {
    let task = tame(task);
    let short: String = task.chars().take(60).collect();
    match short.len() < task.len() {
        true => format!("{}...", short.trim_end()),
        false => short,
    }
}

fn lines(did: Vec<String>) -> String {
    match did.is_empty() {
        true => "There are no characters.".into(),
        false => did.join("\n"),
    }
}

fn chosen(state: &State, name: Option<&str>) -> Done<Vec<String>> {
    match name {
        None => Ok(state.minds.keys().cloned().collect()),
        Some(n) if state.minds.contains_key(n) => Ok(vec![n.into()]),
        Some(n) => Err(format!("There is no {}.", tame(n))),
    }
}

fn clock(ms: &Value) -> String {
    ms.as_f64()
        .and_then(|ms| Local.timestamp_millis_opt(ms as i64).single())
        .map_or("never".into(), |t| t.format("%d %b %H:%M").to_string())
}
