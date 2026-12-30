//! Files with lines such as `item = value`, and the lines of a scenario.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp, Src/Orbiter/OrbiterAPI.cpp

use std::fmt;

use mlua::{Error, FromLua, IntoLua, Lua, UserDataRefMut, Value};
use orbiter_core::files::decode;
use orbiter_core::glam::DVec3;

use crate::cage::{OpenFile, cage_of};
use crate::functions::Functions;
use crate::interpreter::with_world;
use crate::requests::{Request, Requests};
use crate::values::{Vector, general, words};

// ANCHOR: open
/// The path of a file in the installation. The numbers are those of the table `PATH_ROOT`.
/// C++: `oapiOpenFile`.
fn path_of(name: &str, root: u32) -> mlua::Result<String> {
    Ok(match root {
        0 => name.to_owned(),
        1 => format!("Config/{name}"),
        2 => format!("Scenarios/{name}.scn"),
        3 => format!("Textures/{name}.dds"),
        4 => format!("Textures2/{name}.dds"),
        5 => format!("Meshes/{name}.msh"),
        6 => format!("Modules/{name}"),
        _ => return Err(Error::runtime("use the numbers of PATH_ROOT")),
    })
}

fn open(lua: &Lua, path: &str, access: u32) -> mlua::Result<Option<OpenFile>> {
    let mode = match access {
        0 | 3 => "r",
        1 => "w",
        2 => "a",
        _ => return Err(Error::runtime("use the numbers of FILE_ACCESS_MODE")),
    };
    match OpenFile::open(&cage_of(lua), path, mode) {
        Ok(file) => Ok(Some(file)),
        // In the original a file that is missing opens like one that is empty. Only
        // `FILE_IN_ZEROONFAIL` says that it is not there.
        Err(_) if access == 0 => Ok(Some(OpenFile::of(Vec::new()))),
        Err(_) if access == 3 => Ok(None),
        Err(problem) => Err(Error::runtime(problem)),
    }
}
// ANCHOR_END: open

// ANCHOR: items
/// The value behind `name =` in a file, wherever it stands. C++: `GetItemString`.
fn item(file: &OpenFile, name: &str) -> Option<String> {
    let text = decode(file.bytes());
    text.lines().find_map(|line| {
        let line = line.split(';').next()?;
        let (own, value) = line.split_once('=')?;
        let is_it = own.trim().eq_ignore_ascii_case(name.trim());
        is_it.then(|| value.trim().to_owned())
    })
}

/// Reads something like a file of the original does.
type Read<T> = fn(&str) -> Option<T>;

fn number(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

fn whole(text: &str) -> Option<f64> {
    number(text).map(f64::trunc)
}

fn flag(text: &str) -> Option<bool> {
    [("TRUE", true), ("FALSE", false)]
        .into_iter()
        .find(|(word, _)| text.eq_ignore_ascii_case(word))
        .map(|(_, flag)| flag)
}

fn vector(text: &str) -> Option<Vector> {
    let mut numbers = text.split_whitespace().map(str::parse);
    let mut next = || numbers.next()?.ok();
    Some(Vector(DVec3::new(next()?, next()?, next()?)))
}
// ANCHOR_END: items

/// How a value stands in a file.
fn float_word(value: f64) -> String {
    general(value)
}

fn whole_word(value: f64) -> String {
    value.trunc().to_string()
}

fn flag_word(value: bool) -> String {
    let word = if value { "TRUE" } else { "FALSE" };
    word.to_owned()
}

fn vector_word(Vector(value): Vector) -> String {
    value.to_array().map(general).join(" ")
}

fn text_word(value: Value) -> String {
    words(&value)
}

fn write(file: &mut OpenFile, line: impl fmt::Display) -> mlua::Result<()> {
    let line = format!("{line}\n");
    file.write(line.as_bytes()).map_err(Error::runtime)
}

fn add_reader<T: IntoLua + 'static>(
    oapi: &Functions,
    kind: &str,
    read: Read<T>,
) -> mlua::Result<()> {
    let name = format!("readitem_{kind}");
    oapi.add(
        &name,
        move |_, (file, name): (UserDataRefMut<OpenFile>, String)| {
            Ok(item(&file, &name).and_then(|text| read(&text)))
        },
    )?;
    Ok(())
}

/// Adds the two functions that write an item: one for files in general, and one for the
/// state of a ship in a scenario.
fn add_writers<T: FromLua + 'static>(
    oapi: &Functions,
    kind: &str,
    word: fn(T) -> String,
) -> mlua::Result<()> {
    type Arguments<T> = (UserDataRefMut<OpenFile>, String, T);
    let name = format!("writeitem_{kind}");
    oapi.add(&name, move |_, (mut file, item, value): Arguments<T>| {
        write(&mut file, format_args!("{item} = {}", word(value)))
    })?;
    let name = format!("writescenario_{kind}");
    oapi.add(&name, move |_, (mut file, item, value): Arguments<T>| {
        write(&mut file, format_args!("  {item} {}", word(value)))
    })?;
    Ok(())
}

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    oapi.add(
        "openfile",
        |lua, (name, access, root): (String, u32, Option<u32>)| {
            open(lua, &path_of(&name, root.unwrap_or(0))?, access)
        },
    )?;
    // `closefile(nil)` is allowed, and does nothing.
    oapi.add(
        "closefile",
        |_, (file, _): (Value, Option<u32>)| match file {
            Value::UserData(file) => {
                file.take::<OpenFile>()?.save().map_err(Error::runtime)
            }
            _ => Ok(()),
        },
    )?;
    oapi.add(
        "writeline",
        |_, (mut file, line): (UserDataRefMut<OpenFile>, Value)| {
            write(&mut file, words(&line))
        },
    )?;

    add_reader(oapi, "string", |text| Some(text.to_owned()))?;
    add_reader(oapi, "float", number)?;
    add_reader(oapi, "int", whole)?;
    add_reader(oapi, "bool", flag)?;
    add_reader(oapi, "vec", vector)?;
    add_writers(oapi, "string", text_word)?;
    add_writers(oapi, "float", float_word)?;
    add_writers(oapi, "int", whole_word)?;
    add_writers(oapi, "bool", flag_word)?;
    add_writers(oapi, "vec", vector_word)?;

    // ANCHOR: scenario
    // The lines of one ship in a scenario, until `END`.
    oapi.add(
        "readscenario_nextline",
        |lua, mut file: UserDataRefMut<OpenFile>| {
            let line = file.line();
            let line = line.map(|line| decode(line.trim_ascii()).into_owned());
            let line = line.filter(|line| !line.eq_ignore_ascii_case("END"));
            line.map(|line| lua.create_string(line)).transpose()
        },
    )?;
    // ANCHOR_END: scenario
    oapi.add(
        "savescenario",
        |lua, (name, _): (String, Option<String>)| {
            with_world(lua, |world| {
                let requests = world.get_resource_mut::<Requests>();
                let is_heard = requests.is_some();
                if let Some(mut requests) = requests {
                    requests.add(Request::Save(name));
                }
                is_heard
            })
        },
    )?;
    Ok(())
}
