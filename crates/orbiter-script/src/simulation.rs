//! The table `oapi`: everything that a script can ask or change without having a ship.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

mod bodies;
mod camera;
pub(crate) mod displays;
mod files;
mod keys;
pub(crate) mod notes;
mod radio;
mod ships;
mod time;
mod tools;

pub(crate) use bodies::{Which, place_table};
pub(crate) use radio::handle_of;
pub(crate) use ships::altitude;

use mlua::Lua;

use crate::cage::line_of;
use crate::functions::Functions;
use crate::interpreter::{overdue, resume, write};

// ANCHOR: add
/// Fills the table `oapi`.
pub(crate) fn add(oapi: &Functions) -> mlua::Result<()> {
    time::add(oapi)?;
    bodies::add(oapi)?;
    ships::add(oapi)?;
    radio::add(oapi)?;
    displays::add(oapi)?;
    camera::add(oapi)?;
    notes::add(oapi)?;
    keys::add(oapi)?;
    files::add(oapi)?;
    tools::add(oapi)
}
// ANCHOR_END: add

/// Adds the tables `term` and `proc`. Most of `proc` is in `init.lua`.
pub(crate) fn add_terminal(lua: &Lua) -> mlua::Result<()> {
    let term = lua.create_table()?;
    let functions = Functions::new(lua, "term", term.clone());
    functions.add("out", |lua, values| {
        write(lua, line_of(&values), false);
        Ok(())
    })?;
    functions.add("err", |lua, values| {
        write(lua, line_of(&values), true);
        Ok(())
    })?;
    let proc = lua.create_table()?;
    Functions::new(lua, "proc", proc.clone()).add("is_overdue", overdue)?;
    // `init.lua` takes this one away again, and keeps it for itself.
    proc.set("count_resume", lua.create_function(resume)?)?;
    lua.globals().set("term", term)?;
    lua.globals().set("proc", proc)
}
