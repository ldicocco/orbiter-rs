//! Scripts as a part of the world: they work a little in every step.
//!
//! Port of: Src/Orbiter/Script.cpp
//!
//! The original gives each script a thread, in a library of its own. Here they take turns
//! in one system, and nothing comes from that library.

use std::collections::VecDeque;

use bevy::prelude::*;
use mlua::{IntoLuaMulti, MultiValue};
use orbiter_core::files::Installation;
use orbiter_sim::air_pilot::AirPilot;
use orbiter_sim::session::{BeginFlight, FlightResources, OfFlight};
use orbiter_sim::{Clock, SimStep, loading, modules::Moment};

use crate::asking::Ship;
use crate::cage::Cage;
use crate::interpreter::{Interpreter, Line, Loan, explain};
use crate::requests::{
    DebugLine, Elapsed, Keyboard, Lens, Question, Request, Requests,
};
use crate::{air_pilot, asking, helm, quadcopter};

// ANCHOR: script
/// A script that runs, or a terminal in which somebody types one line after the other.
#[derive(Component)]
#[require(OfFlight)]
pub struct Script {
    /// What people call it.
    pub name: String,
    /// What it has written, and what somebody has typed.
    pub lines: Vec<Line>,
    /// Its place among all scripts. They work in this order.
    number: usize,
    /// While the script works, this is empty: a script cannot reach itself.
    interpreter: Option<Interpreter>,
    /// What somebody has typed and what has not begun yet.
    typed: VecDeque<String>,
}

/// Which files the scripts of this program can reach. If it names no installation, it is
/// that from which the ships of the flight come.
#[derive(Resource, Clone, Debug, Default)]
pub struct Scripts(pub Cage);

/// The cage of a script that begins now.
fn cage(world: &World) -> Cage {
    let scripts = world.get_resource::<Scripts>();
    let Cage { orbiter, own } = scripts.cloned().unwrap_or_default().0;
    let orbiter = orbiter.or_else(|| loading::installation(world).cloned());
    Cage { orbiter, own }
}
// ANCHOR_END: script

impl Script {
    /// So many lines somebody can read again.
    const LINES: usize = 1000;

    /// Types a line. It begins as soon as everything before it has ended.
    pub fn enter(&mut self, line: &str) {
        self.write(Line {
            text: format!("> {line}"),
            is_error: false,
        });
        self.typed.push_back(line.to_owned());
    }

    fn new(world: &mut World, name: &str, interpreter: Option<Interpreter>) -> Self {
        let mut scripts = world.query::<&Self>();
        let last = scripts.iter(world).map(|script| script.number).max();
        Self {
            name: name.to_owned(),
            lines: Vec::new(),
            number: last.map_or(0, |last| last + 1),
            interpreter,
            typed: VecDeque::new(),
        }
    }

    /// Its place among all scripts.
    pub(crate) fn number(&self) -> usize {
        self.number
    }

    /// What runs it, unless it is running just now.
    pub(crate) fn interpreter(&self) -> Option<&Interpreter> {
        self.interpreter.as_ref()
    }

    /// Whether it still has something to do.
    pub fn is_busy(&self) -> bool {
        let interpreter = self.interpreter.as_ref();
        let works = interpreter.is_some_and(|it| it.is_busy() || it.jobs() > 0);
        works || !self.typed.is_empty()
    }

    fn write(&mut self, line: Line) {
        self.lines.push(line);
        let superfluous = self.lines.len().saturating_sub(Self::LINES);
        self.lines.drain(..superfluous);
    }

    fn complain(&mut self, text: String) {
        let is_error = true;
        self.write(Line { text, is_error });
    }
}

// ANCHOR: open
/// Opens a terminal that waits for its first line.
pub fn open(world: &mut World, name: &str) -> Entity {
    let script = match Interpreter::new(cage(world), None) {
        Ok(interpreter) => Script::new(world, name, Some(interpreter)),
        Err(error) => {
            let mut script = Script::new(world, name, None);
            script.complain(explain(&error));
            script
        }
    };
    world.spawn(script).id()
}

/// Opens a terminal for whoever flies a ship. It knows the ship by the name `V`, and if the
/// ship has an autopilot that is a script, it can use it. C++: `MFDInterpreter::SetSelf`.
pub fn open_for(world: &mut World, name: &str, ship: Option<Entity>) -> Entity {
    let entity = open(world, name);
    let Some(ship) = ship else { return entity };
    let known = take(world, entity, |script, world| {
        script.with(Loan::Whole(world), |lua| lua.globals().set("V", Ship(ship)))
    });
    if known.is_ok() && world.get::<AirPilot>(ship).is_some() {
        begin_file(world, entity, air_pilot::FILE);
    }
    entity
}

/// Makes a script a part of its ship.
pub(crate) fn attach(world: &mut World, ship: Entity, name: &str, it: Interpreter) {
    let script = Script::new(world, name, Some(it));
    world.entity_mut(ship).insert(script);
}

/// Starts a file from the folder `Script`. Its name has no `.lua` at its end.
/// C++: `ScriptInterface::RunInterpreter`.
pub fn run(world: &mut World, file: &str) -> Entity {
    let entity = open(world, file);
    begin_file(world, entity, file);
    entity
}

/// Lets a script begin with a file.
fn begin_file(world: &mut World, entity: Entity, file: &str) {
    let path = format!("Script/{}.lua", file.replace('\\', "/"));
    let code = cage(world).read(&path);
    if let Some(mut script) = world.get_mut::<Script>(entity) {
        let started = match (&mut script.interpreter, code) {
            (Some(it), Some(code)) => it.begin(&code, &format!("@{path}")),
            (_, None) => Err(mlua::Error::runtime(format!("there is no {path}"))),
            (None, _) => Ok(()),
        };
        if let Err(error) = started {
            let problem = explain(&error);
            script.complain(problem.clone());
            announce(world, problem);
        }
    }
}

/// Tells the pilot about a mistake in a script that is running somewhere.
fn announce(world: &mut World, problem: String) {
    if let Some(mut requests) = world.get_resource_mut::<Requests>() {
        requests.add(Request::Notice(problem));
    }
}
// ANCHOR_END: open

// ANCHOR: work
/// Lets every script do its part of a step.
pub(crate) fn work(world: &mut World) {
    let clock = world.resource::<Clock>();
    let step = clock.step() / clock.warp();
    let mut elapsed = world.resource_mut::<Elapsed>();
    elapsed.sum += step;
    elapsed.step = step;
    for entity in all(world) {
        continue_with(world, entity, true);
    }
}

/// All scripts of this flight, in the order in which they work.
pub fn all(world: &mut World) -> Vec<Entity> {
    let mut scripts = world.query::<(Entity, &Script)>();
    let mut scripts: Vec<_> = scripts
        .iter(world)
        .map(|(entity, script)| (script.number, entity))
        .collect();
    scripts.sort_unstable();
    scripts.into_iter().map(|(_, entity)| entity).collect()
}

// ANCHOR: take
/// Does something with a script and the world. For so long the script is not in the world,
/// because it gets the world. Whatever it writes, and its mistakes, go to its lines.
fn take<R: Default>(
    world: &mut World,
    entity: Entity,
    act: impl FnOnce(&mut Interpreter, &mut World) -> mlua::Result<R>,
) -> mlua::Result<R> {
    let script = world.get_mut::<Script>(entity);
    let interpreter = script.and_then(|mut script| script.interpreter.take());
    let Some(mut interpreter) = interpreter else {
        return Ok(R::default());
    };
    let result = act(&mut interpreter, world);
    // It can have deleted its own ship.
    if let Some(mut script) = world.get_mut::<Script>(entity) {
        for line in interpreter.take_lines() {
            script.write(line);
        }
        if let Err(error) = &result {
            script.complain(explain(error));
        }
        script.interpreter = Some(interpreter);
    }
    result
}
// ANCHOR_END: take

/// Lets one script work until it waits. Without time, its jobs go on waiting.
fn continue_with(world: &mut World, entity: Entity, time_passes: bool) {
    let script = world.get_mut::<Script>(entity);
    let line = script.and_then(|mut script| {
        let is_free = script.interpreter.as_ref().is_some_and(|it| !it.is_busy());
        is_free.then(|| script.typed.pop_front()).flatten()
    });
    let is_new = line.is_some();
    let result: mlua::Result<()> = take(world, entity, |script, world| {
        if let Some(line) = line {
            script.begin(line.as_bytes(), "=line")?;
        }
        script.step(world, time_passes)
    });
    // Whoever has just typed something looks at the lines of the script anyway.
    if let Err(error) = result
        && !is_new
    {
        announce(world, explain(&error));
    }
}

/// Calls a function of a script, if it has it. This function cannot wait.
pub(crate) fn call(
    world: &mut World,
    entity: Entity,
    name: &str,
    arguments: impl IntoLuaMulti,
) -> mlua::Result<Option<MultiValue>> {
    take(world, entity, |script, world| {
        script.call(Loan::Whole(world), name, arguments)
    })
}
// ANCHOR_END: work

/// Lets the scripts answer what somebody has typed, although the time stands still. One
/// that waits goes on waiting.
pub fn answer(world: &mut World) {
    let has_question = |script: &Script| {
        let is_free = script.interpreter.as_ref().is_some_and(|it| !it.is_busy());
        is_free && !script.typed.is_empty()
    };
    for entity in all(world) {
        if world.get::<Script>(entity).is_some_and(has_question) {
            continue_with(world, entity, false);
        }
    }
}

// ANCHOR: plugin
/// Starts the script of a scenario together with the flight.
fn begin(world: &mut World) {
    if let Some(file) = loading::script(world) {
        run(world, &file);
    }
}

/// Adds scripts to a program.
#[derive(Clone, Debug, Default)]
pub struct ScriptPlugin {
    /// The files that they can reach.
    pub cage: Cage,
}

impl ScriptPlugin {
    /// Scripts that can read an installation, and write nothing.
    pub fn reading(orbiter: Installation) -> Self {
        Self {
            cage: Cage {
                orbiter: Some(orbiter),
                own: None,
            },
        }
    }
}

impl Plugin for ScriptPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Scripts(self.cage.clone()))
            .init_resource::<Lens>()
            .init_resource::<Keyboard>()
            .init_flight_resource::<Requests>()
            .init_flight_resource::<Question>()
            .init_flight_resource::<DebugLine>()
            .init_flight_resource::<Elapsed>()
            .add_observer(asking::count)
            .add_systems(BeginFlight, begin)
            .add_systems(SimStep, work.in_set(Moment::Steer));
        helm::plugin(app);
        quadcopter::plugin(app);
        air_pilot::plugin(app);
    }
}
// ANCHOR_END: plugin
