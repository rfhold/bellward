use super::{Done, ask, no};
use crate::{
    door::Ask,
    history::Kind,
    kept::Lesson,
    server::Shared,
    skills::{ABOUT, MINE, good_about, good_name},
    text::now_ms,
    tools::QUIET_MINUTES,
};
use serde::Deserialize;
use serde_json::json;

const NOTES_BYTES: usize = 16 * 1024;
const LESSON_BYTES: usize = 8 * 1024;
const LESSONS: usize = 12;

pub async fn notes(s: &Shared, who: &str) -> Done {
    let n = ask(s, who, Ask::Notes).await?;
    Ok(json!({ "ok": true, "version": n.version, "text": n.text }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notes {
    text: String,
    based_on: u32,
}

pub async fn write_notes(s: &Shared, who: &str, a: Notes) -> Done {
    if a.text.len() > NOTES_BYTES {
        let message = format!(
            "The notes have {} bytes, the most is {NOTES_BYTES}.",
            a.text.len()
        );
        return Err(no("too_much", message, "Leave out what no longer matters."));
    }
    let write = |reply| Ask::WriteNotes {
        text: a.text,
        based_on: a.based_on,
        reply,
    };
    let version = ask(s, who, write).await?;
    Ok(json!({ "ok": true, "version": version }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Learned {
    name: String,
    about: Option<String>,
    text: Option<String>,
    #[serde(default)]
    replace: bool,
    #[serde(default)]
    remove: bool,
}

pub fn write_lesson(s: &Shared, who: &str, a: Learned) -> Done {
    let name = a.name.strip_prefix(MINE).unwrap_or(&a.name).to_string();
    if !good_name(&name) {
        return Err(no(
            "not_allowed",
            "This is no good name.",
            "Use lowercase letters, digits and single hyphens, up to 40. Example: crossing-water",
        ));
    }
    let lesson = if a.remove {
        None
    } else {
        let (Some(about), Some(text)) = (a.about, a.text) else {
            return Err(no("not_allowed", "about and text are missing.", ""));
        };
        if !good_about(&about) {
            let next = format!("One line of 1 to {ABOUT} characters, without < and >.");
            return Err(no("not_allowed", "This is no good about.", &next));
        }
        if text.trim().is_empty() {
            return Err(no(
                "not_allowed",
                "text is empty.",
                "To drop it use remove.",
            ));
        }
        if text.len() > LESSON_BYTES {
            let message = format!(
                "The lesson has {} bytes, the most is {LESSON_BYTES}.",
                text.len()
            );
            return Err(no("too_much", message, "Make it shorter, or two lessons."));
        }
        Some(Lesson { about, text })
    };
    let skill = format!("{MINE}{name}");
    s.kept.lessons(who, |all| {
        let there = all.contains_key(&name);
        match lesson {
            None if !there => {
                let names: Vec<&str> = all.keys().map(String::as_str).collect();
                let next = format!("Your lessons: {}.", names.join(", "));
                return Err(no("not_found", "You have no such lesson.", &next));
            }
            None => {
                all.remove(&name);
            }
            Some(_) if there && !a.replace => {
                return Err(no(
                    "not_allowed",
                    format!("You have a lesson {name} already."),
                    "Load it, then send the whole new text with replace true.",
                ));
            }
            Some(_) if !there && all.len() >= LESSONS => {
                let message = format!("You have {LESSONS} lessons, the most there can be.");
                let next = "Remove one, or put this into another with replace.";
                return Err(no("too_much", message, next));
            }
            Some(l) => {
                all.insert(name, l);
            }
        }
        let names: Vec<&String> = all.keys().collect();
        Ok(json!({ "ok": true, "skill": skill, "lessons": names }))
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    wake_on: Option<Vec<Kind>>,
    quiet_minutes: Option<u32>,
}

pub fn attention(s: &Shared, who: &str, a: Choice) -> Done {
    let mut now = s.kept.attention(who);
    let changes = a.wake_on.is_some() || a.quiet_minutes.is_some();
    if let Some(kinds) = a.wake_on {
        if kinds.iter().any(|k| !Kind::WAKING.contains(k)) {
            let next = "Use only kinds that can wake: see the arguments of attention.";
            return Err(no(
                "not_allowed",
                "heard, said and printed wake nobody.",
                next,
            ));
        }
        now.wake_on = kinds;
    }
    if let Some(m) = a.quiet_minutes {
        if !QUIET_MINUTES.contains(&m) {
            let message = format!(
                "quiet_minutes must be {} to {}.",
                QUIET_MINUTES.start(),
                QUIET_MINUTES.end()
            );
            return Err(no("not_allowed", message, ""));
        }
        now.quiet_minutes = m;
    }
    now.wake_on = Kind::WAKING.into_iter().filter(|k| now.wants(*k)).collect();
    let out = json!({ "ok": true, "wake_on": now.wake_on, "quiet_minutes": now.quiet_minutes });
    if changes {
        now.since = now_ms();
        s.kept.set_attention(who, now);
    }
    Ok(out)
}
