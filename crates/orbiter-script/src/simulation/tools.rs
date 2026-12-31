//! Small tools: text, random numbers, compressed data, and words for the pilot.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp, Src/Orbiter/OrbiterAPI.cpp

use std::io::{Read, Write};

use bevy::prelude::Resource;
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use mlua::{LuaString, MultiValue, Value};
use orbiter_core::units::{Reading, signed};

use crate::cage::roll;
use crate::functions::Functions;
use crate::interpreter::{end, see_world, with_world, write};
use crate::requests::{DebugLine, Request, Requests};
use crate::values::words;

/// The largest text that a script can unpack, in bytes.
const LARGEST: u64 = 16 << 20;

/// How the menu shows itself. Scripts put it to another value and back again.
#[derive(Resource, Clone, Copy, Debug, Default)]
struct MenuMode(u32);

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    // The original says on which day somebody has built it. This is the day of the version
    // that this port follows. C++: `Orbiter::GetVersion`.
    oapi.add("get_orbiter_version", |_, ()| Ok(261_228))?;
    oapi.add("rand", |lua, ()| Ok(roll(lua)))?;
    // ANCHOR: zip
    oapi.add("deflate", |lua, text: LuaString| {
        let mut packer = ZlibEncoder::new(Vec::new(), Compression::default());
        packer.write_all(&text.as_bytes())?;
        lua.create_string(packer.finish()?)
    })?;
    oapi.add("inflate", |lua, packed: LuaString| {
        let mut text = Vec::new();
        let packed = packed.as_bytes();
        ZlibDecoder::new(&*packed)
            .take(LARGEST)
            .read_to_end(&mut text)?;
        lua.create_string(text)
    })?;
    // ANCHOR_END: zip
    oapi.add("get_color", |_, (red, green, blue): (u8, u8, u8)| {
        Ok(u32::from_be_bytes([0, red, green, blue]))
    })?;
    oapi.add(
        "formatvalue",
        |_, (number, digits): (f64, Option<usize>)| {
            // Rust ends the program if somebody wants more than 65535 of them.
            let digits = digits.unwrap_or(4).min(1000);
            Ok(signed(format!("{:.digits$}", Reading(number))))
        },
    )?;
    oapi.add("write_log", |lua, text: Value| {
        write(lua, words(&text), false);
        Ok(())
    })?;
    oapi.add("dbg_out", |lua, text: Value| {
        with_world(lua, |world| {
            world.insert_resource(DebugLine(words(&text)));
        })
    })?;
    oapi.add(
        "add_notification",
        |lua, (_, title, content): (u32, String, Option<String>)| {
            let text = match content {
                Some(content) => format!("{title}: {content}"),
                None => title,
            };
            with_world(lua, |world| {
                if let Some(mut requests) = world.get_resource_mut::<Requests>() {
                    requests.add(Request::Notice(text));
                }
            })
        },
    )?;
    // A script can keep the parts of the terrain that it asks for. Here the terrain keeps
    // them itself.
    oapi.add("init_tilecache", |lua, _: MultiValue| lua.create_table())?;
    oapi.add("release_tilecache", |_, _: MultiValue| Ok(()))?;
    // DIVERGES: the original ends the whole program. Here it is the end of the script.
    oapi.add("exit", |lua, _: MultiValue| end(lua))?;
    oapi.add("get_mainmenuvisibilitymode", |lua, ()| {
        see_world(lua, |world| {
            world
                .get_resource::<MenuMode>()
                .copied()
                .unwrap_or_default()
                .0
        })
    })?;
    oapi.add("set_mainmenuvisibilitymode", |lua, mode: u32| {
        with_world(lua, |world| world.insert_resource(MenuMode(mode)))
    })?;
    Ok(())
}
