use crate::{
    Done, Minds,
    add::{id_of, new_session_id},
    state::*,
};
use serde_json::json;

const EVERY: &str = "10 minutes";

impl Minds<'_> {
    /// OpenCode runs `command` every ten minutes, without a model.
    pub fn timer_on(&self, command: &str) -> Done {
        // They would widen the permission, which is a pattern.
        if command.contains(['*', '?', '\\', '\n']) {
            return Err("A path with *, ? or \\ in it cannot be used for the timer.".into());
        }
        let mut state = self.store.load()?;
        if let Some(old) = &state.steward {
            let here = self.session(Some(&old.session))?.is_some();
            if here && old.command == command && self.timer_runs(&state) {
                return Ok("The timer is on already.".into());
            }
            self.timer_off()?;
            state = self.store.load()?;
        }
        let id = new_session_id()?;
        state.steward = Some(Steward {
            session: id.clone(),
            command: command.into(),
            timer: None,
        });
        self.store.save(&state)?;
        let body = json!({
            "id": id,
            "title": "Bellward, the check of the minds",
            "location": { "directory": self.store.folder },
            "permissions": [
                { "action": "*", "resource": "*", "effect": "deny" },
                { "action": "shell", "resource": command, "effect": "allow" },
            ],
        });
        self.api.call("POST", "/api/session", Some(&body))?;
        let body = json!({
            "sessionID": id,
            "name": "Bellward check",
            "trigger": { "type": "every", "every": EVERY },
            "action": { "type": "shell", "command": command },
            "timeout": "5 minutes",
        });
        let made = self
            .api
            .call("POST", "/api/experimental/automation", Some(&body))?;
        let timer = id_of(&made["data"])?.to_string();
        let text = format!("The timer is on, every {EVERY}: session {id}, timer {timer}.");
        if let Some(s) = &mut state.steward {
            s.timer = Some(timer);
        }
        self.store.save(&state)?;
        Ok(text)
    }

    pub fn timer_off(&self) -> Done {
        let mut state = self.store.load()?;
        let Some(steward) = &state.steward else {
            return Ok("The timer is off already.".into());
        };
        self.delete_session(&steward.session)?;
        state.steward = None;
        self.store.save(&state)?;
        Ok("The timer is off.".into())
    }

    pub(crate) fn timer_runs(&self, state: &State) -> bool {
        let id = state.steward.as_ref().and_then(|s| s.timer.as_ref());
        matches!(self.automation(id), Ok(Some(t)) if t["status"] == "active")
    }
}
