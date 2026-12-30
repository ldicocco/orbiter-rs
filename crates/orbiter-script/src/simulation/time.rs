//! Time for scripts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::World;
use mlua::Error;
use orbiter_core::constants::DAY;
use orbiter_core::dates::{unix_to_utc, utc_to_tt};
use orbiter_sim::Clock;
use orbiter_sim::jump::{Moves, Way, jump};
use orbiter_sim::playback::decides_warp;

use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::requests::{Elapsed, Request, Requests};

// ANCHOR: time
/// A question about time, which has no arguments.
type Question = fn(&World) -> f64;

const QUESTIONS: [(&str, Question); 7] = [
    ("get_simtime", |world| clock(world).now()),
    ("get_simstep", |world| clock(world).step()),
    ("get_simmjd", |world| clock(world).date()),
    ("get_tacc", |world| clock(world).warp()),
    ("get_systime", |world| elapsed(world).sum),
    ("get_sysstep", |world| elapsed(world).step),
    ("get_sysmjd", |_| {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        utc_to_tt(unix_to_utc(since.map_or(0.0, |since| since.as_secs_f64())))
    }),
];

fn clock(world: &World) -> &Clock {
    world.resource()
}

fn elapsed(world: &World) -> Elapsed {
    world.get_resource().copied().unwrap_or_default()
}

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    for (name, question) in QUESTIONS {
        oapi.add(name, move |lua, ()| {
            with_world(lua, |world| question(world))
        })?;
    }
    oapi.add("time2mjd", |lua, time: f64| {
        with_world(lua, |world| {
            let clock = clock(world);
            clock.date() + (time - clock.now()) / DAY
        })
    })?;
    oapi.add("set_tacc", |lua, warp: f64| {
        with_world(lua, |world| {
            // During a film the film decides.
            if !decides_warp(world) {
                let [lowest, highest] = orbiter_core::time::SimClock::WARP_LIMITS;
                let warp = warp.clamp(lowest, highest);
                world.resource_mut::<Clock>().set_warp(warp, 0.0);
            }
        })
    })?;
    oapi.add("set_simmjd", |lua, (date, moves): (f64, Option<u32>)| {
        let moves = moves_of(moves.unwrap_or(0))?;
        with_world(lua, |world| jump(world, date, moves))
    })?;
    oapi.add("set_pause", |lua, is_on: bool| {
        with_world(lua, |world| {
            let mut requests = world.resource_mut::<Requests>();
            requests.add(Request::Pause(is_on));
        })
    })?;
    // Whoever asks is running.
    oapi.add("get_pause", |_, ()| Ok(false))?;
    Ok(())
}
// ANCHOR_END: time

/// How ships move when the date changes: the constants of the table `PROP`, added up.
/// C++: `PROP_ORBITAL`, `PROP_SORBITAL`.
fn moves_of(number: u32) -> mlua::Result<Moves> {
    let ways = [Way::Orbit, Way::Space, Way::Ground, Way::Vanish];
    let way = |number: u32| {
        let way = usize::try_from(number).ok();
        let way = way.and_then(|number| ways.get(number).copied());
        way.ok_or_else(|| Error::runtime("argument 2: use the numbers of PROP"))
    };
    Ok(Moves {
        orbiting: way(number & 0xf)?,
        falling: way(number >> 4)?,
    })
}
