// harness: run data
//! Chapter 12: a flight around the Moon, over the last second of a kernel.

use bevy::prelude::*;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::elements::Orbit;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::gravity::StateVector;
use orbiter_sim::celestials::Sky;
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::Focus;
use orbiter_sim::{Clock, SimulationPlugin, State, advance, session};

type Failure = Box<dyn std::error::Error>;

/// The kernel ends with January 2027.
const END: f64 = 61437.0;

/// Two seconds before, a glider is 100 kilometers above the Moon.
const SCENARIO: &str = "\
BEGIN_ENVIRONMENT
  System Sol
  Date MJD 61436.99997685185
END_ENVIRONMENT
BEGIN_FOCUS
  Ship GL-01
END_FOCUS
BEGIN_SHIPS
GL-01:DeltaGlider
  STATUS Orbiting Moon
  RPOS 1838200.0 0.0 0.0
  RVEL 0.0 0.0 1633.0
END
END_SHIPS
";

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    // ANCHOR: begin
    // The add-on has the Sun, the Earth and the Moon for two months. The installation has
    // the theories of Volume 1.
    let add_on = orbiter_golden::winter("end");
    let orbiter = Installation::new(folder).with_add_ons([add_on]);
    let file = TextFile {
        path: "End of a kernel.scn".into(),
        text: SCENARIO.to_owned(),
    };
    let loaded = Loaded::from_file(&orbiter, file)?;
    let system = loaded.system.clone();
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: END });
    let world = app.world_mut();
    session::begin(world, loaded, 0.0);
    // ANCHOR_END: begin

    let find = |name: &str| system.index(name).ok_or("no such body");
    let [sun, earth, moon] = [find("Sun")?, find("Earth")?, find("Moon")?];
    let mu = GRAVITATIONAL_CONSTANT * system.bodies[moon].mass;
    let ship = world.resource::<Focus>().0.ok_or("no ship")?;
    let state = |world: &World, entity: Entity| {
        let state = world.get::<State>(entity).copied();
        state.map(StateVector::from).ok_or("no state")
    };
    // Earth from the Sun, Moon from the Earth, ship from the Moon.
    let look = |world: &World| {
        let bodies = world.resource::<Sky>().entities();
        let [sun, earth, moon] = [sun, earth, moon].map(|index| bodies[index]);
        let of =
            |one, other| Ok::<_, Failure>(state(world, one)? - state(world, other)?);
        Ok::<_, Failure>([of(earth, sun)?, of(moon, earth)?, of(ship, moon)?])
    };

    println!("                        leap of     leap of      orbit of the ship");
    println!("                      the Earth    the Moon    lowest        highest");
    // ANCHOR: watch
    const STEP: f64 = 1.0;
    let mut before = look(world)?;
    for _ in 0..4 {
        advance(world, STEP);
        let date = world.resource::<Clock>().date();
        let now = look(world)?;
        // What is left if the velocity did not explain it, in kilometers.
        let [earth, moon] = [0, 1].map(|index| {
            let way = (before[index].velocity + now[index].velocity) * (STEP / 2.0);
            (now[index].position - before[index].position - way).length() / 1e3
        });
        let orbit = Orbit::from_state(now[2], mu);
        let highest = orbit.apoapsis_distance().ok_or("the ship escapes")?;
        println!(
            "{}{earth:>9.3} km{moon:>9.3} km{:>12.1} m{:>12.1} m{}",
            &Date::from_mjd((date * DAY).round() / DAY).to_string()[4..19],
            orbit.periapsis_distance(),
            highest,
            if world.resource::<Sky>().is_outside(date) {
                "   no kernel"
            } else {
                ""
            },
        );
        before = now;
    }
    // ANCHOR_END: watch
    Ok(())
}
