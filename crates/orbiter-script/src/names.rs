//! Names that the original has and this port has not, so that a script which needs one of
//! them gets a sentence and not "attempt to call a nil value".
//!
//! New: the original has all of them.

use std::collections::BTreeSet;

use mlua::{Error, Lua, MultiValue, Table, Value};

use crate::asking::{DRAFTS, METHODS};
use crate::cage::Cage;
use crate::functions::caller;
use crate::interpreter::{Interpreter, Loan, write};

// ANCHOR: missing
/// What is missing: the table, what it would be for, and the names. Functions behind a `~`
/// only change how something looks. A script can go on without them.
const MISSING: &str = include_str!("missing.txt");

/// A function of the original that this port does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missing {
    /// Its name.
    pub name: &'static str,
    /// What it needs.
    pub reason: &'static str,
    /// Whether it does nothing here. The others are mistakes.
    pub is_harmless: bool,
}

/// Everything that is missing in a table.
pub fn missing(table: &str) -> impl Iterator<Item = Missing> {
    let lines = MISSING.lines().filter(|line| !line.starts_with('#'));
    let entries = lines.filter_map(move |line| {
        let (head, names) = line.split_once(": ")?;
        let (own, reason) = head.split_once(' ')?;
        let own = own
            .strip_suffix('~')
            .map_or((own, false), |own| (own, true));
        (own.0 == table).then_some((reason, own.1, names))
    });
    entries.flat_map(|(reason, is_harmless, names)| {
        let names = names.split_whitespace();
        names.map(move |name| Missing {
            name,
            reason,
            is_harmless,
        })
    })
}

/// All tables with functions, as a script writes them. A ship has the functions of `v`, and
/// while a script describes it, those of `vi` as well.
pub const TABLES: [&str; 9] = [
    "oapi", "v", "vi", "vessel", "proc", "term", "vec", "mat", "bit",
];

/// The names of all functions in a table.
pub fn offered(table: &str) -> mlua::Result<BTreeSet<String>> {
    let script = Interpreter::new(Cage::default(), None)?;
    script.with(Loan::Nothing, |lua| {
        let functions: Table = match table {
            "v" => lua.named_registry_value(METHODS)?,
            "vi" => lua.named_registry_value(DRAFTS)?,
            other => lua.globals().get(other)?,
        };
        let names = functions.pairs::<String, Value>().flatten();
        let names = names.filter(|(_, value)| value.is_function());
        Ok(names.map(|(name, _)| name).collect())
    })
}

/// What a script gets for a name that its table does not have: `nil`, or a mistake that
/// says why, or a function that does nothing.
pub(crate) fn explain(lua: &Lua, table: &str, key: &str) -> mlua::Result<Value> {
    let Some(missing) = missing(table).find(|missing| missing.name == key) else {
        return Ok(Value::Nil);
    };
    let Missing { reason, .. } = missing;
    if missing.is_harmless {
        write(
            lua,
            format!("{table}.{key} does nothing yet: it needs {reason}"),
            false,
        );
        return lua
            .create_function(|_, _: MultiValue| Ok(()))
            .map(Value::Function);
    }
    let place = caller(lua);
    let text = format!("{place}{table}.{key} is not there yet: it needs {reason}");
    Err(Error::runtime(text))
}

/// Lets the table `oapi` explain what it does not have.
pub(crate) fn watch(lua: &Lua, table: &Table) -> mlua::Result<()> {
    let meta = lua.create_table()?;
    let index = |lua: &Lua, (table, key): (Table, String)| {
        let value = explain(lua, "oapi", &key)?;
        if !value.is_nil() {
            // The next time it says nothing.
            table.raw_set(key, value.clone())?;
        }
        Ok(value)
    };
    meta.set("__index", lua.create_function(index)?)?;
    table.set_metatable(Some(meta))
}
// ANCHOR_END: missing
