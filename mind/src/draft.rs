use crate::help;
use mlua::chunk::Compiler;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Bytes of one script.
pub const TEXT_MOST: usize = 64 * 1024;

/// A text that compiles. Making one touches no running script and may happen on any thread.
#[derive(Clone, Debug)]
pub struct Draft {
    pub(crate) text: Arc<str>,
    pub(crate) code: Arc<[u8]>,
}
/// Why a text was refused.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub line: Option<u32>,
    pub message: String,
    /// The author's line.
    pub code: Option<String>,
    pub help: Option<String>,
}
impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        help::write(f, self.line, &self.message, &self.code, &self.help)
    }
}
impl std::error::Error for Problem {}

pub(crate) fn compiler() -> Compiler {
    // Higher levels copy functions into each other, which blurs the lines of a trace.
    Compiler::new().set_optimization_level(1).set_debug_level(1)
}
impl Draft {
    pub fn new(text: &str) -> Result<Self, Problem> {
        if text.len() > TEXT_MOST {
            return Err(Problem {
                line: None,
                message: format!(
                    "the script has {} bytes, the most is {TEXT_MOST}",
                    text.len()
                ),
                code: None,
                help: None,
            });
        }
        match compiler().compile(text) {
            Ok(code) => Ok(Self {
                text: text.into(),
                code: code.into(),
            }),
            Err(e) => {
                let said = match e {
                    mlua::Error::SyntaxError { message, .. } => message,
                    e => e.to_string(),
                };
                let (line, message) = help::place(&said);
                let code = line.and_then(|n| help::code(text, n));
                Err(Problem {
                    line,
                    help: help::syntax(&message, code.as_deref().unwrap_or("")),
                    message,
                    code,
                })
            }
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}
