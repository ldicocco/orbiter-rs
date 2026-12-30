//! Stars, planets and moons for scripts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::{Entity, World};
use mlua::{Error, FromLua, Lua, MultiValue, Table, Value, Variadic};
use orbiter_core::atmosphere::{Air, Daylight};
use orbiter_core::frames::{Frame, Place};
use orbiter_core::glam::DVec3;
use orbiter_core::system::Spin;
use orbiter_sim::air::{Envelope, Terrain};
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::{Celestial, Rotation, Sky};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::ships::Ship;
use orbiter_sim::turning::Attitude;

use crate::asking::{ask, focus, handle_in, ships_of};
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::questions::body_attitude;
use crate::values::{Handle, Matrix, Vector, expected};

// ANCHOR: find
/// How a script says which object it means.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Which {
    Number(i64),
    Name(String),
}

impl FromLua for Which {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        match &value {
            Value::Integer(_) | Value::Number(_) => {
                i64::from_lua(value, lua).map(Self::Number)
            }
            Value::String(name) => Ok(Self::Name(name.to_string_lossy())),
            other => Err(expected("a name or a number", other)),
        }
    }
}

impl Which {
    /// Finds it in a list. Capital letters do not count.
    pub(crate) fn find(&self, world: &World, all: &[Entity]) -> Option<Entity> {
        match self {
            Self::Number(number) => all.get(usize::try_from(*number).ok()?).copied(),
            Self::Name(name) => {
                let name_of = |ship| Cockpit { world, ship }.name(ship);
                let mut all = all.iter().copied();
                all.find(|&thing| name_of(thing).eq_ignore_ascii_case(name))
            }
        }
    }
}

pub(crate) fn bodies(world: &World) -> Vec<Entity> {
    let sky = world.get_resource::<Sky>();
    sky.map_or_else(Vec::new, |sky| sky.entities().to_vec())
}

/// The bodies, and after them the ships. C++: `PlanetarySystem::bodies`.
fn objects(world: &World) -> Vec<Entity> {
    let mut all = bodies(world);
    all.extend(ships_of(world));
    all
}
// ANCHOR_END: find

/// The kinds of objects. C++: `OBJTP_STAR` and the others.
fn kind(world: &World, thing: Entity) -> u8 {
    let Ok(thing) = world.get_entity(thing) else {
        return 0;
    };
    match thing.get::<Celestial>() {
        Some(Celestial(0)) => 3,
        Some(_) => 4,
        None if thing.contains::<Ship>() => 10,
        None if thing.contains::<SurfaceBase>() => 20,
        None => 0,
    }
}

// ANCHOR: frame
/// The axes of a ship or of a body, as seen in the global frame.
fn frame(it: Cockpit) -> Option<Frame> {
    let own = it.world.get::<Attitude>(it.ship);
    let own = own.map(|attitude| attitude.0.attitude);
    Some(Frame {
        origin: it.place(it.ship)?,
        rotation: own.or_else(|| body_attitude(it, it.ship))?,
    })
}

/// A place on a body, as a table with `lng`, `lat` and `rad`.
pub(crate) fn place_table(lua: &Lua, place: Place) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    table.set("lng", place.longitude)?;
    table.set("lat", place.latitude)?;
    table.set("rad", place.radius)?;
    Ok(table)
}

fn place_in(table: &Table) -> mlua::Result<Place> {
    Ok(Place {
        longitude: table.get("lng")?,
        latitude: table.get("lat")?,
        radius: table.get::<Option<f64>>("rad")?.unwrap_or(1.0),
    })
}
// ANCHOR_END: frame

/// How a body turns.
fn spin(it: Cockpit<'_>) -> Option<&Spin> {
    it.world.get::<Rotation>(it.ship).map(|spin| &spin.0)
}

/// A question about a body with a number as the answer.
type Question = fn(Cockpit) -> Option<f64>;

const NUMBERS: [(&str, Question); 4] = [
    ("get_planetperiod", |it| Some(spin(it)?.period)),
    ("get_planetobliquity", |it| {
        Some(spin(it)?.equator_at(it.clock().date()).obliquity)
    }),
    ("get_planettheta", |it| {
        Some(spin(it)?.equator_at(it.clock().date()).node)
    }),
    ("get_planetcurrentrotation", |it| {
        Some(spin(it)?.angle_at(it.clock().date()))
    }),
];

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    find(oapi)?;
    coordinates(oapi)?;
    motions(oapi)?;
    for (name, question) in NUMBERS {
        oapi.add(name, move |lua, body: Handle| ask(lua, body, question))?;
    }
    oapi.add("get_planetobliquitymatrix", |lua, body: Handle| {
        ask(lua, body, |it| {
            let equator = spin(it)?.equator_at(it.clock().date());
            Some(Matrix::from(equator.rotation()))
        })
    })?;
    air(oapi)?;
    ground(oapi)
}

fn find(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("get_objhandle", |lua, which: Which| {
        let found = with_world(lua, |world| which.find(world, &objects(world)))?;
        handle_in(lua, found)
    })?;
    oapi.add("get_objcount", |lua, ()| {
        with_world(lua, |world| objects(world).len())
    })?;
    oapi.add("get_objname", |lua, thing: Handle| {
        ask(lua, thing, |it| it.name(it.ship).to_owned())
    })?;
    oapi.add("get_objecttype", |lua, thing: Handle| {
        let thing = Entity::try_from(thing).ok();
        with_world(lua, |world| thing.map_or(0, |thing| kind(world, thing)))
    })?;
    oapi.add("get_gbody", |lua, which: Which| {
        let found = with_world(lua, |world| which.find(world, &bodies(world)))?;
        handle_in(lua, found)
    })?;
    oapi.add("get_gbodycount", |lua, ()| {
        with_world(lua, |world| bodies(world).len())
    })?;
    oapi.add("get_gbodyparent", |lua, body: Handle| {
        let parent = ask(lua, body, |it| it.center(it.ship))?;
        handle_in(lua, parent)
    })?;
    Ok(())
}

// ANCHOR: coordinates
fn coordinates(oapi: &Functions) -> mlua::Result<()> {
    let from_global = |lua: &Lua, thing: Handle, point: Vector| {
        ask(lua, thing, |it| Some(frame(it)?.point_from_parent(point.0)))
    };
    oapi.add(
        "global_to_local",
        move |lua, (thing, point): (Handle, Vector)| {
            Ok(from_global(lua, thing, point)?.map(Vector))
        },
    )?;
    oapi.add(
        "global_to_equ",
        move |lua, (thing, point): (Handle, Vector)| {
            let local = from_global(lua, thing, point)?;
            local
                .map(|local| place_table(lua, local.into()))
                .transpose()
        },
    )?;
    oapi.add("local_to_equ", |lua, (_, point): (Handle, Vector)| {
        place_table(lua, point.0.into())
    })?;
    oapi.add("equ_to_global", |lua, (thing, place): (Handle, Table)| {
        let local = DVec3::from(place_in(&place)?);
        ask(lua, thing, |it| {
            Some(Vector(frame(it)?.point_to_parent(local)))
        })
    })?;
    oapi.add("orthodome", |_, (here, there): (Table, Table)| {
        Ok(place_in(&here)?.course_to(place_in(&there)?).angle)
    })?;
    oapi.add("get_rotationmatrix", |lua, thing: Handle| {
        ask(lua, thing, |it| Some(Matrix::from(frame(it)?.rotation)))
    })?;
    Ok(())
}
// ANCHOR_END: coordinates

fn motions(oapi: &Functions) -> mlua::Result<()> {
    /// An object, and another one from which it is seen. If there is only one, it is the
    /// second, and the first is the ship of the pilot.
    fn pair(lua: &Lua, both: Variadic<Handle>) -> mlua::Result<[Handle; 2]> {
        match both[..] {
            [from] => Ok([focus(lua)?.into(), from]),
            [thing, from, ..] => Ok([thing, from]),
            [] => Err(Error::runtime("a handle is missing")),
        }
    }
    oapi.add("get_globalpos", |lua, thing: Option<Handle>| {
        let thing = thing.map_or_else(|| focus(lua).map(Handle::from), Ok)?;
        ask(lua, thing, |it| it.place(it.ship).map(Vector))
    })?;
    oapi.add("get_globalvel", |lua, thing: Option<Handle>| {
        let thing = thing.map_or_else(|| focus(lua).map(Handle::from), Ok)?;
        ask(lua, thing, |it| velocity(it).map(Vector))
    })?;
    oapi.add("get_relativepos", |lua, both: Variadic<Handle>| {
        let [thing, from] = pair(lua, both)?;
        let from = from.try_into()?;
        ask(lua, thing, |it| {
            Some(Vector(it.motion(it.ship, from)?.position))
        })
    })?;
    oapi.add("get_relativevel", |lua, both: Variadic<Handle>| {
        let [thing, from] = pair(lua, both)?;
        let from = from.try_into()?;
        ask(lua, thing, |it| {
            Some(Vector(it.motion(it.ship, from)?.velocity))
        })
    })?;
    Ok(())
}

pub(crate) fn velocity(it: Cockpit) -> Option<DVec3> {
    it.world
        .get::<orbiter_sim::State>(it.ship)
        .map(|state| state.velocity)
}

// ANCHOR: air
/// The air of a body at a place.
fn air_at(it: Cockpit, altitude: f64, place: [f64; 2]) -> Option<Air> {
    let Envelope(air) = it.world.get(it.ship)?;
    let sun = *bodies(it.world).first()?;
    let to_sun = it.motion(sun, it.ship)?.position;
    let zenith = Place::from(body_attitude(it, it.ship)?.inverse() * to_sun);
    let daylight = Daylight {
        date: it.clock().date(),
        sun: [zenith.longitude, zenith.latitude],
    };
    air.at(altitude, place, &daylight)
}

/// A table with the temperature, the pressure and the density of the air.
pub(super) fn air_table(lua: &Lua, air: Option<Air>) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    table.set("T", air.map_or(0.0, |air| air.temperature))?;
    table.set("p", air.map_or(0.0, |air| air.pressure))?;
    table.set("rho", air.map_or(0.0, |air| air.density))?;
    Ok(table)
}

fn air(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("planet_hasatmosphere", |lua, body: Handle| {
        ask(lua, body, |it| it.world.get::<Envelope>(it.ship).is_some())
    })?;
    oapi.add(
        "get_planetatmparams",
        |lua, (body, height, east, north): (Handle, f64, Option<f64>, Option<f64>)| {
            let air = ask(lua, body, |it| match east {
                Some(longitude) => {
                    air_at(it, height, [longitude, north.unwrap_or(0.0)])
                }
                // With one number, this is the distance from the center.
                None => air_at(it, height - it.radius(it.ship)?, [0.0; 2]),
            })?;
            air_table(lua, air)
        },
    )?;
    oapi.add("get_planetatmconstants", |lua, body: Handle| {
        let facts = ask(lua, body, |it| {
            let Envelope(air) = it.world.get(it.ship)?;
            Some((*air, it.radius(it.ship)?, it.mu(it.ship)?))
        })?;
        let Some((air, radius, mu)) = facts else {
            return Ok(None);
        };
        let ground = air.on_the_ground();
        let table = lua.create_table()?;
        table.set("p0", ground.pressure)?;
        table.set("rho0", ground.density)?;
        table.set("R", air.gas_constant)?;
        table.set("gamma", air.gamma)?;
        table.set("C", ground.density / ground.pressure * mu / radius.powi(2))?;
        table.set("altlimit", air.limit)?;
        table.set("radlimit", radius + air.limit)?;
        Ok(Some(table))
    })?;
    Ok(())
}
// ANCHOR_END: air

// ANCHOR: ground
fn ground(oapi: &Functions) -> mlua::Result<()> {
    oapi.add(
        "get_groundvector",
        |lua, (body, longitude, latitude, axes): (Handle, f64, f64, i64)| {
            ask(lua, body, |it| {
                let place = Place {
                    longitude,
                    latitude,
                    radius: it.radius(it.ship)?,
                };
                let velocity = spin(it)?.velocity_of_ground(place.into());
                // Only the frames 2 and 3 have a meaning here.
                Some(Vector(match axes {
                    2 => velocity,
                    3 => body_attitude(it, it.ship)? * velocity + self::velocity(it)?,
                    _ => DVec3::ZERO,
                }))
            })
        },
    )?;
    // There is no wind yet.
    oapi.add("get_windvector", |_, _: MultiValue| {
        Ok((Vector(DVec3::ZERO), 0.0))
    })?;
    oapi.add(
        "surface_elevation",
        |lua, arguments: (Handle, f64, f64, Value, Value, Option<bool>)| {
            let (body, longitude, latitude, _, _, wants_normal) = arguments;
            let (height, normal) = ask(lua, body, |it| {
                let place = Place {
                    longitude,
                    latitude,
                    radius: it.radius(it.ship).unwrap_or(0.0),
                };
                let relief = it.world.get::<Terrain>(it.ship);
                let ground = relief.map(|relief| relief.0.ground(place, 0.0));
                ground.map_or((0.0, DVec3::Y), |it| (it.elevation, it.normal))
            })?;
            let normal = wants_normal.unwrap_or(false).then_some(Vector(normal));
            Ok((height, normal))
        },
    )?;
    Ok(())
}
// ANCHOR_END: ground
