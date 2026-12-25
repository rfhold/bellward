//! What the tools do.

mod body;
mod memory;
mod past;
mod script;

use crate::{
    door::{Ask, Asked, Refusal, Reply},
    server::Shared,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::mpsc::error::TrySendError;

const CLOSED: &str = "The world is closed right now. Nothing is lost.";

/// Why there is no good answer.
pub enum Stop {
    /// An expected refusal, already in the shape of an answer.
    No(Value),
    /// A real fault: wrong arguments, or nobody knows what became of the ask.
    Fault(String),
}

pub type Done = Result<Value, Stop>;

pub fn no(reason: &str, message: impl Into<String>, next: &str) -> Stop {
    let mut v = json!({ "ok": false, "reason": reason, "message": message.into() });
    if !next.is_empty() {
        v["next"] = next.into();
    }
    Stop::No(v)
}

pub fn closed() -> Stop {
    no("busy", CLOSED, "Try again in a minute.")
}

impl Stop {
    fn with(mut self, key: &str, value: Value) -> Self {
        if let Stop::No(v) = &mut self {
            v[key] = value;
        }
        self
    }
    fn next(self, next: &str) -> Self {
        self.with("next", next.into())
    }
}

pub async fn call(s: &Shared, who: &str, name: &str, args: Value) -> Done {
    s.load.call(who).map_err(|n| {
        no(
            "busy",
            "Too many calls.",
            &format!("Wait {n} seconds, then go on."),
        )
    })?;
    match name {
        "look" => body::look(s, who, parse(args)?).await,
        "say" => body::say(s, who, parse(args)?).await,
        "spar" => body::spar(s, who, parse(args)?).await,
        "read_script" => script::read(s, who, parse(args)?).await,
        "write_script" => script::write(s, who, parse(args)?).await,
        "edit_script" => script::edit(s, who, parse(args)?).await,
        "history" => past::history(s, who, parse(args)?),
        "wait" => past::wait(s, who, parse(args)?).await,
        "notes" => {
            let Nothing {} = parse(args)?;
            memory::notes(s, who).await
        }
        "write_notes" => memory::write_notes(s, who, parse(args)?).await,
        "write_lesson" => memory::write_lesson(s, who, parse(args)?),
        "attention" => memory::attention(s, who, parse(args)?),
        _ => Err(Stop::Fault("Unknown tool.".into())),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

fn parse<T: DeserializeOwned>(args: Value) -> Result<T, Stop> {
    serde_json::from_value(args).map_err(|e| {
        Stop::Fault(format!(
            "Wrong arguments: {e}. Look at the tool's arguments and call it again."
        ))
    })
}

/// Puts an ask before the game and waits for the answer, but not for long.
pub async fn ask<T>(s: &Shared, who: &str, make: impl FnOnce(Reply<T>) -> Ask) -> Result<T, Stop> {
    ask_within(s, who, s.answer_within, make).await
}

async fn ask_within<T>(
    s: &Shared,
    who: &str,
    within: Duration,
    make: impl FnOnce(Reply<T>) -> Ask,
) -> Result<T, Stop> {
    let (reply, answer) = Reply::new();
    let asked = Asked {
        who: who.into(),
        ask: make(reply),
    };
    s.door.try_send(asked).map_err(|e| match e {
        TrySendError::Full(_) => no(
            "busy",
            "The world is busy. Nothing was done.",
            "Try again in a few seconds.",
        ),
        TrySendError::Closed(_) => closed(),
    })?;
    match tokio::time::timeout(within, answer).await {
        Ok(Ok(Ok(value))) => Ok(value),
        Ok(Ok(Err(refusal))) => Err(match refusal {
            Refusal::Stale { current } => no(
                "stale",
                format!("Not written: it was changed since and has version {current} now."),
                &format!(
                    "Read it again, put your change into that text and send based_on {current}."
                ),
            )
            .with("current", current.into()),
            Refusal::DoesNotCompile { line, message } => no(
                "does_not_compile",
                format!("Line {line}: {message}"),
                "Fix the line and send it again. Your running script goes on as before.",
            )
            .with("line", line.into()),
            Refusal::NotFound(what) => no("not_found", format!("Not found: {what}."), ""),
            Refusal::No(why) => no("not_allowed", why, ""),
        }),
        Ok(Err(_)) if s.door.is_closed() => Err(closed()),
        Ok(Err(_)) => Err(Stop::Fault(
            "The world did not answer this. Look again before you repeat it.".into(),
        )),
        Err(_) => Err(no(
            "busy",
            format!(
                "No answer from the world within {} seconds.",
                within.as_secs()
            ),
            "Check whether it was done before you repeat it.",
        )),
    }
}
