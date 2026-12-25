use super::{Done, no};
use crate::{
    events::{gather, item, wanted},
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
    let mut all = s.history.after(who, a.since.unwrap_or(0), usize::MAX);
    // The cursor covers everything looked at, also what the filter hid.
    let mut cursor = all.last().map_or_else(|| s.history.newest(who), |e| e.id);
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
    if a.since.is_some_and(|c| c < s.history.lost(who)) {
        out["lost"] = true.into();
    }
    out["entries"] = all.iter().map(|e| item(e)).collect::<Vec<Value>>().into();
    out["cursor"] = cursor.into();
    Ok(out)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wait {
    seconds: Option<u64>,
    since: Option<u64>,
    #[serde(default)]
    kinds: Vec<Kind>,
}

pub async fn wait(s: &Shared, who: &str, a: Wait) -> Done {
    if a.kinds.iter().any(|k| !Kind::WAKING.contains(k)) {
        let message = "heard, said and printed wake nobody.";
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
    let mut at = a
        .since
        .filter(|c| *c <= s.history.newest(who))
        .unwrap_or_else(|| s.history.pace(who).upto);
    loop {
        let upto = s.history.pace(who).upto;
        if upto > at {
            let found = gather(s, who, at, upto, &a.kinds);
            at = upto;
            if let Some(e) = found {
                let mut out = e.data;
                out["ok"] = true.into();
                out["woke"] = true.into();
                return Ok(out);
            }
        }
        tokio::select! {
            _ = stirred.changed() => {}
            _ = tokio::time::sleep_until(end) => {
                return Ok(json!({ "ok": true, "woke": false, "cursor": at }));
            }
        }
    }
}
