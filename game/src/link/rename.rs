//! Another name for whoever plays at the window. It goes into everything that the characters
//! remember, or their scripts would look for somebody who is gone.
use super::sheet::{Ground, PLAYER, Sheet, good_name};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

/// Counts each affected character once, apart from the world itself.
pub fn rename(ground: &mut Ground, sheets: &mut [Sheet], new: &str) -> Result<usize, String> {
    if !good_name(new) {
        return Err("A name is a letter, then letters, digits or -, at most 24".into());
    }
    let other = |n: &&String| n.eq_ignore_ascii_case(new) && **n != ground.player;
    if let Some(who) = ground.names(sheets).find(other) {
        return Err(format!("{who} already lives there"));
    }
    let old = std::mem::replace(&mut ground.player, new.into());
    if old == new {
        return Ok(0);
    }
    all(&mut ground.moment, &old, new)?;
    all(&mut ground.race, &old, new)?;
    all(&mut ground.parties, &old, new)?;
    all(&mut ground.friends, &old, new)?;
    all(&mut ground.admins, &old, new)?;
    let mut characters = 0;
    for sheet in sheets {
        let mut script = std::mem::take(&mut sheet.script_more);
        let mut diary = std::mem::take(&mut sheet.diary_more);
        let changed =
            all(sheet, &old, new)? | all(&mut script, &old, new)? | all(&mut diary, &old, new)?;
        sheet.script_more = script;
        sheet.diary_more = diary;
        characters += usize::from(changed);
    }
    Ok(characters)
}
fn all<T: Serialize + DeserializeOwned>(
    file: &mut T,
    old: &str,
    new: &str,
) -> Result<bool, String> {
    let before = serde_json::to_value(&*file).map_err(|e| e.to_string())?;
    let mut value = before.clone();
    walk(&mut value, old, new, "", false)?;
    let changed = value != before;
    if changed {
        *file = serde_json::from_value(value).map_err(|e| e.to_string())?;
    }
    Ok(changed)
}
fn walk(value: &mut Value, old: &str, new: &str, field: &str, state: bool) -> Result<(), String> {
    match value {
        Value::String(text) => *text = put(text, old, new),
        Value::Array(all) => {
            for v in all {
                walk(v, old, new, "", state)?;
            }
        }
        Value::Object(all) => {
            // A player can have the same name as a field, for instance `script`.
            let names = matches!(field, "people" | "met" | "lessons");
            for (key, mut v) in std::mem::take(all) {
                walk(&mut v, old, new, &key, state || key == "state")?;
                let key = if names || state {
                    put(&key, old, new)
                } else {
                    key
                };
                if all.insert(key, v).is_some() {
                    return Err(format!("The name {new} would overwrite a memory"));
                }
            }
        }
        _ => {}
    }
    Ok(())
}
/// Whole words only: a name never stands inside another one. `player` was a word and not a name, so
/// it is found in any case.
fn put(text: &str, old: &str, new: &str) -> String {
    let part = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    let bytes = text.as_bytes();
    let (mut out, mut from, mut at) = (String::with_capacity(text.len()), 0, 0);
    while at + old.len() <= bytes.len() {
        let end = at + old.len();
        let same = match old {
            PLAYER => bytes[at..end].eq_ignore_ascii_case(old.as_bytes()),
            _ => bytes[at..end] == *old.as_bytes(),
        };
        let whole = same
            && !at.checked_sub(1).is_some_and(|i| part(bytes[i]))
            && !bytes.get(end).is_some_and(|b| part(*b));
        if !whole {
            at += 1;
            continue;
        }
        let mut before = &text[from..at];
        // "the player" was a description, but nobody is called "the Bram".
        if old == PLAYER {
            let cut = before.len().saturating_sub(4);
            let article = before
                .get(cut..)
                .is_some_and(|w| w.eq_ignore_ascii_case("the "));
            if article
                && !cut
                    .checked_sub(1)
                    .is_some_and(|i| part(before.as_bytes()[i]))
            {
                before = &before[..cut];
            }
        }
        out.push_str(before);
        out.push_str(new);
        (from, at) = (end, end);
    }
    out.push_str(&text[from..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_words_change() {
        for (text, wanted) in [
            ("player hit you", "Bram hit you"),
            ("I was hit by the player.", "I was hit by Bram."),
            ("The player's sword", "Bram's sword"),
            ("Player! PLAYER?", "Bram! Bram?"),
            ("bathe player", "bathe Bram"),
            (
                "player-2, players, my_player",
                "player-2, players, my_player",
            ),
            (
                "p = person(\"player\") -- größer",
                "p = person(\"Bram\") -- größer",
            ),
            ("", ""),
        ] {
            assert_eq!(put(text, "player", "Bram"), wanted);
        }
        assert_eq!(put("the Hope, I hope", "Hope", "Edda"), "the Edda, I hope");
    }
}
