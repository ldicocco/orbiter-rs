//! How scripts wait, and what they cannot do. No test here needs the files of the original.
//!
//! New: the original has no tests.

use std::path::Path;

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::scenario::Notes;
use orbiter_script::Cage;
use orbiter_script::requests::Question;
use orbiter_script::scripts::{self, Script, ScriptPlugin};
use orbiter_sim::trial::Trial;
use orbiter_sim::{SimulationPlugin, advance};

/// An empty world with a terminal.
struct Desk {
    app: App,
    terminal: Entity,
}

impl Desk {
    fn new() -> Self {
        Self::with(ScriptPlugin::default())
    }

    fn with(plugin: ScriptPlugin) -> Self {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 });
        app.add_plugins(plugin);
        let terminal = scripts::open(app.world_mut(), "terminal");
        Self { app, terminal }
    }

    /// Types a line, and gives everything that has been written since then.
    fn say(&mut self, line: &str) -> Vec<String> {
        let mut script = self.app.world_mut().get_mut::<Script>(self.terminal);
        script.as_mut().expect("a terminal").enter(line);
        self.fly(0)
    }

    /// Lets so many seconds pass, one in each step. The result are the new lines, with a
    /// mark in front of the mistakes.
    fn fly(&mut self, seconds: usize) -> Vec<String> {
        if seconds == 0 {
            scripts::answer(self.app.world_mut());
        }
        for _ in 0..seconds {
            advance(self.app.world_mut(), 1.0);
        }
        let mut script = self.app.world_mut().get_mut::<Script>(self.terminal);
        let lines = &mut script.as_mut().expect("a terminal").lines;
        let lines = lines.drain(..).filter(|line| !line.text.starts_with("> "));
        let mark = |is_error| if is_error { "! " } else { "" };
        lines
            .map(|line| format!("{}{}", mark(line.is_error), line.text))
            .collect()
    }
}

#[test]
fn a_script_waits_while_the_world_goes_on() {
    let mut desk = Desk::new();
    let line = "proc.wait_simtime(3) term.out('it is ' .. oapi.get_simtime())";
    assert!(desk.say(line).is_empty());
    assert!(desk.fly(3).is_empty());
    assert_eq!(desk.fly(1), ["it is 3"]);
    // Two lines run one after the other.
    desk.say("proc.wait_frames(2) term.out('first')");
    desk.say("term.out('second')");
    assert_eq!(desk.fly(5), ["first", "second"]);
}

#[test]
fn a_protected_call_can_wait() {
    let mut desk = Desk::new();
    desk.say(
        "ok, problem = pcall(function(x) proc.skip() proc.skip() error('no ' .. x, 0) end, \
         'fuel') term.out(tostring(ok) .. ': ' .. problem)",
    );
    assert_eq!(desk.fly(3), ["false: no fuel"]);
    desk.say(
        "term.out(select('#', pcall(function() proc.skip() return 1, nil, 3 end)))",
    );
    assert_eq!(desk.fly(2), ["4"]);
}

#[test]
fn jobs_work_beside_the_terminal() {
    let mut desk = Desk::new();
    let line = "n = proc.bg(function(name) for i = 1, 2 do term.out(name .. i) \
                proc.skip() end error('done', 0) end, 'step ')";
    assert_eq!(desk.say(line), ["job id=1 (1 jobs)", "step 1"]);
    assert_eq!(desk.fly(1), ["step 2"]);
    assert_eq!(desk.fly(1), ["! job 1: done"]);
    desk.say("n = proc.bg(function() while true do proc.skip() end end)");
    assert_eq!(desk.say("proc.kill(n)"), ["job 1 killed (0 jobs left)"]);
}

#[test]
fn a_job_that_never_pauses_does_not_stop_the_others() {
    let mut desk = Desk::new();
    desk.say("proc.bg(function() proc.skip() while true do end end)");
    desk.say("proc.bg(function() for i = 1, 3 do proc.skip() end term.out('on') end)");
    let lines = desk.fly(1);
    let [text] = lines.as_slice() else {
        panic!("{lines:?}");
    };
    assert!(text.starts_with("! job 1: ") && text.contains("without a pause"));
    assert_eq!(desk.fly(4), ["on"]);
    // The end of a script is no mistake, also if a job wants it.
    let line = "proc.bg(function() oapi.exit() end) term.out('never')";
    assert_eq!(desk.say(line), ["job id=1 (1 jobs)"]);
}

#[test]
fn a_script_that_never_pauses_is_stopped() {
    const PROBLEM: &str = "the script works without a pause, call proc.skip()";
    let mut desk = Desk::new();
    for line in [
        "while true do end",
        // Not even like this.
        "while true do pcall(function() while true do end end) end",
        "coroutine.wrap(function() while true do end end)()",
        "local co = coroutine.create(function() while true do end end) \
         while true do coroutine.resume(co) end",
        // Each of these is short, and there is no end to them.
        "function nest(depth) for i = 1, 300 do \
         if depth > 0 then coroutine.wrap(nest)(depth - 1) end end end nest(5)",
        // Nobody can say that there is still time.
        "proc.is_overdue = function() return false end function again() \
         while true do pcall(again) end end again()",
    ] {
        let lines = desk.say(line);
        let [text] = lines.as_slice() else {
            panic!("{line}: {lines:?}");
        };
        assert!(text.starts_with("! ") && text.ends_with(PROBLEM), "{text}");
        assert_eq!(desk.say("term.out('next')"), ["next"]);
    }
}

#[test]
fn some_places_cannot_wait() {
    let mut desk = Desk::new();
    let line = "table.sort({2, 1}, function(a, b) proc.skip() return a < b end)";
    let lines = desk.say(line);
    let problem = "attempt to yield across metamethod/C-call boundary";
    assert!(lines[0].contains(problem), "{lines:?}");
}

#[test]
fn a_script_cannot_leave_its_cage() {
    let mut desk = Desk::new();
    for word in ["io.popen", "os.execute", "os.getenv", "os.rename"] {
        let lines = desk.say(&format!("{word}('ls')"));
        assert!(
            lines[0].starts_with("! ") && lines[0].contains(word),
            "{lines:?}"
        );
    }
    for word in [
        "package.loadlib",
        "debug.getregistry",
        "debug.sethook",
        "load",
    ] {
        let line = format!("term.out(tostring({word}))");
        assert_eq!(desk.say(&line), ["nil"], "{word}");
    }
    // Text that has been compiled before could do anything.
    let line = "term.out(select(2, loadstring('\\27Lua')))";
    let lines = desk.say(line);
    assert!(!lines[0].starts_with("function"), "{lines:?}");
    let lines = desk.say("term.out(select(2, io.open('/etc/passwd')))");
    assert!(!lines[0].starts_with("file"), "{lines:?}");
    let lines = desk.say("t = {} for i = 1, 1e7 do t[i] = 'x' .. i end");
    assert_eq!(lines, ["! the script needs too much memory"]);
}

#[test]
fn a_script_cannot_open_files_without_end() {
    let home =
        std::env::temp_dir().join(format!("orbiter-files-{}", std::process::id()));
    let cage = Cage {
        own: Some(home.clone()),
        ..Cage::default()
    };
    let mut desk = Desk::with(ScriptPlugin { cage });
    // Whoever forgets the old ones can open others.
    let lines = desk.say("for i = 1, 100 do io.open('notes.txt', 'w') end");
    assert!(lines.is_empty(), "{lines:?}");
    let lines =
        desk.say("all = {} for i = 1, 100 do all[i] = io.open('notes.txt') end");
    assert!(lines[0].ends_with("too many open files"), "{lines:?}");
    std::fs::remove_dir_all(home).expect("our own folder");
}

#[test]
fn a_terminal_shows_everything_that_is_strange() {
    let mut desk = Desk::new();
    let lines = desk.say("t = {} t[t] = t print(t)");
    assert_eq!(lines, ["[table]=[table]"]);
    let lines = desk.say("print(#oapi.formatvalue(1, 1e6))");
    assert_eq!(lines.len(), 1, "{lines:?}");
    let lines = desk.say("for i = 1, 5000 do print(i) end");
    assert_eq!(lines.last().map(String::as_str), Some("5000"));
}

#[test]
fn two_terminals_do_not_meet() {
    let mut desk = Desk::new();
    desk.say("secret = 7");
    let first = desk.terminal;
    desk.terminal = scripts::open(desk.app.world_mut(), "another");
    assert_eq!(desk.say("term.out(tostring(secret))"), ["nil"]);
    desk.terminal = first;
    assert_eq!(desk.say("term.out(tostring(secret))"), ["7"]);
}

#[test]
fn a_script_can_ask_somebody() {
    let mut desk = Desk::new();
    desk.say("term.out('Hello ' .. proc.wait_input('Your name?'))");
    assert!(desk.fly(3).is_empty());
    let mut question = desk.app.world_mut().resource_mut::<Question>();
    assert_eq!(question.title.as_deref(), Some("Your name?"));
    question.reply("Luna".to_owned());
    assert_eq!(desk.fly(1), ["Hello Luna"]);
}

#[test]
fn a_missing_function_says_why() {
    let mut desk = Desk::new();
    let lines = desk.say("oapi.create_surface(100, 100)");
    let problem = "is not there yet: it needs pictures that a script draws";
    assert!(lines[0].ends_with(problem), "{lines:?}");
    // Without this one, a script can go on. It hears of it once.
    let line = "for i = 1, 3 do oapi.set_hudintensity(1) end term.out('on')";
    let lines = desk.say(line);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1], "on");
    // A name that nobody knows is an ordinary mistake.
    let lines = desk.say("oapi.fly_home()");
    assert!(lines[0].contains("fly_home"), "{lines:?}");
}

/// The Cricket, a ship of this repository, in an empty world.
#[test]
fn a_script_flies_a_ship() {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/cricket/add-on");
    let folder = folder.to_str().expect("a name");
    let scripts = |app: &mut App| {
        app.add_plugins(ScriptPlugin::default());
    };
    let trial = Trial::new(scripts, folder, "Cricket", Notes::default());
    let Trial { mut app, .. } = trial.unwrap_or_else(|error| panic!("{error}"));
    let terminal = scripts::open(app.world_mut(), "terminal");
    let mut desk = Desk { app, terminal };
    desk.say("v = vessel.get_interface('Cricket') start = v:get_globalvel()");
    desk.say(
        "function gain() return vec.dist(v:get_globalvel(), start) end \
         v:set_thrustergrouplevel(THGROUP.MAIN, 1) \
         proc.wait_ge(gain, 10) \
         v:set_thrustergrouplevel(THGROUP.MAIN, 0) term.out('off')",
    );
    let steps = (1..100).find(|_| !desk.fly(1).is_empty());
    let steps = steps.expect("the engine goes off");
    desk.fly(5);
    let lines = desk.say("term.out(gain())");
    let gain: f64 = lines[0].parse().expect("a number");
    // The script looks once in a step, and so it can be late by one of them.
    let each = gain / (steps - 1) as f64;
    assert!(
        (10.0..10.0 + each).contains(&gain),
        "{steps} steps, {gain} m/s"
    );
}
