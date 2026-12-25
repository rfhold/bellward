use crate::help;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// All an author needs to repair a script.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Failure {
    pub version: u32,
    /// What ran: `main loop`, `on hurt`, `every 20`, `when`, `state`.
    pub during: String,
    pub line: Option<u32>,
    pub message: String,
    /// The author's line.
    pub code: Option<String>,
    pub help: Option<String>,
    /// The author's lines that led here, innermost first.
    pub trace: Vec<String>,
    /// The first time.
    pub view: Value,
    pub orders: Value,
    pub count: u32,
    pub first: f64,
    pub last: f64,
    /// Seconds until the script starts again. None if it went on.
    pub restart: Option<f64>,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "version {}, {}, ", self.version, self.during)?;
        help::write(f, self.line, &self.message, &self.code, &self.help)?;
        for t in &self.trace {
            write!(f, "\n  {t}")?;
        }
        match self.restart {
            Some(s) => write!(f, "\nIt starts again in {s} s."),
            None => Ok(()),
        }
    }
}
