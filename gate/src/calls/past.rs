use super::{Done, no};
use crate::{
    events::{begin, cursor_at, gather, item, scope, wanted},
    history::Kind,
    load::Long,
    server::Shared,
    tools::{HISTORY, WAIT_SECONDS},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ago {
    since: Option<u64>,
    #[serde(default)]
    kinds: Vec<Kind>,
    limit: Option<usize>,
}

pub fn history(s: &Shared, who: &str, a: Ago) -> Done {
    let limit = a.limit.unwrap_or(20).clamp(1, HISTORY);
    let newest = s.history.newest(who);
    let mut all = s.history.after(who, a.since.unwrap_or(0), usize::MAX);
    // The cursor covers everything looked at, also what the filter hid.
    let mut cursor = all.last().map_or(newest, |e| e.id);
    let mut previous = a.since.unwrap_or(0);
    let gap = all.iter().find_map(|e| {
        let missing = e.id != previous + 1;
        previous = e.id;
        missing.then_some(e.id)
    });
    all.retain(|e| wanted(&a.kinds, e.what.kind));
    let mut out = json!({ "ok": true });
    if all.len() > limit {
        out["more"] = true.into();
        if a.since.is_some() {
            all.truncate(limit);
            cursor = all[limit - 1].id;
        } else {
            all.drain(..all.len() - limit);
        }
    }
    if a.since.is_some_and(|c| {
        c > newest || c < s.history.lost(who) || gap.is_some_and(|id| id <= cursor)
    }) {
        out["lost"] = true.into();
        out["next"] = "Refresh look and check retained history before you act.".into();
    }
    out["entries"] = all.iter().map(|e| item(e)).collect::<Vec<Value>>().into();
    out["cursor"] = cursor.into();
    out["scope"] = scope(s, who).into();
    Ok(out)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wait {
    seconds: Option<u64>,
    since: Option<u64>,
    resume: Option<String>,
    max_age_ms: Option<u64>,
    #[serde(default)]
    kinds: Vec<Kind>,
}

pub async fn wait(s: &Shared, who: &str, a: Wait) -> Done {
    if a.since.is_some() && a.resume.is_some() {
        return Err(no(
            "not_allowed",
            "Two cursors.",
            "Give only resume or since.",
        ));
    }
    if a.kinds.iter().any(|k| !Kind::WAKING.contains(k)) {
        let message = "heard, said, learned and printed wake nobody.";
        return Err(no("not_allowed", message, "Leave them out."));
    }
    let Some(_running) = s.load.start(who, Long::Wait) else {
        let next = "Let one of them end first.";
        return Err(no("busy", "Too many waits are running.", next));
    };
    s.looked.notify_one();
    let seconds = a.seconds.unwrap_or(60).clamp(1, WAIT_SECONDS);
    let end = tokio::time::Instant::now() + Duration::from_secs(seconds);
    let mut stirred = s.stirred.subscribe();
    let cursor = a.resume.or_else(|| a.since.map(|n| n.to_string()));
    let (mut at, lost) = begin(s, who, cursor.as_deref(), a.max_age_ms, &a.kinds);
    let acknowledged = cursor
        .as_deref()
        .and_then(|c| c.split('.').next()?.parse::<u64>().ok())
        .unwrap_or(at);
    let idle = |at, lost| {
        let mut out = json!({ "ok": true, "woke": false, "cursor": at,
            "resume": cursor_at(s, who, at), "scope": scope(s, who), "lost": lost });
        if lost {
            out["next"] = "Refresh look and check retained history before you act.".into();
        }
        Ok(out)
    };
    loop {
        if lost || at < s.history.lost(who) {
            return idle(at.max(s.history.lost(who)), true);
        }
        let upto = s.history.pace(who).upto;
        if upto > at {
            let found = gather(s, who, at, upto, &a.kinds);
            if at < s.history.lost(who) {
                return idle(s.history.lost(who), true);
            }
            at = upto;
            if let Some(e) = found {
                let mut out = e.data;
                out["since"] = acknowledged.into();
                out["event_id"] = e.id.into();
                out["ok"] = true.into();
                out["woke"] = true.into();
                return Ok(out);
            }
        }
        tokio::select! {
            _ = stirred.changed() => {}
            _ = tokio::time::sleep_until(end) => {
                let through = s.history.lost(who);
                return idle(at.max(through), at < through);
            }
        }
    }
}
