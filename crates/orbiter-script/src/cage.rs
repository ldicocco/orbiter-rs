//! What a script must not be able to do, and what it gets instead.
//!
//! New: a script of the original can do everything that Lua can, also delete files and
//! start other programs.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use mlua::chunk::ChunkMode;
use mlua::{
    AnyUserData, Error, Function, Lua, LuaString, MetaMethod, MultiValue, Table,
    UserData, UserDataMethods, Value, Variadic,
};
use orbiter_core::dice::Dice;
use orbiter_core::files::Installation;

use crate::functions::{Functions, caller};
use crate::interpreter::write;
use crate::values::words;

// ANCHOR: cage
/// The files that a script can reach. By default there are none.
#[derive(Clone, Debug, Default)]
pub struct Cage {
    /// A script can read everything in here, but change nothing.
    pub orbiter: Option<Installation>,
    /// Whatever it writes goes into this folder, with the same names as in the
    /// installation. When it reads a file again, it gets its own.
    pub own: Option<PathBuf>,
}

/// The largest file that a script can read or write, in bytes.
const LARGEST: u64 = 16 << 20;

/// The parts of a path, if it leads nowhere out of the folder where it begins.
fn steps(path: &str) -> Option<Vec<&str>> {
    let steps = path.split(['/', '\\']);
    let steps = steps.filter(|name| !name.is_empty() && *name != ".");
    // On Windows a name with a colon can be another disk.
    let is_harmless = |name: &str| name != ".." && !name.contains(':');
    steps
        .map(|name| is_harmless(name).then_some(name))
        .collect()
}

impl Cage {
    /// Reads a file: that of the script if it has one with this name, or that of the
    /// installation.
    pub(crate) fn read(&self, path: &str) -> Option<Vec<u8>> {
        let path = steps(path)?.join("/");
        let own = self.own.as_ref().map(Installation::new);
        let folders = own.iter().chain(&self.orbiter);
        let mut files = folders.filter_map(|folder| folder.find(&path).ok());
        let file = files.find(|file| file.is_file())?;
        let size = fs::metadata(&file).ok()?.len();
        (size <= LARGEST).then(|| fs::read(file).ok()).flatten()
    }

    /// Where a script writes a file with this name.
    pub(crate) fn target(&self, path: &str) -> Option<PathBuf> {
        let steps = steps(path).filter(|steps| !steps.is_empty())?;
        Some(self.own.as_ref()?.join(steps.iter().collect::<PathBuf>()))
    }

    /// Deletes a file that a script has written.
    fn remove(&self, path: &str) -> Result<(), String> {
        let own = self.target(path).filter(|file| file.is_file());
        let own = own.ok_or_else(|| format!("{path}: the script has no such file"))?;
        fs::remove_file(own).map_err(|error| format!("{path}: {error}"))
    }
}
// ANCHOR_END: cage

// ANCHOR: file
/// What somebody can do with an open file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rights {
    reads: bool,
    writes: bool,
    /// Whatever it writes comes behind what is there.
    appends: bool,
}

/// An open file. It is read at once, and written when it is closed.
#[derive(Debug)]
pub(crate) struct OpenFile {
    bytes: Vec<u8>,
    position: usize,
    rights: Rights,
    target: Option<PathBuf>,
    is_new: bool,
    ticket: Option<Arc<()>>,
}

/// Every open file has a copy of this. So one can count them.
struct Tickets(Arc<()>);

/// Opens a file for a script. What is in it does not count as memory of Lua, and so
/// there cannot be many of them at once.
pub(crate) fn open(
    lua: &Lua,
    path: &str,
    mode: &str,
) -> mlua::Result<Result<OpenFile, String>> {
    /// So many files can be open.
    const MOST: usize = 16;
    let tickets = lua.app_data_ref::<Tickets>();
    let ticket = tickets.map(|tickets| tickets.0.clone()).unwrap_or_default();
    // Two more copies are here and in the interpreter.
    let is_full = || Arc::strong_count(&ticket) >= MOST + 2;
    if is_full() {
        // Perhaps the script has forgotten some of them.
        lua.gc_collect()?;
    }
    if is_full() {
        return Err(Error::runtime("too many open files"));
    }
    let file = OpenFile::open(&cage_of(lua), path, mode);
    Ok(file.map(|mut file| {
        file.ticket = Some(ticket);
        file
    }))
}

impl OpenFile {
    /// Opens a file with a mode of Lua's `io.open`.
    fn open(cage: &Cage, path: &str, mode: &str) -> Result<Self, String> {
        let kind = mode.chars().next().unwrap_or('r');
        let is_both = mode.contains('+');
        let rights = Rights {
            reads: kind == 'r' || is_both,
            writes: kind != 'r' || is_both,
            appends: kind == 'a',
        };
        let target = cage.target(path).filter(|_| rights.writes);
        if rights.writes && target.is_none() {
            return Err(format!("{path}: a script cannot write here"));
        }
        let old = (kind != 'w').then(|| cage.read(path)).flatten();
        if kind == 'r' && old.is_none() {
            return Err(format!("{path}: No such file or directory"));
        }
        Ok(Self {
            is_new: kind != 'r',
            bytes: old.unwrap_or_default(),
            position: 0,
            rights,
            target,
            ticket: None,
        })
    }

    /// One that is only in the memory, such as the lines of a ship in a scenario.
    pub(crate) fn of(bytes: Vec<u8>) -> Self {
        let rights = Rights {
            reads: true,
            writes: true,
            appends: true,
        };
        Self {
            bytes,
            position: 0,
            rights,
            target: None,
            is_new: false,
            ticket: None,
        }
    }

    /// All of it.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Everything that has not been read.
    fn rest(&self) -> &[u8] {
        self.bytes.get(self.position..).unwrap_or_default()
    }

    fn take(&mut self, count: usize) -> Vec<u8> {
        let count = count.min(self.rest().len());
        let taken = self.rest()[..count].to_vec();
        self.position += count;
        taken
    }

    /// The next line without its end, or `None` behind the last one.
    pub(crate) fn line(&mut self) -> Option<Vec<u8>> {
        let rest = self.rest();
        if rest.is_empty() {
            return None;
        }
        let end = rest.iter().position(|&byte| byte == b'\n');
        let mut line = self.take(end.map_or(usize::MAX, |end| end + 1));
        line.pop_if(|byte| *byte == b'\n');
        line.pop_if(|byte| *byte == b'\r');
        Some(line)
    }

    /// The next number.
    fn number(&mut self) -> Option<f64> {
        let is_space = |byte: &&u8| byte.is_ascii_whitespace();
        self.position += self.rest().iter().take_while(is_space).count();
        let is_part =
            |byte: &&u8| byte.is_ascii_alphanumeric() || b"+-.".contains(byte);
        let count = self.rest().iter().take_while(is_part).count();
        let text = self.take(count);
        str::from_utf8(&text).ok()?.parse().ok()
    }

    pub(crate) fn write(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        if !self.rights.writes {
            return Err("the file is open for reading only");
        }
        if self.bytes.len() as u64 + bytes.len() as u64 > LARGEST {
            return Err("the file is too large");
        }
        if self.rights.appends {
            self.position = self.bytes.len();
        }
        let end = (self.position + bytes.len()).min(self.bytes.len());
        self.bytes.splice(self.position..end, bytes.iter().copied());
        self.position += bytes.len();
        self.is_new = true;
        Ok(())
    }

    /// Writes it to the disk, if something has changed.
    pub(crate) fn save(&mut self) -> Result<(), String> {
        let Some(target) = self.target.as_ref().filter(|_| self.is_new) else {
            return Ok(());
        };
        let folder = target.parent().map_or(Ok(()), fs::create_dir_all);
        folder
            .and_then(|()| fs::write(target, &self.bytes))
            .map_err(|error| format!("{}: {error}", target.display()))?;
        self.is_new = false;
        Ok(())
    }
}

/// A script can forget to close it.
impl Drop for OpenFile {
    fn drop(&mut self) {
        self.save().ok();
    }
}
// ANCHOR_END: file

/// Reads what a format of Lua asks for: `*l`, `*a`, `*n`, or a number of bytes.
fn read(lua: &Lua, file: &mut OpenFile, format: &Value) -> mlua::Result<Value> {
    let string = |bytes: Vec<u8>| lua.create_string(bytes).map(Value::String);
    if let Some(count) = lua.coerce_integer(format.clone())? {
        if file.rest().is_empty() {
            return Ok(Value::Nil);
        }
        return string(file.take(usize::try_from(count).unwrap_or(0)));
    }
    let format = words(format);
    match format.trim_start_matches('*').chars().next() {
        Some('l') => file.line().map_or(Ok(Value::Nil), string),
        Some('a') => string(file.take(usize::MAX)),
        Some('n') => Ok(file.number().map_or(Value::Nil, Value::Number)),
        _ => Err(Error::runtime(format!("read: unknown format {format}"))),
    }
}

/// The methods of a file in Lua.
impl UserData for OpenFile {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("read", |lua, file, formats: Variadic<Value>| {
            if !file.rights.reads {
                return Err(Error::runtime("read: the file is open for writing only"));
            }
            if formats.is_empty() {
                let line = file.line().map(|line| lua.create_string(line));
                let line = line.transpose()?.map_or(Value::Nil, Value::String);
                return Ok(MultiValue::from_iter([line]));
            }
            formats
                .iter()
                .map(|format| read(lua, file, format))
                .collect()
        });
        methods.add_method_mut("write", |_, file, texts: Variadic<LuaString>| {
            for text in texts.iter() {
                file.write(&text.as_bytes()).map_err(Error::runtime)?;
            }
            Ok(true)
        });
        methods.add_method_mut(
            "seek",
            |_, file, (from, by): (Option<String>, Option<i64>)| {
                let start = match from.as_deref() {
                    Some("set") => 0,
                    Some("end") => file.bytes.len(),
                    _ => file.position,
                };
                let start = i64::try_from(start).unwrap_or(0);
                let place = start.saturating_add(by.unwrap_or(0));
                file.position =
                    usize::try_from(place).unwrap_or(0).min(file.bytes.len());
                Ok(file.position as u64)
            },
        );
        methods.add_method_mut("flush", |_, file, ()| {
            file.save().map(|()| true).map_err(Error::runtime)
        });
        methods.add_function("close", |_, file: AnyUserData| {
            let mut file = file.take::<Self>()?;
            file.save().map(|()| true).map_err(Error::runtime)
        });
        methods.add_function("lines", |lua, file: AnyUserData| lines(lua, file));
        methods.add_meta_method(MetaMethod::ToString, |_, _, ()| Ok("file"));
    }
}

/// A function that gives the next line whenever it is called.
fn lines(lua: &Lua, file: AnyUserData) -> mlua::Result<Function> {
    lua.create_function(move |lua, _: MultiValue| {
        let line = file.borrow_mut::<OpenFile>()?.line();
        line.map(|line| lua.create_string(line)).transpose()
    })
}

/// The cage of a script.
pub(crate) fn cage_of(lua: &Lua) -> Cage {
    let cage = lua.app_data_ref::<Cage>();
    cage.map_or_else(Cage::default, |cage| cage.clone())
}

// ANCHOR: close
/// Closes the cage: takes away what is dangerous, and puts something harmless in its place.
pub(crate) fn close(lua: &Lua, cage: Cage) -> mlua::Result<()> {
    lua.set_app_data(cage);
    lua.set_app_data(Tickets(Arc::default()));
    lua.set_app_data(Dice(1));
    let globals = lua.globals();

    // Lua can also load its own machine code, and does not check it.
    let load = |lua: &Lua, code: &[u8], name: String| {
        let chunk = lua.load(code).set_name(name).set_mode(ChunkMode::Text);
        match chunk.into_function() {
            Ok(function) => Ok((Some(function), None)),
            Err(error) => Ok((None, Some(crate::interpreter::explain(&error)))),
        }
    };
    let main = Functions::new(lua, "", globals.clone());
    main.add(
        "loadstring",
        move |lua, (code, name): (LuaString, Option<String>)| {
            let name = name.unwrap_or_else(|| "=line".to_owned());
            load(lua, &code.as_bytes(), name)
        },
    )?;
    main.add("loadfile", move |lua, path: String| {
        match cage_of(lua).read(&path) {
            Some(code) => {
                load(lua, &code, format!("@{}", path.trim_start_matches("./")))
            }
            None => Ok((None, Some(format!("cannot open {path}")))),
        }
    })?;
    main.add("print", |lua, values: MultiValue| {
        write(lua, line_of(&values), false);
        Ok(())
    })?;
    for name in ["load", "newproxy", "gcinfo"] {
        globals.set(name, Value::Nil)?;
    }

    let os: Table = globals.get("os")?;
    for pair in os.pairs::<String, Value>() {
        let (name, _) = pair?;
        if !["clock", "date", "difftime", "time"].contains(&name.as_str()) {
            os.set(name.as_str(), forbidden(lua, format!("os.{name}"))?)?;
        }
    }
    Functions::new(lua, "os", os).add("remove", |lua, path: String| {
        Ok(match cage_of(lua).remove(&path) {
            Ok(()) => (Some(true), None),
            Err(problem) => (None, Some(problem)),
        })
    })?;

    let io = lua.create_table()?;
    let files = Functions::new(lua, "io", io.clone());
    files.add("open", |lua, (path, mode): (String, Option<String>)| {
        let mode = mode.as_deref().unwrap_or("r");
        Ok(match open(lua, &path, mode)? {
            Ok(file) => (Some(lua.create_userdata(file)?), None),
            Err(problem) => (None, Some(problem)),
        })
    })?;
    files.add("lines", |lua, path: String| {
        let file = open(lua, &path, "r")?.map_err(Error::runtime)?;
        let file = lua.create_userdata(file)?;
        lines(lua, file)
    })?;
    files.add("write", |lua, values: MultiValue| {
        write(lua, line_of(&values), false);
        Ok(())
    })?;
    io.set("popen", forbidden(lua, "io.popen".to_owned())?)?;
    globals.set("io", io)?;
    chance(lua, &globals.get("math")?)?;
    look_inside(lua)
}
// ANCHOR_END: close

/// A function that only says why it does nothing.
fn forbidden(lua: &Lua, name: String) -> mlua::Result<Function> {
    lua.create_function(move |lua, _: MultiValue| {
        let text = format!("{}{name}: a script cannot do this here", caller(lua));
        Err::<(), _>(Error::runtime(text))
    })
}

/// Several values in one line, as `print` shows them.
pub(crate) fn line_of(values: &MultiValue) -> String {
    let words: Vec<_> = values.iter().map(words).collect();
    words.join("\t")
}

// ANCHOR: chance
/// Random numbers that are the same in every flight.
fn chance(lua: &Lua, math: &Table) -> mlua::Result<()> {
    let math = Functions::new(lua, "math", math.clone());
    math.add("random", |lua, (low, high): (Option<f64>, Option<f64>)| {
        let part = roll(lua);
        let (low, high) = match (low, high) {
            (None, _) => return Ok(part),
            (Some(high), None) => (1.0, high),
            (Some(low), Some(high)) => (low, high),
        };
        if high < low {
            return Err(Error::runtime("the interval is empty"));
        }
        Ok((low + part * (high - low + 1.0)).floor())
    })?;
    math.add("randomseed", |lua, seed: f64| {
        lua.set_app_data(Dice(seed.to_bits()));
        Ok(())
    })?;
    Ok(())
}

/// The next random number, from 0 to 1.
pub(crate) fn roll(lua: &Lua) -> f64 {
    let dice = lua.app_data_mut::<Dice>();
    dice.map_or(0.0, |mut dice| dice.roll())
}
// ANCHOR_END: chance

/// The harmless part of Lua's library `debug`.
fn look_inside(lua: &Lua) -> mlua::Result<()> {
    let debug = lua.create_table()?;
    let functions = Functions::new(lua, "debug", debug.clone());
    functions.add("getinfo", |lua, (level, _): (usize, Option<String>)| {
        let seen = lua.inspect_stack(level, |debug| {
            let source = debug.source();
            let text =
                |text: Option<std::borrow::Cow<str>>| text.map(|it| it.into_owned());
            let line = debug.current_line();
            (
                source.what,
                text(source.source),
                text(source.short_src),
                line,
            )
        });
        let Some((what, source, short, line)) = seen else {
            return Ok(None);
        };
        let info = lua.create_table()?;
        info.set("what", what)?;
        info.set("source", source)?;
        info.set("short_src", short)?;
        info.set("currentline", line)?;
        Ok(Some(info))
    })?;
    functions.add("traceback", |lua, message: Option<String>| {
        lua.traceback(message.as_deref(), 1)
    })?;
    lua.globals().set("debug", debug)
}
