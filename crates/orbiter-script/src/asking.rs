//! How a script asks about things in the world, and gives orders to ships.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use bevy::prelude::{Add, Commands, Component, Entity, On, Query, World};
use mlua::{
    Error, FromLua, IntoLua, Lua, MetaMethod, Table, UserData, UserDataMethods, Value,
};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::pilot::Focus;
use orbiter_sim::playback::is_playing;

use crate::draft;
use crate::helm;
use crate::interpreter::{has_world, see_world, with_world};
use crate::names;
use crate::values::{Handle, expected};
use crate::vessel;

// ANCHOR: ship
/// A ship as a script knows it: the `v` in `v:get_mass()`. C++: `VESSEL*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ship(pub(crate) Entity);

/// The functions that every ship has, among the things that Lua keeps for us.
pub(crate) const METHODS: &str = "methods of ships";
/// Those of a ship that a script is describing.
pub(crate) const DRAFTS: &str = "methods of drafts";

/// Whatever ship has the pilot at the moment: the global `focus`. C++: `vfocus`.
pub(crate) struct Focused;

/// The function or the value behind a word of a ship.
fn word(lua: &Lua, ship: Ship, key: &str) -> mlua::Result<Value> {
    if draft::is_open(lua) {
        let functions: Table = lua.named_registry_value(DRAFTS)?;
        let function: Value = functions.raw_get(key)?;
        if !function.is_nil() {
            return Ok(function);
        }
    }
    let functions: Table = lua.named_registry_value(METHODS)?;
    let mut function: Value = functions.raw_get(key)?;
    // The script of the ship, and then its module, can have words of their own.
    if function.is_nil() {
        function = helm::word(lua, ship, key)?;
    }
    if function.is_nil() && has_world(lua) {
        function = vessel::word(lua, ship, key)?;
    }
    match function {
        Value::Nil => names::explain(lua, "v", key),
        function => Ok(function),
    }
}

impl UserData for Ship {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |lua, ship, key: String| {
            word(lua, *ship, &key)
        });
        methods.add_meta_function(MetaMethod::Eq, |_, (one, other): (Self, Self)| {
            Ok(one == other)
        });
        methods.add_meta_method(MetaMethod::ToString, |lua, ship, ()| {
            ask(lua, Handle::from(ship.0), |cockpit| {
                cockpit.name(cockpit.ship).to_owned()
            })
        });
    }
}

impl UserData for Focused {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |lua, _, key: String| {
            word(lua, Ship(focus(lua)?), &key)
        });
    }
}

impl FromLua for Ship {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        let data = value.as_userdata();
        if data.is_some_and(|data| data.is::<Focused>()) {
            return focus(lua).map(Self);
        }
        let ship = data.and_then(|it| it.borrow::<Self>().ok());
        let ship = ship.map(|ship| *ship);
        ship.ok_or_else(|| expected("a ship (write v:name() and not v.name())", &value))
    }
}

impl From<Ship> for Handle {
    fn from(ship: Ship) -> Self {
        ship.0.into()
    }
}
// ANCHOR_END: ship

// ANCHOR: ask
/// Asks something about a ship, a planet, or a part of a ship.
pub(crate) fn ask<R>(
    lua: &Lua,
    thing: impl Into<Handle>,
    question: impl FnOnce(Cockpit) -> R,
) -> mlua::Result<R> {
    let entity = Entity::try_from(thing.into())?;
    see_world(lua, |world| {
        if world.get_entity(entity).is_err() {
            return Err(Error::runtime("this object does not exist any more"));
        }
        let ship = entity;
        Ok(question(Cockpit { world, ship }))
    })?
}

/// Changes a ship. Nothing happens to one that a recording moves.
pub(crate) fn order(
    lua: &Lua,
    ship: impl Into<Handle>,
    act: impl FnOnce(&mut World, Entity),
) -> mlua::Result<()> {
    let entity = Entity::try_from(ship.into())?;
    with_world(lua, |world| {
        if world.get_entity(entity).is_ok() && !is_playing(world, entity) {
            act(world, entity);
        }
    })
}

/// The ship in which the pilot sits.
pub(crate) fn focus(lua: &Lua) -> mlua::Result<Entity> {
    let focus = see_world(lua, |world| world.get_resource::<Focus>()?.0)?;
    focus.ok_or_else(|| Error::runtime("there is no ship"))
}

/// The object with this handle, or the ship in which the pilot sits.
pub(crate) fn or_focus(lua: &Lua, thing: Option<Handle>) -> mlua::Result<Handle> {
    thing.map_or_else(|| focus(lua).map(Handle::from), Ok)
}
// ANCHOR_END: ask

/// Several results, the first of which can be a handle.
pub(crate) fn handle_in(lua: &Lua, entity: Option<Entity>) -> mlua::Result<Value> {
    entity.map(Handle::from).into_lua(lua)
}

// ANCHOR: arrival
/// The number of a ship in the order in which all ships came into the world. A script can
/// ask for the first ship or the second one, and a query promises no order.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Arrival(usize);

/// Gives every new ship its number.
pub(crate) fn count(
    ship: On<Add<orbiter_sim::ships::Ship>>,
    others: Query<&Arrival>,
    mut commands: Commands,
) {
    let next = others.iter().max().map_or(0, |last| last.0 + 1);
    commands.entity(ship.entity).insert(Arrival(next));
}

/// All ships, in the order in which they came.
pub(crate) fn ships_of(world: &World) -> Vec<Entity> {
    let ships = world.try_query::<(Entity, &Arrival)>();
    let mut ships: Vec<_> = ships
        .into_iter()
        .flat_map(|mut ships| ships.iter(world).collect::<Vec<_>>())
        .collect();
    ships.sort_by_key(|(_, arrival)| **arrival);
    ships.into_iter().map(|(ship, _)| ship).collect()
}
// ANCHOR_END: arrival
