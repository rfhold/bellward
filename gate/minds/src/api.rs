use crate::tame;
use serde_json::Value;
use std::{
    fmt,
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, PartialEq)]
pub enum Fault {
    /// OpenCode answered that there is no such thing.
    Missing,
    Other(String),
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Missing => f.write_str("OpenCode does not know it"),
            Fault::Other(text) => f.write_str(text),
        }
    }
}

impl From<Fault> for String {
    fn from(f: Fault) -> String {
        f.to_string()
    }
}

/// OpenCode's HTTP API, or a stand-in for it.
pub trait Api {
    /// The answer, `null` when it has no body.
    fn call(&self, verb: &str, path: &str, body: Option<&Value>) -> Result<Value, Fault>;
}

/// The user's running service, through `opencode api`.
pub struct OpenCode {
    pub program: PathBuf,
    pub patience: Duration,
}

impl Api for OpenCode {
    fn call(&self, verb: &str, path: &str, body: Option<&Value>) -> Result<Value, Fault> {
        let other = |text: &str| Fault::Other(format!("{verb} {path}: {}", tame(text)));
        let mut command = Command::new(&self.program);
        command.args(["api", verb, path]);
        if let Some(body) = body {
            command.arg("--data").arg(body.to_string());
        }
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| other(&format!("opencode does not start, {e}")))?;
        let out = collect(child.stdout.take());
        let err = collect(child.stderr.take());
        let end = Instant::now() + self.patience;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(10)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(other("no answer in time"));
                }
            }
        };
        let (out, err) = (
            out.join().unwrap_or_default(),
            err.join().unwrap_or_default(),
        );
        if !status.success() {
            if err
                .lines()
                .chain(out.lines())
                .any(|l| l.starts_with("HTTP 404"))
            {
                return Err(Fault::Missing);
            }
            return Err(other(&format!("{err} {out}")));
        }
        if out.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&out).map_err(|_| other("the answer is not JSON"))
    }
}

fn collect(from: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut from) = from {
            let _ = from.read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}
