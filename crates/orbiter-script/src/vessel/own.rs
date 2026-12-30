//! What only some ships can do, such as the landing gear of a glider.
//!
//! Port of: Src/Vessel/DeltaGlider/DGLua.cpp, Src/Vessel/ShuttleA/ShuttleALua.cpp
//!
//! The original gives every class of ships a table of its own. Here all ships have these
//! functions, and one that has no such thing says so.

use bevy::prelude::World;
use mlua::{Error, IntoLua, Lua, Value, Variadic};
use orbiter_core::ball::{Aim, Angles, Layout, Yardstick};
use orbiter_core::vessel::Device;
use orbiter_sim::animations::{Switches, Turn, operate};
use orbiter_sim::modules::Words;
use orbiter_sim::panels::BallSettings;

use super::missing;
use crate::asking::{Ship, ask, order};
use crate::functions::{Functions, blame};
use crate::values::Vector;

// ANCHOR: devices
/// The words for what a glider can open and close.
const DEVICES: [(&str, Device); 9] = [
    ("Gear", Device::Gear),
    ("gear", Device::Gear),
    ("Nosecone", Device::NoseCone),
    ("Hatch", Device::Hatch),
    ("Retro", Device::RetroDoors),
    ("OLock", Device::OuterLock),
    ("ILock", Device::InnerLock),
    ("Radiator", Device::Radiator),
    ("ABrake", Device::AirBrake),
];

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    for (name, device) in DEVICES {
        // `CLOSE` is 0, `OPEN` 1, `UP` 2, `DOWN` 3: what is odd opens.
        ship.add(name, move |lua, (ship, action): (Ship, u32)| {
            let has_it = ask(lua, ship, |it| {
                let switches = it.world.get::<Switches>(it.ship);
                let mut switches = switches.into_iter().flat_map(|it| &it.0);
                switches.any(|switch| switch.device == device)
            })?;
            if !has_it {
                return Err(missing(&device.to_string()));
            }
            let turn = if action & 1 == 1 {
                Turn::Open
            } else {
                Turn::Close
            };
            order(lua, ship, |world, ship| operate(world, ship, device, turn))
        })?;
    }
    ball(ship)
}
// ANCHOR_END: devices

// ANCHOR: ball
/// The attitude ball of the Shuttle-A.
fn turn_ball(
    ship: &Functions,
    name: &str,
    act: fn(&mut BallSettings, usize) -> Option<()>,
) -> mlua::Result<()> {
    ship.add(name, move |lua, (ship, number): (Ship, usize)| {
        let mut ball = ball_of(lua, ship)?;
        let done = act(&mut ball, number);
        done.ok_or_else(|| Error::runtime("the ball has no such position"))?;
        put(lua, ship, ball)
    })?;
    Ok(())
}

fn ball_of(lua: &Lua, ship: Ship) -> mlua::Result<BallSettings> {
    let ball = ask(lua, ship, |it| {
        it.world.get::<BallSettings>(it.ship).copied()
    })?;
    ball.ok_or_else(|| missing("attitude ball"))
}

fn put(lua: &Lua, ship: Ship, ball: BallSettings) -> mlua::Result<()> {
    order(lua, ship, |world: &mut World, ship| {
        world.entity_mut(ship).insert(ball);
    })
}

fn ball(ship: &Functions) -> mlua::Result<()> {
    turn_ball(ship, "set_adilayout", |ball, number| {
        ball.layout = *[Layout::Upright, Layout::Lying].get(number)?;
        Some(())
    })?;
    turn_ball(ship, "set_attrefmode", |ball, number| {
        ball.yardstick = *Yardstick::ALL.get(number)?;
        Some(())
    })?;
    turn_ball(ship, "set_attreftgtmode", |ball, number| {
        ball.aim = *Aim::ALL.get(number)?;
        Some(())
    })?;
    turn_ball(ship, "set_attoffsetmode", |ball, number| {
        ball.sets_aim = *[false, true].get(number)?;
        Some(())
    })?;
    turn_ball(ship, "set_atttgtframemode", |ball, number| {
        ball.shows_change = *[true, false].get(number)?;
        Some(())
    })?;
    for (place, name) in ["set_attrefoffset", "set_atttgtoffset"]
        .into_iter()
        .enumerate()
    {
        ship.add(name, move |lua, (ship, angles): (Ship, Vector)| {
            let mut ball = ball_of(lua, ship)?;
            let [roll, pitch, yaw] = angles.0.to_array();
            ball.offsets[place] = Angles { roll, pitch, yaw };
            put(lua, ship, ball)
        })?;
    }
    Ok(())
}
// ANCHOR_END: ball

// ANCHOR: words
/// The function for a word that only the module of this ship knows.
pub(crate) fn word(lua: &Lua, ship: Ship, key: &str) -> mlua::Result<Value> {
    let words = ask(lua, ship, |it| it.world.get::<Words>(it.ship).copied())?;
    let Some(deed) = words.and_then(|words| words.deed(key)) else {
        return Ok(Value::Nil);
    };
    let name = format!("v.{key}");
    let act = move |lua: &Lua, (ship, numbers): (Ship, Variadic<f64>)| {
        let result = order(lua, ship, |world, ship| deed(world, ship, &numbers));
        result.map_err(|error| blame(lua, &name, &error))
    };
    lua.create_function(act)?.into_lua(lua)
}
// ANCHOR_END: words
