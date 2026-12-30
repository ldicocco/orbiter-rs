//! Ships by their handles.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::Entity;
use mlua::{Error, MultiValue, Table, Value};
use orbiter_core::aerodynamics::induced_drag;
use orbiter_sim::docking::{CatchesNothing, DockedTo};
use orbiter_sim::editing;
use orbiter_sim::engines::weigh_all;
use orbiter_sim::pilot::{Focus, Pilot};
use orbiter_sim::vessels::{DockingPort, Hull, PartOf, Tank};

use super::bodies::{Which, air_table, place_table};
use crate::asking::{Ship, ask, focus, handle_in, or_focus, order, ships_of};
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::questions::{Axes, nearby};
use crate::values::{Handle, Vector};
use crate::vessel::parts::{self, part_at};
use crate::vessel::status;

// ANCHOR: speeds
pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    for name in ["get_groundspeedvector", "get_airspeedvector"] {
        oapi.add(name, |lua, (one, other): (Value, Option<i64>)| {
            // The number of the frame can stand behind a handle or alone.
            let (ship, axes) = match other {
                Some(axes) => (Handle::from_value(&one)?, axes),
                None => {
                    let axes = lua.coerce_integer(one)?;
                    let axes = axes.ok_or_else(|| Error::runtime("a frame is missing"));
                    (focus(lua)?.into(), axes?)
                }
            };
            let axes = Axes::new(axes)?;
            ask(lua, ship, |it| axes.velocity(it).map(Vector))
        })?;
    }
    oapi.add("get_altitude", |lua, (one, other): (Value, Option<i64>)| {
        let ship = Handle::from_value(&one).ok();
        let mode = match ship {
            Some(_) => other,
            None => lua.coerce_integer(one)?,
        };
        ask(lua, or_focus(lua, ship)?, |it| altitude(it, mode))
    })?;
    // ANCHOR_END: speeds
    oapi.add("get_equpos", |lua, ship: Option<Handle>| {
        let place = ask(lua, or_focus(lua, ship)?, |it| Some(nearby(it)?.place))?;
        place.map(|place| place_table(lua, place)).transpose()
    })?;
    oapi.add("get_atm", |lua, ship: Option<Handle>| {
        let found = ask(lua, or_focus(lua, ship)?, |it| {
            let air = nearby(it)?.air?;
            Some((air, it.center(it.ship)?))
        })?;
        let table = air_table(lua, found.map(|(air, _)| air))?;
        table.set("ref", handle_in(lua, found.map(|(_, body)| body))?)?;
        Ok(table)
    })?;
    oapi.add("set_emptymass", |lua, (ship, mass): (Handle, f64)| {
        order(lua, ship, |world, ship| {
            if let Some(mut hull) = world.get_mut::<Hull>(ship) {
                hull.empty_mass = mass;
            }
            weigh_all(world);
        })
    })?;
    drag(oapi)?;
    docks(oapi)?;
    crowd(oapi)
}

/// The altitude above the mean radius, or above the ground. C++: `AltitudeMode`.
pub(crate) fn altitude(
    it: orbiter_sim::displays::Cockpit,
    mode: Option<i64>,
) -> Option<f64> {
    let around = nearby(it)?;
    Some(match mode {
        Some(1) => around.height(),
        _ => around.altitude,
    })
}

fn drag(oapi: &Functions) -> mlua::Result<()> {
    oapi.add(
        "get_induceddrag",
        |_, (lift, aspect, efficiency): (f64, f64, f64)| {
            Ok(induced_drag(lift, aspect, efficiency))
        },
    )?;
    // ANCHOR: wave
    // The drag near the speed of sound: nothing, then a slope up, the greatest value, and
    // behind the speed of sound a slow way down. C++: `oapiGetWaveDrag`.
    oapi.add(
        "get_wavedrag",
        |_, (mach, m1, m2, m3, most): (f64, f64, f64, f64, f64)| {
            Ok(match mach {
                mach if mach < m1 => 0.0,
                mach if mach < m2 => most * (mach - m1) / (m2 - m1),
                mach if mach < m3 => most,
                mach => most * ((m3 * m3 - 1.0) / (mach * mach - 1.0)).sqrt(),
            })
        },
    )?;
    // ANCHOR_END: wave
    Ok(())
}

fn docks(oapi: &Functions) -> mlua::Result<()> {
    oapi.add(
        "get_propellanthandle",
        |lua, (ship, number): (Handle, usize)| {
            let tank = ask(lua, ship, |it| parts::nth::<Tank>(it, number))?;
            handle_in(lua, tank)
        },
    )?;
    oapi.add("get_propellantmass", |lua, tank: Handle| {
        ask(lua, part_at::<Tank>(lua, None, tank)?, |it| {
            it.world.get::<Tank>(it.ship).map(|tank| tank.contents)
        })
    })?;
    oapi.add("get_propellantmaxmass", |lua, tank: Handle| {
        ask(lua, part_at::<Tank>(lua, None, tank)?, |it| {
            it.world.get::<Tank>(it.ship).map(|tank| tank.capacity)
        })
    })?;
    oapi.add("get_dockhandle", |lua, (ship, number): (Handle, usize)| {
        let port = ask(lua, ship, |it| it.ports(it.ship).nth(number))?;
        handle_in(lua, port)
    })?;
    oapi.add("get_dockstatus", |lua, port: Handle| {
        let other = ask(lua, part_at::<DockingPort>(lua, None, port)?, |it| {
            let DockedTo(other) = it.world.get(it.ship)?;
            it.ship_of(*other)
        })?;
        handle_in(lua, other)
    })?;
    oapi.add("get_dockowner", |lua, port: Handle| {
        let owner = ask(lua, part_at::<DockingPort>(lua, None, port)?, |it| {
            it.world.get::<PartOf>(it.ship).map(|part| part.0)
        })?;
        handle_in(lua, owner)
    })?;
    oapi.add("set_autocapture", |lua, (port, does): (Handle, bool)| {
        let port = part_at::<DockingPort>(lua, None, port)?;
        with_world(lua, |world| {
            let mut port = world.entity_mut(port);
            if does {
                port.remove::<CatchesNothing>();
            } else {
                port.insert(CatchesNothing);
            }
        })
    })?;
    Ok(())
}

// ANCHOR: crowd
fn crowd(oapi: &Functions) -> mlua::Result<()> {
    oapi.add(
        "create_vessel",
        |lua, (name, class, status): (String, String, Option<Table>)| {
            let ship = with_world(lua, |world| editing::create(world, &name, &class))?;
            let ship = ship.map_err(|error| Error::runtime(error.to_string()))?;
            if let Some(status) = status {
                status::apply(lua, Ship(ship), &status)?;
            }
            handle_in(lua, Some(ship))
        },
    )?;
    oapi.add("del_vessel", |lua, which: Value| {
        let ship = match Handle::from_value(&which) {
            Ok(ship) => Some(ship.try_into()?),
            Err(_) => {
                let which = Which::Name(which.to_string()?);
                with_world(lua, |world| which.find(world, &ships_of(world)))?
            }
        };
        let ship: Entity =
            ship.ok_or_else(|| Error::runtime("there is no such ship"))?;
        let result = with_world(lua, |world| editing::remove(world, ship))?;
        result.map_err(|error| Error::runtime(error.to_string()))
    })?;
    oapi.add("set_focusobject", |lua, which: Value| {
        let ship = match Handle::from_value(&which) {
            Ok(ship) => Entity::try_from(ship).ok(),
            Err(_) => {
                let which: Which = mlua::FromLua::from_lua(which, lua)?;
                with_world(lua, |world| which.find(world, &ships_of(world)))?
            }
        };
        let before = with_world(lua, |world| {
            let ship = ship.filter(|&ship| world.get::<Pilot>(ship).is_some())?;
            world.resource_mut::<Focus>().0.replace(ship)
        })?;
        let problem = "there is no such ship, or nobody can fly it";
        let mut results = MultiValue::from_iter([handle_in(lua, before)?]);
        if before.is_none() {
            results.push_back(Value::String(lua.create_string(problem)?));
        }
        Ok(results)
    })?;
    Ok(())
}
// ANCHOR_END: crowd
