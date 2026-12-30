//! The instruments for scripts.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::World;
use mlua::{Error, Variadic};
use orbiter_core::glam::DVec2;
use orbiter_core::hud::Mode;
use orbiter_core::mfd::Knob;
use orbiter_sim::displays::{Displays, Side, press};
use orbiter_sim::hud::HeadUp;
use orbiter_sim::panels::Highlight;

use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::tables::constants;
use crate::values::Vector;

// ANCHOR: mfd
/// The keys that choose the modes, in the order of the numbers in the table `MFDMODE`.
/// C++: `MFD_ORBIT` and the others.
const KEYS: [char; 10] = ['O', 'S', 'M', 'H', 'L', 'D', 'A', 'Y', 'X', 'C'];

fn side(number: usize) -> mlua::Result<Side> {
    let side = Side::all().nth(number);
    side.ok_or_else(|| Error::runtime("argument 1: use the numbers of MFDID"))
}

/// The number of a mode, or 0 if the display is off.
pub(crate) fn mode_on(world: &World, side: Side) -> usize {
    let displays = world.get_resource::<Displays>();
    let mfd = displays.map(|displays| displays.at(side));
    let key = mfd.and_then(|mfd| mfd.about()).map(|about| about.key);
    let place = key.and_then(|key| KEYS.iter().position(|other| *other == key));
    match (key, place) {
        (None, _) => 0,
        (Some(_), Some(place)) => place + 1,
        // One that somebody has added. C++: `MFD_USERTYPE`.
        (Some(_), None) => 64,
    }
}

/// Turns a display on or off, if it is not as it shall be.
fn turn(world: &mut World, side: Side, is_on: bool) {
    if (mode_on(world, side) != 0) != is_on {
        press(world, side, Knob::Power, false);
    }
}

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("open_mfd", |lua, (number, mode): (usize, usize)| {
        let side = side(number)?;
        let key = mode.checked_sub(1).and_then(|mode| KEYS.get(mode).copied());
        with_world(lua, |world| {
            turn(world, side, key.is_some());
            if let Some(key) = key.filter(|_| mode_on(world, side) != mode) {
                open(world, side, key);
            }
        })
    })?;
    oapi.add("get_mfdmode", |lua, number: usize| {
        let side = side(number)?;
        with_world(lua, |world| mode_on(world, side))
    })?;
    oapi.add("toggle_mfdon", |lua, number: usize| {
        let side = side(number)?;
        with_world(lua, |world| press(world, side, Knob::Power, false))
    })?;
    // C++: `PANEL_MOUSE_LBDOWN` is the beginning of a click. The end does nothing here.
    oapi.add(
        "process_mfdbutton",
        |lua, (number, button, event): (usize, usize, Option<u32>)| {
            let side = side(number)?;
            let is_click = event.is_none_or(|event| event & 1 != 0);
            with_world(lua, |world| {
                if is_click {
                    press(world, side, Knob::Function(button), false);
                }
                is_click
            })
        },
    )?;
    oapi.add("send_mfdkey", |lua, (number, key): (usize, i32)| {
        let side = side(number)?;
        let letter = letter_of(key);
        with_world(lua, |world| {
            let displays = world.get_resource::<Displays>();
            let knob = displays.and_then(|it| it.at(side).knob(letter?));
            if let Some(knob) = knob {
                press(world, side, knob, false);
            }
            knob.is_some()
        })
    })?;
    oapi.add(
        "mfd_buttonlabel",
        |lua, (number, button): (usize, usize)| {
            let side = side(number)?;
            with_world(lua, |world| {
                let mfd = world.get_resource::<Displays>()?.at(side);
                mfd.labels().nth(button).map(ToOwned::to_owned)
            })
        },
    )?;
    // They draw themselves again whenever something has changed.
    oapi.add("refresh_mfdbuttons", |_, _: mlua::MultiValue| Ok(()))?;
    // ANCHOR: blink
    oapi.add("set_panelblink", |lua, corners: Variadic<Vector>| {
        let corners = corners.iter().map(|corner| corner.0.truncate());
        let corners = corners.collect::<Vec<_>>();
        // Without corners, nothing blinks any more.
        let corners = <[DVec2; 4]>::try_from(corners).ok();
        with_world(lua, |world| {
            if let Some(mut highlight) = world.get_resource_mut::<Highlight>() {
                highlight.0 = corners;
            }
        })
    })?;
    // ANCHOR_END: blink
    head_up(oapi)
}

/// Shows a mode: the list of all of them, and then the key.
fn open(world: &mut World, side: Side, key: char) {
    press(world, side, Knob::Select, false);
    let knob = world.resource::<Displays>().at(side).knob(key);
    match knob {
        Some(knob) => press(world, side, knob, false),
        // This ship does not have it.
        None => press(world, side, Knob::Select, false),
    }
}
// ANCHOR_END: mfd

/// The letter or the digit on a key of DirectInput.
fn letter_of(key: i32) -> Option<char> {
    let mut keys = constants("OAPI_KEY").filter(|(_, code)| *code == key);
    let (name, _) = keys.next()?;
    let mut letters = name.chars();
    letters.next().filter(|_| letters.next().is_none())
}

/// The modes of the head-up display in the order of the numbers in the table `HUD`.
const MODES: [Mode; 3] = [Mode::Orbit, Mode::Surface, Mode::Docking];

/// The number of its mode, or 0 if it is off.
pub(crate) fn hud_mode(world: &World) -> usize {
    let hud = world.get_resource::<HeadUp>().filter(|hud| hud.is_on);
    let mode = hud.map(|hud| hud.mode);
    let place = MODES.iter().position(|other| Some(*other) == mode);
    place.map_or(0, |place| place + 1)
}

fn head_up(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("get_hudmode", |lua, ()| {
        with_world(lua, |world| hud_mode(world))
    })?;
    oapi.add("set_hudmode", |lua, number: usize| {
        let mode = number.checked_sub(1).map(|mode| MODES.get(mode).copied());
        let is_wrong = mode.is_some_and(|mode| mode.is_none());
        if is_wrong {
            return Err(Error::runtime("use the numbers of HUD"));
        }
        with_world(lua, |world| {
            if let Some(mut hud) = world.get_resource_mut::<HeadUp>() {
                hud.is_on = mode.is_some();
                hud.mode = mode.flatten().unwrap_or(hud.mode);
            }
        })
    })?;
    oapi.add("toggle_hudcolour", |lua, ()| {
        with_world(lua, |world| {
            if let Some(mut hud) = world.get_resource_mut::<HeadUp>() {
                hud.change_color();
            }
        })
    })?;
    Ok(())
}
