//! The tanks and the engines of a ship.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use bevy::ecs::component::Mutable;
use bevy::prelude::{Component, Entity, World};
use mlua::{Error, Lua, Value};
use orbiter_core::constants::SEA_LEVEL_PRESSURE;
use orbiter_core::engine::Engine;
use orbiter_core::glam::DVec3;
use orbiter_core::vessel::Group;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::engines::{parts_with, weigh_all};
use orbiter_sim::pilot::{Pilot, SmallThrusters};
use orbiter_sim::vessels::{
    Attachment, DockingPort, FedBy, Hull, PartOf, Tank, Throttle, Thruster,
    ThrusterGroup,
};

use super::missing;
use crate::asking::{Ship, ask, handle_in, order};
use crate::functions::Functions;
use crate::interpreter::{Owner, with_world};
use crate::values::{Handle, Kind, Vector};

// ANCHOR: part
/// A part of a ship that a script can hold in its hand.
pub(crate) trait Part: Component<Mutability = Mutable> {
    /// The kind of its handles while a script describes the ship.
    const KIND: Kind;
    /// What people call it.
    const NAME: &str;
}

impl Part for Tank {
    const KIND: Kind = Kind::Tank;
    const NAME: &str = "tank";
}

impl Part for Thruster {
    const KIND: Kind = Kind::Engine;
    const NAME: &str = "engine";
}

impl Part for ThrusterGroup {
    const KIND: Kind = Kind::Group;
    const NAME: &str = "group of engines";
}

impl Part for DockingPort {
    const KIND: Kind = Kind::Port;
    const NAME: &str = "docking port";
}

impl Part for Attachment {
    const KIND: Kind = Kind::Attachment;
    const NAME: &str = "attachment point";
}

/// The part with this handle. A script that has described its own ship got the handles
/// before there were any parts, so theirs only say which one it is.
pub(crate) fn part_at<C: Part>(
    lua: &Lua,
    ship: Option<Entity>,
    handle: Handle,
) -> mlua::Result<Entity> {
    let owner = lua.app_data_ref::<Owner>().and_then(|owner| owner.0);
    let part = with_world(lua, |world| match handle.number(C::KIND) {
        Some(number) => {
            let ship = ship.or(owner)?;
            parts_with::<C>(world, ship).get(number).copied()
        }
        None => {
            let part = Entity::try_from(handle).ok()?;
            let owner = world.get_entity(part).ok()?.get::<PartOf>()?.0;
            let is_right = ship.is_none_or(|ship| ship == owner);
            (is_right && world.get::<C>(part).is_some()).then_some(part)
        }
    })?;
    part.ok_or_else(|| missing(C::NAME))
}
// ANCHOR_END: part

/// The part of a kind with this number, counted from 0.
pub(crate) fn nth<C: Component>(it: Cockpit, number: usize) -> Option<Entity> {
    parts_with::<C>(it.world, it.ship).get(number).copied()
}

/// Asks something about a part.
pub(super) fn look<C: Part, R>(
    lua: &Lua,
    ship: Ship,
    handle: Handle,
    question: impl FnOnce(&C) -> R,
) -> mlua::Result<R> {
    let part = part_at::<C>(lua, Some(ship.0), handle)?;
    let answer = with_world(lua, |world| world.get::<C>(part).map(question))?;
    answer.ok_or_else(|| missing(C::NAME))
}

/// Changes a part, unless a recording moves the ship.
pub(super) fn change<C: Part>(
    lua: &Lua,
    ship: Ship,
    handle: Handle,
    act: impl FnOnce(&mut C),
) -> mlua::Result<()> {
    let part = part_at::<C>(lua, Some(ship.0), handle)?;
    order(lua, ship, |world, _| {
        if let Some(mut part) = world.get_mut::<C>(part) {
            act(&mut part);
        }
    })
}

/// How many parts of a kind there are, and which is the one with a number.
pub(super) fn add_list<C: Part>(
    ship: &Functions,
    [count, handle]: [&str; 2],
) -> mlua::Result<()> {
    ship.add(count, |lua, ship: Ship| {
        ask(lua, ship, |it| parts_with::<C>(it.world, it.ship).len())
    })?;
    ship.add(handle, |lua, (ship, number): (Ship, i64)| {
        let number = usize::try_from(number).ok();
        let part = ask(lua, ship, |it| nth::<C>(it, number?))?;
        handle_in(lua, part)
    })?;
    Ok(())
}

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    tanks(ship)?;
    engines(ship)?;
    levels(ship)?;
    hands(ship)?;
    groups(ship)
}

// ANCHOR: tanks
fn tanks(ship: &Functions) -> mlua::Result<()> {
    add_list::<Tank>(ship, ["get_propellantcount", "get_propellanthandle"])?;
    ship.add("get_propellantmass", |lua, (ship, tank): (Ship, Handle)| {
        look(lua, ship, tank, |tank: &Tank| tank.contents)
    })?;
    ship.add(
        "get_propellantmaxmass",
        |lua, (ship, tank): (Ship, Handle)| {
            look(lua, ship, tank, |tank: &Tank| tank.capacity)
        },
    )?;
    ship.add(
        "get_propellantefficiency",
        |lua, (ship, tank): (Ship, Handle)| {
            look(lua, ship, tank, |tank: &Tank| tank.efficiency)
        },
    )?;
    ship.add(
        "set_propellantmass",
        |lua, (ship, tank, mass): (Ship, Handle, f64)| {
            change(lua, ship, tank, |tank: &mut Tank| {
                tank.contents = mass.clamp(0.0, tank.capacity);
            })?;
            order(lua, ship, |world, _| weigh_all(world))
        },
    )?;
    ship.add(
        "set_propellantmaxmass",
        |lua, (ship, tank, mass): (Ship, Handle, f64)| {
            change(lua, ship, tank, |tank: &mut Tank| {
                tank.capacity = mass.max(0.0);
                tank.contents = tank.contents.min(tank.capacity);
            })?;
            order(lua, ship, |world, _| weigh_all(world))
        },
    )?;
    ship.add(
        "set_propellantefficiency",
        |lua, (ship, tank, efficiency): (Ship, Handle, f64)| {
            change(lua, ship, tank, |tank: &mut Tank| {
                tank.efficiency = efficiency
            })
        },
    )?;
    ship.add(
        "get_propellantflowrate",
        |lua, (ship, tank): (Ship, Handle)| {
            let tank = part_at::<Tank>(lua, Some(ship.0), tank)?;
            ask(lua, ship, |it| flow(it, Some(tank)))
        },
    )?;
    ship.add("get_totalpropellantflowrate", |lua, ship: Ship| {
        ask(lua, ship, |it| flow(it, None))
    })?;
    Ok(())
}

/// What the engines take out of a tank each second, or out of all, in kg/s.
fn flow(it: Cockpit, from: Option<Entity>) -> f64 {
    let engines = parts_with::<Thruster>(it.world, it.ship).into_iter();
    let flows = engines.filter_map(|engine| {
        let engine = it.world.entity(engine);
        let parts = engine.get_components::<(&Thruster, &Throttle, &FedBy)>();
        let (Thruster(engine), throttle, &FedBy(tank)) = parts.ok()?;
        let efficiency = it.world.get::<Tank>(tank)?.efficiency;
        let is_meant = from.is_none_or(|from| from == tank);
        is_meant.then(|| engine.flow(throttle.level) / efficiency)
    });
    flows.sum()
}
// ANCHOR_END: tanks

// ANCHOR: engines
/// The part of the thrust and of the exhaust speed that is left in air of a pressure.
fn left_at(engine: &Engine, pressure: f64) -> f64 {
    (1.0 - pressure * engine.loss_in_air).max(0.0)
}

/// The pressure that somebody asks for, or that of the air around the ship.
fn pressure_for(lua: &Lua, ship: Ship, wish: Option<f64>) -> mlua::Result<f64> {
    let here = ask(lua, ship, |it| it.nearby().map(|around| around.pressure()))?;
    Ok(wish.or(here).unwrap_or(0.0))
}

fn engines(ship: &Functions) -> mlua::Result<()> {
    add_list::<Thruster>(ship, ["get_thrustercount", "get_thrusterhandle"])?;
    ship.add(
        "get_thrusterresource",
        |lua, (ship, engine): (Ship, Handle)| {
            let engine = part_at::<Thruster>(lua, Some(ship.0), engine)?;
            let tank =
                with_world(lua, |world| world.get::<FedBy>(engine).map(|it| it.0))?;
            handle_in(lua, tank)
        },
    )?;
    ship.add(
        "set_thrusterresource",
        |lua, (ship, engine, tank): (Ship, Handle, Option<Handle>)| {
            let engine = part_at::<Thruster>(lua, Some(ship.0), engine)?;
            let tank = tank.map(|tank| part_at::<Tank>(lua, Some(ship.0), tank));
            let tank = tank.transpose()?;
            order(lua, ship, |world, _| {
                let mut engine = world.entity_mut(engine);
                match tank {
                    Some(tank) => engine.insert(FedBy(tank)),
                    None => engine.remove::<FedBy>(),
                };
            })
        },
    )?;
    ship.add("get_thrusterpos", |lua, (ship, engine): (Ship, Handle)| {
        look(lua, ship, engine, |it: &Thruster| Vector(it.0.place))
    })?;
    ship.add("get_thrusterdir", |lua, (ship, engine): (Ship, Handle)| {
        look(lua, ship, engine, |it: &Thruster| Vector(it.0.direction))
    })?;
    ship.add("get_thrustermax0", |lua, (ship, engine): (Ship, Handle)| {
        look(lua, ship, engine, |it: &Thruster| it.0.thrust)
    })?;
    ship.add("get_thrusterisp0", |lua, (ship, engine): (Ship, Handle)| {
        look(lua, ship, engine, |it: &Thruster| it.0.exhaust_speed)
    })?;
    ship.add(
        "get_thrustermax",
        |lua, (ship, engine, pressure): (Ship, Handle, Option<f64>)| {
            let pressure = pressure_for(lua, ship, pressure)?;
            look(lua, ship, engine, |it: &Thruster| {
                it.0.thrust * left_at(&it.0, pressure)
            })
        },
    )?;
    ship.add(
        "get_thrusterisp",
        |lua, (ship, engine, pressure): (Ship, Handle, Option<f64>)| {
            let pressure = pressure_for(lua, ship, pressure)?;
            look(lua, ship, engine, |it: &Thruster| {
                it.0.exhaust_speed * left_at(&it.0, pressure)
            })
        },
    )?;
    ship.add(
        "set_thrusterpos",
        |lua, (ship, engine, place): (Ship, Handle, Vector)| {
            change(lua, ship, engine, |it: &mut Thruster| it.0.place = place.0)
        },
    )?;
    ship.add(
        "set_thrusterdir",
        |lua, (ship, engine, way): (Ship, Handle, Vector)| {
            let way = way.0.try_normalize();
            let way =
                way.ok_or_else(|| Error::runtime("a direction needs a length"))?;
            change(lua, ship, engine, |it: &mut Thruster| it.0.direction = way)
        },
    )?;
    ship.add(
        "set_thrustermax0",
        |lua, (ship, engine, thrust): (Ship, Handle, f64)| {
            change(lua, ship, engine, |it: &mut Thruster| it.0.thrust = thrust)
        },
    )?;
    ship.add(
        "set_thrusterisp",
        |lua, (ship, engine, speed, in_air, at): SpeedOf| {
            change(lua, ship, engine, |it: &mut Thruster| {
                it.0.exhaust_speed = speed;
                it.0.loss_in_air = loss(speed, in_air, at);
            })
        },
    )?;
    Ok(())
}

/// An engine, its exhaust speed in vacuum, that in air, and the pressure of this air.
type SpeedOf = (Ship, Handle, f64, Option<f64>, Option<f64>);

/// How much of the thrust is lost per pascal, if the exhaust has this speed in vacuum and
/// that one in air of a pressure. C++: `VESSEL::SetThrusterIsp`.
pub(super) fn loss(speed: f64, in_air: Option<f64>, pressure: Option<f64>) -> f64 {
    let pressure = pressure.unwrap_or(SEA_LEVEL_PRESSURE);
    in_air.map_or(0.0, |slower| (speed - slower) / (pressure * speed))
}
// ANCHOR_END: engines

// ANCHOR: levels
/// What a script does with the throttle of an engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// It puts the lever somewhere, where it stays.
    Set,
    /// It moves the lever.
    Move,
    /// It chooses the level for the next step only.
    SetOnce,
    /// It adds something for the next step only.
    MoveOnce,
}

impl Way {
    /// Moves a throttle. The new level can be seen at once, and the engine follows in this
    /// step.
    fn act(self, throttle: &mut Throttle, value: f64) {
        match self {
            Self::Set => throttle.lever = value,
            Self::Move => throttle.lever += value,
            Self::SetOnce => throttle.held = value - throttle.lever,
            Self::MoveOnce => throttle.held += value,
        }
        throttle.lever = throttle.lever.clamp(0.0, 1.0);
        throttle.level = (throttle.lever + throttle.held).clamp(0.0, 1.0);
    }

    fn act_on(self, world: &mut World, engines: &[Entity], value: f64) {
        for &engine in engines {
            if let Some(mut throttle) = world.get_mut::<Throttle>(engine) {
                self.act(&mut throttle, value);
            }
        }
    }
}

fn level_of(world: &World, engines: &[Entity]) -> f64 {
    let levels = engines.iter().filter_map(|&it| world.get::<Throttle>(it));
    levels.map(|it| it.level).sum::<f64>() / engines.len().max(1) as f64
}

fn levels(ship: &Functions) -> mlua::Result<()> {
    ship.add(
        "get_thrusterlevel",
        |lua, (ship, engine): (Ship, Handle)| {
            let engine = part_at::<Thruster>(lua, Some(ship.0), engine)?;
            with_world(lua, |world| level_of(world, &[engine]))
        },
    )?;
    ship.add(
        "get_thrustergrouplevel",
        |lua, (ship, group): (Ship, Value)| {
            let engines = engines_of(lua, ship, &group)?;
            with_world(lua, |world| level_of(world, &engines))
        },
    )?;
    let ways = [
        (Way::Set, "set", ""),
        (Way::Move, "inc", ""),
        (Way::SetOnce, "set", "_singlestep"),
        (Way::MoveOnce, "inc", "_singlestep"),
    ];
    for (way, verb, ending) in ways {
        let name = format!("{verb}_thrusterlevel{ending}");
        ship.add(
            &name,
            move |lua, (ship, engine, value): (Ship, Handle, f64)| {
                let engine = part_at::<Thruster>(lua, Some(ship.0), engine)?;
                order(lua, ship, |world, _| way.act_on(world, &[engine], value))
            },
        )?;
        // For groups, the original has no word for the level of one step.
        if way == Way::SetOnce {
            continue;
        }
        let name = format!("{verb}_thrustergrouplevel{ending}");
        ship.add(
            &name,
            move |lua, (ship, group, value): (Ship, Value, f64)| {
                let engines = engines_of(lua, ship, &group)?;
                order(lua, ship, |world, _| way.act_on(world, &engines, value))
            },
        )?;
    }
    Ok(())
}
// ANCHOR_END: levels

// ANCHOR: groups
/// The engines of a group, which has a handle or one of the numbers in `THGROUP`. A group
/// that the ship does not have is empty.
fn engines_of(lua: &Lua, ship: Ship, group: &Value) -> mlua::Result<Vec<Entity>> {
    if let Ok(handle) = Handle::from_value(group) {
        return look(lua, ship, handle, |it: &ThrusterGroup| it.thrusters.clone());
    }
    let kind = kind_of(lua, group)?;
    ask(lua, ship, |it| {
        let group =
            group_in(it, kind).and_then(|it2| it.world.get::<ThrusterGroup>(it2));
        group.map_or_else(Vec::new, |group| group.thrusters.clone())
    })
}

/// The kind of a group with this number. Those that only this port has are not among them.
pub(crate) fn kind_of(lua: &Lua, number: &Value) -> mlua::Result<Group> {
    let number = lua.coerce_integer(number.clone())?;
    let number = number.and_then(|number| usize::try_from(number).ok());
    let mut known = Group::ALL.into_iter().filter(|kind| *kind <= Group::Back);
    let kind = number.and_then(|number| known.nth(number));
    kind.ok_or_else(|| Error::runtime("use a handle, or the numbers of THGROUP"))
}

fn group_in(it: Cockpit, kind: Group) -> Option<Entity> {
    let mut groups = parts_with::<ThrusterGroup>(it.world, it.ship).into_iter();
    groups.find(|&group| {
        let group = it.world.get::<ThrusterGroup>(group);
        group.is_some_and(|group| group.kind == kind)
    })
}

// ANCHOR: hands
/// How strongly the pilot wants the ship to turn or to move, whether the ship has
/// thrusters for it or not. C++: `VESSEL::GetManualControlLevel`.
fn hands(ship: &Functions) -> mlua::Result<()> {
    // A fourth number can ask only for the keyboard or only for the joystick. Here nobody
    // knows any more from where the wish came.
    ship.add(
        "get_manualcontrollevel",
        |lua, (ship, group, mode): (Ship, Value, Option<u32>)| {
            use SmallThrusters::{Move, Off, Turn};
            let group = kind_of(lua, &group)?;
            ask(lua, ship, |it| {
                let small = it.world.get::<SmallThrusters>(it.ship);
                // The numbers of `MANCTRL`: as the ship is set, the other way round,
                // turning, moving, or both.
                let (turns, moves) = match (mode, small.copied().unwrap_or_default()) {
                    (None | Some(0), Turn) | (Some(1), Move) | (Some(2), _) => {
                        (true, false)
                    }
                    (None | Some(0), Move) | (Some(1), Turn) | (Some(3), _) => {
                        (false, true)
                    }
                    (None | Some(0 | 1), Off) => (false, false),
                    _ => (true, true),
                };
                let is_heard = turns && group.turns() || moves && group.moves();
                let pilot = it.world.get::<Pilot>(it.ship).filter(|_| is_heard);
                pilot.map_or(0.0, |pilot| pilot.strength(group))
            })
        },
    )?;
    Ok(())
}
// ANCHOR_END: hands

fn groups(ship: &Functions) -> mlua::Result<()> {
    ship.add(
        "get_thrustergrouphandle",
        |lua, (ship, kind): (Ship, Value)| {
            let kind = kind_of(lua, &kind)?;
            let group = ask(lua, ship, |it| group_in(it, kind))?;
            handle_in(lua, group)
        },
    )?;
    // C++: this one counts only the groups with a purpose of their own, and so do we.
    ship.add(
        "get_thrustergrouphandlebyindex",
        |lua, (ship, number): (Ship, usize)| {
            let group = ask(lua, ship, |it| {
                let groups = parts_with::<ThrusterGroup>(it.world, it.ship);
                let is_own = |group: &Entity| {
                    let group = it.world.get::<ThrusterGroup>(*group);
                    group.is_some_and(|group| group.kind > Group::Back)
                };
                groups.into_iter().filter(is_own).nth(number)
            })?;
            handle_in(lua, group)
        },
    )?;
    ship.add(
        "get_groupthrustercount",
        |lua, (ship, group): (Ship, Value)| Ok(engines_of(lua, ship, &group)?.len()),
    )?;
    ship.add(
        "get_groupthruster",
        |lua, (ship, group, number): (Ship, Value, usize)| {
            let engines = engines_of(lua, ship, &group)?;
            handle_in(lua, engines.get(number).copied())
        },
    )?;
    Ok(())
}
// ANCHOR_END: groups

/// The place of the eye of the pilot, and other things of the hull.
pub(super) fn hull(
    lua: &Lua,
    ship: Ship,
    act: impl FnOnce(&mut Hull),
) -> mlua::Result<()> {
    order(lua, ship, |world, ship| {
        if let Some(mut hull) = world.get_mut::<Hull>(ship) {
            act(&mut hull);
        }
    })
}

/// A direction with the length 1.
pub(super) fn direction(Vector(way): Vector) -> mlua::Result<DVec3> {
    let way = way.try_normalize();
    way.ok_or_else(|| Error::runtime("a direction needs a length"))
}
