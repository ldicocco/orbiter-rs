//! Where a ship is, how it points, and how it moves.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use bevy::prelude::Entity;
use mlua::{Error, Table, Value};
use orbiter_core::constants::DAY;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::frames::attitude;
use orbiter_core::glam::DQuat;
use orbiter_core::gravity::StateVector;
use orbiter_sim::air::Nearby;
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::celestials::Rotation;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::editing::Edit;
use orbiter_sim::pilot::SmallThrusters;
use orbiter_sim::ships::Uneven;

use super::status::{make, with_body};
use crate::asking::{Ship, ask, order};
use crate::functions::Functions;
use crate::questions::{self, Axes, body_attitude, nearby};
use crate::simulation::{altitude, place_table};
use crate::values::{Handle, Matrix, Vector, number};

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    places(ship)?;
    turns(ship)?;
    air(ship)?;
    orbits(ship)?;
    programs(ship)
}

// ANCHOR: places
/// How something moves, seen from another object.
fn seen_from(it: Cockpit, other: Handle) -> Option<StateVector> {
    it.course(it.ship, Entity::try_from(other).ok()?)
}

fn state(it: Cockpit) -> Option<StateVector> {
    let state = it.world.get::<orbiter_sim::State>(it.ship)?;
    Some(StateVector::from(*state))
}

fn places(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_globalpos", |lua, ship: Ship| {
        ask(lua, ship, |it| Some(Vector(state(it)?.position)))
    })?;
    ship.add("get_globalvel", |lua, ship: Ship| {
        ask(lua, ship, |it| Some(Vector(state(it)?.velocity)))
    })?;
    ship.add("get_relativepos", |lua, (ship, other): (Ship, Handle)| {
        ask(lua, ship, |it| Some(Vector(seen_from(it, other)?.position)))
    })?;
    ship.add("get_relativevel", |lua, (ship, other): (Ship, Handle)| {
        ask(lua, ship, |it| Some(Vector(seen_from(it, other)?.velocity)))
    })?;
    ship.add("local2global", |lua, (ship, point): (Ship, Vector)| {
        ask(lua, ship, |it| {
            Some(Vector(state(it)?.position + axes(it)? * point.0))
        })
    })?;
    ship.add("global2local", |lua, (ship, point): (Ship, Vector)| {
        ask(lua, ship, |it| {
            Some(Vector(
                axes(it)?.inverse() * (point.0 - state(it)?.position),
            ))
        })
    })?;
    // From the center of the body around which it flies.
    ship.add("local2rel", |lua, (ship, point): (Ship, Vector)| {
        ask(lua, ship, |it| {
            let state = it.course(it.ship, it.center(it.ship)?)?;
            Some(Vector(state.position + axes(it)? * point.0))
        })
    })?;
    Ok(())
}
// ANCHOR_END: places

// ANCHOR: turns
/// The turn from the axes of a ship to those of the ecliptic.
fn axes(it: Cockpit) -> Option<DQuat> {
    Some(questions::attitude(it)?.0.attitude)
}

/// The turn from the axes of a ship to east, up and north. C++: `VESSEL::HorizonRot`.
fn to_horizon(it: Cockpit) -> Option<DQuat> {
    let around = nearby(it)?;
    let body = body_attitude(it, it.center(it.ship)?)?;
    let horizon = body * around.place.horizon().rotation;
    Some(horizon.inverse() * axes(it)?)
}

fn turns(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_rotationmatrix", |lua, ship: Ship| {
        ask(lua, ship, |it| axes(it).map(Matrix::from))
    })?;
    ship.add("globalrot", |lua, (ship, way): (Ship, Vector)| {
        ask(lua, ship, |it| Some(Vector(axes(it)? * way.0)))
    })?;
    ship.add("horizonrot", |lua, (ship, way): (Ship, Vector)| {
        ask(lua, ship, |it| Some(Vector(to_horizon(it)? * way.0)))
    })?;
    ship.add("horizoninvrot", |lua, (ship, way): (Ship, Vector)| {
        ask(lua, ship, |it| {
            Some(Vector(to_horizon(it)?.inverse() * way.0))
        })
    })?;
    ship.add(
        "set_globalorientation",
        |lua, (ship, angles): (Ship, Vector)| {
            make(lua, ship, [Edit::Turn(attitude(angles.0))])
        },
    )?;
    ship.add(
        "set_rotationmatrix",
        |lua, (ship, matrix): (Ship, Matrix)| {
            make(lua, ship, [Edit::Turn(DQuat::from_mat3(&matrix.0))])
        },
    )?;
    ship.add("set_angvel", |lua, (ship, spin): (Ship, Vector)| {
        make(lua, ship, [Edit::Spin(spin.0)])
    })?;
    Ok(())
}
// ANCHOR_END: turns

fn air(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_altitude", |lua, (ship, mode): (Ship, Option<i64>)| {
        ask(lua, ship, |it| altitude(it, mode))
    })?;
    for name in ["get_airspeedvector", "get_groundspeedvector"] {
        ship.add(name, |lua, (ship, axes): (Ship, i64)| {
            let axes = Axes::new(axes)?;
            ask(lua, ship, |it| axes.velocity(it).map(Vector))
        })?;
    }
    ship.add("get_equpos", |lua, ship: Ship| {
        let place = ask(lua, ship, |it| Some(nearby(it)?.place))?;
        place.map(|place| place_table(lua, place)).transpose()
    })?;
    Ok(())
}

// ANCHOR: orbits
/// The names of the six elements in a table. C++: `ELEMENTS`.
const ELEMENTS: [&str; 6] = ["a", "e", "i", "theta", "omegab", "L"];

fn row(elements: Elements) -> [f64; 6] {
    [
        elements.semi_major_axis,
        elements.eccentricity,
        elements.inclination,
        elements.node,
        elements.periapsis,
        elements.mean_longitude,
    ]
}

/// What follows from the elements. C++: `ORBITPARAM`.
fn details(orbit: &Orbit) -> [(&'static str, f64); 12] {
    let e = orbit.elements.eccentricity;
    let a = orbit.elements.semi_major_axis;
    let true_anomaly = orbit.true_anomaly_at(0.0);
    let (sin, cos) = true_anomaly.sin_cos();
    let root = (1.0 - e * e).abs().sqrt();
    let eccentric_anomaly = if orbit.is_closed() {
        (root * sin).atan2(e + cos)
    } else {
        (root * sin / (1.0 + e * cos)).asinh()
    };
    let mean_anomaly = orbit.mean_anomaly_at(0.0);
    let periapsis = orbit.elements.periapsis;
    [
        ("SMi", (a * root).abs()),
        ("PeD", orbit.periapsis_distance()),
        ("ApD", orbit.apoapsis_distance().unwrap_or(0.0)),
        ("MnA", mean_anomaly),
        ("TrA", true_anomaly),
        ("MnL", periapsis + mean_anomaly),
        ("TrL", periapsis + true_anomaly),
        ("EcA", eccentric_anomaly),
        ("Lec", (a * e).abs()),
        ("T", orbit.period().unwrap_or(0.0)),
        ("PeT", orbit.time_to_periapsis(0.0)),
        ("ApT", orbit.time_to_apoapsis(0.0).unwrap_or(0.0)),
    ]
}

/// The orbit around the body that attracts the ship most, and this body.
fn own_orbit(it: Cockpit) -> Option<(Orbit, Entity)> {
    let body = it.center(it.ship)?;
    Some((questions::orbit(it, body)?, body))
}

fn orbits(ship: &Functions) -> mlua::Result<()> {
    ship.add("get_elements", |lua, ship: Ship| {
        let orbit = ask(lua, ship, own_orbit)?;
        let row = orbit.map(|(orbit, _)| ELEMENTS.into_iter().zip(row(orbit.elements)));
        row.map(|row| lua.create_table_from(row)).transpose()
    })?;
    ship.add(
        "get_elementsex",
        |lua, (ship, body): (Ship, Option<Handle>)| {
            let body = body.map(Entity::try_from).transpose()?;
            let orbit = ask(lua, ship, |it| match body {
                Some(body) => questions::orbit(it, body),
                None => own_orbit(it).map(|(orbit, _)| orbit),
            })?;
            let orbit = orbit.ok_or_else(|| Error::runtime("there is no orbit"))?;
            let elements = ELEMENTS.into_iter().zip(row(orbit.elements));
            Ok((
                lua.create_table_from(elements)?,
                lua.create_table_from(details(&orbit))?,
            ))
        },
    )?;
    ship.add(
        "set_elements",
        |lua, (ship, elements, more): (Ship, Table, Option<Table>)| {
            let [a, e, i, node, periapsis, mean_longitude] =
                ELEMENTS.map(|name| elements.get::<f64>(name));
            let elements = Elements {
                semi_major_axis: a?,
                eccentricity: e?,
                inclination: i?,
                node: node?,
                periapsis: periapsis?,
                mean_longitude: mean_longitude?,
            };
            let more = |name: &str| more.as_ref().map(|more| more.get::<Value>(name));
            let body = match more("href").transpose()? {
                Some(Value::Nil) | None => None,
                Some(handle) => Some(Entity::try_from(Handle::from_value(&handle)?)?),
            };
            let date = more("mjd_ref").transpose()?.and_then(|date| number(&date));
            let frame = more("frame").transpose()?;
            let is_equator =
                frame.is_some_and(|it| it.as_string().is_some_and(|it| it == "equ"));
            let state = ask(lua, ship, |it| {
                let body = body.or_else(|| it.center(it.ship))?;
                let now = it.clock().date();
                let date = date.filter(|date| *date != 0.0).unwrap_or(now);
                let orbit = Orbit::new(elements, it.mu(body)?);
                let state = orbit.state_at((now - date) * DAY);
                let turn = match it.world.get::<Rotation>(body) {
                    Some(Rotation(spin)) if is_equator => {
                        spin.equator_at(now).rotation()
                    }
                    _ => DQuat::IDENTITY,
                };
                let state = StateVector {
                    position: turn * state.position,
                    velocity: turn * state.velocity,
                };
                Some((body, state))
            })?;
            let (body, state) =
                state.ok_or_else(|| Error::runtime("there is nothing to orbit"))?;
            make(lua, ship, [Edit::Fly(body, state)])
        },
    )?;
    type Part = fn(&Orbit) -> f64;
    let parts: [(&str, Part); 4] = [
        ("get_smi", |orbit| details(orbit)[0].1),
        ("get_argper", |orbit| {
            orbit.elements.periapsis - orbit.elements.node
        }),
        ("get_pedist", |orbit| orbit.periapsis_distance()),
        ("get_apdist", |orbit| {
            orbit.apoapsis_distance().unwrap_or(0.0)
        }),
    ];
    for (name, part) in parts {
        ship.add(name, move |lua, ship: Ship| {
            let orbit = ask(lua, ship, own_orbit)?;
            with_body(lua, orbit.map(|(orbit, body)| (part(&orbit), body)))
        })?;
    }
    Ok(())
}
// ANCHOR_END: orbits

// ANCHOR: programs
/// The program with this number, which counts from 1. C++: `NAVMODE_KILLROT` and others.
fn program(number: usize) -> mlua::Result<Program> {
    let program = number
        .checked_sub(1)
        .and_then(|number| Program::ALL.get(number));
    program
        .copied()
        .ok_or_else(|| Error::runtime("use the numbers of NAVMODE"))
}

fn programs(ship: &Functions) -> mlua::Result<()> {
    ship.add("is_nonsphericalgravityenabled", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            let bodies = it.world.try_query::<&Uneven>();
            bodies.is_some_and(|mut bodies| bodies.iter(it.world).next().is_some())
        })
    })?;
    ship.add("get_navmode", |lua, (ship, number): (Ship, usize)| {
        let program = program(number)?;
        ask(lua, ship, |it| {
            let pilot = it.world.get::<Autopilot>(it.ship);
            pilot.is_some_and(|pilot| pilot.is_on(program))
        })
    })?;
    ship.add(
        "set_navmode",
        |lua, (ship, number, is_on): (Ship, usize, Option<bool>)| {
            if number == 0 {
                // This ends all programs.
                return autopilot(lua, ship, |pilot| {
                    for program in Program::ALL {
                        pilot.end(program);
                    }
                });
            }
            let program = program(number)?;
            autopilot(lua, ship, |pilot| {
                if is_on.unwrap_or(true) {
                    pilot.start(program);
                } else {
                    pilot.end(program);
                }
            })
        },
    )?;
    ship.add("toggle_navmode", |lua, (ship, number): (Ship, usize)| {
        let program = program(number)?;
        autopilot(lua, ship, |pilot| pilot.toggle(program))
    })?;
    ship.add("get_hoverholdaltitude", |lua, ship: Ship| {
        let altitude = ask(lua, ship, |it| {
            it.world
                .get::<Autopilot>(it.ship)
                .and_then(Autopilot::altitude)
        })?;
        // Above the ground it cannot hold one.
        Ok((altitude.unwrap_or(0.0), false, altitude.is_some()))
    })?;
    type Height = (Ship, f64, Option<bool>);
    ship.add(
        "set_hoverholdaltitude",
        |lua, (ship, altitude, is_above_ground): Height| {
            if is_above_ground == Some(true) {
                let text = "only an altitude above the mean radius is possible";
                return Err(Error::runtime(text));
            }
            order(lua, ship, |world, ship| {
                let nearby = world.get::<Nearby>(ship).and_then(|it| it.0.as_ref());
                let climb = nearby.map_or(0.0, |it| it.velocity.y);
                if let Some(mut pilot) = world.get_mut::<Autopilot>(ship) {
                    pilot.hold(altitude, climb);
                }
            })
        },
    )?;
    ship.add("get_rcsmode", |lua, ship: Ship| {
        ask(lua, ship, |it| {
            let mode = it.world.get::<SmallThrusters>(it.ship).copied();
            RCS.iter()
                .position(|other| Some(*other) == mode)
                .unwrap_or(0)
        })
    })?;
    ship.add("set_rcsmode", |lua, (ship, number): (Ship, usize)| {
        let mode = RCS.get(number).copied();
        let mode = mode.ok_or_else(|| Error::runtime("use the numbers of RCSMODE"))?;
        order(lua, ship, |world, ship| {
            world.entity_mut(ship).insert(mode);
        })
    })?;
    ship.add("toggle_RCSmode", |lua, ship: Ship| {
        order(lua, ship, |world, ship| {
            if let Some(mut mode) = world.get_mut::<SmallThrusters>(ship) {
                mode.change();
            }
        })
    })?;
    Ok(())
}
// ANCHOR_END: programs

/// What the small thrusters do, in the order of the table `RCSMODE`.
const RCS: [SmallThrusters; 3] = [
    SmallThrusters::Off,
    SmallThrusters::Turn,
    SmallThrusters::Move,
];

fn autopilot(
    lua: &mlua::Lua,
    ship: Ship,
    act: impl FnOnce(&mut Autopilot),
) -> mlua::Result<()> {
    order(lua, ship, |world, ship| {
        if let Some(mut pilot) = world.get_mut::<Autopilot>(ship) {
            act(&mut pilot);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_orbit_knows_its_details() {
        let elements = Elements {
            semi_major_axis: 7e6,
            eccentricity: 0.1,
            inclination: 0.5,
            node: 1.0,
            periapsis: 2.0,
            mean_longitude: 2.0,
        };
        let orbit = Orbit::new(elements, 3.986e14);
        let details = details(&orbit);
        let of = |name| details.iter().find(|(own, _)| *own == name).expect("one").1;
        assert!((of("PeD") - 6.3e6).abs() < 1e-3);
        assert!((of("ApD") - 7.7e6).abs() < 1e-3);
        assert!((of("Lec") - 7e5).abs() < 1e-3);
        let halves = [of("SMi"), of("Lec")].map(|half| half * half);
        assert!((halves[0] + halves[1] - 4.9e13).abs() < 1.0);
        assert!(of("TrA").abs() < 1e-12 && of("EcA").abs() < 1e-12);
        assert!((of("ApT") - of("T") / 2.0).abs() < 1e-6);
    }
}
