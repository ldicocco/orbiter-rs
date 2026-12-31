//! The keyboard and the person in front of it.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use mlua::{Error, Table, Value, Variadic};

use crate::functions::Functions;
use crate::interpreter::{see_world, with_world};
use crate::requests::{Elapsed, Keyboard, Question, Request, Requests};
use crate::values::words;

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    // ANCHOR: input
    oapi.add("open_inputbox", |lua, (title, _): (Value, Value)| {
        with_world(lua, |world| {
            if let Some(mut question) = world.get_resource_mut::<Question>() {
                question.title = Some(words(&title));
                question.answer = None;
            }
        })
    })?;
    oapi.add("receive_input", |lua, ()| {
        see_world(lua, |world| {
            world.get_resource::<Question>()?.answer.clone()
        })
    })?;
    // ANCHOR_END: input
    // ANCHOR: keys
    oapi.add("simulatebufferedkey", |lua, keys: Variadic<u32>| {
        let Some((&key, with)) = keys.split_first() else {
            return Err(Error::runtime("a key is missing"));
        };
        let with = with.to_vec();
        with_world(lua, |world| {
            if let Some(mut requests) = world.get_resource_mut::<Requests>() {
                requests.add(Request::Key { key, with });
            }
        })
    })?;
    // The callback of a ship gets the keys that are down as a table with their numbers.
    oapi.add("keydown", |_, (keys, key): (Table, u32)| {
        Ok(keys.get::<Option<bool>>(key)?.unwrap_or(false))
    })?;
    oapi.add("resetkey", |_, (keys, key): (Table, u32)| {
        keys.set(key, Value::Nil)
    })?;
    oapi.add("get_keystate", |lua, ()| {
        let keyboard =
            see_world(lua, |world| world.get_resource::<Keyboard>().cloned())?;
        let held = keyboard.unwrap_or_default().held;
        lua.create_table_from(held.into_iter().map(|key| (key, true)))
    })?;
    // ANCHOR_END: keys
    // A key that somebody holds counts again after some seconds of real time.
    // C++: `oapiAcceptDelayedKey`.
    oapi.add("acceptdelayedkey", |lua, (key, seconds): (u32, f64)| {
        let now = see_world(lua, |world| {
            world.get_resource::<Elapsed>().map_or(0.0, |it| it.sum)
        })?;
        let is_early = lua.app_data_ref::<LastKey>().is_some_and(|last| {
            last.key == key && (0.0..seconds).contains(&(now - last.time))
        });
        if !is_early {
            lua.set_app_data(LastKey { key, time: now });
        }
        Ok(!is_early)
    })?;
    Ok(())
}

/// The key that a script has accepted last, and when.
struct LastKey {
    key: u32,
    time: f64,
}
