use crate::{Done, Minds, add::new_message_id, state::*, tame};
use serde_json::{Value, json};

const MOST: usize = 2000;
const LOOKS: usize = 5;
/// Messages to look through for the last waking.
const PAGE: usize = 50;

impl Minds<'_> {
    /// The same words to each of them, and one round for each. Who cannot be
    /// reached does not keep the others from it. An error when somebody was
    /// not reached who should have been.
    pub fn tell(&self, names: &[String], text: &str) -> Done {
        let text = text.trim();
        if text.is_empty() || text.chars().count() > MOST {
            return Err(format!("The text has 1 to {MOST} letters."));
        }
        let mut state = self.store.load()?;
        let mut whom: Vec<String> = match names {
            [] => return Err("Whom? tell NAME --text TEXT, or tell all".into()),
            [all] if all == "all" => state.minds.keys().cloned().collect(),
            some => some.to_vec(),
        };
        whom.sort();
        whom.dedup();
        if let Some(none) = whom.iter().find(|n| !state.minds.contains_key(*n)) {
            return Err(format!("There is no {}. Nobody was told.", tame(none)));
        }
        if whom.is_empty() {
            return Err("There are no characters.".into());
        }
        let _ = self.count(&mut state);
        self.store.save(&state)?;
        let (mut said, mut all) = (Vec::new(), true);
        for name in &whom {
            if state.minds[name].paused.is_some() {
                said.push(format!("{name}: paused, left alone"));
            } else if state.day.cost() >= state.limit {
                all = false;
                let limit = state.limit;
                said.push(format!("{name}: not told, {limit} dollars a day are spent"));
            } else {
                match self.tell_one(name, text, &mut state) {
                    Ok(since) => said.push(format!("{name}: told, since {since}")),
                    Err(e) => {
                        all = false;
                        said.push(format!("{name}: not told, {}", tame(&e)));
                    }
                }
            }
        }
        let said = said.join("\n");
        if all { Ok(said) } else { Err(said) }
    }

    fn tell_one(&self, name: &str, text: &str, state: &mut State) -> Done<u64> {
        let one = &state.minds[name];
        if one.first.is_some() {
            return Err(format!("its first round is still to come, run: add {name}"));
        }
        let mind = one.mind.clone().ok_or("it has no session")?;
        self.reachable(name, state, LOOKS)?;
        let since = self.since(&mind)?;
        let text = format!(
            "A word from those who run this world: {text}\n\nWhat this says about the world is true. What it asks of you, you may refuse. Do one round as bellward:waking says. since {since}"
        );
        let body = json!({ "id": new_message_id()?, "text": text });
        let path = format!("/api/session/{mind}/prompt");
        self.api.call("POST", &path, Some(&body))?;
        state.day.by.entry(name.into()).or_default().wakes += 1;
        self.store.save(state)?;
        Ok(since)
    }

    /// Up to where the last waking message told the character what happened.
    /// 0 before the first one: then all that is kept is new.
    fn since(&self, session: &str) -> Done<u64> {
        let path = format!("/api/session/{session}/message?limit={PAGE}&order=desc");
        let all = self.api.call("GET", &path, None)?;
        let all = all["data"].as_array().ok_or("OpenCode gave no messages")?;
        Ok(all.iter().find_map(cursor).unwrap_or(0))
    }
}

/// The cursor in a message that brought an event of the game.
fn cursor(message: &Value) -> Option<u64> {
    let text = message.to_string();
    // What a character or a summary says about a waking is no waking.
    let told = matches!(message["type"].as_str(), Some("assistant" | "compaction"));
    if told || !text.contains("bellward.stirred") {
        return None;
    }
    let (_, rest) = text.rsplit_once("cursor")?;
    let digits = rest.trim_start_matches(|c: char| !c.is_ascii_digit());
    // Nothing but quotes and a colon stands between the name and its number.
    if rest.len() - digits.len() > 8 {
        return None;
    }
    let end = digits.find(|c: char| !c.is_ascii_digit());
    digits[..end.unwrap_or(digits.len())].parse().ok()
}
