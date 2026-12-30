//! Flights with planets from a kernel, and over its end.
//!
//! New: the original stops the whole program when the kernel ends.

use bevy::prelude::*;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::gravity::StateVector;
use orbiter_golden::winter;
use orbiter_sim::celestials::{Orbits, Sky};
use orbiter_sim::loading::Loaded;
use orbiter_sim::ships::Ship;
use orbiter_sim::{Clock, SimulationPlugin, State, advance, session};

/// A ship above the Earth, ten minutes before the kernel ends.
const SCENARIO: &str = "\
BEGIN_ENVIRONMENT
  System Sol
  Date MJD 61436.993
END_ENVIRONMENT
BEGIN_FOCUS
  Ship Probe
END_FOCUS
BEGIN_SHIPS
Probe:Probe
  STATUS Orbiting Earth
  RPOS 7000000.0 0.0 0.0
  RVEL 0.0 0.0 7546.0
END
END_SHIPS
";

// ANCHOR: end
/// A ship flies relative to its planet, and the planet takes it along.
#[test]
fn a_ship_does_not_feel_the_end_of_the_kernel() {
    let folder = winter("flight");
    std::fs::create_dir_all(folder.join("Config/Vessels")).expect("a folder");
    let probe = "ClassName = Probe\nMass = 1000\nSize = 5\n";
    std::fs::write(folder.join("Config/Vessels/Probe.cfg"), probe).expect("a file");
    let file = TextFile {
        path: "Scenarios/End.scn".into(),
        text: SCENARIO.to_owned(),
    };
    let loaded = Loaded::from_file(&Installation::new(folder), file);
    let loaded = loaded.unwrap_or_else(|error| panic!("{error}"));
    let mu = GRAVITATIONAL_CONSTANT * loaded.system.bodies[1].mass;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 61436.993 });
    let world = app.world_mut();
    session::begin(world, loaded, 0.0);
    let mut ships = world.query_filtered::<(&State, &Orbits), With<Ship>>();
    let mut half_axis = |world: &World| {
        let (ship, body) = ships.single(world).expect("one ship");
        let body = world.get::<State>(body.0).expect("the Earth");
        let state = StateVector::from(*ship) - StateVector::from(*body);
        -mu / (2.0 * state.energy(mu))
    };
    let before = half_axis(world);
    let is_outside = |world: &World| {
        let date = world.resource::<Clock>().date();
        world.resource::<Sky>().is_outside(date)
    };
    assert!(!is_outside(world));
    for _ in 0..1200 {
        advance(world, 1.0);
    }
    assert!(is_outside(world));
    let growth = half_axis(world) - before;
    // The Sun and the Moon pull a little, before and after.
    assert!(growth.abs() < 10.0, "{growth} m");
    assert!((world.resource::<Clock>().date() - 61437.0) * DAY > 500.0);
}
// ANCHOR_END: end
