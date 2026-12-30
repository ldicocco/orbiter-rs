//! What a script can ask about a ship with one word, such as `v:get_altitude()`.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp,
//!   Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::Entity;
use mlua::IntoLua;
use orbiter_core::aerodynamics::Stream;
use orbiter_core::attitude::angles;
use orbiter_core::elements::Orbit;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::surroundings::Surroundings;
use orbiter_sim::Clock;
use orbiter_sim::celestials::Rotation;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::engines::parts_with;
use orbiter_sim::feet::Footing;
use orbiter_sim::forces::Forces;
use orbiter_sim::ground::Landed;
use orbiter_sim::turning::{Attitude, Rigid};
use orbiter_sim::vessels::{Hull, Tank};

use crate::asking::{Ship, ask, or_focus};
use crate::functions::Functions;
use crate::values::{Handle, Vector};

// ANCHOR: question
/// A question about a ship. If it has no such thing, the answer is `None`, and in Lua `nil`.
type Question<T> = fn(Cockpit) -> Option<T>;

/// Who has a function for a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    /// Every ship: `v:get_mass()`.
    Ship,
    /// The table `oapi`, where a handle says which ship is meant: `oapi.get_heading(h)`.
    /// Without a handle it is that of the pilot.
    Oapi,
    /// Both.
    Both,
}

/// The questions whose answer is a number.
const NUMBERS: &[(At, &str, Question<f64>)] = &[
    (At::Both, "get_mass", |it| it.mass(it.ship)),
    (At::Both, "get_size", size),
    (At::Both, "get_emptymass", |it| Some(hull(it)?.empty_mass)),
    (At::Ship, "get_totalpropellantmass", |it| {
        Some(tanks(it, |tank| tank.contents))
    }),
    (At::Oapi, "get_fuelmass", |it| {
        Some(tanks(it, |tank| tank.contents))
    }),
    (At::Oapi, "get_maxfuelmass", |it| {
        Some(tanks(it, |tank| tank.capacity))
    }),
    (At::Both, "get_pitch", |it| Some(nearby(it)?.angles.pitch)),
    (At::Both, "get_bank", |it| Some(nearby(it)?.angles.bank)),
    (At::Ship, "get_yaw", |it| Some(nearby(it)?.angles.heading)),
    (At::Oapi, "get_heading", |it| {
        Some(nearby(it)?.angles.heading)
    }),
    (At::Both, "get_groundspeed", |it| Some(nearby(it)?.speed())),
    (At::Both, "get_airspeed", |it| Some(nearby(it)?.speed())),
    (At::Ship, "get_aoa", |it| {
        Some(stream(it)?.shown_angle_of_attack())
    }),
    (At::Ship, "get_slipangle", |it| {
        Some(stream(it)?.angle_of_slip())
    }),
    (At::Ship, "get_machnumber", |it| Some(stream(it)?.mach)),
    (At::Ship, "get_dynpressure", |it| {
        Some(stream(it)?.dynamic_pressure())
    }),
    (At::Ship, "get_atmtemperature", |it| {
        Some(nearby(it)?.air.map_or(0.0, |air| air.temperature))
    }),
    (At::Ship, "get_atmdensity", |it| {
        Some(nearby(it)?.air.map_or(0.0, |air| air.density))
    }),
    (At::Ship, "get_atmpressure", |it| {
        Some(nearby(it)?.pressure())
    }),
    (At::Ship, "get_surfaceelevation", |it| {
        Some(nearby(it)?.ground.elevation)
    }),
    (At::Ship, "get_lift", |it| Some(forces(it)?.lift.length())),
    (At::Ship, "get_drag", |it| Some(forces(it)?.drag.length())),
    (At::Ship, "get_gravitygradientdamping", |it| {
        Some(it.world.get::<Rigid>(it.ship)?.0.damping)
    }),
];
// ANCHOR_END: question

/// The questions whose answer is a vector.
const VECTORS: &[(At, &str, Question<DVec3>)] = &[
    (At::Ship, "get_angvel", |it| Some(attitude(it)?.0.spin)),
    (At::Ship, "get_pmi", |it| {
        Some(it.world.get::<Rigid>(it.ship)?.0.inertia)
    }),
    (At::Ship, "get_shipairspeedvector", |it| {
        Some(stream(it)?.velocity)
    }),
    (At::Oapi, "get_shipairspeedvector", |it| {
        Some(stream(it)?.velocity)
    }),
    (At::Ship, "get_horizonairspeedvector", |it| {
        Some(nearby(it)?.velocity)
    }),
    (At::Ship, "get_surfacenormal", |it| {
        Some(nearby(it)?.ground.normal)
    }),
    (At::Ship, "get_weightvector", |it| Some(forces(it)?.weight)),
    (At::Ship, "get_thrustvector", |it| Some(forces(it)?.thrust)),
    (At::Ship, "get_liftvector", |it| Some(forces(it)?.lift)),
    (At::Ship, "get_dragvector", |it| Some(forces(it)?.drag)),
    (At::Ship, "get_forcevector", |it| Some(forces(it)?.sum())),
    (At::Ship, "get_torquevector", |it| Some(forces(it)?.torque)),
    (At::Ship, "get_angularmoment", |it| Some(forces(it)?.torque)),
    (At::Ship, "get_linearmoment", |it| Some(forces(it)?.sum())),
    (At::Ship, "get_angularacc", |it| {
        let body = it.world.get::<Rigid>(it.ship)?.0;
        let torque = forces(it)?.torque / it.mass(it.ship)?;
        Some(body.angular_acceleration(torque, attitude(it)?.0.spin))
    }),
    (At::Ship, "get_globalorientation", |it| {
        Some(angles(attitude(it)?.0.attitude))
    }),
    (At::Ship, "get_cameraoffset", |it| Some(hull(it)?.seat)),
    (At::Ship, "get_progradedir", |it| {
        let motion = it.motion(it.ship, it.center(it.ship)?)?;
        let ahead = attitude(it)?.0.attitude.inverse() * motion.velocity;
        Some(ahead.normalize_or_zero())
    }),
];

/// The questions whose answer is another object.
const OBJECTS: &[(At, &str, Question<Entity>)] = &[
    (At::Ship, "get_handle", |it| Some(it.ship)),
    (At::Ship, "get_gravityref", |it| it.center(it.ship)),
    (At::Ship, "get_surfaceref", |it| {
        nearby(it).and_then(|_| it.center(it.ship))
    }),
    (At::Ship, "get_atmref", |it| {
        nearby(it)?.air.and_then(|_| it.center(it.ship))
    }),
    (At::Ship, "is_landed", |it| {
        it.world
            .get::<Landed>(it.ship)
            .and_then(|_| it.center(it.ship))
    }),
];

/// The questions with a yes or a no.
const FLAGS: &[(At, &str, Question<bool>)] = &[
    (At::Ship, "get_groundcontact", |it| {
        let footing = it.world.get::<Footing>(it.ship);
        let is_parked = it.world.get::<Landed>(it.ship).is_some();
        Some(is_parked || footing.is_some_and(|footing| footing.touches))
    }),
    (At::Ship, "is_orbitstabilised", |_| Some(false)),
];

// ANCHOR: register
/// Makes a function of every question.
pub(crate) fn add(ship: &Functions, oapi: &Functions) -> mlua::Result<()> {
    register(NUMBERS, |number| number, ship, oapi)?;
    register(VECTORS, Vector, ship, oapi)?;
    register(OBJECTS, Handle::from, ship, oapi)?;
    register(FLAGS, |flag| flag, ship, oapi)
}

fn register<T: 'static, R: IntoLua + 'static>(
    questions: &[(At, &str, Question<T>)],
    pack: fn(T) -> R,
    ship: &Functions,
    oapi: &Functions,
) -> mlua::Result<()> {
    for &(at, name, question) in questions {
        if at != At::Oapi {
            ship.add(name, move |lua, ship: Ship| {
                ask(lua, ship, |it| question(it).map(pack))
            })?;
        }
        if at != At::Ship {
            oapi.add(name, move |lua, ship: Option<Handle>| {
                ask(lua, or_focus(lua, ship)?, |it| question(it).map(pack))
            })?;
        }
    }
    Ok(())
}
// ANCHOR_END: register

pub(crate) fn nearby(it: Cockpit<'_>) -> Option<&Surroundings> {
    it.nearby()
}

fn stream(it: Cockpit) -> Option<Stream> {
    Some(nearby(it)?.stream)
}

fn hull(it: Cockpit<'_>) -> Option<&Hull> {
    it.world.get(it.ship)
}

pub(crate) fn attitude(it: Cockpit<'_>) -> Option<&Attitude> {
    it.world.get(it.ship)
}

fn forces(it: Cockpit) -> Option<Forces> {
    Forces::on(it.world, it.ship)
}

/// The radius of a body, or the size of a ship. C++: `Body::Size`.
fn size(it: Cockpit) -> Option<f64> {
    let ship = hull(it).map(|hull| hull.size);
    ship.or_else(|| it.radius(it.ship))
}

fn tanks(it: Cockpit, measure: fn(&Tank) -> f64) -> f64 {
    let tanks = parts_with::<Tank>(it.world, it.ship).into_iter();
    tanks
        .filter_map(|tank| it.world.get(tank))
        .map(measure)
        .sum()
}

// ANCHOR: velocity
/// The axes in which a function shall give a vector. C++: `REFFRAME`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Axes {
    /// Those of the ecliptic.
    Global,
    /// Those of the ship.
    Ship,
    /// Those of the body below, which turn with it.
    Body,
    /// To the east, up, and to the north.
    Horizon,
}

impl Axes {
    /// The axes with this number.
    pub(crate) fn new(number: i64) -> mlua::Result<Self> {
        let all = [Self::Global, Self::Ship, Self::Body, Self::Horizon];
        let axes = usize::try_from(number).ok();
        axes.and_then(|number| all.get(number).copied())
            .ok_or_else(|| {
                mlua::Error::runtime("there are only the frames of REFFRAME")
            })
    }

    /// The velocity of a ship over the ground, and as long as there is no wind, also
    /// through the air. C++: `oapiGetAirspeedVector`.
    pub(crate) fn velocity(self, it: Cockpit) -> Option<DVec3> {
        let around = nearby(it)?;
        Some(match self {
            Self::Horizon => around.velocity,
            Self::Ship => around.stream.velocity,
            Self::Global => attitude(it)?.0.attitude * around.stream.velocity,
            Self::Body => {
                let global = Self::Global.velocity(it)?;
                body_attitude(it, it.center(it.ship)?)?.inverse() * global
            }
        })
    }
}
// ANCHOR_END: velocity

/// How a body points at the moment.
pub(crate) fn body_attitude(it: Cockpit, body: Entity) -> Option<DQuat> {
    let Rotation(spin) = it.world.get(body)?;
    Some(spin.attitude_at(it.world.resource::<Clock>().date()))
}

/// The orbit of a ship around a body, in the axes of the ecliptic, with the present as
/// the beginning of its time. C++: `VESSEL::GetElements`.
pub(crate) fn orbit(it: Cockpit, body: Entity) -> Option<Orbit> {
    // A ship has a mass, too, but nobody goes around it.
    it.radius(body)?;
    Some(Orbit::from_state(it.course(it.ship, body)?, it.mu(body)?))
}
