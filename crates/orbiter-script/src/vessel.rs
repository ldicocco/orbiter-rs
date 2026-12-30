//! The table `vessel`, and what a script can do with a ship: `v:set_navmode(3)`.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

pub(crate) mod air;
mod docks;
mod own;
pub(crate) mod parts;
mod places;
mod shape;
pub(crate) mod status;

pub(crate) use own::word;

use bevy::prelude::Entity;
use mlua::{Error, FromLua, Lua, MultiValue, Value};

use crate::asking::{Ship, handle_in, ships_of};
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::simulation::Which;
use crate::values::Handle;

/// Adds the functions that every ship has.
pub(crate) fn add(ship: &Functions) -> mlua::Result<()> {
    status::add(ship)?;
    places::add(ship)?;
    parts::add(ship)?;
    air::add(ship)?;
    docks::add(ship)?;
    shape::add(ship)?;
    own::add(ship)
}

// ANCHOR: table
/// The ship that somebody means with a name, a number, or a handle.
fn find(lua: &Lua, which: Value) -> mlua::Result<Option<Entity>> {
    if let Ok(handle) = Handle::from_value(&which) {
        let ship = Entity::try_from(handle)?;
        let is_there = with_world(lua, |world| ships_of(world).contains(&ship))?;
        return Ok(is_there.then_some(ship));
    }
    if which.is_nil() {
        return Ok(None);
    }
    let which = Which::from_lua(which, lua)?;
    with_world(lua, |world| which.find(world, &ships_of(world)))
}

/// The ship of the pilot.
fn focus(lua: &Lua) -> mlua::Result<Option<Entity>> {
    use orbiter_sim::pilot::Focus;
    with_world(lua, |world| world.get_resource::<Focus>()?.0)
}

/// Adds the table `vessel`, which finds ships.
pub(crate) fn add_table(lua: &Lua) -> mlua::Result<()> {
    let table = lua.create_table()?;
    let vessel = Functions::new(lua, "vessel", table.clone());
    vessel.add("get_count", |lua, _: MultiValue| {
        with_world(lua, |world| ships_of(world).len())
    })?;
    vessel.add("get_handle", |lua, which: Value| {
        handle_in(lua, find(lua, which)?)
    })?;
    vessel.add("get_focushandle", |lua, ()| handle_in(lua, focus(lua)?))?;
    vessel.add("get_interface", |lua, which: Value| {
        Ok(find(lua, which)?.map(Ship))
    })?;
    vessel.add("get_focusinterface", |lua, ()| Ok(focus(lua)?.map(Ship)))?;
    lua.globals().set("vessel", table)
}
// ANCHOR_END: table

/// What a function of the original says about something that is not there.
fn missing(what: &str) -> Error {
    Error::runtime(format!("the ship has no such {what}"))
}
