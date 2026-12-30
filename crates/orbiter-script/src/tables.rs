//! Tables of constants, such as `THGROUP.MAIN`.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp,
//!   Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use mlua::Lua;

// ANCHOR: constants
/// All tables: a name, and then the names in it with their values.
const CONSTANTS: &str = include_str!("constants.txt");

/// The names in a table, with their values.
pub(crate) fn constants(table: &str) -> impl Iterator<Item = (&'static str, i32)> {
    let mut lines = CONSTANTS.lines();
    let begins = move |line: &&str| line.split(' ').next() == Some(table);
    let first = lines.by_ref().find(begins);
    let others = lines.take_while(|line| line.starts_with(' '));
    let words = first
        .into_iter()
        .chain(others)
        .flat_map(str::split_whitespace);
    words.filter_map(entry)
}

fn entry(word: &'static str) -> Option<(&'static str, i32)> {
    let (name, value) = word.split_once('=')?;
    Some((name, value.parse().ok()?))
}

/// Fills the globals of a script with all tables.
pub(crate) fn fill(lua: &Lua) -> mlua::Result<()> {
    let globals = lua.globals();
    let names = CONSTANTS
        .lines()
        .filter(|line| !line.starts_with(['#', ' ']));
    for name in names.filter_map(|line| line.split(' ').next()) {
        globals.set(name, lua.create_table_from(constants(name))?)?;
    }
    // Some words are numbers without a table: what a door can do, and every port.
    for (word, value) in [("CLOSE", 0), ("OPEN", 1), ("UP", 2), ("DOWN", 3)] {
        globals.set(word, value)?;
    }
    globals.set("ALLDOCKS", u32::MAX)
}
// ANCHOR_END: constants

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_can_have_several_lines() {
        let keys: Vec<_> = constants("OAPI_KEY").collect();
        assert_eq!(keys.first(), Some(&("ESCAPE", 1)));
        assert_eq!(keys.last(), Some(&("DELETE", 211)));
        assert_eq!(constants("HUD").count(), 4);
        assert_eq!(constants("NOTHING").count(), 0);
    }
}
