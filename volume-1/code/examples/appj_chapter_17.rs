// harness: run
//! Appendix J: answers to the exercises of Chapter 17.

use std::sync::Arc;

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::atmosphere::AirSource;
use orbiter_core::bodies::find;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::dates::Date;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::system::{CelestialBody, OrbitSource, Shape, Spin, System};
use orbiter_sim::celestials::{Sky, spawn_system};
use orbiter_sim::ships::{Ship, Uneven, launch};
use orbiter_sim::{
    Clock, NextState, SimStep, SimulationPlugin, State, StepPhase, advance,
};

/// A world with nothing but the Earth, which stands still in the origin.
fn earth_alone() -> Result<(App, Entity, f64)> {
    let earth = find("Earth").ok_or("not in the catalogue")?;
    let body = CelestialBody {
        name: earth.name.to_owned(),
        parent: None,
        mass: earth.mass,
        radius: earth.radius,
        orbit: OrbitSource::default(),
        spin: Spin::default(),
        shape: Shape::default(),
        air: AirSource::default(),
        relief: None,
    };
    let system = System {
        name: "Alone".to_owned(),
        bodies: vec![body],
    };
    let almanac = Almanac::read(&Installation::new("nowhere"), &system)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    spawn_system(app.world_mut(), &system, almanac);
    let earth_entity = app.world().resource::<Sky>().entities()[0];
    Ok((app, earth_entity, earth.mu()))
}

fn low_orbit(mu: f64) -> StateVector {
    let radius: f64 = 6.771e6;
    StateVector {
        position: DVec3::X * radius,
        velocity: DVec3::new(0.0, 0.6, 0.8) * (1.02 * mu / radius).sqrt(),
    }
}

// ANCHOR: turns
#[derive(Component)]
struct Tethered(Entity);

/// The ships take turns in going first.
fn taking_turns(
    clock: Res<Clock>,
    mut frame: Local<usize>,
    order: Query<Entity, With<Tethered>>,
    mut ships: Query<(&Tethered, &mut State, &mut NextState)>,
) {
    let mut order: Vec<_> = order.iter().collect();
    let count = order.len();
    order.rotate_left(*frame % count);
    *frame += 1;
    for ship in order {
        let Ok((tethered, ..)) = ships.get(ship) else {
            continue;
        };
        let Ok([mut own, other]) = ships.get_many_mut([ship, tethered.0]) else {
            continue;
        };
        let ahead = other.1.position.x - own.1.position.x;
        let pull = 0.01 * (ahead.abs() - 100.0) * ahead.signum();
        own.1.velocity.x += pull * clock.step();
        let way = own.1.velocity * clock.step();
        own.1.position += way;
        own.2.0 = *own.1;
    }
}
// ANCHOR_END: turns

// ANCHOR: recorder
/// What a black box has written down: times and distances from the center of the Earth.
#[derive(Resource, Default)]
struct Tape(Vec<(f64, f64)>);

fn record_now(
    clock: Res<Clock>,
    ship: Single<&State, With<Ship>>,
    mut tape: ResMut<Tape>,
) {
    tape.0.push((clock.now(), ship.position.length()));
}

fn record_next(
    clock: Res<Clock>,
    ship: Single<&State, With<Ship>>,
    mut tape: ResMut<Tape>,
) {
    tape.0.push((clock.next(), ship.position.length()));
}
// ANCHOR_END: recorder

/// Flies for ten minutes with a recorder, and returns its largest error in meters.
fn error_of(recorder: ScheduleConfigs<ScheduleSystem>) -> Result<f64> {
    let (mut app, earth, mu) = earth_alone()?;
    app.init_resource::<Tape>().add_systems(SimStep, recorder);
    let start = low_orbit(mu);
    launch(app.world_mut(), "GL-01", earth, start);
    for _ in 0..600 {
        advance(app.world_mut(), 1.0);
    }
    let orbit = Orbit::from_state(start, mu);
    let tape = app.world().resource::<Tape>();
    let errors = tape.0.iter().map(|&(time, distance)| {
        (orbit.state_at(time).position.length() - distance).abs()
    });
    Ok(errors.fold(0.0, f64::max))
}

// ANCHOR: comets
#[derive(Component)]
struct Comet;

fn careless(mut comets: Query<&mut NextState, With<Comet>>) {
    for mut next in &mut comets {
        next.0.position.x += 1.0;
    }
}

fn careful(mut comets: Query<&mut NextState, (With<Comet>, Without<Ship>)>) {
    for mut next in &mut comets {
        next.0.position.x += 1.0;
    }
}
// ANCHOR_END: comets

/// Whether Bevy finds a race when this system is added.
fn races(system: ScheduleConfigs<ScheduleSystem>) -> Result<bool> {
    let (mut app, ..) = earth_alone()?;
    app.add_systems(SimStep, system);
    let mut schedule = app
        .world_mut()
        .resource_mut::<Schedules>()
        .remove(SimStep)
        .ok_or("no schedule")?;
    schedule.set_build_settings(ScheduleBuildSettings {
        ambiguity_detection: LogLevel::Error,
        ..default()
    });
    Ok(schedule.initialize(app.world_mut()).is_err())
}

fn main() -> Result {
    println!("Exercise 1: one step of a date");
    // ANCHOR: date
    let date = Date::new(2026, 12, 29).mjd();
    let grain = (date.next_up() - date) * DAY;
    println!("  {:.2} microseconds", grain * 1e6);
    println!("  the Earth: {:.0} mm", grain * 29.8e3 * 1e3);
    println!("  the Moon around it: {:.2} mm", grain * 1.02e3 * 1e3);
    // ANCHOR_END: date

    println!("\nExercise 2: taking turns");
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 })
        .add_systems(SimStep, taking_turns.in_set(StepPhase::Vessels));
    let world = app.world_mut();
    let state = |x: f64| State {
        position: DVec3::X * x,
        velocity: DVec3::X * 7.67e3,
    };
    let [back, front] = [0.0, 100.0].map(|x| world.spawn(state(x)).id());
    world.entity_mut(back).insert(Tethered(front));
    world.entity_mut(front).insert(Tethered(back));
    let get =
        |world: &World, ship| world.get::<State>(ship).copied().unwrap_or_default();
    for second in [2, 4, 6, 8, 10] {
        for _ in 0..120 {
            advance(world, 1.0 / 60.0);
        }
        let [a, b] = [back, front].map(|ship| get(world, ship));
        println!(
            "  after {second:>2} s: {:+.3} m/s, {:.1} m apart",
            (a.velocity.x + b.velocity.x) / 2.0 - 7.67e3,
            b.position.x - a.position.x
        );
    }

    println!("\nExercise 3: a black box");
    for (name, recorder) in [
        ("now, before", record_now.before(StepPhase::Celestials)),
        ("next, before", record_next.before(StepPhase::Celestials)),
        ("now, after", record_now.after(StepPhase::Publish)),
        ("next, after", record_next.after(StepPhase::Publish)),
    ] {
        println!("  {name:<13} wrong by {:.3} m", error_of(recorder)?);
    }

    println!("\nExercise 4: races");
    // ANCHOR: races
    let anywhere = || {
        careless
            .after(StepPhase::Celestials)
            .before(StepPhase::Publish)
    };
    println!("  careless: {}", races(anywhere())?);
    println!(
        "  with an order: {}",
        races(anywhere().before(StepPhase::Composites))?
    );
    let anywhere = careful
        .after(StepPhase::Celestials)
        .before(StepPhase::Publish);
    println!("  with a filter: {}", races(anywhere)?);
    // ANCHOR_END: races

    println!("\nExercise 5: a flight over the bulge");
    // ANCHOR: bulge
    let fly = |field: Option<Harmonics>| -> Result<DVec3> {
        let (mut app, earth, mu) = earth_alone()?;
        let ship = launch(app.world_mut(), "GL-01", earth, low_orbit(mu));
        if let Some(field) = field {
            let uneven = Uneven(Arc::new(field));
            app.world_mut().entity_mut(earth).insert(uneven);
        }
        for _ in 0..5600 {
            advance(app.world_mut(), 1.0);
        }
        let state = ship.and_then(|ship| app.world().get::<State>(ship));
        Ok(state.ok_or("no ship")?.position)
    };
    let mu = find("Earth").ok_or("not in the catalogue")?.mu();
    let bulge = Harmonics::zonal(6.378_137e6, mu, &[1.082_63e-3]);
    let apart = (fly(Some(bulge))? - fly(None)?).length();
    println!("  {:.1} km apart after one revolution", apart / 1e3);
    // ANCHOR_END: bulge
    Ok(())
}
