//! One script: what it can see, how it waits, and how far it may go.
//!
//! Port of: Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp, Script/oapi_init.lua
//!
//! The original gives every interpreter a thread of the operating system, and two locks
//! make sure that it runs only while the simulation waits. Here a script is a coroutine:
//! a function that can pause.

use std::collections::VecDeque;
use std::mem;

use bevy::prelude::{Entity, World};
use mlua::chunk::ChunkMode;
use mlua::{
    AnyUserData, Error, Function, HookTriggers, IntoLuaMulti, Lua, LuaOptions,
    MultiValue, StdLib, Thread, VmState,
};

use crate::asking::{DRAFTS, Focused, METHODS};
use crate::cage::{self, Cage};
use crate::functions::{Functions, place};
use crate::{arithmetic, draft, names, questions, simulation, tables, vessel};

// ANCHOR: line
/// Something that a script has written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The text, without a line break at its end.
    pub text: String,
    /// Whether it tells of a mistake.
    pub is_error: bool,
}
// ANCHOR_END: line

/// So many lines somebody can read again.
pub(crate) const LINES: usize = 1000;

/// What a script has written since somebody has asked for it: the last lines.
#[derive(Default)]
struct Transcript(VecDeque<Line>);

/// The ship to which a script belongs, if it is a part of one.
#[derive(Clone, Copy)]
pub(crate) struct Owner(pub(crate) Option<Entity>);

// ANCHOR: world
/// The world, for as long as somebody lends it to a script.
struct Here(AnyUserData);

fn here(lua: &Lua) -> mlua::Result<AnyUserData> {
    let here = lua.app_data_ref::<Here>();
    let here = here.map(|here| here.0.clone());
    here.ok_or_else(|| Error::runtime("there is no flight yet"))
}

/// Whether there is a world at the moment.
pub(crate) fn has_world(lua: &Lua) -> bool {
    lua.app_data_ref::<Here>().is_some()
}

/// Lets a function that a script has called look at the world, or change it.
pub(crate) fn with_world<R>(
    lua: &Lua,
    act: impl FnOnce(&mut World) -> R,
) -> mlua::Result<R> {
    let changed = here(lua)?.borrow_mut_scoped(act);
    changed.map_err(|error| match error {
        Error::UserDataBorrowMutError => {
            Error::runtime("nothing can change while a flight is saved")
        }
        other => other,
    })
}

/// Lets such a function only look at the world.
pub(crate) fn see_world<R>(
    lua: &Lua,
    look: impl FnOnce(&World) -> R,
) -> mlua::Result<R> {
    here(lua)?.borrow_scoped(look)
}

/// How somebody lends the world to a script.
pub(crate) enum Loan<'a> {
    /// The script can change it.
    Whole(&'a mut World),
    /// The script can only look at it.
    Glance(&'a World),
    /// There is no world.
    Nothing,
}

/// Lends the world to a script. When `act` returns, nobody in Lua can reach it any more.
fn lend<R>(
    lua: &Lua,
    world: Loan,
    act: impl FnOnce() -> mlua::Result<R>,
) -> mlua::Result<R> {
    lua.scope(|scope| {
        let here = match world {
            Loan::Whole(world) => scope.create_any_userdata_ref_mut(world)?,
            Loan::Glance(world) => scope.create_any_userdata_ref(world)?,
            Loan::Nothing => return act(),
        };
        lua.set_app_data(Here(here));
        let result = act();
        lua.remove_app_data::<Here>();
        result
    })
}
// ANCHOR_END: world

// ANCHOR: patience
/// How many instructions a script has worked without a pause.
#[derive(Default)]
struct Worked(u32);

/// So many instructions are possible between two pauses. It takes about a tenth of a
/// second.
const PATIENCE: u32 = 10_000_000;
/// How often somebody looks.
const GLANCE: u32 = 10_000;
/// Every coroutine counts for itself, and nobody looks at one that is shorter. So it
/// counts as this many instructions when a script goes on with one.
const RESUME: u32 = 1_000;

const TOO_LONG: &str = "the script works without a pause, call proc.skip()";

fn is_overdue(lua: &Lua) -> bool {
    lua.app_data_ref::<Worked>()
        .is_some_and(|worked| worked.0 > PATIENCE)
}

/// Counts more instructions. The answer is whether these are too many.
fn count(lua: &Lua, instructions: u32) -> bool {
    if let Some(mut worked) = lua.app_data_mut::<Worked>() {
        worked.0 = worked.0.saturating_add(instructions);
    }
    is_overdue(lua)
}

/// Stops a script that works too long. It counts instructions and not seconds, so that the
/// same script stops at the same place on every computer.
fn limit(lua: &Lua) -> mlua::Result<()> {
    lua.set_app_data(Worked::default());
    let triggers = HookTriggers::new().every_nth_instruction(GLANCE);
    lua.set_global_hook(triggers, |lua, debug| {
        if count(lua, GLANCE) {
            return Err(Error::runtime(format!("{}{TOO_LONG}", place(debug))));
        }
        Ok(VmState::Continue)
    })
}
// ANCHOR_END: patience

// ANCHOR: interpreter
/// A Lua state with everything that a script needs, and the script that is running in it.
/// C++: `Interpreter`.
pub struct Interpreter {
    lua: Lua,
    /// The script, until it has ended.
    trunk: Option<Thread>,
    /// Lets the jobs in the background do their part of a step.
    idle: Function,
    /// How many of them there are.
    jobs: usize,
    /// Whether the script has asked for its end, and for that of its jobs.
    has_ended: bool,
}

impl Interpreter {
    /// So much memory a script can have, in bytes.
    const MEMORY: usize = 64 << 20;

    /// An interpreter for a script that can open these files. If it is a part of a ship,
    /// this ship is its `owner`. C++: `Interpreter::Initialise`.
    pub fn new(cage: Cage, owner: Option<Entity>) -> mlua::Result<Self> {
        let libraries = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::OS;
        let lua = Lua::new_with(libraries, LuaOptions::default())?;
        lua.set_memory_limit(Self::MEMORY)?;
        lua.set_app_data(Transcript::default());
        lua.set_app_data(Owner(owner));
        limit(&lua)?;
        cage::close(&lua, cage)?;
        tables::fill(&lua)?;
        arithmetic::add(&lua)?;
        library(&lua)?;
        let init = lua.load(include_str!("init.lua")).set_name("@init.lua");
        init.exec()?;
        let idle = lua.globals().get("_idle")?;
        Ok(Self {
            lua,
            trunk: None,
            idle,
            jobs: 0,
            has_ended: false,
        })
    }
}
// ANCHOR_END: interpreter

// ANCHOR: library
/// Fills the tables with everything that a script can call.
fn library(lua: &Lua) -> mlua::Result<()> {
    let [table, methods, drafts] = [(); 3].map(|()| lua.create_table());
    let [table, methods, drafts] = [table?, methods?, drafts?];
    let oapi = Functions::new(lua, "oapi", table.clone());
    let ship = Functions::new(lua, "v", methods.clone());
    draft::add(&Functions::new(lua, "vi", drafts.clone()), &oapi)?;
    questions::add(&ship, &oapi)?;
    simulation::add(&oapi)?;
    simulation::add_terminal(lua)?;
    vessel::add(&ship)?;
    vessel::add_table(lua)?;
    names::watch(lua, &table)?;
    lua.globals().set("focus", lua.create_userdata(Focused)?)?;
    lua.set_named_registry_value(METHODS, methods)?;
    lua.set_named_registry_value(DRAFTS, drafts)?;
    lua.globals().set("oapi", table)
}
// ANCHOR_END: library

// ANCHOR: step
impl Interpreter {
    /// Begins with a script. The first part of it runs in the next step.
    /// C++: `Interpreter::RunChunk`.
    pub fn begin(&mut self, code: &[u8], name: &str) -> mlua::Result<()> {
        let chunk = self.lua.load(code).set_name(name).set_mode(ChunkMode::Text);
        self.trunk = Some(self.lua.create_thread(chunk.into_function()?)?);
        Ok(())
    }

    /// Lets the script work until it waits, and then, if time passes, each of its jobs. If
    /// it makes a mistake, this is its end, but not that of the jobs.
    pub fn step(&mut self, world: &mut World, time_passes: bool) -> mlua::Result<()> {
        if self.has_ended {
            return Ok(());
        }
        self.lua.set_app_data(Worked::default());
        let (trunk, idle) = (&self.trunk, &self.idle);
        let result = lend(&self.lua, Loan::Whole(world), || {
            let result = match trunk {
                Some(trunk) => trunk.resume::<MultiValue>(()).map(drop),
                None => Ok(()),
            };
            Ok((result, idle.call(time_passes)))
        });
        let (result, jobs) = result?;
        self.trunk.take_if(|trunk| !trunk.is_resumable());
        self.jobs = jobs.unwrap_or(0);
        if self.lua.remove_app_data::<Ended>().is_some() {
            (self.trunk, self.jobs, self.has_ended) = (None, 0, true);
            return Ok(());
        }
        result
    }

    /// Whether the script has not ended yet. C++: `Interpreter::IsBusy`.
    pub fn is_busy(&self) -> bool {
        self.trunk.is_some()
    }

    /// How many jobs run in the background.
    pub fn jobs(&self) -> usize {
        self.jobs
    }

    /// Takes away what the script has written.
    pub fn take_lines(&self) -> Vec<Line> {
        let transcript = self.lua.app_data_mut::<Transcript>();
        transcript.map_or_else(Vec::new, |mut it| mem::take(&mut it.0).into())
    }
}
// ANCHOR_END: step

// ANCHOR: call
impl Interpreter {
    /// Does something with the script that cannot wait.
    pub(crate) fn with<R>(
        &self,
        world: Loan,
        act: impl FnOnce(&Lua) -> mlua::Result<R>,
    ) -> mlua::Result<R> {
        self.lua.set_app_data(Worked::default());
        lend(&self.lua, world, || act(&self.lua))
    }

    /// Calls a global function of the script, if it has it.
    pub(crate) fn call(
        &self,
        world: Loan,
        name: &str,
        arguments: impl IntoLuaMulti,
    ) -> mlua::Result<Option<MultiValue>> {
        let function = self.lua.globals().raw_get::<Option<Function>>(name)?;
        let Some(function) = function else {
            return Ok(None);
        };
        self.with(world, |_| function.call(arguments).map(Some))
    }
}
// ANCHOR_END: call

/// Writes something down for the terminal. After its own end, a script has nothing to
/// say.
pub(crate) fn write(lua: &Lua, mut text: String, is_error: bool) {
    /// The longest text of one line, in bytes.
    const LONGEST: usize = 1 << 16;
    if lua.app_data_ref::<Ended>().is_some() {
        return;
    }
    text.truncate(text.floor_char_boundary(LONGEST));
    if let Some(mut transcript) = lua.app_data_mut::<Transcript>() {
        transcript.0.push_back(Line { text, is_error });
        if transcript.0.len() > LINES {
            transcript.0.pop_front();
        }
    }
}

// ANCHOR: end
/// The script has asked for its own end.
struct Ended;

/// Ends the script. It is an error that nobody can catch, and that nobody sees.
pub(crate) fn end(lua: &Lua) -> mlua::Result<()> {
    lua.set_app_data(Ended);
    // Whoever tries to catch this makes no further step.
    lua.set_app_data(Worked(u32::MAX));
    Err(Error::runtime("the script has ended"))
}
// ANCHOR_END: end

/// Whether a script has worked too long. For `init.lua`.
pub(crate) fn overdue(lua: &Lua, (): ()) -> mlua::Result<bool> {
    Ok(is_overdue(lua))
}

/// A script goes on with a coroutine, if there is still time. For `init.lua`.
pub(crate) fn resume(lua: &Lua, (): ()) -> mlua::Result<()> {
    if count(lua, RESUME) {
        return Err(Error::runtime(TOO_LONG));
    }
    Ok(())
}

// ANCHOR: explain
/// A mistake of a script in one line, for somebody who reads it and not for a debugger.
pub fn explain(error: &Error) -> String {
    match error {
        Error::RuntimeError(text) | Error::SyntaxError { message: text, .. } => {
            text.lines().next().unwrap_or_default().to_owned()
        }
        Error::CallbackError { cause, .. } => explain(cause),
        Error::MemoryError(_) => "the script needs too much memory".to_owned(),
        other => other.to_string(),
    }
}
// ANCHOR_END: explain
