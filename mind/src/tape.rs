//! Hands a view to a script. The way of mlua makes a protected call for every single field,
//! which costs more than all scripts together. Here the values go onto a flat tape first, and one
//! call builds the tables from it. Nothing and units become nil.
use mlua::{Function, LightUserData, Lua, Value, ffi, lua_State};
use serde::ser::{self, Serialize};
use std::ffi::{c_int, c_void};

/// Levels of tables inside each other.
const DEPTH: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Nil,
    Bool(bool),
    Number(f64),
    /// From and to in `text`.
    Text(usize, usize),
    List(usize),
    Map(usize),
    End,
}
#[derive(Default)]
pub(crate) struct Tape {
    pieces: Vec<Piece>,
    text: String,
}
pub(crate) fn builder(lua: &Lua) -> mlua::Result<Function> {
    // SAFETY: only `Tape::give` calls it, with a pointer to a tape that outlives the call.
    unsafe { lua.create_c_function(build) }
}
impl Tape {
    /// The tape is used again and again, so it soon needs no more memory.
    pub fn give(&mut self, value: &impl Serialize, builder: &Function) -> mlua::Result<Value> {
        self.pieces.clear();
        self.text.clear();
        value.serialize(&mut *self).map_err(mlua::Error::external)?;
        let tape: *const Self = self;
        builder.call(LightUserData(tape as *mut c_void))
    }
    fn put(&mut self, piece: Piece) -> Result<(), Odd> {
        self.pieces.push(piece);
        Ok(())
    }
    fn word(&mut self, text: &str) -> Result<(), Odd> {
        let from = self.text.len();
        self.text.push_str(text);
        self.put(Piece::Text(from, self.text.len()))
    }
}

/// Nothing in here and below may have a destructor: an error of the machine skips it.
unsafe extern "C-unwind" fn build(state: *mut lua_State) -> c_int {
    // SAFETY: see `builder`.
    unsafe {
        let tape = &*(ffi::lua_touserdata(state, 1) as *const Tape);
        let mut at = 0;
        value(state, tape, &mut at, 0);
    }
    1
}
/// Push the value that starts at `at` and go behind it.
unsafe fn value(state: *mut lua_State, tape: &Tape, at: &mut usize, depth: usize) {
    unsafe {
        let piece = tape.pieces.get(*at).copied().unwrap_or(Piece::Nil);
        *at += 1;
        match piece {
            Piece::Nil | Piece::End => ffi::lua_pushnil(state),
            Piece::Bool(b) => ffi::lua_pushboolean(state, b.into()),
            Piece::Number(n) => ffi::lua_pushnumber(state, n),
            Piece::Text(from, to) => {
                let text = tape.text.as_bytes();
                ffi::lua_pushlstring_(state, text.as_ptr().add(from).cast(), to - from);
            }
            Piece::List(size) | Piece::Map(size) => {
                if depth > DEPTH {
                    ffi::lua_pushliteral(state, c"nested too deeply");
                    ffi::lua_error(state);
                }
                ffi::lua_rawcheckstack(state, 4);
                let size = size.min(1000) as c_int;
                let list = matches!(piece, Piece::List(_));
                let (few, many) = if list { (size, 0) } else { (0, size) };
                ffi::lua_createtable(state, few, many);
                let mut n = 0;
                while !matches!(tape.pieces.get(*at), None | Some(Piece::End)) {
                    value(state, tape, at, depth + 1);
                    if list {
                        n += 1;
                        ffi::lua_rawseti(state, -2, n);
                        continue;
                    }
                    let key = !ffi::lua_isnil(state, -1) as c_int;
                    if key == 0 || tape.pieces.get(*at) == Some(&Piece::Nil) {
                        *at += 1;
                        ffi::lua_pop(state, 1);
                    } else {
                        value(state, tape, at, depth + 1);
                        ffi::lua_rawset(state, -3);
                    }
                }
                *at += 1;
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct Odd(String);
impl std::fmt::Display for Odd {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Odd {}
impl ser::Error for Odd {
    fn custom<T: std::fmt::Display>(said: T) -> Self {
        Self(said.to_string())
    }
}
macro_rules! numbers {
    ($($name:ident $kind:ty),*) => {
        $(fn $name(self, v: $kind) -> Result<(), Odd> {
            self.put(Piece::Number(v as f64))
        })*
    };
}
type Part<'a> = Result<&'a mut Tape, Odd>;
impl<'a> ser::Serializer for &'a mut Tape {
    type Ok = ();
    type Error = Odd;
    type SerializeSeq = Open<'a>;
    type SerializeTuple = Open<'a>;
    type SerializeTupleStruct = Open<'a>;
    type SerializeTupleVariant = Open<'a>;
    type SerializeMap = Open<'a>;
    type SerializeStruct = Open<'a>;
    type SerializeStructVariant = Open<'a>;

    numbers!(serialize_i8 i8, serialize_i16 i16, serialize_i32 i32, serialize_i64 i64,
        serialize_u8 u8, serialize_u16 u16, serialize_u32 u32, serialize_u64 u64,
        serialize_f32 f32, serialize_f64 f64);
    fn serialize_bool(self, v: bool) -> Result<(), Odd> {
        self.put(Piece::Bool(v))
    }
    fn serialize_char(self, v: char) -> Result<(), Odd> {
        self.word(v.encode_utf8(&mut [0; 4]))
    }
    fn serialize_str(self, v: &str) -> Result<(), Odd> {
        self.word(v)
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<(), Odd> {
        v.serialize(self)
    }
    fn serialize_none(self) -> Result<(), Odd> {
        self.put(Piece::Nil)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<(), Odd> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), Odd> {
        self.put(Piece::Nil)
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), Odd> {
        self.put(Piece::Nil)
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
    ) -> Result<(), Odd> {
        self.word(name)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<(), Odd> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        v: &T,
    ) -> Result<(), Odd> {
        self.variant(name)?;
        v.serialize(&mut *self)?;
        self.put(Piece::End)
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Open<'a>, Odd> {
        Open::new(self.open(Piece::List(len.unwrap_or(0))), 1)
    }
    fn serialize_tuple(self, len: usize) -> Result<Open<'a>, Odd> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<Open<'a>, Odd> {
        self.serialize_seq(Some(len))
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        len: usize,
    ) -> Result<Open<'a>, Odd> {
        self.variant(name)?;
        Open::new(self.open(Piece::List(len)), 2)
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Open<'a>, Odd> {
        Open::new(self.open(Piece::Map(len.unwrap_or(0))), 1)
    }
    fn serialize_struct(self, _: &'static str, len: usize) -> Result<Open<'a>, Odd> {
        self.serialize_map(Some(len))
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        len: usize,
    ) -> Result<Open<'a>, Odd> {
        self.variant(name)?;
        Open::new(self.open(Piece::Map(len)), 2)
    }
}
impl Tape {
    fn open(&mut self, piece: Piece) -> Part<'_> {
        self.put(piece)?;
        Ok(self)
    }
    fn variant(&mut self, name: &str) -> Result<(), Odd> {
        self.put(Piece::Map(1))?;
        self.word(name)
    }
}
/// A list or map that is being written, with how many ends close it.
pub(crate) struct Open<'a> {
    tape: &'a mut Tape,
    ends: usize,
}
impl<'a> Open<'a> {
    fn new(tape: Part<'a>, ends: usize) -> Result<Self, Odd> {
        tape.map(|tape| Self { tape, ends })
    }
    fn close(self) -> Result<(), Odd> {
        (0..self.ends).try_for_each(|_| self.tape.put(Piece::End))
    }
}
macro_rules! lists {
    ($($name:ident $element:ident),*) => {
        $(impl ser::$name for Open<'_> {
            type Ok = ();
            type Error = Odd;
            fn $element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Odd> {
                v.serialize(&mut *self.tape)
            }
            fn end(self) -> Result<(), Odd> {
                self.close()
            }
        })*
    };
}
lists!(SerializeSeq serialize_element, SerializeTuple serialize_element,
    SerializeTupleStruct serialize_field, SerializeTupleVariant serialize_field);
macro_rules! fields {
    ($($name:ident),*) => {
        $(impl ser::$name for Open<'_> {
            type Ok = ();
            type Error = Odd;
            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                name: &'static str,
                v: &T,
            ) -> Result<(), Odd> {
                self.tape.word(name)?;
                v.serialize(&mut *self.tape)
            }
            fn end(self) -> Result<(), Odd> {
                self.close()
            }
        })*
    };
}
fields!(SerializeStruct, SerializeStructVariant);
impl ser::SerializeMap for Open<'_> {
    type Ok = ();
    type Error = Odd;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Odd> {
        let at = self.tape.pieces.len();
        key.serialize(&mut *self.tape)?;
        match self.tape.pieces[at..] {
            [Piece::Text(..) | Piece::Number(_) | Piece::Bool(_)] => Ok(()),
            _ => Err(Odd("a key has to be a name or a number".into())),
        }
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Odd> {
        v.serialize(&mut *self.tape)
    }
    fn end(self) -> Result<(), Odd> {
        self.close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mlua::LuaSerdeExt;
    use serde::Serialize;
    use std::collections::BTreeMap;

    #[derive(Serialize)]
    enum Shape {
        Ring,
        Who(usize),
        Pair(u8, u8),
        To { x: f32, list: Vec<Option<u8>> },
    }
    #[derive(Serialize)]
    struct All {
        none: Option<u8>,
        some: Option<&'static str>,
        shapes: Vec<Shape>,
        unit: (),
        map: BTreeMap<String, BTreeMap<String, i32>>,
        empty: Vec<u8>,
        last: bool,
    }
    #[test]
    fn tables_hold_what_was_given() {
        let lua = Lua::new();
        let inner = BTreeMap::from([("a".to_string(), -1), ("b".to_string(), 2)]);
        let all = All {
            none: None,
            some: Some("text"),
            shapes: vec![
                Shape::Ring,
                Shape::Who(3),
                Shape::Pair(1, 2),
                Shape::To {
                    x: 0.5,
                    list: vec![Some(1), Some(2)],
                },
            ],
            unit: (),
            map: BTreeMap::from([("inner".to_string(), inner)]),
            empty: vec![],
            last: true,
        };
        let mut tape = Tape::default();
        let builder = builder(&lua).unwrap();
        let value = tape.give(&all, &builder).unwrap();
        lua.globals().set("v", &value).unwrap();
        lua.load(
            r#"assert(v.none == nil and v.unit == nil and v.some == "text" and v.last == true)
               assert(v.shapes[1] == "Ring" and v.shapes[2].Who == 3 and v.shapes[3].Pair[2] == 2)
               assert(v.shapes[4].To.x == 0.5 and #v.shapes[4].To.list == 2 and #v.shapes == 4)
               assert(v.map.inner.a == -1 and v.map.inner.b == 2 and next(v.empty) == nil)"#,
        )
        .exec()
        .unwrap();
        let back: serde_json::Value = lua.from_value(value).unwrap();
        assert_eq!(back["shapes"][3]["To"]["list"][1], 2);
        let mut deep = serde_json::Value::Null;
        for _ in 0..100 {
            deep = serde_json::json!([deep]);
        }
        assert!(tape.give(&deep, &builder).is_err());
    }
}
