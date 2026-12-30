// harness: run
//! Chapter 6: a file with settings that contains only what somebody has changed.

use bevy::prelude::*;
use orbiter_core::config::Config;
use orbiter_core::settings::Settings;

fn main() -> Result {
    // ANCHOR: changes
    let mut file = Settings::default();
    println!("a new file has {} characters", file.changes().len());
    file.rules.damage = true;
    file.view.names = false;
    println!("somebody changes two switches:\n{}", file.changes());
    // ANCHOR_END: changes

    // ANCHOR: today
    // Another start, with `--set physics.tides=true --easy`.
    let mut before = file.clone();
    before.set("physics.tides=true")?;
    before.set("rules.flight-model=easy")?;
    // While the program runs, somebody hides the orbits.
    let mut now = before.clone();
    now.view.orbits = false;
    println!(
        "the file after that:\n{}",
        file.updated(&before, &now).changes()
    );
    // ANCHOR_END: today

    println!("mistakes:");
    for text in ["rules.luck=7", "rules.damage=maybe"] {
        if let Err(mistake) = Settings::default().set(text) {
            println!("  --set {text}: {mistake}");
        }
    }
    let (_, strange) = Settings::read("[weather]\nrain = true\n")?;
    println!("  unknown in a file: {}", strange.join(", "));

    let old = "FlightModel = 0\nUnlimitedFuel = TRUE\nJoystickDeadzone = 1000\n";
    let mut settings = Settings::default();
    settings.import(&Config::parse(old))?;
    println!("\nfrom Orbiter.cfg:\n{}", settings.changes());
    Ok(())
}
