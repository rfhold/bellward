//! What scripts look up about the things of the game. The game says it, by name or id.
use mlua::{Function, Lua, LuaSerdeExt, Value, serde::ser::Options as SerializeOptions};
use std::sync::OnceLock;

/// The thing of this name, or none.
pub type Book = fn(&str) -> Option<serde_json::Value>;
static BOOK: OnceLock<Book> = OnceLock::new();

/// Give every script this book. The first one stays.
pub fn know(book: Book) {
    let _ = BOOK.set(book);
}
pub(crate) fn reader(lua: &Lua) -> mlua::Result<Function> {
    lua.create_function(|lua, name: String| {
        let options = SerializeOptions::new()
            .set_array_metatable(false)
            .serialize_none_to_null(false);
        match BOOK.get().and_then(|book| book(&name)) {
            Some(found) => lua.to_value_with(&found, options),
            None => Ok(Value::Nil),
        }
    })
}
