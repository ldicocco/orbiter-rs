//! Who a ship is, and its whole state in one table.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use bevy::prelude::{Entity, World};
use mlua::{Error, FromLua, Lua, MultiValue, Table, Value};
use orbiter_core::attitude::angles;
use orbiter_core::frames::attitude;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::vessel::FlightModel;
use orbiter_sim::damage::Failures;
use orbiter_sim::docking::DockedTo;
use orbiter_sim::editing::{Edit, edit};
use orbiter_sim::engines::{parts_with, weigh_all};
use orbiter_sim::ground::Landed;
use orbiter_sim::loading::{VesselClass, flight_model};
use orbiter_sim::pilot::{Focus, Pilot};
use orbiter_sim::radio::Transponder;
use orbiter_sim::turning::{Attitude, Rigid};
use orbiter_sim::vessels::{Hull, Tank, Throttle};

use super::parts::hull;
use crate::asking::{Ship, ask, handle_in, order};
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::values::{Handle, Vector};

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    identity(ship)?;
    ship.add("get_status", |lua, (ship, version): (Ship, Option<u32>)| {
        read(lua, ship, version.unwrap_or(2))
    })?;
    ship.add(
        "get_rawstatus",
        |lua, (ship, version): (Ship, Option<u32>)| {
            read(lua, ship, version.unwrap_or(2))
        },
    )?;
    ship.add("defset_status", |lua, (ship, table): (Ship, Table)| {
        apply(lua, ship, &table)
    })?;
    Ok(())
}

// ANCHOR: identity
/// The generation of the interface that a ship of the original uses, which decides about
/// the functions that it can have. C++: `VESSEL::Version`.
fn generation(class: &str) -> u32 {
    match class.to_lowercase().as_str() {
        "deltaglider" | "dg-s" | "atlantis" | "shuttlea" | "scriptpb"
        | "quadcopter" => 3,
        "shuttlepb" | "hst" | "solarsail" | "sphere" => 2,
        "dragonfly" | "atlantis_srb" | "atlantis_tank" | "shuttlea_pl" | "nasa_mmu" => {
            1
        }
        _ => 0,
    }
}

/// What a ship does at the moment, as a number with a bit for the ground and a bit for its
/// ports. C++: `VESSEL::GetFlightStatus`.
fn flight(world: &World, ship: Entity) -> u32 {
    let is_landed = world.get::<Landed>(ship).is_some();
    let is_docked = !parts_with::<DockedTo>(world, ship).is_empty();
    u32::from(is_landed) | u32::from(is_docked) << 1
}

fn identity(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_name", |lua, ship: Ship| {
        ask(lua, ship, |it| it.name(it.ship).to_owned())
    })?;
    ship.add("get_classname", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            it.world.get(it.ship).map(|VesselClass(it)| it.clone())
        })
    })?;
    ship.add("version", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            let class = it.world.get::<VesselClass>(it.ship);
            class.map_or(0, |VesselClass(class)| generation(class))
        })
    })?;
    ship.add("get_flightmodel", |lua, _: Ship| {
        let model = with_world(lua, |world| flight_model(world))?;
        Ok(u32::from(model == FlightModel::Complex))
    })?;
    ship.add("get_damagemodel", |lua, _: Ship| {
        with_world(lua, |world| {
            let failures = world.get_resource::<Failures>();
            u32::from(failures.is_some_and(|failures| failures.is_on))
        })
    })?;
    ship.add("get_flightstatus", |lua, ship: Ship| {
        ask(lua, ship, |it| flight(it.world, it.ship))
    })?;
    // ANCHOR_END: identity
    // ANCHOR: pilot
    ship.add("get_enablefocus", |lua, ship: Ship| {
        ask(lua, ship, |it| it.world.get::<Pilot>(it.ship).is_some())
    })?;
    ship.add(
        "set_enablefocus",
        |lua, (ship, is_possible): (Ship, bool)| {
            let has_pilot = with_world(lua, |world| {
                world
                    .get_resource::<Focus>()
                    .is_some_and(|it| it.0 == Some(ship.0))
            })?;
            if has_pilot && !is_possible {
                return Err(Error::runtime("the pilot sits in this ship"));
            }
            order(lua, ship, |world, ship| {
                let mut ship = world.entity_mut(ship);
                if is_possible {
                    ship.insert_if_new(Pilot::default());
                } else {
                    ship.remove::<Pilot>();
                }
            })
        },
    )?;
    // ANCHOR_END: pilot
    ship.add("set_size", |lua, (ship, size): (Ship, f64)| {
        hull(lua, ship, |hull| hull.size = size)
    })?;
    ship.add("set_emptymass", |lua, (ship, mass): (Ship, f64)| {
        hull(lua, ship, |hull: &mut Hull| hull.empty_mass = mass)?;
        order(lua, ship, |world, _| weigh_all(world))
    })?;
    ship.add("set_pmi", |lua, (ship, inertia): (Ship, Vector)| {
        rigid(lua, ship, |body| body.0.inertia = inertia.0)
    })?;
    ship.add(
        "set_gravitygradientdamping",
        |lua, (ship, damping): (Ship, f64)| {
            rigid(lua, ship, |body| body.0.damping = damping)?;
            Ok(true)
        },
    )?;
    ship.add("set_cameraoffset", |lua, (ship, place): (Ship, Vector)| {
        hull(lua, ship, |hull| hull.seat = place.0)
    })?;
    Ok(())
}

fn rigid(lua: &Lua, ship: Ship, act: impl FnOnce(&mut Rigid)) -> mlua::Result<()> {
    order(lua, ship, |world, ship| {
        if let Some(mut body) = world.get_mut::<Rigid>(ship) {
            act(&mut body);
        }
    })
}

// ANCHOR: status
/// The state of a ship as a table. C++: `VESSELSTATUS`, `VESSELSTATUS2`.
fn read(lua: &Lua, ship: Ship, version: u32) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    let found = ask(lua, ship, |it| {
        let body = it.center(ship.0)?;
        let state = it.course(ship.0, body)?;
        let &Attitude(turning) = it.world.get(ship.0)?;
        let landed = it.world.get::<Landed>(ship.0).is_some();
        Some((body, state, turning, landed, it.nearby().copied()))
    })?;
    let (body, state, turning, is_landed, around) =
        found.ok_or_else(|| Error::runtime("the ship is nowhere"))?;
    table.set("version", version)?;
    table.set("rpos", Vector(state.position))?;
    table.set("rvel", Vector(state.velocity))?;
    table.set("vrot", Vector(turning.spin))?;
    table.set("arot", Vector(angles(turning.attitude)))?;
    table.set("rbody", Handle::from(body))?;
    table.set("status", u32::from(is_landed))?;
    if version == 1 {
        let level = ask(lua, ship, |it| {
            let tanks = parts_with::<Tank>(it.world, it.ship).into_iter();
            let mut tanks = tanks.filter_map(|tank| it.world.get::<Tank>(tank));
            tanks.next().map(|tank| tank.contents / tank.capacity)
        })?;
        table.set("fuel", level.unwrap_or(0.0))?;
        return Ok(table);
    }
    if let Some(around) = around.filter(|_| is_landed) {
        table.set("surf_lng", around.place.longitude)?;
        table.set("surf_lat", around.place.latitude)?;
        table.set("surf_hdg", around.angles.heading)?;
    }
    let channel = ask(lua, ship, |it| {
        it.world
            .get(ship.0)
            .map(|Transponder(channel)| channel.number())
    })?;
    table.set("xpdr", channel)?;
    let [tanks, engines] = ask(lua, ship, |it| {
        let tanks = parts_with::<Tank>(it.world, ship.0).into_iter();
        let tanks = tanks.filter_map(|tank| it.world.get::<Tank>(tank));
        let engines = parts_with::<Throttle>(it.world, ship.0).into_iter();
        let engines = engines.filter_map(|engine| it.world.get::<Throttle>(engine));
        [
            tanks
                .map(|tank| tank.contents / tank.capacity)
                .collect::<Vec<_>>(),
            engines.map(|engine| engine.level).collect(),
        ]
    })?;
    table.set("fuel", levels(lua, tanks)?)?;
    table.set("thruster", levels(lua, engines)?)?;
    table.set("dockinfo", docked(lua, ship)?)?;
    Ok(table)
}

/// A list of entries with a number from 0 and a level.
fn levels(lua: &Lua, levels: Vec<f64>) -> mlua::Result<Table> {
    let list = lua.create_table()?;
    for (number, level) in levels.into_iter().enumerate() {
        let entry = lua.create_table()?;
        entry.set("idx", number)?;
        entry.set("level", level)?;
        list.push(entry)?;
    }
    Ok(list)
}

/// Which port is connected with which port of which ship.
fn docked(lua: &Lua, ship: Ship) -> mlua::Result<Table> {
    let docked = ask(lua, ship, |it| {
        let ports = it.ports(it.ship).enumerate();
        let ports = ports.filter_map(|(number, port)| {
            let other = it.docked_to(port)?;
            let partner = it.ship_of(other)?;
            Some((
                number,
                it.ports(partner).position(|it| it == other)?,
                partner,
            ))
        });
        ports.collect::<Vec<_>>()
    })?;
    let list = lua.create_table()?;
    for (own, other, partner) in docked {
        let entry = lua.create_table()?;
        entry.set("idx", own)?;
        entry.set("ridx", other)?;
        entry.set("rvessel", handle_in(lua, Some(partner))?)?;
        list.push(entry)?;
    }
    Ok(list)
}
// ANCHOR_END: status

// ANCHOR: apply
/// Gives a ship the state in a table. What the table does not say stays as it is.
/// C++: `VESSEL::DefSetStateEx`.
pub(crate) fn apply(lua: &Lua, ship: Ship, table: &Table) -> mlua::Result<()> {
    let now = read(lua, ship, 2)?;
    let field = |name: &str| -> mlua::Result<Value> {
        let value: Value = table.get(name)?;
        Ok(if value.is_nil() {
            now.get(name)?
        } else {
            value
        })
    };
    let vector = |name: &str| -> mlua::Result<DVec3> {
        Ok(Vector::from_lua(field(name)?, lua)?.0)
    };
    let body = Entity::try_from(Handle::from_value(&field("rbody")?)?)?;
    let number = |name: &str| -> mlua::Result<f64> {
        let value = lua.coerce_number(field(name)?)?;
        Ok(value.unwrap_or(0.0))
    };
    let mut edits = Vec::new();
    if number("status")? == 1.0 {
        let place = [number("surf_lng")?, number("surf_lat")?].map(f64::to_degrees);
        let heading = number("surf_hdg")?.to_degrees();
        edits.push(Edit::Stand(body, place, heading));
    } else {
        let state = StateVector {
            position: vector("rpos")?,
            velocity: vector("rvel")?,
        };
        edits.push(Edit::Fly(body, state));
        edits.push(Edit::Turn(attitude(vector("arot")?)));
        edits.push(Edit::Spin(vector("vrot")?));
    }
    match table.get("fuel")? {
        Value::Table(tanks) => {
            for tank in tanks.sequence_values::<Table>() {
                let tank = tank?;
                edits.push(Edit::Fill(tank.get("idx")?, tank.get("level")?));
            }
        }
        other => {
            let level = lua.coerce_number(other)?;
            edits.extend(level.map(|level| Edit::Fill(None, level)));
        }
    }
    make(lua, ship, edits)?;
    if let Value::Table(engines) = table.get("thruster")? {
        for engine in engines.sequence_values::<Table>() {
            let engine = engine?;
            let (number, level): (usize, f64) =
                (engine.get("idx")?, engine.get("level")?);
            order(lua, ship, |world, ship| {
                let engine = parts_with::<Throttle>(world, ship).get(number).copied();
                let throttle = engine.and_then(|engine| world.get_mut(engine));
                if let Some(mut throttle) = throttle {
                    let throttle: &mut Throttle = &mut throttle;
                    throttle.lever = level.clamp(0.0, 1.0);
                    throttle.level = throttle.lever;
                }
            })?;
        }
    }
    Ok(())
}

/// Changes a ship as the editor for scenarios does. If something is in the way, the script
/// gets to know what it is.
pub(super) fn make(
    lua: &Lua,
    ship: Ship,
    edits: impl IntoIterator<Item = Edit>,
) -> mlua::Result<()> {
    let result = with_world(lua, |world| {
        let mut edits = edits.into_iter();
        edits.try_for_each(|change| edit(world, ship.0, change))
    })?;
    result.map_err(|obstacle| Error::runtime(obstacle.to_string()))
}
// ANCHOR_END: apply

/// Several numbers, and then the body to which they belong.
pub(super) fn with_body(
    lua: &Lua,
    found: Option<(f64, Entity)>,
) -> mlua::Result<MultiValue> {
    let Some((number, body)) = found else {
        return Ok(MultiValue::from_iter([Value::Nil, Value::Nil]));
    };
    let body = handle_in(lua, Some(body))?;
    Ok(MultiValue::from_iter([Value::Number(number), body]))
}
