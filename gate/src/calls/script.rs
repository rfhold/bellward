use super::{Done, Stop, ask, no};
use crate::{door::Ask, server::Shared, tools::WHY};
use serde::Deserialize;
use serde_json::{Value, json};

const SCRIPT_BYTES: usize = 64 * 1024;
const VERSIONS: usize = 10;
const STOP: &str = "-- Yield to Bellward's guard until a new version starts.\nreturn\n";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Read {
    version: Option<u32>,
    compare_to: Option<u32>,
    #[serde(default)]
    diagnostics: bool,
}

pub async fn read(s: &Shared, who: &str, a: Read) -> Done {
    // Version 0 is what a character without a script has.
    let version = a.version.filter(|v| *v > 0);
    let script = ask(s, who, |r| Ask::ReadScript(version, r))
        .await
        .map_err(old_ones)?;
    if a.version == Some(0) && script.version > 0 {
        return Err(old_ones(no("not_found", "There is no version 0.", "")));
    }
    let versions = if script.version == 0 {
        Vec::new()
    } else {
        ask(s, who, |reply| Ask::Versions {
            limit: VERSIONS,
            reply,
        })
        .await?
    };
    let mut out = json!({
        "ok": true, "version": script.version, "current": script.current,
        "text": script.text, "why": script.why, "versions": versions
    });
    if let Some(v) = a.compare_to {
        if v == 0 {
            return Err(old_ones(no("not_found", "There is no version 0.", "")));
        }
        let other = ask(s, who, |r| Ask::ReadScript(Some(v), r))
            .await
            .map_err(old_ones)?;
        let same = script.text == other.text;
        let equal_lines = script
            .text
            .split_inclusive('\n')
            .zip(other.text.split_inclusive('\n'))
            .take_while(|(a, b)| a == b)
            .count();
        out["comparison"] = json!({
            "version": v, "same": same, "first_difference": (!same).then_some(equal_lines + 1),
            "uri": format!("bellward://me/script/{v}")
        });
    }
    if a.diagnostics {
        let view = ask(s, who, Ask::Look).await?;
        // A second observation can refer to a newer version than the source.
        out["runtime"] = view
            .get("script")
            .filter(|v| v.is_object() && v.to_string().len() <= super::body::LOOK_BYTES)
            .cloned()
            .unwrap_or(Value::Null);
        let mut logs = s
            .history
            .after(who, 0, usize::MAX)
            .into_iter()
            .rev()
            .filter(|e| {
                matches!(
                    e.what.kind,
                    crate::Kind::Failed | crate::Kind::Printed | crate::Kind::Asked
                )
            })
            .take(10)
            .map(|e| crate::events::item(&e))
            .collect::<Vec<_>>();
        logs.reverse();
        out["logs"] = logs.into();
    }
    Ok(out)
}

fn old_ones(stop: Stop) -> Stop {
    match stop {
        Stop::No(v) if v["reason"] == "not_found" => {
            Stop::No(v).next("Call read_script without version: it names the last ten.")
        }
        other => other,
    }
}

pub fn check_size(text: &str) -> Result<(), Stop> {
    if text.len() > SCRIPT_BYTES {
        let message = format!(
            "The script has {} bytes, the most is {SCRIPT_BYTES}.",
            text.len()
        );
        return Err(no("too_much", message, "Make it shorter."));
    }
    Ok(())
}

/// Nobody shall believe in a change that is none.
fn same() -> Stop {
    no(
        "not_allowed",
        "Not written: your script has exactly this text already.",
        "Send a text that differs, or leave the script as it is.",
    )
}

fn check_why(why: &str) -> Result<(), Stop> {
    if why.trim().is_empty() {
        return Err(no(
            "not_allowed",
            "Not written: why is empty.",
            "Send it again with a short reason.",
        ));
    }
    if why.chars().count() > WHY {
        let message = format!("Not written: why is too long, the most is {WHY} characters.");
        return Err(no(
            "too_much",
            message,
            "Send it again with one short sentence.",
        ));
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Write {
    text: Option<String>,
    bring_back: Option<u32>,
    #[serde(default)]
    stop: bool,
    based_on: u32,
    why: String,
}

pub async fn write(s: &Shared, who: &str, a: Write) -> Done {
    check_why(&a.why)?;
    let text = match (a.text, a.bring_back, a.stop) {
        (None, None, true) if a.based_on > 0 => STOP.to_owned(),
        (Some(text), None, false) => text,
        (None, Some(0), false) => {
            return Err(old_ones(no("not_found", "There is no version 0.", "")));
        }
        (None, Some(v), false) => {
            let old = ask(s, who, |r| Ask::ReadScript(Some(v), r)).await;
            old.map_err(old_ones)?.text
        }
        _ => {
            return Err(no(
                "not_allowed",
                "Not written: give text, bring_back or stop for a current script.",
                "Choose one operation.",
            ));
        }
    };
    let now = ask(s, who, |r| Ask::ReadScript(None, r)).await?;
    if now.version > 0 && now.version == a.based_on && now.text == text {
        return Err(same());
    }
    put(s, who, text, a.based_on, a.why).await
}

async fn put(s: &Shared, who: &str, text: String, based_on: u32, why: String) -> Done {
    check_size(&text)?;
    let write = |reply| Ask::WriteScript {
        text,
        based_on,
        why,
        reply,
    };
    let version = ask(s, who, write).await?;
    Ok(json!({ "ok": true, "version": version, "rollback": (based_on > 0).then_some(based_on) }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    old: String,
    new: String,
    based_on: u32,
    why: String,
}

pub async fn edit(s: &Shared, who: &str, a: Edit) -> Done {
    check_why(&a.why)?;
    let now = ask(s, who, |r| Ask::ReadScript(None, r)).await?;
    if now.version != a.based_on {
        return Err(no(
            "stale",
            format!("Not written: your script has version {} now.", now.version),
            &format!(
                "Read it again and make your change with based_on {}.",
                now.version
            ),
        )
        .with("current", now.version.into()));
    }
    if now.version == 0 {
        if a.old.is_empty() && !a.new.trim().is_empty() {
            return put(s, who, a.new, 0, a.why).await;
        }
        return Err(no(
            "not_found",
            "Not written: you have no script yet, so there is no passage to replace.",
            "Send the whole first script with write_script and based_on 0.",
        ));
    }
    if a.old.is_empty() {
        return Err(no(
            "not_allowed",
            "Not written: old is empty.",
            "To replace the whole script use write_script. For one passage copy it into old from read_script.",
        ));
    }
    let n = now.text.matches(a.old.as_str()).count();
    if n == 0 {
        let next = "Copy it exactly from read_script, with all spaces.";
        return Err(no(
            "not_found",
            "Not written: old is not in the script.",
            next,
        ));
    }
    if n > 1 {
        return Err(no(
            "not_allowed",
            format!("Not written: old occurs {n} times."),
            "Take more of the lines around it, so that it occurs once.",
        ));
    }
    if a.old == a.new {
        return Err(same());
    }
    let text = now.text.replacen(a.old.as_str(), &a.new, 1);
    // The world checks `based_on` once more when it writes.
    put(s, who, text, a.based_on, a.why).await
}
