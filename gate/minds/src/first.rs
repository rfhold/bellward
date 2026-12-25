use crate::{Done, Minds, add::Wish, state::*};
use serde_json::json;

/// A character may have a script from an earlier life, so this asks.
const PROMPT: &str = "You have just come into the world. This is your first round. since 0. If your character has no script yet, write its first one now.";
/// `check` has more to do than to wait for one character.
const LOOKS: usize = 5;

impl Minds<'_> {
    /// Starts the first round of a new character, once, and does not wait for
    /// its end. A paused one begins when it is resumed.
    pub(crate) fn first_round(
        &self,
        name: &str,
        state: &mut State,
        looks: usize,
    ) -> Done<Vec<String>> {
        let one = &state.minds[name];
        let (Some(id), Some(mind), None) = (&one.first, &one.mind, one.paused) else {
            return Ok(vec![]);
        };
        self.reachable(name, state, looks)?;
        let path = format!("/api/session/{mind}/prompt");
        let body = json!({ "id": id, "text": PROMPT });
        self.api.call("POST", &path, Some(&body))?;
        state.minds.get_mut(name).expect("looked up above").first = None;
        state.day.by.entry(name.into()).or_default().wakes += 1;
        self.store.save(state)?;
        Ok(vec!["first round started".into()])
    }

    /// Finishes what `add` could not do while the world was closed.
    pub(crate) fn begin(&self, faults: &mut Vec<String>) -> Done<Vec<String>> {
        let mut did = Vec::new();
        for (name, one) in self.store.load()?.minds {
            if one.first.is_none() || one.paused.is_some() {
                continue;
            }
            match self.set_up(&name, Wish::default(), LOOKS) {
                Ok(said) => did.push(said.trim_end_matches('.').to_string()),
                Err(e) => faults.push(e),
            }
        }
        Ok(did)
    }
}
