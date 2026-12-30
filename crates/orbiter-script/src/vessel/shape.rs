//! How a ship looks: its meshes, what moves on them, and its lamps.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use mlua::MultiValue;
use orbiter_sim::animations::{AnimationStates, Shape};
use orbiter_sim::lamps::Lamps;
use orbiter_sim::playback::is_playing;
use orbiter_sim::vessels::Fire;

use super::missing;
use crate::asking::{Ship, ask, order};
use crate::functions::Functions;
use crate::requests::{Request, Requests};
use crate::values::Vector;

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    // ANCHOR: animations
    ship.add("get_animation", |lua, (ship, number): (Ship, usize)| {
        let state = ask(lua, ship, |it| {
            let states = it.world.get::<AnimationStates>(it.ship)?;
            states.0.get(number).map(|progress| progress.state)
        })?;
        state.ok_or_else(|| missing("animation"))
    })?;
    ship.add(
        "set_animation",
        |lua, (ship, number, state): (Ship, usize, f64)| {
            let is_there = ask(lua, ship, |it| {
                let states = it.world.get::<AnimationStates>(it.ship);
                states.is_some_and(|states| number < states.0.len())
            })?;
            order(lua, ship, |world, ship| {
                let states = world.get_mut::<AnimationStates>(ship);
                if let Some(mut states) = states
                    && let Some(progress) = states.0.get_mut(number)
                {
                    progress.state = state.clamp(0.0, 1.0);
                    progress.speed = 0.0;
                }
            })?;
            Ok(is_there)
        },
    )?;
    // ANCHOR_END: animations
    ship.add("get_exhaustcount", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            it.world
                .get::<Fire>(it.ship)
                .map_or(0, |fire| fire.flames.len())
        })
    })?;
    // Everything that the simulator understands of a scenario, it has read before it asks
    // the script. There is nothing left to do for a line that the script does not know.
    ship.add("parse_scenario_line_ex", |_, _: MultiValue| Ok(()))?;
    ship.add("get_meshcount", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            it.world
                .get::<Shape>(it.ship)
                .map_or(0, |shape| shape.meshes.len())
        })
    })?;
    ship.add("get_meshoffset", |lua, (ship, number): (Ship, usize)| {
        ask(lua, ship, |it| {
            let shape = it.world.get::<Shape>(it.ship)?;
            shape.meshes.get(number).map(|(_, place)| Vector(*place))
        })
    })?;
    ship.add("get_lightemittercount", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            it.world
                .get::<Lamps>(it.ship)
                .map_or(0, |lamps| lamps.lights.len())
        })
    })?;
    // ANCHOR: keys
    ship.add("send_bufferedkey", |lua, (ship, key): (Ship, u32)| {
        let is_flown = ask(lua, ship, |it| {
            let focus = it.world.get_resource::<orbiter_sim::pilot::Focus>();
            focus.is_some_and(|focus| focus.0 == Some(it.ship))
        })?;
        // Only the keys of the ship in which the pilot sits do something.
        order(lua, ship, |world, _| {
            let requests = world.get_resource_mut::<Requests>();
            if let Some(mut requests) = requests.filter(|_| is_flown) {
                requests.add(Request::Key {
                    key,
                    with: Vec::new(),
                });
            }
        })?;
        Ok(u32::from(is_flown))
    })?;
    // ANCHOR_END: keys
    ship.add("playback", |lua, ship: Ship| {
        ask(lua, ship, |it| is_playing(it.world, it.ship))
    })?;
    Ok(())
}
