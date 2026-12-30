//! Radio stations for scripts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::{Entity, World};
use mlua::{Error, Lua};
use orbiter_core::glam::DVec3;
use orbiter_core::radio::{Channel, TRANSPONDER_RANGE, strength};
use orbiter_core::stations::{Kind as StationKind, Station};
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::radio::{Beacon, Sender, Transponder};
use orbiter_sim::vessels::PartOf;

use super::bodies::bodies;
use crate::asking::handle_in;
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::questions::body_attitude;
use crate::values::{Handle, Kind, Vector};

/// So many stations a body can have.
const MOST: usize = 1 << 20;

// ANCHOR: sender
/// The handle of a transmitter: that of a ship, that of a port, or the numbers of a body
/// and of a station on it.
pub(crate) fn handle_of(world: &World, sender: Sender) -> Handle {
    match sender {
        Sender::Transponder(ship) => ship.into(),
        Sender::Port { port, .. } => port.into(),
        Sender::Station { body, number } => {
            let place = bodies(world).iter().position(|other| *other == body);
            Handle::numbered(Kind::Station, place.unwrap_or(0) * MOST + number)
        }
    }
}

/// The transmitter with a handle.
fn sender_of(world: &World, handle: Handle) -> Option<Sender> {
    if let Some(number) = handle.number(Kind::Station) {
        let body = *bodies(world).get(number / MOST)?;
        let number = number % MOST;
        return Some(Sender::Station { body, number });
    }
    let sender = Entity::try_from(handle).ok()?;
    if world.get::<Transponder>(sender).is_some() {
        return Some(Sender::Transponder(sender));
    }
    world.get::<Beacon>(sender)?;
    let ship = world.get::<PartOf>(sender)?.0;
    Some(Sender::Port { ship, port: sender })
}
// ANCHOR_END: sender

fn with_sender<R>(
    lua: &Lua,
    handle: Handle,
    question: impl FnOnce(Cockpit, Sender) -> Option<R>,
) -> mlua::Result<R> {
    let answer = with_world(lua, |world| {
        let sender = sender_of(world, handle)?;
        let (Sender::Transponder(ship)
        | Sender::Port { ship, .. }
        | Sender::Station { body: ship, .. }) = sender;
        question(Cockpit { world, ship }, sender)
    })?;
    answer.ok_or_else(|| Error::runtime("this transmitter does not exist any more"))
}

fn channel(it: Cockpit, sender: Sender) -> Option<Channel> {
    match sender {
        Sender::Transponder(ship) => Some(it.world.get::<Transponder>(ship)?.0),
        Sender::Port { port, .. } => Some(it.world.get::<Beacon>(port)?.channel),
        Sender::Station { .. } => Some(sender.station(it)?.channel),
    }
}

fn range(it: Cockpit, sender: Sender) -> Option<f64> {
    match sender {
        Sender::Transponder(_) => Some(TRANSPONDER_RANGE),
        Sender::Port { port, .. } => Some(it.world.get::<Beacon>(port)?.range),
        Sender::Station { .. } => Some(sender.station(it)?.range),
    }
}

/// Where a transmitter is, in the global frame.
fn place(it: Cockpit, sender: Sender) -> Option<DVec3> {
    let center = it.place(it.ship)?;
    match sender {
        Sender::Transponder(_) => Some(center),
        Sender::Port { port, .. } => Some(center + it.port_from_here(port)?.origin),
        Sender::Station { body, .. } => {
            let place = DVec3::from(sender.station(it)?.place);
            Some(center + body_attitude(it, body)? * place)
        }
    }
}

/// What it is for. C++: `TRANSMITTER_VOR` and the others.
fn kind(it: Cockpit, sender: Sender) -> Option<u8> {
    Some(match sender {
        Sender::Port { .. } => 4,
        Sender::Transponder(_) => 5,
        Sender::Station { .. } => match sender.station(it)?.kind {
            StationKind::Beacon(_) => 1,
            StationKind::Pad { .. } => 2,
            StationKind::Runway { .. } => 3,
        },
    })
}

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("get_navpos", |lua, sender: Handle| {
        with_sender(lua, sender, place).map(Vector)
    })?;
    oapi.add("get_navchannel", |lua, sender: Handle| {
        with_sender(lua, sender, channel).map(Channel::number)
    })?;
    oapi.add("get_navrange", |lua, sender: Handle| {
        with_sender(lua, sender, range)
    })?;
    oapi.add("get_navtype", |lua, sender: Handle| {
        with_sender(lua, sender, kind)
    })?;
    oapi.add("get_navsignal", |lua, (sender, here): (Handle, Vector)| {
        with_sender(lua, sender, |it, sender| {
            let away = place(it, sender)?.distance(here.0);
            Some(strength(range(it, sender)?, away))
        })
    })?;
    // ANCHOR: data
    oapi.add("get_navdata", |lua, handle: Handle| {
        let facts = with_sender(lua, handle, |it, sender| {
            let station = sender.station(it).cloned();
            let base = station.as_ref().and_then(|it_| base_of(it.world, it_));
            Some((
                (kind(it, sender)?, channel(it, sender)?, range(it, sender)?),
                (sender.name(it), sender, station, base),
            ))
        })?;
        let ((kind, channel, range), (name, sender, station, base)) = facts;
        let table = lua.create_table()?;
        table.set("type", kind)?;
        table.set("ch", channel.number())?;
        table.set("power", range)?;
        table.set("descr", name)?;
        match (sender, station.map(|it| (it.kind, it.place))) {
            (Sender::Transponder(ship), _) => {
                table.set("hvessel", handle_in(lua, Some(ship))?)?;
            }
            (Sender::Port { ship, port }, _) => {
                table.set("hvessel", handle_in(lua, Some(ship))?)?;
                table.set("hdock", handle_in(lua, Some(port))?)?;
            }
            (Sender::Station { body, .. }, Some((StationKind::Beacon(_), place))) => {
                table.set("hplanet", handle_in(lua, Some(body))?)?;
                table.set("lng", place.longitude)?;
                table.set("lat", place.latitude)?;
            }
            (_, Some((StationKind::Pad { number, .. }, _))) => {
                table.set("hbase", handle_in(lua, base)?)?;
                table.set("npad", number)?;
            }
            (_, Some((StationKind::Runway { course, .. }, _))) => {
                table.set("hbase", handle_in(lua, base)?)?;
                table.set("appdir", course)?;
            }
            (Sender::Station { .. }, None) => {}
        }
        Ok(table)
    })?;
    // ANCHOR_END: data
    Ok(())
}

/// The base to which a station belongs.
fn base_of(world: &World, station: &Station) -> Option<Entity> {
    let (StationKind::Pad { base, .. } | StationKind::Runway { base, .. }) =
        &station.kind
    else {
        return None;
    };
    let mut bases = world.try_query::<(Entity, &SurfaceBase)>()?;
    let mut bases = bases.iter(world);
    bases
        .find(|(_, it)| it.base.name == *base)
        .map(|(base, _)| base)
}
