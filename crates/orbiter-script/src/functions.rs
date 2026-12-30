//! Tables of functions for scripts.
//!
//! New: the original registers every function of C++ in a table, and each of them takes
//! its arguments from Lua's stack one by one.

use std::borrow::Cow;

use mlua::debug::Debug;
use mlua::{Error, FromLuaMulti, IntoLuaMulti, Lua, MultiValue, Table};

use crate::interpreter::explain;

// ANCHOR: functions
/// A table of Lua that gets its functions from Rust.
pub(crate) struct Functions<'a> {
    lua: &'a Lua,
    /// How a script writes the table, such as `oapi`.
    name: &'static str,
    table: Table,
}

impl<'a> Functions<'a> {
    pub(crate) fn new(lua: &'a Lua, name: &'static str, table: Table) -> Self {
        Self { lua, name, table }
    }

    /// Adds a function. Its arguments and its results are values of Rust, and `mlua`
    /// translates them.
    pub(crate) fn add<A: FromLuaMulti, R: IntoLuaMulti>(
        &self,
        name: &str,
        function: impl Fn(&Lua, A) -> mlua::Result<R> + Send + 'static,
    ) -> mlua::Result<&Self> {
        let full = match self.name {
            "" => name.to_owned(),
            table => format!("{table}.{name}"),
        };
        let function = self.lua.create_function(move |lua, values: MultiValue| {
            A::from_lua_multi(values, lua)
                .and_then(|arguments| function(lua, arguments))
                .map_err(|error| blame(lua, &full, &error))
        })?;
        self.table.set(name, function)?;
        Ok(self)
    }
}

/// The file and the line of a script, as they stand in front of a mistake.
pub(crate) fn place(debug: &Debug) -> String {
    let file = debug.source().short_src.map(Cow::into_owned);
    let place = file.zip(debug.current_line());
    place.map_or_else(String::new, |(file, line)| format!("{file}:{line}: "))
}

/// The line in which the script has called the function that is running.
pub(crate) fn caller(lua: &Lua) -> String {
    lua.inspect_stack(1, place).unwrap_or_default()
}

/// Says in which line of the script something went wrong, and in which function.
/// C++: `luaL_error`.
pub(crate) fn blame(lua: &Lua, function: &str, error: &Error) -> Error {
    let place = caller(lua);
    let problem = match error {
        Error::BadArgument { pos, cause, .. } => {
            format!("argument {pos}: {}", explain(cause))
        }
        other => explain(other),
    };
    // Lua has another opinion about what is outside of a script.
    if problem.starts_with(&place) && !place.is_empty() {
        return Error::runtime(problem);
    }
    Error::runtime(format!("{place}{function}: {problem}"))
}
// ANCHOR_END: functions
