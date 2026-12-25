//! `state` as JSON and back. Number keys become `#12`, so that `state.seen[who.id]` survives.
use mlua::{Lua, Table, Value};
use serde_json::{Map, Number, Value as Json};

const DEPTH: usize = 12;
/// Values and bytes that fit.
const VALUES: usize = 5000;
const BYTES: usize = 64 * 1024;

pub(crate) struct Kept {
    pub json: Json,
    /// What could not be kept, and why.
    pub lost: Vec<String>,
}
struct Walk {
    lost: Vec<String>,
    above: Vec<usize>,
    values: usize,
    bytes: usize,
}
/// Whole numbers come as their own kind.
pub(crate) fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Integer(i) => Some(*i as f64),
        Value::Number(n) => Some(*n),
        _ => None,
    }
}
pub(crate) fn keep(state: &Table) -> Kept {
    let mut walk = Walk {
        lost: vec![],
        above: vec![],
        values: 0,
        bytes: 0,
    };
    let json = walk.table(state, "state").unwrap_or(Json::Null);
    Kept {
        json,
        lost: walk.lost,
    }
}
impl Walk {
    fn refuse(&mut self, path: &str, why: &str) -> Option<Json> {
        if self.lost.len() < 8 {
            let path: String = path.chars().take(120).collect();
            self.lost.push(format!("{path} {why}"));
        }
        None
    }
    fn full(&self) -> bool {
        self.values > VALUES || self.bytes > BYTES
    }
    fn value(&mut self, value: &Value, path: &str) -> Option<Json> {
        self.values += 1;
        if self.full() {
            return None;
        }
        match value {
            Value::Boolean(b) => Some(Json::Bool(*b)),
            Value::Integer(i) => Some(Json::from(*i)),
            Value::Number(n) => match Number::from_f64(*n) {
                Some(n) => Some(Json::Number(n)),
                None => self.refuse(path, "is not a finite number and cannot be kept"),
            },
            Value::String(s) => match s.to_str() {
                Ok(s) => {
                    self.bytes += s.len();
                    Some(Json::String(s.to_string()))
                }
                Err(_) => self.refuse(path, "is not readable text and cannot be kept"),
            },
            Value::Table(t) => self.table(t, path),
            Value::Nil => None,
            other => {
                let why = format!("is a {} and cannot be kept", other.type_name());
                self.refuse(path, &why)
            }
        }
    }
    fn table(&mut self, table: &Table, path: &str) -> Option<Json> {
        let say = |t: Table| t.raw_get::<Option<String>>("__unkept").ok().flatten();
        if let Some(why) = table.metatable().and_then(say) {
            return self.refuse(path, &why);
        }
        let me = table.to_pointer() as usize;
        if self.above.contains(&me) {
            return self.refuse(path, "contains itself and cannot be kept");
        }
        if self.above.len() >= DEPTH {
            return self.refuse(path, "is nested too deeply and cannot be kept");
        }
        self.above.push(me);
        let length = table.raw_len();
        let mut list = vec![];
        let mut map = Map::new();
        // Each name goes into the map as it comes, so no order of keys is lost or made up.
        let walked = table.for_each(|k: Value, v: Value| {
            if self.full() {
                return Ok(());
            }
            let (key, place) = match &k {
                Value::String(s) => {
                    let Ok(s) = s.to_str() else {
                        self.refuse(path, "has a name that is not readable text");
                        return Ok(());
                    };
                    let place = format!("{path}.{}", &*s);
                    let mark = if s.starts_with('#') { "#" } else { "" };
                    (format!("{mark}{}", &*s), place)
                }
                Value::Integer(_) | Value::Number(_) => {
                    let n = number(&k).unwrap_or(0.);
                    (format!("#{n}"), format!("{path}[{n}]"))
                }
                _ => {
                    let why = format!(
                        "has a {} as a key, only names and numbers can be kept",
                        k.type_name()
                    );
                    self.refuse(path, &why);
                    return Ok(());
                }
            };
            self.bytes += key.len();
            if let Some(json) = self.value(&v, &place) {
                let next = (list.len() + 1) as f64;
                if map.is_empty() && list.len() < length && number(&k) == Some(next) {
                    list.push(json);
                } else {
                    map.insert(key, json);
                }
            }
            Ok(())
        });
        self.above.pop();
        if walked.is_err() {
            return self.refuse(path, "cannot be read");
        }
        if self.full() && !self.lost.iter().any(|l| l.contains("too large")) {
            self.lost.insert(
                0,
                format!(
                    "state is too large: the most is {VALUES} values and {} kB of text. \
                     A part of it was not kept",
                    BYTES / 1024
                ),
            );
        }
        if map.is_empty() && !list.is_empty() {
            return Some(Json::Array(list));
        }
        for (i, json) in list.into_iter().enumerate() {
            map.insert(format!("#{}", i + 1), json);
        }
        Some(Json::Object(map))
    }
}
pub(crate) fn bring(lua: &Lua, json: &Json) -> mlua::Result<Value> {
    Ok(match json {
        Json::Null => Value::Nil,
        Json::Bool(b) => Value::Boolean(*b),
        Json::Number(n) => Value::Number(n.as_f64().unwrap_or(0.)),
        Json::String(s) => Value::String(lua.create_string(s)?),
        Json::Array(list) => {
            let table = lua.create_table()?;
            for v in list {
                table.raw_push(bring(lua, v)?)?;
            }
            Value::Table(table)
        }
        Json::Object(map) => {
            let table = lua.create_table()?;
            for (k, v) in map {
                let v = bring(lua, v)?;
                match k.strip_prefix('#') {
                    Some(rest) if rest.starts_with('#') => table.raw_set(rest, v)?,
                    Some(rest) => match rest.parse::<f64>() {
                        Ok(n) => table.raw_set(n, v)?,
                        Err(_) => table.raw_set(k.as_str(), v)?,
                    },
                    None => table.raw_set(k.as_str(), v)?,
                }
            }
            Value::Table(table)
        }
    })
}
