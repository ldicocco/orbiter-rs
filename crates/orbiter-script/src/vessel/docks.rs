//! Docking ports, attachment points, and the radios of a ship.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp

use bevy::prelude::{Entity, World};
use mlua::{Error, Lua, MultiValue, Value};
use orbiter_core::radio::Channel;
use orbiter_core::vessel;
use orbiter_sim::attachments::{attach, release};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::docking::{PARTING, dock, undock};
use orbiter_sim::editing::{Edit, edit};
use orbiter_sim::engines::parts_with;
use orbiter_sim::radio::{Beacon, Receivers, Transponder};
use orbiter_sim::vessels::{Attachment, DockingPort};

use super::parts::{add_list, change, direction, look, part_at};
use crate::asking::{Ship, ask, handle_in, order};
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::simulation::handle_of;
use crate::values::{Handle, Vector};

pub(super) fn add(ship: &Functions) -> mlua::Result<()> {
    ports(ship)?;
    couple(ship)?;
    points(ship)?;
    radios(ship)
}

type Placed = (Ship, Handle, Vector, Vector, Vector);

// ANCHOR: ports
fn ports(ship: &Functions) -> mlua::Result<()> {
    add_list::<DockingPort>(ship, ["get_dockcount", "get_dockhandle"])?;
    ship.add("get_dockparams", |lua, (ship, port): (Ship, Handle)| {
        look(lua, ship, port, |port: &DockingPort| {
            let vessel::Port {
                place,
                direction,
                up,
                ..
            } = port.0;
            (Vector(place), Vector(direction), Vector(up))
        })
    })?;
    // Without a handle the first port is meant.
    ship.add("set_dockparams", |lua, mut values: MultiValue| {
        let has_handle = matches!(values.get(1), Some(Value::LightUserData(_)));
        if !has_handle {
            let first = Handle::numbered(crate::values::Kind::Port, 0);
            values.insert(1, mlua::IntoLua::into_lua(first, lua)?);
        }
        let values = mlua::FromLuaMulti::from_lua_multi(values, lua)?;
        move_port(lua, values)
    })?;
    ship.add("move_dock", move_port)?;
    ship.add("get_dockindex", |lua, (ship, port): (Ship, Handle)| {
        index_of::<DockingPort>(lua, ship, port)
    })?;
    ship.add("get_dockstatus", |lua, (ship, port): (Ship, Handle)| {
        let port = part_at::<DockingPort>(lua, Some(ship.0), port)?;
        let partner = ask(lua, ship, |it| it.ship_of(it.docked_to(port)?))?;
        handle_in(lua, partner)
    })?;
    ship.add("get_proxydock", |lua, (ship, port): (Ship, Handle)| {
        let port = part_at::<DockingPort>(lua, Some(ship.0), port)?;
        let near = ask(lua, ship, |it| {
            let found = it.nearest_port(port, it.ships())?;
            Some(found.0)
        })?;
        handle_in(lua, near)
    })?;
    ship.add(
        "get_targetdockalignment",
        |lua, (ship, own, other): (Ship, Handle, Handle)| {
            let own = part_at::<DockingPort>(lua, Some(ship.0), own)?;
            let other = part_at::<DockingPort>(lua, None, other)?;
            let seen = ask(lua, ship, |it| {
                let approach = it.approach(own, other)?;
                let axes = crate::questions::attitude(it)?.0.attitude;
                let [own, other] = [it.port_from_here(own)?, it.port_from_here(other)?];
                let here = |way| Vector(axes.inverse() * way);
                Some((
                    here(other.origin - own.origin),
                    here(other.rotation * orbiter_core::glam::DVec3::Z),
                    here(other.rotation * orbiter_core::glam::DVec3::Y),
                    Vector(own.rotation * approach.velocity),
                ))
            })?;
            seen.ok_or_else(|| Error::runtime("the ports are at different bodies"))
        },
    )?;
    Ok(())
}

fn move_port(lua: &Lua, (ship, port, place, way, up): Placed) -> mlua::Result<()> {
    let (way, up) = (direction(way)?, direction(up)?);
    change(lua, ship, port, |port: &mut DockingPort| {
        port.0 = vessel::Port {
            place: place.0,
            direction: way,
            up,
            ..port.0
        };
    })
}

fn index_of<C: super::parts::Part>(
    lua: &Lua,
    ship: Ship,
    part: Handle,
) -> mlua::Result<Option<usize>> {
    let part = part_at::<C>(lua, Some(ship.0), part)?;
    ask(lua, ship, |it| {
        let parts = parts_with::<C>(it.world, it.ship);
        parts.iter().position(|other| *other == part)
    })
}
// ANCHOR_END: ports

// ANCHOR: couple
/// Docks two ports: slowly as they are, or by moving one of the ships at once. The answer
/// is a number: 0 for done, 1 and 2 for a port that is taken, 3 for ships that belong
/// together already. C++: `Vessel::Dock`.
fn couple_ports(
    world: &mut World,
    [own, other]: [Entity; 2],
    mode: u32,
) -> mlua::Result<i32> {
    let it = Cockpit { world, ship: own };
    if it.docked_to(own).is_some() {
        return Ok(1);
    }
    if it.docked_to(other).is_some() {
        return Ok(2);
    }
    let ships = [own, other].map(|port| {
        let ship = it.ship_of(port)?;
        let number = it.ports(ship).position(|it| it == port)?;
        Some((ship, number))
    });
    let [Some(own_end), Some(other_end)] = ships else {
        return Ok(-4);
    };
    // The one that moves comes first.
    let (moving, resting) = match mode {
        0 => {
            dock(world, own, other);
            return Ok(3 * i32::from(
                Cockpit { world, ship: own }.docked_to(own).is_none(),
            ));
        }
        1 => (other_end, own_end),
        2 => (own_end, other_end),
        _ => return Err(Error::runtime("the modes are 0, 1 and 2")),
    };
    let change = Edit::Dock(moving.1, resting.0, resting.1);
    Ok(3 * i32::from(edit(world, moving.0, change).is_err()))
}

fn couple(ship: &Functions) -> mlua::Result<()> {
    // Either a ship and two numbers of ports, or the handles of two ports.
    ship.add("dock", |lua, (ship, one, two, three, four): Couple| {
        let (own, other, mode) = match (Handle::from_value(&two), four) {
            (Ok(target), _) => {
                let own = part_at::<DockingPort>(lua, None, one)?;
                (own, part_at::<DockingPort>(lua, None, target)?, three)
            }
            (Err(_), Some(mode)) => {
                let target = Entity::try_from(one)?;
                let number = lua.coerce_integer(two)?;
                let number = number.and_then(|number| usize::try_from(number).ok());
                let ports = ask(lua, ship, |it| {
                    let own = it.ports(it.ship).nth(number?)?;
                    let other = it.ports(target).nth(usize::try_from(three).ok()?)?;
                    Some((own, other))
                })?;
                let (own, other) =
                    ports.ok_or_else(|| super::missing("docking port"))?;
                (own, other, mode)
            }
            _ => return Err(Error::runtime("the mode is missing")),
        };
        with_world(lua, |world| couple_ports(world, [own, other], mode))?
    })?;
    // `ALLDOCKS` opens all of them.
    ship.add("undock", |lua, (ship, number): (Ship, u32)| {
        order(lua, ship, |world, ship| {
            let ports: Vec<_> = Cockpit { world, ship }.ports(ship).collect();
            let is_meant = |own: usize| number == u32::MAX || own == number as usize;
            for (own, port) in ports.into_iter().enumerate() {
                if is_meant(own) {
                    undock(world, port, PARTING);
                }
            }
        })
    })?;
    ship.add("dockingstatus", |lua, (ship, number): (Ship, usize)| {
        ask(lua, ship, |it| {
            u32::from(it.partner(it.ship, number).is_some())
        })
    })?;
    Ok(())
}

/// Two ways to say what shall be docked.
type Couple = (Ship, Handle, Value, u32, Option<u32>);
// ANCHOR_END: couple

// ANCHOR: points
/// The points at which others take the ship, or those at which it takes others.
fn points_of(it: Cockpit, to_parent: bool) -> Vec<Entity> {
    if to_parent {
        it.hooks(it.ship).collect()
    } else {
        it.holds(it.ship).collect()
    }
}

fn points(ship: &Functions) -> mlua::Result<()> {
    ship.add(
        "get_attachmentcount",
        |lua, (ship, to_parent): (Ship, bool)| {
            ask(lua, ship, |it| points_of(it, to_parent).len())
        },
    )?;
    ship.add(
        "get_attachmenthandle",
        |lua, (ship, to_parent, number): (Ship, bool, usize)| {
            let points = ask(lua, ship, |it| points_of(it, to_parent))?;
            handle_in(lua, points.get(number).copied())
        },
    )?;
    ship.add(
        "get_attachmentindex",
        |lua, (ship, point): (Ship, Handle)| {
            let point = part_at::<Attachment>(lua, Some(ship.0), point)?;
            ask(lua, ship, |it| {
                let to_parent = it.world.get::<Attachment>(point)?.0.to_parent;
                points_of(it, to_parent)
                    .iter()
                    .position(|other| *other == point)
            })
        },
    )?;
    ship.add("get_attachmentid", |lua, (ship, point): (Ship, Handle)| {
        look(lua, ship, point, |point: &Attachment| point.0.name.clone())
    })?;
    ship.add(
        "get_attachmentparams",
        |lua, (ship, point): (Ship, Handle)| {
            look(lua, ship, point, |Attachment(point): &Attachment| {
                (
                    Vector(point.place),
                    Vector(point.direction),
                    Vector(point.up),
                )
            })
        },
    )?;
    ship.add(
        "set_attachmentparams",
        |lua, (ship, point, place, way, up): Placed| {
            let (way, up) = (direction(way)?, direction(up)?);
            change(lua, ship, point, |Attachment(point): &mut Attachment| {
                point.place = place.0;
                point.direction = way;
                point.up = up;
            })
        },
    )?;
    ship.add(
        "get_attachmentstatus",
        |lua, (ship, point): (Ship, Handle)| {
            let point = part_at::<Attachment>(lua, Some(ship.0), point)?;
            let other = ask(lua, ship, |it| {
                let is_hook = it.world.get::<Attachment>(point)?.0.to_parent;
                if is_hook {
                    it.carrier_of(it.ship)
                } else {
                    it.load_at(point)
                }
            })?;
            handle_in(lua, other)
        },
    )?;
    ship.add(
        "attach_child",
        |lua, (ship, load, hold, hook): (Ship, Handle, Handle, Handle)| {
            let hold = part_at::<Attachment>(lua, Some(ship.0), hold)?;
            let load = Entity::try_from(load)?;
            let hook = part_at::<Attachment>(lua, Some(load), hook)?;
            with_world(lua, |world| attach(world, hold, hook))
        },
    )?;
    ship.add(
        "detach_child",
        |lua, (ship, hold, speed): (Ship, Handle, Option<f64>)| {
            let hold = part_at::<Attachment>(lua, Some(ship.0), hold)?;
            let load = ask(lua, ship, |it| it.load_at(hold))?;
            let Some(load) = load else { return Ok(false) };
            with_world(lua, |world| release(world, load, speed.unwrap_or(0.0)))
        },
    )?;
    Ok(())
}
// ANCHOR_END: points

// ANCHOR: radios
fn channel(number: u32) -> mlua::Result<Channel> {
    Channel::new(number).ok_or_else(|| Error::runtime("there are 640 channels, from 0"))
}

fn radios(ship: &Functions) -> mlua::Result<()> {
    ship.add("enable_transponder", |lua, (ship, is_on): (Ship, bool)| {
        order(lua, ship, |world, ship| {
            let mut ship = world.entity_mut(ship);
            if is_on {
                ship.insert_if_new(Transponder(Channel::default()));
            } else {
                ship.remove::<Transponder>();
            }
        })
    })?;
    ship.add("get_transponder", |lua, ship: Ship| {
        let sends = ask(lua, ship, |it| {
            it.world.get::<Transponder>(it.ship).is_some()
        })?;
        handle_in(lua, sends.then_some(ship.0))
    })?;
    ship.add(
        "set_transponderchannel",
        |lua, (ship, number): (Ship, u32)| {
            let channel = channel(number)?;
            order(lua, ship, |world, ship| {
                if let Some(mut transponder) = world.get_mut::<Transponder>(ship) {
                    transponder.0 = channel;
                }
            })
        },
    )?;
    ship.add(
        "enable_ids",
        |lua, (ship, port, is_on): (Ship, Handle, bool)| {
            let port = part_at::<DockingPort>(lua, Some(ship.0), port)?;
            order(lua, ship, |world, _| {
                let mut port = world.entity_mut(port);
                if is_on {
                    port.insert_if_new(Beacon::new(Channel::default()));
                } else {
                    port.remove::<Beacon>();
                }
            })
        },
    )?;
    ship.add("get_ids", |lua, (ship, port): (Ship, Handle)| {
        let port = part_at::<DockingPort>(lua, Some(ship.0), port)?;
        let sends = ask(lua, ship, |it| it.world.get::<Beacon>(port).is_some())?;
        handle_in(lua, sends.then_some(port))
    })?;
    ship.add(
        "set_idschannel",
        |lua, (ship, port, number): (Ship, Handle, u32)| {
            let port = part_at::<DockingPort>(lua, Some(ship.0), port)?;
            let channel = channel(number)?;
            order(lua, ship, |world, _| {
                if let Some(mut beacon) = world.get_mut::<Beacon>(port) {
                    beacon.channel = channel;
                }
            })
        },
    )?;
    ship.add("init_navradios", |lua, (ship, count): (Ship, usize)| {
        order(lua, ship, |world, ship| {
            let receivers = vec![Channel::default(); count.min(16)];
            world.entity_mut(ship).insert(Receivers(receivers));
        })
    })?;
    ship.add("get_navcount", |lua, ship: Ship| {
        ask(lua, ship, |it| it.receivers().len())
    })?;
    ship.add("get_navchannel", |lua, (ship, number): (Ship, usize)| {
        ask(lua, ship, |it| {
            let channel = it.receivers().get(number);
            channel.map_or(0, |channel| channel.number())
        })
    })?;
    ship.add(
        "set_navchannel",
        |lua, (ship, number, to): (Ship, usize, u32)| {
            let channel = channel(to)?;
            order(lua, ship, |world, ship| {
                let receivers = world.get_mut::<Receivers>(ship);
                if let Some(mut receivers) = receivers
                    && let Some(receiver) = receivers.0.get_mut(number)
                {
                    *receiver = channel;
                }
            })
        },
    )?;
    ship.add("get_navsource", |lua, (ship, number): (Ship, usize)| {
        ask(lua, ship, |it| {
            let signal = it.signal(*it.receivers().get(number)?)?;
            Some(handle_of(it.world, signal.sender))
        })
    })?;
    Ok(())
}
// ANCHOR_END: radios
