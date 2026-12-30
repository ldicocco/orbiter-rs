//! Wings, rudders, wheels: what the air and the ground can touch.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use mlua::{Error, FromLua, IntoLua, Lua, MultiValue, Value};
use orbiter_core::aerodynamics::{AirControl, Airframe};
use orbiter_core::contact::{Foot, Gear};
use orbiter_core::glam::DVec3;
use orbiter_sim::air::{Rudders, Wings};
use orbiter_sim::feet::{Brakes, Feet};
use orbiter_sim::pilot::Wheel;
use orbiter_sim::turning::Push;

use crate::asking::{Ship, ask, order};
use crate::functions::Functions;
use crate::values::{Vector, expected};

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    frame(ship)?;
    rudders(ship)?;
    feet(ship)?;
    brakes(ship)?;
    // The place comes behind the force, and the force acts only during this step.
    ship.add(
        "add_force",
        |lua, (ship, force, place): (Ship, Vector, Vector)| {
            order(lua, ship, |world, ship| {
                if let Some(mut push) = world.get_mut::<Push>(ship) {
                    push.force += force.0;
                    push.torque += force.0.cross(place.0);
                }
            })
        },
    )?;
    Ok(())
}

// ANCHOR: frame
fn change(lua: &Lua, ship: Ship, act: impl FnOnce(&mut Airframe)) -> mlua::Result<()> {
    order(lua, ship, |world, ship| {
        if let Some(mut wings) = world.get_mut::<Wings>(ship) {
            act(&mut wings.0);
        }
    })
}

/// Something of the body of a ship that is a vector.
fn part(
    ship: &Functions,
    [get, set]: [&str; 2],
    find: fn(&mut Airframe) -> &mut DVec3,
) -> mlua::Result<()> {
    ship.add(get, move |lua, ship: Ship| {
        ask(lua, ship, |it| {
            let mut wings = it.world.get::<Wings>(it.ship)?.0.clone();
            Some(Vector(*find(&mut wings)))
        })
    })?;
    ship.add(set, move |lua, (ship, value): (Ship, Vector)| {
        change(lua, ship, |wings| *find(wings) = value.0)
    })?;
    Ok(())
}

fn frame(ship: &Functions) -> mlua::Result<()> {
    part(ship, ["get_crosssections", "set_crosssections"], |it| {
        &mut it.cross_sections
    })?;
    part(ship, ["get_rotdrag", "set_rotdrag"], |it| {
        &mut it.turning_drag
    })?;
    // The drag from behind is the same as that from ahead here.
    ship.add("get_cw", |lua, ship: Ship| {
        let blunt = ask(lua, ship, |it| it.world.get::<Wings>(it.ship)?.0.blunt)?;
        let blunt = blunt.unwrap_or_default();
        let table = Vector(blunt).into_lua(lua)?;
        if let Value::Table(table) = &table {
            table.set("zn", blunt.z)?;
        }
        Ok(table)
    })?;
    ship.add("set_cw", |lua, (ship, cw): (Ship, Vector)| {
        change(lua, ship, |wings| wings.blunt = Some(cw.0))
    })?;
    Ok(())
}
// ANCHOR_END: frame

// ANCHOR: rudders
/// The control with this number. C++: `AIRCTRL_TYPE`.
pub(crate) fn control(number: usize) -> mlua::Result<AirControl> {
    const ALL: [AirControl; 6] = [
        AirControl::Elevator,
        AirControl::Rudder,
        AirControl::Aileron,
        AirControl::Flap,
        AirControl::ElevatorTrim,
        AirControl::RudderTrim,
    ];
    let control = ALL.get(number).copied();
    control.ok_or_else(|| Error::runtime("use the numbers of AIRCTRL"))
}

fn rudders(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_adclevel", |lua, (ship, number): (Ship, usize)| {
        let control = control(number)?;
        ask(lua, ship, |it| {
            let rudders = it.world.get::<Rudders>(it.ship);
            rudders.map_or(0.0, |rudders| rudders.level(control))
        })
    })?;
    ship.add(
        "set_adclevel",
        |lua, (ship, number, level): (Ship, usize, f64)| {
            let control = control(number)?;
            order(lua, ship, |world, ship| {
                if let Some(mut rudders) = world.get_mut::<Rudders>(ship) {
                    rudders.set.set(control, level);
                }
            })
        },
    )?;
    ship.add("get_adcmode", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            let rudders = it.world.get::<Rudders>(it.ship);
            rudders.map_or(0, |rudders| Rudders::mode_of(rudders.listening))
        })
    })?;
    ship.add("set_adcmode", |lua, (ship, mode): (Ship, u8)| {
        order(lua, ship, |world, ship| {
            if let Some(mut rudders) = world.get_mut::<Rudders>(ship) {
                rudders.listening = Rudders::listening_in(mode);
            }
        })
    })?;
    Ok(())
}
// ANCHOR_END: rudders

// ANCHOR: feet
/// A point with which a ship touches the ground. C++: `TOUCHDOWNVTX`.
// DIVERGES: the original copies one struct into another, and the first one has a field
// more. A script finds how far the spring gives way in `mu`, and what should be there
// in `mu_lng`.
pub(super) struct Touch(pub(super) Foot);

impl IntoLua for Touch {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        let Self(foot) = self;
        let table = lua.create_table()?;
        table.set("pos", Vector(foot.place))?;
        table.set("stiffness", foot.stiffness)?;
        table.set("damping", foot.damping)?;
        table.set("mu", foot.grip)?;
        table.set("mu_lng", foot.roll)?;
        Ok(Value::Table(table))
    }
}

impl FromLua for Touch {
    fn from_lua(value: Value, _: &Lua) -> mlua::Result<Self> {
        let table = value
            .as_table()
            .ok_or_else(|| expected("a point", &value))?;
        let place: Vector = table.get("pos")?;
        Ok(Self(Foot {
            place: place.0,
            stiffness: table.get("stiffness")?,
            damping: table.get("damping")?,
            grip: table.get("mu")?,
            roll: table.get("mu_lng")?,
        }))
    }
}

/// Feet from a list. The first three are those on which the ship stands.
pub(crate) fn gear_of(feet: &[Foot]) -> mlua::Result<Gear> {
    let [nose, left, right, hull @ ..] = feet else {
        return Err(Error::runtime("a ship needs three points at least"));
    };
    Ok(Gear::new([*nose, *left, *right], hull))
}

fn feet_of(lua: &Lua, ship: Ship) -> mlua::Result<Vec<Foot>> {
    ask(lua, ship, |it| {
        let feet = it.world.get::<Feet>(it.ship);
        feet.map_or_else(Vec::new, |feet| feet.gear().feet().to_vec())
    })
}

/// The points in the arguments of `set_touchdownpoints`: a list, or three places. Three
/// places alone get springs that suit the mass. C++: `VESSEL::SetTouchdownPoints`.
pub(crate) fn points_in(
    lua: &Lua,
    values: MultiValue,
    mass: f64,
) -> mlua::Result<Vec<Foot>> {
    let values: Vec<_> = values.into_iter().collect();
    if let [Value::Table(list)] = values.as_slice() {
        let feet = list.sequence_values::<Touch>();
        return feet.map(|foot| Ok(foot?.0)).collect();
    }
    let stiffness = if mass == 1e3 { 1e6 } else { mass * 20.0 };
    let place = |value| Vector::from_lua(value, lua);
    let feet = values.into_iter().map(|value| {
        Ok(Foot {
            stiffness,
            damping: stiffness * 0.1,
            ..Foot::usual(place(value)?.0)
        })
    });
    feet.collect()
}

fn feet(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_touchdownpointcount", |lua, ship: Ship| {
        Ok(feet_of(lua, ship)?.len())
    })?;
    // With a number everything about one point, and without one three places.
    ship.add(
        "get_touchdownpoints",
        |lua, (ship, number): (Ship, Option<usize>)| {
            let feet = feet_of(lua, ship)?;
            match number {
                Some(number) => {
                    let foot = feet.get(number).copied().map(Touch);
                    Ok(MultiValue::from_iter([foot.into_lua(lua)?]))
                }
                None => {
                    let places = feet.iter().take(3).map(|foot| Vector(foot.place));
                    places.map(|place| place.into_lua(lua)).collect()
                }
            }
        },
    )?;
    ship.add("set_touchdownpoints", |lua, mut values: MultiValue| {
        let ship = Ship::from_lua(values.pop_front().unwrap_or(Value::Nil), lua)?;
        let mass = ask(lua, ship, |it| it.mass(it.ship))?.unwrap_or(1e3);
        let gear = gear_of(&points_in(lua, values, mass)?)?;
        order(lua, ship, |world, ship| {
            if let Some(mut feet) = world.get_mut::<Feet>(ship) {
                feet.set_gear(gear);
            }
        })
    })?;
    ship.add(
        "set_surfacefrictioncoeff",
        |lua, (ship, roll, grip): (Ship, f64, f64)| {
            let mut feet = feet_of(lua, ship)?;
            for foot in feet.iter_mut().take(3) {
                (foot.roll, foot.grip) = (roll, grip);
            }
            let gear = gear_of(&feet)?;
            order(lua, ship, |world, ship| {
                if let Some(mut feet) = world.get_mut::<Feet>(ship) {
                    feet.set_gear(gear);
                }
            })
        },
    )?;
    ship.add("get_COG_elev", |lua, ship: Ship| {
        let gear = gear_of(&feet_of(lua, ship)?)?;
        Ok(gear.stance(0.0).height)
    })?;
    Ok(())
}
// ANCHOR_END: feet

// ANCHOR: brakes
/// Both wheels, or one of them. C++: `VESSEL::SetWheelbrakeLevel`.
fn wheels(number: Option<u32>) -> mlua::Result<&'static [Wheel]> {
    match number {
        None | Some(0) => Ok(&[Wheel::Left, Wheel::Right]),
        Some(1) => Ok(&[Wheel::Left]),
        Some(2) => Ok(&[Wheel::Right]),
        _ => Err(Error::runtime("a wheel is 0 (both), 1 (left) or 2 (right)")),
    }
}

/// A ship, how far to pull, which wheels, and whether the brake stays pulled.
type Brake = (Ship, f64, Option<u32>, Option<bool>);

fn brakes(ship: &Functions) -> mlua::Result<()> {
    ship.add(
        "get_wheelbrakelevel",
        |lua, (ship, which): (Ship, Option<u32>)| {
            let wheels = wheels(which)?;
            ask(lua, ship, |it| {
                let brakes =
                    it.world.get::<Brakes>(it.ship).copied().unwrap_or_default();
                let levels = wheels.iter().map(|&wheel| brakes.level(wheel));
                levels.sum::<f64>() / wheels.len() as f64
            })
        },
    )?;
    ship.add(
        "set_wheelbrakelevel",
        |lua, (ship, level, which, stays): Brake| {
            let wheels = wheels(which)?;
            order(lua, ship, |world, ship| {
                let Some(mut brakes) = world.get_mut::<Brakes>(ship) else {
                    return;
                };
                for &wheel in wheels {
                    match stays {
                        Some(false) => brakes.hold(wheel, level),
                        _ => brakes.pull(wheel, level),
                    }
                }
            })
        },
    )?;
    Ok(())
}
// ANCHOR_END: brakes
