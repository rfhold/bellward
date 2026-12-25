use crate::{Fault, Minds, state::*};
use serde_json::Value;
use std::collections::BTreeMap;

/// What OpenCode says about one character's things; `None` is not there.
#[derive(Default)]
pub(crate) struct Seen {
    pub mind: Option<Value>,
    pub warden: Option<Value>,
    pub watch: Option<Value>,
    pub faults: Vec<String>,
}

impl Seen {
    pub fn active(&self) -> bool {
        self.watch.as_ref().is_some_and(|w| w["status"] == "active")
    }
}

impl Minds<'_> {
    pub(crate) fn session(&self, id: Option<&String>) -> Result<Option<Value>, Fault> {
        let Some(id) = id else { return Ok(None) };
        match self.api.call("GET", &format!("/api/session/{id}"), None) {
            Ok(v) => Ok(Some(v["data"].clone())),
            Err(Fault::Missing) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub(crate) fn automation(&self, id: Option<&String>) -> Result<Option<Value>, Fault> {
        let Some(id) = id else { return Ok(None) };
        let path = format!("/api/experimental/automation/{id}");
        match self.api.call("GET", &path, None) {
            Ok(v) => Ok(Some(v["data"].clone())),
            Err(Fault::Missing) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Adds what was spent since the last count to today. What cannot be read
    /// is counted next time.
    pub(crate) fn count(&self, state: &mut State) -> BTreeMap<String, Seen> {
        if state.day.date != self.today {
            state.day = Day {
                date: self.today.clone(),
                stopped: state.day.stopped.take(),
                ..Day::default()
            };
        }
        let mut all = BTreeMap::new();
        for (name, one) in &mut state.minds {
            let mut now = Seen::default();
            let share = state.day.by.entry(name.clone()).or_default();
            for (id, place) in [(&one.mind, &mut now.mind), (&one.warden, &mut now.warden)] {
                match self.session(id.as_ref()) {
                    Ok(info) => {
                        if let (Some(id), Some(cost)) =
                            (id, info.as_ref().and_then(|i| i["cost"].as_f64()))
                        {
                            let before = state.seen.entry(id.clone()).or_default();
                            share.cost += (cost - *before).max(0.0);
                            *before = before.max(cost);
                        }
                        *place = info;
                    }
                    Err(e) => now.faults.push(e.to_string()),
                }
            }
            match self.automation(one.watch.as_ref()) {
                Ok(info) => {
                    if let Some(runs) = info.as_ref().and_then(|i| i["runCount"].as_u64()) {
                        share.wakes += runs.saturating_sub(one.runs);
                        one.runs = one.runs.max(runs);
                    }
                    now.watch = info;
                }
                Err(e) => now.faults.push(e.to_string()),
            }
            all.insert(name.clone(), now);
        }
        all
    }
}
