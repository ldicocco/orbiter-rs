//! Ships whose program is a script: it describes the ship, and steers it.
//!
//! Port of: Src/Vessel/ScriptVessel/ScriptVessel.cpp
//! Not ported: panels, cockpits and displays that a script draws; what happens when the
//!   picture of a ship begins and ends; light that pushes in a way of its own

use std::collections::BTreeSet;
use std::fmt;

use bevy::prelude::*;
use mlua::{Function, IntoLua, IntoLuaMulti, Lua, MultiValue, Table, Value, Variadic};
use orbiter_core::config::{Config, Mistake, Problem};
use orbiter_core::files::{Installation, decode};
use orbiter_core::scenario::Notes;
use orbiter_core::ships::Brief;
use orbiter_core::vessel::{Design, FlightModel, class_file};
use orbiter_sim::air::Rudders;
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::displays::{Cockpit, Side};
use orbiter_sim::engines::{parts_with, weigh_all};
use orbiter_sim::loading::{VesselClass, flight_model, installation};
use orbiter_sim::modules::{AddShips, Module, Moment};
use orbiter_sim::pilot::{Focus, SmallThrusters};
use orbiter_sim::vessels::{DockingPort, Tank};
use orbiter_sim::{Clock, SimStep};

use crate::air_pilot;
use crate::asking::{Ship, ask};
use crate::cage::{Cage, OpenFile};
use crate::draft;
use crate::functions::blame;
use crate::interpreter::{
    Interpreter, Loan, Owner, explain, with_world, write as note_down,
};
use crate::names::{Missing, missing};
use crate::requests::{Keyboard, Request, Requests};
use crate::scripts::{self, Script, Scripts};
use crate::simulation::displays::{hud_mode, mode_on};
use crate::values::{Handle, Parcel, number};

/// The name of the program that the file of such a class has behind `Module =`.
pub const MODULE: &str = "ScriptVessel";

// ANCHOR: source
/// The script of a class, and what it needs.
#[derive(Clone, Debug)]
pub(crate) struct Source {
    /// Its file.
    path: String,
    /// Its text, if it is a part of this program.
    code: Option<&'static str>,
    /// Where the files are that it asks for with `require`.
    folder: String,
    /// Whether an unknown global shall be a mistake.
    is_strict: bool,
    /// The file of the class, which the script can read.
    config: String,
}

/// The lines of the file of a class.
fn lines_of(config: &Config) -> String {
    let lines = config.items();
    lines.map(|item| format!("{}\n", item.line.text)).collect()
}

impl Source {
    /// Looks into the file of a class.
    fn read(config: &Config) -> Result<Self, Mistake> {
        let file = config.get("Script").map_or("", |item| item.value);
        let path = format!("Config/Vessels/{}", file.replace('\\', "/"));
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        Ok(Self {
            folder: format!("{folder}/"),
            path,
            code: None,
            is_strict: config.flag("StrictMode")?,
            config: lines_of(config),
        })
    }

    /// A script that is a part of this program.
    pub(crate) fn built_in(name: &str, code: &'static str, config: &Config) -> Self {
        Self {
            path: format!("{name}.lua"),
            code: Some(code),
            folder: "Config/Vessels/".to_owned(),
            is_strict: false,
            config: lines_of(config),
        }
    }
}
// ANCHOR_END: source

/// Says that the script which a file names is wrong.
fn wrong(config: &Config, problem: impl fmt::Display) -> Mistake {
    let item = config.get("Script").or_else(|| config.items().next());
    let problem = Problem::Script(problem.to_string());
    match item {
        Some(item) => item.mistake(problem),
        None => Mistake {
            line: 0,
            text: String::new(),
            problem,
        },
    }
}

// ANCHOR: describe
/// Runs a script until it has described its ship. It gets the numbers of the parts, and
/// the same numbers in the same order whenever somebody asks it again.
/// C++: `ScriptVessel::clbkSetClassCaps`.
fn describe(
    script: &Interpreter,
    world: Loan,
    source: &Source,
    (ship, model): (Entity, FlightModel),
) -> mlua::Result<(Design, Vec<Option<f64>>)> {
    script.with(world, |lua| {
        let globals = lua.globals();
        let names = |lua: &Lua| -> mlua::Result<BTreeSet<String>> {
            let globals = lua.globals();
            let functions = globals.pairs::<String, Value>().flatten();
            let functions = functions.filter(|(_, value)| value.is_function());
            Ok(functions.map(|(name, _)| name).collect())
        };
        let old = names(lua)?;
        let run: Function = globals.get("run_global")?;
        if source.is_strict {
            run.call::<()>("Script/strict.lua")?;
        }
        let folders: Table = globals.get::<Table>("package")?.get("folders")?;
        folders.push(source.folder.as_str())?;
        match source.code {
            Some(code) => lua
                .load(code)
                .set_name(format!("@{}", source.path))
                .exec()?,
            None => run.call::<()>(source.path.as_str())?,
        }
        let new = names(lua)?.into_iter();
        let new = new.filter(|name| !old.contains(name) && !name.starts_with("clbk_"));
        lua.set_app_data(Exports(new.collect()));
        globals.raw_set("hVessel", Handle::from(ship))?;
        globals.raw_set("vi", Ship(ship))?;
        draft::begin(lua);
        if let Some(new) = globals.raw_get::<Option<Function>>("clbk_new")? {
            new.call::<()>(match model {
                FlightModel::Easy => 0,
                FlightModel::Complex => 1,
            })?;
        }
        let set = globals.raw_get::<Option<Function>>("clbk_setclasscaps")?;
        if let Some(set) = set {
            let config = OpenFile::of(source.config.clone().into_bytes());
            set.call::<()>(lua.create_userdata(config)?)?;
        }
        draft::finish(lua, ship.into())
    })
}

/// What a ship is made of. The script runs without a world here.
pub(crate) fn design(source: &Source, brief: &Brief) -> Result<Design, Mistake> {
    let cage = Cage {
        orbiter: Some(brief.orbiter.clone()),
        own: None,
    };
    let ship = (Entity::PLACEHOLDER, brief.model);
    Interpreter::new(cage, Some(ship.0))
        .and_then(|script| describe(&script, Loan::Nothing, source, ship))
        .map(|(design, _)| design)
        .map_err(|error| wrong(brief.config, explain(&error)))
}
// ANCHOR_END: describe

// ANCHOR: by_script
/// A ship that is run by the [`Script`] beside this component.
#[derive(Component, Debug, Default)]
struct ByScript {
    /// Whether the ship has taken part in a step already.
    has_begun: bool,
    /// What the script has heard of last.
    seen: Seen,
    /// The functions that have made a mistake. Nobody calls them again.
    broken: BTreeSet<&'static str>,
}

/// Things that can change, of which a script hears.
#[derive(Clone, Debug, Default, PartialEq)]
struct Seen {
    small: SmallThrusters,
    rudders: u8,
    programs: Vec<Program>,
    focus: Option<Entity>,
    partners: Vec<Option<Entity>>,
    /// What the pilot sees: the mode of the head-up display and those of the others.
    instruments: Option<(usize, Vec<usize>)>,
}
// ANCHOR_END: by_script

// ANCHOR: rig
/// Gives a new ship its script, which gets the lines of the scenario.
/// C++: `ScriptVessel::clbkLoadStateEx`.
pub(crate) fn rig(
    ship: &mut EntityWorldMut,
    notes: &Notes,
    find: Finder,
) -> Result<(), Mistake> {
    let class = ship.get::<VesselClass>().map(|class| class.0.clone());
    let class = class.unwrap_or_default();
    let entity = ship.id();
    ship.world_scope(|world| {
        let orbiter = installation(world).cloned();
        let orbiter = orbiter.unwrap_or_else(|| Installation::new("nowhere"));
        let text = class_file(&orbiter, &class).map(|file| file.text);
        let text = text.unwrap_or_else(|_| format!("Module = {class}"));
        let config = Config::parse(&text);
        let source = find(&config)?;
        let scripts = world.get_resource::<Scripts>();
        let cage = Cage {
            orbiter: Some(orbiter),
            own: scripts.and_then(|scripts| scripts.0.own.clone()),
        };
        let ship = (entity, flight_model(world));
        let script = Interpreter::new(cage, Some(entity)).and_then(|script| {
            let (_, contents) = describe(&script, Loan::Whole(world), &source, ship)?;
            fill(world, entity, &contents, notes);
            script.with(Loan::Whole(world), |lua| {
                warn(lua)?;
                let load: Option<Function> =
                    lua.globals().raw_get("clbk_loadstateex")?;
                let lines = OpenFile::of(notes.to_string().into_bytes());
                let arguments = (lua.create_userdata(lines)?, lua.create_table()?);
                load.map_or(Ok(()), |load| load.call(arguments))
            })?;
            Ok(script)
        });
        let script = script.map_err(|error| wrong(&config, explain(&error)))?;
        scripts::attach(world, entity, &class, script);
        world.entity_mut(entity).insert(ByScript::default());
        Ok(())
    })
}

/// Tells the author of a script about functions that nobody will call.
fn warn(lua: &Lua) -> mlua::Result<()> {
    for Missing { name, reason, .. } in missing("clbk") {
        let name = format!("clbk_{name}");
        if lua.globals().contains_key(name.as_str())? {
            let text = format!("nobody calls {name} yet: it needs {reason}");
            note_down(lua, text, false);
        }
    }
    Ok(())
}

/// How a module finds its script for the file of a class.
pub(crate) type Finder = fn(&Config) -> Result<Source, Mistake>;

/// Fills the tanks as the script wants it, if the scenario says nothing about them.
fn fill(world: &mut World, ship: Entity, contents: &[Option<f64>], notes: &Notes) {
    if ["PRPLEVEL", "FUEL"]
        .iter()
        .any(|word| notes.get(word).is_some())
    {
        return;
    }
    let tanks = parts_with::<Tank>(world, ship);
    for (tank, contents) in tanks.into_iter().zip(contents) {
        if let (Some(mut tank), Some(mass)) = (world.get_mut::<Tank>(tank), contents) {
            tank.contents = mass.min(tank.capacity);
        }
    }
    weigh_all(world);
}

/// Lets the script write its lines into a scenario. C++: `ScriptVessel::clbkSaveState`.
pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
    let script = world.get::<Script>(ship).and_then(Script::interpreter);
    let Some(script) = script else { return };
    let saved = script.with(Loan::Glance(world), |lua| {
        let save: Option<Function> = lua.globals().raw_get("clbk_savestate")?;
        let file = lua.create_userdata(OpenFile::of(Vec::new()))?;
        save.map_or(Ok(()), |save| save.call(file.clone()))
            .or_else(|error| {
                note_down(lua, explain(&error), true);
                Ok::<_, mlua::Error>(())
            })?;
        let file = file.borrow::<OpenFile>()?;
        Ok(decode(file.bytes()).into_owned())
    });
    for line in saved.unwrap_or_default().lines() {
        if let Some((word, rest)) = line.trim().split_once(char::is_whitespace) {
            notes.set(word, rest.trim());
        }
    }
}
// ANCHOR_END: rig

// ANCHOR: callback
/// Calls a function of the script of a ship, if it has it. After a mistake it is never
/// called again, or the same words would come in every step.
fn callback(
    world: &mut World,
    ship: Entity,
    name: &'static str,
    arguments: impl IntoLuaMulti,
) -> Option<MultiValue> {
    let state = world.get::<ByScript>(ship)?;
    if state.broken.contains(name) {
        return None;
    }
    let problem = match scripts::call(world, ship, name, arguments) {
        Ok(results) => return results,
        Err(error) => explain(&error),
    };
    if let Some(mut requests) = world.get_resource_mut::<Requests>() {
        requests.add(Request::Notice(problem));
    }
    world.get_mut::<ByScript>(ship)?.broken.insert(name);
    None
}

/// The ships with scripts, in the order in which they came.
fn ships(world: &mut World) -> Vec<Entity> {
    let mut ships = world.query_filtered::<(Entity, &Script), With<ByScript>>();
    let mut ships: Vec<_> = ships
        .iter(world)
        .map(|(ship, script)| (script.number(), ship))
        .collect();
    ships.sort_unstable();
    ships.into_iter().map(|(_, ship)| ship).collect()
}

/// The time, the length of the step, and the date.
fn moment(world: &World) -> (f64, f64, f64) {
    let clock = world.resource::<Clock>();
    (clock.now(), clock.step(), clock.date())
}

/// Before the engines work. C++: `ScriptVessel::clbkPreStep`.
pub(crate) fn before(world: &mut World) {
    for ship in ships(world) {
        tell(world, ship);
        let moment = moment(world);
        callback(world, ship, "clbk_prestep", moment);
    }
}

/// After everything has moved. C++: `ScriptVessel::clbkPostStep`, `clbkAnimate`.
fn after(world: &mut World) {
    for ship in ships(world) {
        let moment = moment(world);
        callback(world, ship, "clbk_poststep", moment);
        callback(world, ship, "clbk_animate", moment.0);
    }
}
// ANCHOR_END: callback

// ANCHOR: tell
impl Seen {
    fn of(world: &World, ship: Entity) -> Self {
        let rudders = world.get::<Rudders>(ship);
        let autopilot = world.get::<Autopilot>(ship);
        let it = Cockpit { world, ship };
        let ports = parts_with::<DockingPort>(world, ship).into_iter();
        let focus = world.get_resource::<Focus>().and_then(|focus| focus.0);
        let instruments = (focus == Some(ship)).then(|| {
            let displays = Side::all().map(|side| mode_on(world, side));
            (hud_mode(world), displays.collect())
        });
        Self {
            small: world.get(ship).copied().unwrap_or_default(),
            rudders: rudders.map_or(0, |it| Rudders::mode_of(it.listening)),
            programs: autopilot.map_or_else(Vec::new, |it| it.programs().collect()),
            focus,
            instruments,
            partners: ports.map(|port| it.ship_of(it.docked_to(port)?)).collect(),
        }
    }
}

/// Tells the script what has changed since the last step. In the original it hears of it
/// at once.
fn tell(world: &mut World, ship: Entity) {
    let new = Seen::of(world, ship);
    let Some(mut state) = world.get_mut::<ByScript>(ship) else {
        return;
    };
    let has_begun = std::mem::replace(&mut state.has_begun, true);
    let old = std::mem::replace(&mut state.seen, new.clone());
    if !has_begun {
        callback(world, ship, "clbk_postcreation", ());
        return;
    }
    if new.focus != old.focus && [new.focus, old.focus].contains(&Some(ship)) {
        let ships = [new.focus, old.focus].map(|it| it.map(Handle::from));
        let has_focus = new.focus == Some(ship);
        let [now, before] = ships;
        callback(world, ship, "clbk_focuschanged", (has_focus, now, before));
    }
    if new.small != old.small {
        let mode = match new.small {
            SmallThrusters::Off => 0,
            SmallThrusters::Turn => 1,
            SmallThrusters::Move => 2,
        };
        callback(world, ship, "clbk_RCSmode", mode);
    }
    if new.rudders != old.rudders {
        callback(world, ship, "clbk_ADctrlmode", new.rudders);
    }
    for (number, program) in (1..).zip(Program::ALL) {
        let [was_on, is_on] = [&old, &new].map(|it| it.programs.contains(&program));
        if was_on != is_on {
            callback(world, ship, "clbk_NAVmode", (number, is_on));
        }
    }
    if let (Some((hud, displays)), Some(before)) = (new.instruments, old.instruments) {
        if hud != before.0 {
            callback(world, ship, "clbk_HUDmode", hud);
        }
        for (side, (now, before)) in displays.into_iter().zip(before.1).enumerate() {
            if now != before {
                callback(world, ship, "clbk_MFDmode", (side, now));
            }
        }
    }
    let partners = old.partners.iter().zip(&new.partners).enumerate();
    for (port, (before, now)) in partners {
        if before != now {
            let partner = now.map(Handle::from);
            callback(world, ship, "clbk_dockevent", (port, partner));
        }
    }
}
// ANCHOR_END: tell

// ANCHOR: keys
/// The keys that a script has used, and that shall do nothing else.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    /// Those that have just gone down or up. They can still be held for something.
    pub moved: BTreeSet<u32>,
    /// Those that are held.
    pub held: BTreeSet<u32>,
}

/// Offers the keys in [`Keyboard`] to the script of the ship in which the pilot sits.
/// C++: `ScriptVessel::clbkConsumeBufferedKey`, `clbkConsumeDirectKey`.
pub fn offer_keys(world: &mut World) -> Used {
    let mut used = Used::default();
    let ship = world.get_resource::<Focus>().and_then(|focus| focus.0);
    let ship = ship.filter(|&ship| world.get::<ByScript>(ship).is_some());
    let Some(ship) = ship else { return used };
    let keys = world
        .get_resource::<Keyboard>()
        .cloned()
        .unwrap_or_default();
    let table =
        |lua: &Lua| lua.create_table_from(keys.held.iter().map(|key| (*key, true)));
    let script = world.get::<Script>(ship).and_then(Script::interpreter);
    let table = script.and_then(|script| script.with(Loan::Nothing, table).ok());
    let Some(table) = table else { return used };
    let down = keys.pressed.iter().map(|key| (*key, true));
    let up = keys.released.iter().map(|key| (*key, false));
    for (key, is_down) in down.chain(up) {
        let arguments = (key, is_down, table.clone());
        let answer = callback(world, ship, "clbk_consumebufferedkey", arguments);
        let answer = answer.and_then(|mut answer| answer.pop_front());
        let is_used = match answer {
            Some(Value::Boolean(is_used)) => is_used,
            Some(value) => number(&value).is_some_and(|number| number != 0.0),
            None => false,
        };
        if is_used {
            used.moved.insert(key);
        }
    }
    // Here a script says with `oapi.resetkey` which keys it has used.
    callback(world, ship, "clbk_consumedirectkey", table.clone());
    let is_left = |key: &&u32| table.raw_get::<bool>(**key).unwrap_or(false);
    used.held = keys
        .held
        .iter()
        .filter(|key| !is_left(key))
        .copied()
        .collect();
    used
}
// ANCHOR_END: keys

// ANCHOR: words
/// The functions of a script that others can call by the name of the ship. A script that
/// defines a function `set_alt` gives its ship the word `v:set_alt(50)`.
/// C++: `ScriptVessel::exports`.
#[derive(Debug, Default)]
struct Exports(BTreeSet<String>);

impl Exports {
    fn contain(lua: &Lua, name: &str) -> bool {
        lua.app_data_ref::<Self>()
            .is_some_and(|exports| exports.0.contains(name))
    }
}

/// What is behind a word that only the script of this ship knows.
/// C++: `ScriptVessel::Lua_InitInstance`, `lua_crosscall`.
pub(crate) fn word(lua: &Lua, ship: Ship, key: &str) -> mlua::Result<Value> {
    let owner = lua.app_data_ref::<Owner>().and_then(|owner| owner.0);
    if owner == Some(ship.0) {
        return match Exports::contain(lua, key) {
            true => lua.globals().raw_get(key),
            false => Ok(Value::Nil),
        };
    }
    let is_known = ask(lua, ship, |it| {
        let script = it
            .world
            .get::<Script>(it.ship)
            .and_then(Script::interpreter);
        script.is_some_and(|script| {
            let known =
                script.with(Loan::Nothing, |lua| Ok(Exports::contain(lua, key)));
            known.unwrap_or(false)
        })
    })?;
    if !is_known {
        return Ok(Value::Nil);
    }
    let key = key.to_owned();
    let act = move |lua: &Lua, (ship, parcels): (Ship, Variadic<Parcel>)| {
        let results = with_world(lua, |world| {
            let results = scripts::call(world, ship.0, &key, parcels)?;
            let results = results.unwrap_or_default();
            Ok(results.iter().map(Parcel::from).collect::<Variadic<_>>())
        })?;
        results.map_err(|error| blame(lua, &format!("v.{key}"), &error))
    };
    lua.create_function(act)?.into_lua(lua)
}
// ANCHOR_END: words

/// Before a ship disappears. C++: `ScriptVessel::~ScriptVessel`.
fn part(ship: On<Remove<ByScript>>, scripts: Query<&Script>) {
    let script = scripts.get(ship.entity).ok().and_then(Script::interpreter);
    if let Some(script) = script {
        script.call(Loan::Nothing, "clbk_destroy", ()).ok();
    }
}

// ANCHOR: plugin
/// Adds ships whose program is a script.
pub(crate) fn plugin(app: &mut App) {
    app.add_ship(Module {
        design: Some(|brief| design(&Source::read(brief.config)?, brief)),
        rig: |ship, notes| rig(ship, notes, Source::read),
        write,
        needs_file: true,
        ..Module::new(MODULE)
    })
    .add_observer(part)
    .add_systems(
        SimStep,
        (
            before.in_set(Moment::Steer).before(air_pilot::tell),
            after.in_set(Moment::Watch),
        ),
    );
}
// ANCHOR_END: plugin
