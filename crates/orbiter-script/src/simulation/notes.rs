//! Texts that a script writes over the picture.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp

use bevy::prelude::*;
use mlua::{Lua, MultiValue, UserData, UserDataMethods, Value};
use orbiter_sim::playback::Caption;
use orbiter_sim::session::OfFlight;

use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::values::words;

// ANCHOR: note
/// A text over the picture. C++: `NOTEHANDLE`.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(OfFlight)]
pub struct Note(pub Caption);

/// The one that a script has made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NoteOf(Entity);

/// Where a new one is and how it looks. C++: `Interpreter::oapiCreateAnnotation`.
fn blank() -> Caption {
    Caption {
        text: String::new(),
        place: [0.03, 0.2, 0.4, 0.4],
        color: [1.0, 0.8, 0.6],
        size: 1.0,
    }
}

impl NoteOf {
    fn change(self, lua: &Lua, act: impl FnOnce(&mut Caption)) -> mlua::Result<()> {
        with_world(lua, |world| {
            // Another script can have taken it away.
            if let Some(mut note) = world.get_mut::<Note>(self.0) {
                act(&mut note.0);
            }
        })
    }
}

impl UserData for NoteOf {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("set_text", |lua, note, text: Value| {
            let text = words(&text);
            note.change(lua, |caption| caption.text = text)
        });
        methods.add_method(
            "set_pos",
            |lua, note, (l, t, r, b): (f64, f64, f64, f64)| {
                note.change(lua, |caption| caption.place = [l, t, r, b])
            },
        );
        methods.add_method("set_size", |lua, note, size: f64| {
            note.change(lua, |caption| caption.size = size)
        });
        methods.add_method("set_colour", |lua, note, color: mlua::Table| {
            let color = [color.get("r")?, color.get("g")?, color.get("b")?];
            note.change(lua, |caption| caption.color = color)
        });
    }
}

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    oapi.add("create_annotation", |lua, _: MultiValue| {
        let note = with_world(lua, |world| world.spawn(Note(blank())).id())?;
        Ok(NoteOf(note))
    })?;
    oapi.add("del_annotation", |lua, note: mlua::UserDataRef<NoteOf>| {
        with_world(lua, |world| world.despawn(note.0)).map(drop)
    })?;
    oapi.add("get_annotations", |lua, ()| {
        let notes = with_world(lua, |world| {
            let mut notes = world.query_filtered::<Entity, With<Note>>();
            notes.iter(world).collect::<Vec<_>>()
        })?;
        notes
            .into_iter()
            .map(|note| lua.create_userdata(NoteOf(note)).map(Value::UserData))
            .collect::<mlua::Result<MultiValue>>()
    })?;
    Ok(())
}
// ANCHOR_END: note
