use super::{Done, Stop, ask, ask_within, no, script::check_size};
use crate::{
    door::{Against, Ask, ScriptChoice},
    kept::Spar,
    load::{Long, SPARS},
    resources,
    server::Shared,
    text::{cut, now_ms},
    tools::FIGHTS,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};

pub(super) const LOOK_BYTES: usize = 12_000;
const WORST_BYTES: usize = 64 * 1024;
const LINES: usize = 5;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    part: Option<String>,
}

pub async fn look(s: &Shared, who: &str, a: Look) -> Done {
    let Value::Object(mut seen) = ask(s, who, Ask::Look).await? else {
        return Err(Stop::Fault("The world gave no proper view.".into()));
    };
    if let Some(part) = &a.part {
        let Some(v) = seen.remove(part) else {
            let names: Vec<&str> = seen.keys().map(String::as_str).collect();
            return Err(no(
                "not_found",
                format!("There is no part {part:?} now."),
                &format!("Parts: {}.", names.join(", ")),
            ));
        };
        seen = Map::from_iter([(part.clone(), v)]);
    }
    let (mut out, mut left, mut room) = (json!({ "ok": true }), Vec::new(), LOOK_BYTES);
    for (key, v) in seen {
        let size = v.to_string().len();
        if size <= room {
            room -= size;
            out[key] = v;
            continue;
        }
        // Of a list the first ones still fit; other parts stay out whole.
        if let Value::Array(all) = v {
            let first: Vec<Value> = all
                .into_iter()
                .take_while(|v| {
                    let size = v.to_string().len() + 1;
                    let fits = size <= room;
                    room = room.saturating_sub(size);
                    fits
                })
                .collect();
            out[&key] = first.into();
        }
        left.push(key);
    }
    if !left.is_empty() {
        out["left_out"] = left.into();
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    text: String,
    to: Option<String>,
}

pub async fn say(s: &Shared, who: &str, a: Say) -> Done {
    let party = match a.to.as_deref() {
        None | Some("near") => false,
        Some("party") => true,
        Some(_) => {
            let next = "Give near or party, or leave it out for near.";
            return Err(no("not_allowed", "There is no such to.", next));
        }
    };
    let plain = |c: char| if c.is_control() { ' ' } else { c };
    let text: String = a.text.chars().map(plain).collect();
    let text = text.trim().to_string();
    if text.is_empty() {
        return Err(no("not_allowed", "There is nothing to say.", ""));
    }
    if text.chars().count() > s.say {
        let message = format!("Too long: the most is {} characters.", s.say);
        return Err(no("too_much", message, "Say it shorter."));
    }
    let heard = ask(s, who, |reply| Ask::Say { text, party, reply }).await?;
    Ok(json!({ "ok": true, "heard_by": heard }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Try {
    draft: Option<String>,
    version: Option<u32>,
    against: Option<String>,
    against_version: Option<u32>,
    fights: Option<u32>,
}

pub async fn spar(s: &Shared, who: &str, a: Try) -> Done {
    let (script, tried) = match (a.draft, a.version) {
        (None, None) => (ScriptChoice::Current, "running script".into()),
        (None, Some(v)) => (ScriptChoice::Version(v), format!("version {v}")),
        (Some(text), None) => {
            check_size(&text)?;
            (ScriptChoice::Draft(text), "draft".into())
        }
        _ => return Err(no("not_allowed", "Give draft or version, not both.", "")),
    };
    let names = s.yardsticks.join(", ");
    let (against, other) = match (a.against, a.against_version) {
        (Some(n), None) if s.yardsticks.contains(&n) => (Against::Yardstick(n.clone()), n),
        (Some(_), None) => {
            let next = format!("Opponents: {names}.");
            return Err(no("not_found", "There is no such opponent.", &next));
        }
        (None, Some(v)) => (Against::MyVersion(v), format!("my version {v}")),
        _ => {
            return Err(no(
                "not_allowed",
                "Give against or against_version, one of them.",
                &format!("Opponents for against: {names}."),
            ));
        }
    };
    let fights = a.fights.unwrap_or(10);
    if !(1..=FIGHTS).contains(&fights) {
        return Err(no(
            "too_much",
            format!("fights must be 1 to {FIGHTS}."),
            "Send it again with fewer.",
        ));
    }
    let Some(_place) = s.load.start(who, Long::Spar) else {
        return Err(no(
            "busy",
            format!("{SPARS} spars of yours are running or in line already."),
            "Wait for one of them to end.",
        ));
    };
    let _turn = s.load.turn(who).await;
    let mut r = ask_within(s, who, s.spar_within, |reply| Ask::Spar {
        script,
        against,
        fights,
        reply,
    })
    .await?;
    if r.worst.to_string().len() > WORST_BYTES {
        r.worst = "too long to keep".into();
    }
    let mut out = json!({
        "ok": true, "wins": r.wins, "losses": r.losses, "draws": r.draws, "fights": r.fights,
        "endings": r.endings.iter().take(LINES).map(|(how, n)| json!({ "how": how, "times": n })).collect::<Vec<_>>(),
        "hurt_most": r.hurt_most.iter().take(LINES).map(|(by, n)| json!({ "by": by, "health": n.round() as i64 })).collect::<Vec<_>>(),
        "failures": r.failures.iter().take(LINES).map(|f| cut(f, 300).0).collect::<Vec<_>>(),
    });
    let id = s.kept.spar(
        who,
        Spar {
            id: 0,
            at: now_ms(),
            script: tried,
            against: other,
            result: r,
        },
    );
    out["uri"] = resources::spar(id).into();
    Ok(out)
}
