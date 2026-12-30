//! A ship while a script describes it: `vi:create_thruster{...}`.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp,
//!   Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp
//!
//! The original changes the ship with every call. Here all calls together make a
//! [`Design`], and the ship is built from it, like every other one.

use mlua::{Error, FromLua, Function, Lua, MultiValue, Table, Value, Variadic};
use orbiter_core::aerodynamics::{
    Airfoil, Airframe, Coefficients, ControlSurface, Lift, Tunnel,
};
use orbiter_core::animation::{Animation, Motion, MovingPart};
use orbiter_core::engine::Engine;
use orbiter_core::exhaust::{Flame, Jet, Puffs, Scale};
use orbiter_core::glam::DVec3;
use orbiter_core::vessel::{
    Attachment, Design, Group, Port, TankDesign, ThrusterDesign,
};

use crate::asking::Ship;
use crate::functions::Functions;
use crate::values::{Handle, Kind, Vector, expected, number};
use crate::vessel::air::{control, gear_of, points_in};
use crate::vessel::parts::kind_of;

// ANCHOR: draft
/// Everything that a script has said about its ship until now.
#[derive(Default)]
pub(crate) struct Draft {
    design: Design,
    wings: Vec<Wing>,
    /// How much is in each tank at the beginning, if it is not full.
    contents: Vec<Option<f64>>,
}

/// An airfoil, and the function that knows what it does in the air.
struct Wing {
    lift: Lift,
    place: DVec3,
    chord: f64,
    area: f64,
    answer: Function,
}

/// The motions that a script has thought of, for all animations. A script can have them
/// before it has a ship. C++: `MGROUP_TRANSFORM`.
#[derive(Default)]
struct Motions(Vec<(usize, Vec<usize>, Motion)>);

/// Does something with the draft.
fn draw<R>(lua: &Lua, act: impl FnOnce(&mut Draft) -> R) -> mlua::Result<R> {
    let draft = lua.app_data_mut::<Draft>();
    let mut draft =
        draft.ok_or_else(|| Error::runtime("no script describes a ship"))?;
    Ok(act(&mut draft))
}

/// Adds something to a list, and makes a handle of its place there.
fn push<T>(list: &mut Vec<T>, kind: Kind, new: T) -> Handle {
    list.push(new);
    Handle::numbered(kind, list.len() - 1)
}

/// The place of something in a list of the draft.
fn place_in(handle: Handle, kind: Kind, count: usize) -> mlua::Result<usize> {
    let number = handle.number(kind).filter(|number| *number < count);
    number.ok_or_else(|| Error::runtime("this handle belongs to something else"))
}
// ANCHOR_END: draft

// ANCHOR: finish
/// How a wing answers in a tunnel. The Reynolds number is that of a glider which lands.
// DIVERGES: the original asks the function in every step, with the true Reynolds number.
fn measure(ship: Handle, wing: &Function) -> mlua::Result<Tunnel> {
    const REYNOLDS: f64 = 1e7;
    Tunnel::measure(|angle, mach| {
        let answer = wing.call::<(f64, f64, f64)>((ship, angle, mach, REYNOLDS))?;
        let (lift, moment, drag) = answer;
        Ok(Coefficients { lift, drag, moment })
    })
}

/// Lets a script describe a ship from now on.
pub(crate) fn begin(lua: &Lua) {
    lua.set_app_data(Draft::default());
}

/// Whether a script describes a ship at the moment.
pub(crate) fn is_open(lua: &Lua) -> bool {
    lua.app_data_ref::<Draft>().is_some()
}

/// Takes the draft away from the script. The result are the design, and how much is in
/// each tank at the beginning.
pub(crate) fn finish(
    lua: &Lua,
    ship: Handle,
) -> mlua::Result<(Design, Vec<Option<f64>>)> {
    let Draft {
        mut design,
        wings,
        contents,
    } = lua.remove_app_data::<Draft>().unwrap_or_default();
    for wing in wings {
        design.airframe.airfoils.push(Airfoil {
            lift: wing.lift,
            place: wing.place,
            chord: wing.chord,
            area: wing.area,
            profile: measure(ship, &wing.answer)?.into(),
        });
    }
    Ok((design, contents))
}
// ANCHOR_END: finish

/// Something about the body of a ship that is a number or a vector.
type Trait<T> = fn(&mut Design, T);

/// The functions that change one number.
const NUMBERS: &[(&str, Trait<f64>)] = &[
    ("set_size", |ship, size| ship.size = size),
    ("set_emptymass", |ship, mass| ship.empty_mass = mass),
    ("set_gravitygradientdamping", |ship, damping| {
        ship.damping = damping
    }),
];

/// The functions that change one vector.
const VECTORS: &[(&str, Trait<DVec3>)] = &[
    ("set_pmi", |ship, inertia| ship.inertia = Some(inertia)),
    ("set_cameraoffset", |ship, place| ship.camera = place),
    ("set_crosssections", |ship, areas| {
        ship.airframe.cross_sections = areas
    }),
    ("set_rotdrag", |ship, drag| {
        ship.airframe.turning_drag = drag
    }),
    ("set_cw", |ship, coefficients| {
        ship.airframe.blunt = Some(coefficients)
    }),
];

/// Adds everything that a script can say about a ship before there is one.
pub(crate) fn add(ship: &Functions, oapi: &Functions) -> mlua::Result<()> {
    for &(name, set) in NUMBERS {
        ship.add(name, move |lua, (_, value): (Ship, f64)| {
            draw(lua, |draft| set(&mut draft.design, value))
        })?;
    }
    for &(name, set) in VECTORS {
        ship.add(name, move |lua, (_, value): (Ship, Vector)| {
            draw(lua, |draft| set(&mut draft.design, value.0))
        })?;
    }
    ship.add("set_enablefocus", |lua, (_, has_pilot): (Ship, bool)| {
        draw(lua, |draft| draft.design.has_pilot = has_pilot)
    })?;
    ship.add("set_touchdownpoints", |lua, mut values: MultiValue| {
        values.pop_front();
        let mass = draw(lua, |draft| draft.design.empty_mass)?;
        let gear = gear_of(&points_in(lua, values, mass)?)?;
        draw(lua, |draft| draft.design.gear = gear)
    })?;
    engines(ship)?;
    fire(ship)?;
    places(ship)?;
    radios(ship)?;
    wings(ship)?;
    looks(ship, oapi)
}

// ANCHOR: engines
/// A field of a table that can be missing.
fn field(table: &Table, name: &str, usual: f64) -> mlua::Result<f64> {
    Ok(table.get::<Option<f64>>(name)?.unwrap_or(usual))
}

fn engines(ship: &Functions) -> mlua::Result<()> {
    type Tank = (Ship, Option<f64>, Option<f64>, Option<f64>);
    ship.add("create_propellantresource", |lua, tank: Tank| {
        let (_, capacity, contents, efficiency) = tank;
        draw(lua, |draft| {
            draft.contents.push(contents.filter(|mass| *mass >= 0.0));
            let tank = TankDesign {
                capacity: capacity.unwrap_or(1.0),
                efficiency: efficiency.unwrap_or(1.0),
            };
            push(&mut draft.design.tanks, Kind::Tank, tank)
        })
    })?;
    ship.add("create_thruster", |lua, (_, table): (Ship, Table)| {
        let [Vector(place), Vector(direction)] = [table.get("pos")?, table.get("dir")?];
        // The speed of the exhaust in vacuum, and in air of a pressure.
        let vacuum = field(&table, "isp0", 0.0)?;
        let vacuum = if vacuum > 0.0 { vacuum } else { 5e4 };
        let in_air = field(&table, "ispr", 0.0)?;
        let loss = (vacuum - in_air) / (field(&table, "pr", 101.4e3)? * vacuum);
        let engine = Engine {
            place,
            direction: direction.normalize_or_zero(),
            thrust: table.get("maxth0")?,
            exhaust_speed: vacuum,
            loss_in_air: if in_air > 0.0 { loss } else { 0.0 },
        };
        let tank: Option<Handle> = table.get("hprop")?;
        draw(lua, |draft| {
            let design = &mut draft.design;
            let tanks = design.tanks.len();
            let tank = tank.map(|tank| place_in(tank, Kind::Tank, tanks));
            let tank = tank.transpose()?;
            let engine = ThrusterDesign { engine, tank };
            Ok(push(&mut design.thrusters, Kind::Engine, engine))
        })?
    })?;
    type Members = (Ship, Vec<Handle>, Option<Value>);
    ship.add(
        "create_thrustergroup",
        |lua, (_, engines, kind): Members| {
            let kind = kind.map(|kind| kind_of(lua, &kind)).transpose()?;
            draw(lua, |draft| {
                let design = &mut draft.design;
                let count = design.thrusters.len();
                let members = engines.into_iter();
                let members = members.map(|it| place_in(it, Kind::Engine, count));
                let members = members.collect::<mlua::Result<_>>()?;
                // Groups without a purpose of their own get numbers.
                let own = design.groups.iter();
                let own = own
                    .filter(|(kind, _)| matches!(kind, Group::Own(_)))
                    .count();
                let own = u8::try_from(own + 1).unwrap_or(u8::MAX);
                let kind = kind.unwrap_or(Group::Own(own));
                let old = design.groups.iter().position(|(other, _)| *other == kind);
                let Some(old) = old else {
                    return Ok(push(&mut design.groups, Kind::Group, (kind, members)));
                };
                design.groups[old].1 = members;
                Ok(Handle::numbered(Kind::Group, old))
            })?
        },
    )?;
    Ok(())
}
// ANCHOR_END: engines

/// Where the fire of an engine begins, and to where it goes: an engine pushes the ship the
/// other way.
fn behind(
    draft: &Draft,
    engine: Handle,
    by: f64,
) -> mlua::Result<(usize, DVec3, DVec3)> {
    let engines = &draft.design.thrusters;
    let number = place_in(engine, Kind::Engine, engines.len())?;
    let Engine {
        place, direction, ..
    } = engines[number].engine;
    Ok((number, place - direction * by, -direction))
}

/// What the puffs are like. C++: `PARTICLESTREAMSPEC`.
fn puffs(table: &Table) -> mlua::Result<Puffs> {
    let kind = |name| table.get::<Option<u32>>(name);
    let field = |name, usual| field(table, name, usual);
    let level = [field("lmin", 0.0)?, field("lmax", 1.0)?];
    let air = [field("amin", 0.0)?, field("amax", 1.0)?];
    Ok(Puffs {
        size: field("srcsize", 1.0)?,
        rate: field("srcrate", 1.0)?,
        speed: field("v0", 0.0)?,
        spread: field("srcspread", 0.0)?,
        life: field("lifetime", 10.0)?,
        growth: field("growthrate", 0.0)?,
        slowdown: field("atmslowdown", 0.0)?,
        // `PARTICLE.EMISSIVE` is 0.
        glows: kind("ltype")? == Some(0),
        by_level: match kind("levelmap")? {
            Some(0) => Scale::Flat,
            None | Some(1) => Scale::Linear([0.0, 1.0]),
            Some(2) => Scale::Root([0.0, 1.0]),
            Some(3) => Scale::Linear(level),
            Some(_) => Scale::Root(level),
        },
        by_air: match kind("atmsmap")? {
            Some(1) => Scale::Linear(air),
            Some(2) => Scale::Logarithm(air),
            _ => Scale::Flat,
        },
    })
}

// ANCHOR: fire
fn fire(ship: &Functions) -> mlua::Result<()> {
    // `add_exhaust(engine, length, width)`, and then a place and a direction, or how far
    // behind the engine it begins.
    type Exhaust = (Ship, Handle, f64, f64, Variadic<Value>);
    ship.add(
        "add_exhaust",
        |lua, (_, engine, length, width, more): Exhaust| {
            let offset = more.first().and_then(number).unwrap_or(0.0);
            let own = match more.as_slice() {
                [place @ Value::Table(_), direction, ..] => {
                    let [place, direction] = [place, direction]
                        .map(|value| Vector::from_lua(value.clone(), lua));
                    Some((place?.0, direction?.0))
                }
                _ => None,
            };
            draw(lua, |draft| {
                let (thruster, place, direction) = behind(draft, engine, offset)?;
                let (place, direction) = own.unwrap_or((place, direction));
                let flames = &mut draft.design.flames;
                flames.push(Flame {
                    thruster,
                    place,
                    direction,
                    length,
                    width,
                    flicker: 0.0,
                });
                Ok(flames.len() - 1)
            })?
        },
    )?;
    ship.add(
        "add_exhauststream",
        |lua, (_, engine, one, other): (Ship, Handle, Table, Option<Table>)| {
            // The place can be missing.
            let (own, table) = match other {
                Some(table) => (Some(Vector::from_lua(Value::Table(one), lua)?), table),
                None => (None, one),
            };
            let puffs = puffs(&table)?;
            draw(lua, |draft| {
                let (thruster, place, direction) = behind(draft, engine, 0.0)?;
                let jets = &mut draft.design.jets;
                jets.push(Jet {
                    thruster,
                    place: own.map_or(place, |own| own.0),
                    direction,
                    puffs,
                });
                Ok(jets.len() - 1)
            })?
        },
    )?;
    Ok(())
}
// ANCHOR_END: fire

/// A docking port that sends nothing.
fn port(Vector(place): Vector, Vector(direction): Vector, Vector(up): Vector) -> Port {
    Port {
        place,
        direction,
        up,
        channel: None,
    }
}

fn places(ship: &Functions) -> mlua::Result<()> {
    type Spot = (Ship, Vector, Vector, Vector);
    ship.add("create_dock", |lua, (_, place, direction, up): Spot| {
        let port = port(place, direction, up);
        draw(lua, |draft| push(&mut draft.design.ports, Kind::Port, port))
    })?;
    // Without a handle, this is about the first port, which can be new.
    ship.add("set_dockparams", |lua, mut values: MultiValue| {
        values.pop_front();
        let handle = values.front().map(Handle::from_value);
        let handle = handle.and_then(Result::ok);
        if handle.is_some() {
            values.pop_front();
        }
        let (place, direction, up) = mlua::FromLuaMulti::from_lua_multi(values, lua)?;
        let new = port(place, direction, up);
        draw(lua, |draft| {
            let ports = &mut draft.design.ports;
            let count = ports.len();
            let number = handle.map(|port| place_in(port, Kind::Port, count));
            match ports.get_mut(number.transpose()?.unwrap_or(0)) {
                Some(old) => *old = new,
                None => ports.push(new),
            }
            Ok(())
        })?
    })?;
    type Hook = (Ship, bool, Vector, Vector, Vector, String, Option<bool>);
    ship.add("create_attachment", |lua, hook: Hook| {
        let (_, to_parent, place, direction, up, name, is_loose) = hook;
        let new = Attachment {
            to_parent,
            place: place.0,
            direction: direction.0,
            up: up.0,
            name,
            is_loose: is_loose.unwrap_or(false),
            part: None,
        };
        draw(lua, |draft| {
            push(&mut draft.design.attachments, Kind::Attachment, new)
        })
    })?;
    Ok(())
}

/// The channel with which every radio begins.
const FIRST_CHANNEL: u32 = 0;

fn radios(ship: &Functions) -> mlua::Result<()> {
    ship.add("init_navradios", |lua, (_, count): (Ship, usize)| {
        draw(lua, |draft| draft.design.receivers = count.min(16))
    })?;
    ship.add("enable_transponder", |lua, (_, is_on): (Ship, bool)| {
        draw(lua, |draft| {
            let old = draft.design.transponder.unwrap_or(FIRST_CHANNEL);
            draft.design.transponder = is_on.then_some(old);
        })
    })?;
    ship.add(
        "set_transponderchannel",
        |lua, (_, channel): (Ship, u32)| {
            draw(lua, |draft| {
                if let Some(transponder) = &mut draft.design.transponder {
                    *transponder = channel;
                }
            })
        },
    )?;
    ship.add(
        "enable_ids",
        |lua, (_, port, is_on): (Ship, Handle, bool)| {
            change_port(lua, port, |port| {
                let old = port.channel.unwrap_or(FIRST_CHANNEL);
                port.channel = is_on.then_some(old);
            })
        },
    )?;
    ship.add(
        "set_idschannel",
        |lua, (_, port, channel): (Ship, Handle, u32)| {
            change_port(lua, port, |port| {
                port.channel = port.channel.map(|_| channel);
            })
        },
    )?;
    Ok(())
}

fn change_port(
    lua: &Lua,
    port: Handle,
    act: impl FnOnce(&mut Port),
) -> mlua::Result<()> {
    draw(lua, |draft| {
        let ports = &mut draft.design.ports;
        let number = place_in(port, Kind::Port, ports.len())?;
        act(&mut ports[number]);
        Ok(())
    })?
}

// ANCHOR: wings
/// The function that a script means, with its name or as itself.
fn function(lua: &Lua, value: Value) -> mlua::Result<Function> {
    match value {
        Value::Function(function) => Ok(function),
        Value::String(name) => {
            let global: Value = lua.globals().get(name.clone())?;
            let function = global.as_function().cloned();
            function.ok_or_else(|| {
                let name = name.to_string_lossy();
                Error::runtime(format!("there is no function {name}"))
            })
        }
        other => Err(expected("a function", &other)),
    }
}

/// The axis of a control surface. C++: `Vessel::CreateControlSurface`.
fn axis_of(number: u32, kind: u32, place: DVec3) -> DVec3 {
    match number {
        1 => DVec3::Y,
        2 => DVec3::NEG_Y,
        3 => DVec3::X,
        4 => DVec3::NEG_X,
        // Nobody has said it, so it follows from the kind.
        _ => match kind {
            1 | 5 => DVec3::Y,
            2 if place.x <= 0.0 => DVec3::NEG_X,
            _ => DVec3::X,
        },
    }
}

fn wings(ship: &Functions) -> mlua::Result<()> {
    type Foil = (Ship, u32, Vector, Value, f64, f64, f64);
    ship.add("create_airfoil", |lua, foil: Foil| {
        // The aspect ratio at the end is only for the old flight model.
        let (_, lift, Vector(place), answer, chord, area, _) = foil;
        let vertical = lift == 0;
        let wing = Wing {
            lift: if vertical {
                Lift::Vertical
            } else {
                Lift::Horizontal
            },
            place,
            chord,
            area,
            answer: function(lua, answer)?,
        };
        draw(lua, |draft| push(&mut draft.wings, Kind::Airfoil, wing))
    })?;
    type Flap = (Ship, u32, f64, f64, Vector, MultiValue);
    ship.add("create_controlsurface", |lua, flap: Flap| {
        let (_, kind, area, lift, Vector(place), more) = flap;
        type More = (Option<u32>, Option<f64>, Option<usize>);
        let (axis, delay, animation): More =
            mlua::FromLuaMulti::from_lua_multi(more, lua)?;
        let new = ControlSurface {
            control: control(kind as usize)?,
            area,
            lift,
            place,
            axis: axis_of(axis.unwrap_or(0), kind, place),
            animation,
        };
        draw(lua, |draft| {
            let Airframe {
                surfaces,
                delay: old,
                ..
            } = &mut draft.design.airframe;
            // All surfaces of a ship are equally fast here.
            *old = delay.unwrap_or(1.0);
            push(surfaces, Kind::Rudder, new)
        })
    })?;
    Ok(())
}
// ANCHOR_END: wings

// ANCHOR: looks
/// Reads what a part does while its animation runs. C++: `MGROUP_ROTATE` and the others.
fn motion(table: &Table) -> mlua::Result<Motion> {
    let vector = |name| Ok::<_, Error>(table.get::<Vector>(name)?.0);
    let kind: String = table.get("type")?;
    match kind.to_ascii_lowercase().as_str() {
        "rotation" => Ok(Motion::Turn {
            hinge: vector("ref")?,
            axis: vector("axis")?.normalize_or_zero(),
            angle: table.get("angle")?,
        }),
        "translation" => Ok(Motion::Shift(vector("shift")?)),
        "scaling" => Ok(Motion::Grow {
            center: vector("ref")?,
            factors: vector("scale")?,
        }),
        _ => Err(Error::runtime(format!("there is no motion `{kind}`"))),
    }
}

fn looks(ship: &Functions, oapi: &Functions) -> mlua::Result<()> {
    type Mesh = (Ship, String, Option<Vector>);
    ship.add("add_mesh", |lua, (_, name, place): Mesh| {
        draw(lua, |draft| {
            let meshes = &mut draft.design.meshes;
            meshes.push((name, place.map_or(DVec3::ZERO, |place| place.0)));
            meshes.len() - 1
        })
    })?;
    ship.add("create_animation", |lua, (_, state): (Ship, f64)| {
        draw(lua, |draft| {
            let list = &mut draft.design.animations.list;
            list.push(Animation {
                drawn: state,
                start: state,
                word: None,
            });
            list.len() - 1
        })
    })?;
    oapi.add("create_animationcomponent", |lua, table: Table| {
        let groups = match table.get("grp")? {
            Value::Table(list) => {
                list.sequence_values().collect::<mlua::Result<_>>()?
            }
            Value::Nil => Vec::new(),
            one => vec![usize::from_lua(one, lua)?],
        };
        let mesh = table.get::<Option<usize>>("mesh")?.unwrap_or(0);
        let new = (mesh, groups, motion(&table)?);
        if let Some(mut motions) = lua.app_data_mut::<Motions>() {
            return Ok(push(&mut motions.0, Kind::Motion, new));
        }
        lua.set_app_data(Motions(vec![new]));
        Ok(Handle::numbered(Kind::Motion, 0))
    })?;
    // Rust forgets them together with the script.
    oapi.add("del_animationcomponent", |_, _: Handle| Ok(()))?;
    type Component = (Ship, usize, f64, f64, Handle, Option<Handle>);
    ship.add("add_animationcomponent", |lua, component: Component| {
        let (_, animation, from, to, motion, parent) = component;
        let motions = lua.app_data_ref::<Motions>();
        let motions = motions.as_ref().map_or(&[][..], |motions| &motions.0);
        let (mesh, groups, motion) =
            &motions[place_in(motion, Kind::Motion, motions.len())?];
        draw(lua, |draft| {
            let animations = &mut draft.design.animations;
            if animation >= animations.list.len() {
                return Err(Error::runtime("there is no such animation"));
            }
            let parts = &mut animations.parts;
            let count = parts.len();
            let parent = parent.map(|it| place_in(it, Kind::MovingPart, count));
            let part = MovingPart {
                animation,
                during: [from, to],
                mesh: *mesh,
                groups: groups.clone(),
                motion: *motion,
                parent: parent.transpose()?,
            };
            Ok(push(parts, Kind::MovingPart, part))
        })?
    })?;
    Ok(())
}
// ANCHOR_END: looks
