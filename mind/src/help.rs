//! Turns what the machine says into what an author can act on.
use std::collections::BTreeSet;

pub(crate) fn write(
    f: &mut std::fmt::Formatter,
    line: Option<u32>,
    message: &str,
    code: &Option<String>,
    help: &Option<String>,
) -> std::fmt::Result {
    if let Some(n) = line {
        write!(f, "line {n}: ")?;
    }
    write!(f, "{message}")?;
    if let Some(c) = code {
        write!(f, "\n  > {c}")?;
    }
    if let Some(h) = help {
        write!(f, "\n{h}")?;
    }
    Ok(())
}
/// Take `name:12: ` off the front of a message.
pub(crate) fn place(said: &str) -> (Option<u32>, String) {
    let first = said.lines().next().unwrap_or("");
    let mut rest = first;
    let mut line = None;
    while let Some((head, tail)) = rest.split_once(": ") {
        // The compiler gives no name.
        let (name, n) = head.rsplit_once(':').unwrap_or(("", head));
        let ours = name.is_empty()
            || name.starts_with("[string")
            || matches!(name, "script" | "prelude" | "library");
        let (true, Ok(n)) = (ours, n.parse()) else {
            break;
        };
        if name != "prelude" && name != "library" {
            line = Some(n);
        }
        rest = tail;
    }
    (line, rest.trim_start_matches("runtime error: ").to_string())
}
pub(crate) fn code(text: &str, line: u32) -> Option<String> {
    let found = text.lines().nth(line.checked_sub(1)? as usize)?.trim();
    (!found.is_empty()).then(|| found.chars().take(160).collect())
}

/// The name an author most likely meant.
pub(crate) fn nearest<'a>(word: &str, names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let word: Vec<char> = word.to_lowercase().chars().take(40).collect();
    let most = 1 + word.len() / 4;
    (names.into_iter())
        .map(|n| (apart(&word, n), n))
        .filter(|(d, n)| *d <= most && *d < n.chars().count())
        .min()
        .map(|(_, n)| n)
}
/// Letters to change, add, drop or swap.
fn apart(a: &[char], b: &str) -> usize {
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    rows[0] = (0..=b.len()).collect();
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (rows[i - 1][j - 1] + change)
                .min(rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = d;
        }
    }
    rows[a.len()][b.len()]
}

/// The names a script can use at the moment of a failure.
#[derive(Default)]
pub(crate) struct Names {
    pub built_in: BTreeSet<String>,
    /// Given a value by the script.
    pub own: BTreeSet<String>,
}
impl Names {
    fn knows(&self, name: &str) -> bool {
        self.built_in.contains(name) || self.own.contains(name)
    }
    /// What to say about a name that holds nothing.
    fn unknown(&self, name: &str) -> Option<String> {
        if self.knows(name) {
            return None;
        }
        if let Some(s) = absent(name) {
            return Some(s.into());
        }
        let names = self.built_in.iter().chain(&self.own).map(String::as_str);
        nearest(name, names).map(|n| format!("There is no `{name}`. Did you mean `{n}`?"))
    }
}
/// Things of other Lua places that authors reach for.
fn absent(name: &str) -> Option<&'static str> {
    Some(match name {
        "task" | "coroutine" | "spawn" | "delay" => {
            "There are no coroutines and no `task`. Use `wait`, `every`, `when` and `on`."
        }
        "sleep" => "Use `wait(seconds)`.",
        "os" | "tick" | "clock" => "There is no clock of the computer. Use `time()`.",
        "io" | "require" | "loadstring" | "load" | "dofile" => {
            "A script cannot read files or load other code. Everything has to be in this one text."
        }
        "getfenv" | "setfenv" | "debug" | "collectgarbage" | "newproxy" => {
            "This part of Lua is not available to scripts."
        }
        "self" => "There is no `self`. Your own character is `me`.",
        _ => return None,
    })
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
/// The names in a line, each with the character in front of it and the rest of the line after it.
fn words(code: &str) -> Vec<(char, &str, &str)> {
    let mut found = vec![];
    let mut before = ' ';
    let mut rest = code;
    let mut quote = None;
    while let Some(c) = rest.chars().next() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else if c == '"' || c == '\'' {
            quote = Some(c);
        } else if rest.starts_with("--") {
            break;
        } else if word(c) {
            let end = rest.find(|c| !word(c)).unwrap_or(rest.len());
            if !c.is_numeric() {
                found.push((before, &rest[..end], rest[end..].trim_start()));
            }
            before = 'a';
            rest = &rest[end..];
            continue;
        }
        if !c.is_whitespace() {
            before = c;
        }
        rest = &rest[c.len_utf8()..];
    }
    found
}
fn head(before: char) -> bool {
    before != '.' && before != ':'
}

/// Help for a message of the machine, from the line it happened on.
pub(crate) fn running(message: &str, code: &str, names: &Names) -> Option<String> {
    let words = words(code);
    if let Some(field) = between(message, "attempt to index nil with '", "'") {
        let owner = words.iter().find(|(_, w, after)| {
            let after = after.trim_start_matches(['.', ':']);
            after.starts_with(field) && !after[field.len()..].starts_with(word) && *w != field
        });
        let Some((before, name, _)) = owner else {
            return Some(format!(
                "The value in front of `{field}` is nil on this line. Check it with `if` first."
            ));
        };
        if head(*before)
            && let Some(s) = names.unknown(name)
        {
            return Some(s);
        }
        return Some(format!(
            "`{name}` is nil here, so `{name}.{field}` cannot be read. `nearest` and `person` \
             return nil when nobody fits. Write `if {name} then ... end` around it."
        ));
    }
    if message.starts_with("attempt to call a") {
        for (before, name, after) in &words {
            let called = after.starts_with(['(', '"', '\'', '{']);
            if !called {
                continue;
            }
            if head(*before) {
                if let Some(s) = names.unknown(name) {
                    return Some(s);
                }
                if !names.knows(name) && message.contains("nil") {
                    return Some(format!("There is no function `{name}`."));
                }
            } else {
                let library = names.built_in.iter().filter_map(|n| n.split_once('.'));
                let all: Vec<_> = library.map(|(_, f)| f).collect();
                if !all.contains(name)
                    && let Some(n) = nearest(name, all)
                {
                    return Some(format!("There is no `{name}` here. Did you mean `{n}`?"));
                }
            }
        }
        return Some("Something on this line is called with () but is not a function.".into());
    }
    if message.starts_with("attempt to compare")
        || message.starts_with("attempt to perform arithmetic")
        || message.starts_with("attempt to concatenate")
    {
        for (before, name, _) in &words {
            if head(*before)
                && !KEYWORDS.contains(name)
                && let Some(s) = names.unknown(name)
            {
                return Some(s);
            }
        }
        if message.contains("nil") {
            return Some(
                "One of the values on this line is nil. A default helps: `(state.wins or 0) + 1`."
                    .into(),
            );
        }
        if message.contains("concatenate") {
            return Some("Use `tostring(value)`, or print it as it is: `print(a, b)`.".into());
        }
        return None;
    }
    if message.contains("across metamethod/C-call boundary") {
        return Some(
            "`wait` and verbs that take time cannot be used inside the function given to \
             `table.sort` or `string.gsub`, or inside a metatable."
                .into(),
        );
    }
    if message.contains("readonly table") {
        return Some(
            "What the senses and libraries hold cannot be changed. Keep your own values in \
             `state` or in your own tables."
                .into(),
        );
    }
    if message.contains("stack overflow") {
        return Some("A function calls itself without an end.".into());
    }
    None
}
fn between<'a>(text: &'a str, from: &str, to: &str) -> Option<&'a str> {
    let rest = &text[text.find(from)? + from.len()..];
    Some(&rest[..rest.find(to)?])
}
const KEYWORDS: [&str; 22] = [
    "and", "break", "continue", "do", "else", "elseif", "end", "false", "for", "function", "if",
    "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

/// Help for a text that does not compile.
pub(crate) fn syntax(message: &str, code: &str) -> Option<String> {
    let bare = words(code);
    let has = |name: &str| bare.iter().any(|w| w.1 == name);
    let text = if code.contains("!=") {
        "Not equal is written `~=`."
    } else if code.contains("&&") || code.contains("||") {
        "Write `and` and `or`."
    } else if code.contains("++") {
        "Write `n += 1`."
    } else if code.contains("/*") || code.trim_start().starts_with("//") {
        "Comments start with `--`."
    } else if has("null") || has("None") || has("undefined") {
        "Nothing is written `nil`."
    } else if has("let") || has("const") || has("var") {
        "Variables are written `local name = value`."
    } else if has("else") && has("if") {
        "Write `elseif` as one word, or give the inner `if` its own `end`."
    } else if message.contains("got '='") {
        "To compare, write `==`."
    } else if message.contains("got <eof>") {
        "Every `function`, `if ... then`, `while ... do` and `for ... do` needs its own `end`, \
         and `on(...)` needs `end)`."
    } else {
        return None;
    };
    Some(text.into())
}
