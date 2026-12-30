// harness: run timeout=60
//! Chapter 11: what somebody types into a terminal, and what it answers.

use bevy::prelude::*;
use orbiter_core::scenario::Notes;
use orbiter_script::{Script, ScriptPlugin, scripts};
use orbiter_sim::trial::Trial;

// ANCHOR: session
/// Some lines, and the seconds that pass after each of them.
const SESSION: [(&str, u32); 12] = [
    ("v = vessel.get_interface('Cricket')", 1),
    ("print(v:get_name(), v:get_mass())", 1),
    (
        "function count(n) for i = n, 1, -1 do print(i) proc.wait_simdt(1) end end",
        1,
    ),
    ("count(3) print('go')", 5),
    ("proc.bg(count, 2) print('this does not wait')", 4),
    ("v:get_mas()", 1),
    ("v:add_pointlight()", 1),
    ("os.execute('ls')", 1),
    ("print(io.open('../../secret.txt'))", 1),
    ("while true do end", 1),
    ("x = string.rep('x', 1e9)", 1),
    (
        "table.sort({2, 1}, function(a, b) proc.skip() return a < b end)",
        1,
    ),
];
// ANCHOR_END: session

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../templates/cricket/add-on"
    );
    let scripts = |app: &mut App| {
        app.add_plugins(ScriptPlugin::default());
    };
    let mut trial = Trial::new(scripts, folder, "Cricket", Notes::default())?;
    let terminal = scripts::open(trial.app.world_mut(), "terminal");
    for (line, seconds) in SESSION {
        let world = trial.app.world_mut();
        world
            .get_mut::<Script>(terminal)
            .ok_or("it is there")?
            .enter(line);
        for _ in 0..=seconds {
            let time = trial.app.world().resource::<orbiter_sim::Clock>().now();
            trial.fly(1, 1.0);
            let script = trial.app.world_mut().get_mut::<Script>(terminal);
            for line in script.ok_or("it is there")?.lines.drain(..) {
                println!("{time:>3} s  {}", line.text);
            }
        }
    }
    Ok(())
}
