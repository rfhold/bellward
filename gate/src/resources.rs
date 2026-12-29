//! Addresses under `bellward://`. What `me` means comes from the token alone.

use crate::{
    calls::{Stop, ask},
    door::Ask,
    history::Entry,
    server::Shared,
    skills,
    text::iso,
    tools::shape,
};
use rmcp::{
    ErrorData,
    model::{ReadResourceResult, Resource, ResourceContents, ResourceTemplate},
};
use serde_json::{Value, json};

/// Things of the world to look up, such as spells or people met.
#[derive(Debug, Clone)]
pub struct Shelf {
    /// Lowercase letters, digits and single hyphens; not `me`.
    pub name: String,
    /// One short line.
    pub about: String,
    /// Whether `bellward://NAME` stands in the list. Otherwise it can still be
    /// read, for example because it differs from character to character.
    pub listed: bool,
    /// JSON Schema of one thing on it.
    pub schema: Value,
}

const JSON: &str = "application/json";
const CAPABILITIES: &str = "bellward://me/capabilities";

pub enum Address {
    Capabilities,
    Script(u32),
    History(u64),
    Spar(u32),
    Shelf(String, Option<String>),
}

pub fn history(id: u64) -> String {
    format!("bellward://me/history/{id}")
}
pub fn spar(id: u32) -> String {
    format!("bellward://me/spar/{id}")
}

/// One path segment, percent-decoded once.
fn segment(raw: &str) -> Option<String> {
    let (mut out, mut bytes) = (Vec::new(), raw.bytes());
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hex = [bytes.next()?, bytes.next()?];
            let hex = std::str::from_utf8(&hex).ok()?;
            if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            out.push(u8::from_str_radix(hex, 16).ok()?);
        } else {
            out.push(b);
        }
    }
    let name = String::from_utf8(out).ok()?;
    let bad = name.is_empty()
        || name.len() > 200
        || name == "."
        || name == ".."
        || name.contains(|c: char| c.is_control() || matches!(c, '/' | '\\' | '?' | '#'));
    (!bad).then_some(name)
}

/// Only the one plain way to write a number.
fn number<T: std::str::FromStr + ToString>(raw: &str) -> Option<T> {
    let n: T = raw.parse().ok()?;
    (n.to_string() == raw && raw != "0").then_some(n)
}

pub fn parse(uri: &str, shelves: &[Shelf]) -> Option<Address> {
    let parts: Vec<&str> = uri.strip_prefix("bellward://")?.split('/').collect();
    match parts[..] {
        ["me", "capabilities"] => Some(Address::Capabilities),
        ["me", "script", v] => number(v).map(Address::Script),
        ["me", "history", id] => number(id).map(Address::History),
        ["me", "spar", id] => number(id).map(Address::Spar),
        [shelf] | [shelf, _] if shelves.iter().any(|s| s.name == shelf) => {
            let name = match parts.get(1) {
                Some(raw) => Some(segment(raw)?),
                None => None,
            };
            Some(Address::Shelf(shelf.into(), name))
        }
        _ => None,
    }
}

pub fn check(shelves: &[Shelf]) -> Result<(), String> {
    for (i, s) in shelves.iter().enumerate() {
        if !skills::good_name(&s.name) || s.name == "me" {
            return Err(format!("Bad name for a shelf: {:?}", s.name));
        }
        if shelves[..i].iter().any(|o| o.name == s.name) {
            return Err(format!("Two shelves are called {}", s.name));
        }
    }
    Ok(())
}

pub fn list(shelves: &[Shelf]) -> Vec<Resource> {
    let listed = shelves.iter().filter(|s| s.listed);
    listed
        .map(|s| {
            Resource::new(format!("bellward://{}", s.name), &s.name)
                .with_description(format!("{} The whole list.", s.about))
                .with_mime_type(JSON)
        })
        .chain([Resource::new(CAPABILITIES, "my-capabilities")
            .with_description("Your character, cursor scope, delivery limits, script operations and available tools.")
            .with_mime_type(JSON)])
        .collect()
}

pub fn templates(shelves: &[Shelf]) -> Vec<ResourceTemplate> {
    let one = |uri: String, name: &str, about: String, mime: &str| {
        ResourceTemplate::new(uri, name)
            .with_description(about)
            .with_mime_type(mime)
    };
    let mut all = vec![
        one(
            "bellward://me/script/{version}".into(),
            "my-script",
            "Your script as it was in this version.".into(),
            "text/plain",
        ),
        one(
            "bellward://me/history/{id}".into(),
            "my-history",
            "One entry of your history in full. For a failure `detail` holds version, line, message, trace, view, last_orders and count.".into(),
            JSON,
        ),
        one(
            "bellward://me/spar/{id}".into(),
            "my-spar",
            "One of your last ten spars in full, with the course of the worst fight.".into(),
            JSON,
        ),
    ];
    all.extend(shelves.iter().map(|s| {
        let whole = if s.listed {
            String::new()
        } else {
            format!(" bellward://{} gives what you know of them.", s.name)
        };
        one(
            format!("bellward://{}/{{name}}", s.name),
            &s.name,
            format!("{}{whole} One of them: {}", s.about, shape(&s.schema)),
            JSON,
        )
    }));
    all
}

fn not_found() -> ErrorData {
    ErrorData::resource_not_found(
        "Nothing has this address. Take addresses from `uri` in answers, or see the lists of resources",
        None,
    )
}

fn whole(e: &Entry) -> Value {
    let key = if e.what.kind.words_of_others() {
        "their_words"
    } else {
        "text"
    };
    let mut v = json!({ "id": e.id, "at": iso(e.at), "kind": e.what.kind, "wakes": e.what.wakes, key: e.what.text });
    if let Some(by) = &e.what.by {
        v["by"] = by.as_str().into();
    }
    if let Some(to) = e.what.to() {
        v["to"] = to.into();
    }
    if let Some(d) = &e.what.detail {
        v["detail"] = d.clone();
    }
    v
}

pub async fn read(s: &Shared, who: &str, uri: &str) -> Result<ReadResourceResult, ErrorData> {
    if let Some(f) = skills::find(s, who, uri) {
        return Ok(contents(uri, f.text, "text/markdown"));
    }
    if let Err(seconds) = s.load.call(who) {
        return Err(ErrorData::internal_error(
            format!("Too many calls. Wait {seconds} seconds, then go on"),
            None,
        ));
    }
    let found = match parse(uri, &s.shelves).ok_or_else(not_found)? {
        Address::Capabilities => json!({
            "protocol": crate::front::VERSION,
            "character": who, "branch": s.branch, "scope": crate::events::scope(s, who),
            "tools": s.tools.iter().map(|t| t.name.as_ref()).collect::<Vec<&str>>(),
            "delivery": {
                "event": crate::EVENT, "fallback": "wait", "cursor": "resume",
                "acknowledgment": "client", "history_page_limit": crate::tools::HISTORY,
                "gap_ms": s.limits.gap.as_millis(), "per_hour": s.limits.per_hour,
                "recovery": "On lost or truncated, refresh look and history. Save resume only after durable acceptance."
            },
            "scripts": {
                "read": "read_script", "diagnostics": "read_script.diagnostics",
                "compare": "read_script.compare_to", "trial": "spar.draft",
                "start": "write_script.text", "patch": "edit_script",
                "stop": "write_script.stop", "restore": "write_script.bring_back",
                "stop_mode": "return-only version", "rollback": "source only"
            }
        }),
        Address::Script(v) => {
            let script = ask(s, who, |r| Ask::ReadScript(Some(v), r))
                .await
                .map_err(refused)?;
            return Ok(contents(uri, script.text, "text/plain"));
        }
        Address::History(id) => {
            let found = s.history.after(who, id - 1, 1);
            whole(found.first().filter(|e| e.id == id).ok_or_else(not_found)?)
        }
        Address::Spar(id) => {
            let find = |k: &crate::Kept| k.spars.iter().find(|x| x.id == id).cloned();
            let spar = s.kept.read(who, find).ok_or_else(not_found)?;
            let mut v = json!({ "id": spar.id, "at": iso(spar.at), "script": spar.script, "against": spar.against });
            let result = serde_json::to_value(&spar.result).unwrap_or_default();
            if let (Some(v), Value::Object(result)) = (v.as_object_mut(), result) {
                v.extend(result);
            }
            v
        }
        Address::Shelf(shelf, name) => ask(s, who, |reply| Ask::Shelf { shelf, name, reply })
            .await
            .map_err(refused)?,
    };
    Ok(contents(uri, found.to_string(), JSON))
}

fn contents(uri: &str, text: String, mime: &str) -> ReadResourceResult {
    ReadResourceResult::new(vec![ResourceContents::text(text, uri).with_mime_type(mime)])
}

fn refused(stop: Stop) -> ErrorData {
    match stop {
        Stop::No(v) if v["reason"] == "not_found" => not_found(),
        Stop::No(v) => {
            ErrorData::internal_error(v["message"].as_str().unwrap_or("Refused").to_string(), None)
        }
        Stop::Fault(text) => ErrorData::internal_error(text, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_addresses() {
        let shelves = [Shelf {
            name: "spells".into(),
            about: String::new(),
            listed: true,
            schema: Value::Null,
        }];
        for good in [
            "bellward://me/script/3",
            "bellward://me/history/12",
            "bellward://spells",
            "bellward://spells/ice%20wall",
        ] {
            assert!(parse(good, &shelves).is_some(), "{good}");
        }
        for bad in [
            "",
            "bellward://",
            "bellward://me",
            "bellward://me/script",
            "bellward://me/script/0",
            "bellward://me/script/03",
            "bellward://me/script/+3",
            "bellward://me/script/3/",
            "bellward://me/script/%33",
            "bellward://me/../Ash/script/3",
            "bellward://Ash/script/3",
            "bellward://spells/",
            "bellward://spells/..",
            "bellward://spells/%2e%2e",
            "bellward://spells/a%2Fb",
            "bellward://spells/a%5cb",
            "bellward://spells/a%2",
            "bellward://spells/%+1",
            "bellward://spells/%00",
            "bellward://spells/a/b",
            "bellward://spells?x",
            "file:///etc/passwd",
        ] {
            assert!(parse(bad, &shelves).is_none(), "{bad}");
        }
    }
}
