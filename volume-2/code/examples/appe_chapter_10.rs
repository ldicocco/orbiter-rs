// harness: run
//! Appendix E: answers to the exercises of Chapter 10.

use bevy::prelude::*;
use orbiter_core::canvas::Canvas;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::glam::DVec2;
use orbiter_core::mfd::{BUTTONS, GREEN, RED};
use orbiter_core::ships::shuttle_pb;
use orbiter_core::sketch::Sketch;
use orbiter_core::units::Reading;
use orbiter_core::vessel::Group;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::pilot::{Control, Pilot};
use orbiter_sim::vessels::{Parts, Tank, Throttle, Thruster, equip};
use orbiter_sim::{SimulationPlugin, advance};

/// The light of the pixels in a column of a small canvas.
fn column(sketch: &Sketch) -> Vec<[u8; 3]> {
    let mut canvas = Canvas::new([9, 6]);
    canvas.draw(sketch, 1.0);
    (0..6)
        .filter_map(|row| Some(canvas.pixel(4, row)?.0))
        .collect()
}

// ANCHOR: lasts
/// The seconds until the tanks of a ship are empty, if the engines go on as they do now.
fn lasts(cockpit: Cockpit) -> Option<f64> {
    let Cockpit { world, ship } = cockpit;
    let parts = || {
        world
            .get::<Parts>(ship)
            .into_iter()
            .flat_map(|parts| parts.iter())
    };
    let contents: f64 = parts()
        .filter_map(|part| Some(world.get::<Tank>(part)?.contents))
        .sum();
    let flow: f64 = parts()
        .filter_map(|part| {
            let (Thruster(engine), throttle) =
                (world.get(part)?, world.get::<Throttle>(part)?);
            Some(engine.flow(throttle.level))
        })
        .sum();
    (flow > 0.0).then_some(contents / flow)
}
// ANCHOR_END: lasts

fn main() {
    println!("Exercise 1");
    for height in [3.0, 3.5, 3.25] {
        let mut sketch = Sketch::new(GREEN[0]);
        sketch.line([DVec2::new(0.0, height), DVec2::new(9.0, height)]);
        let light = column(&sketch).into_iter().map(|[_, green, _]| green);
        println!("{height:4.2}: {:?}", light.collect::<Vec<_>>());
    }

    println!("\nExercise 2");
    // Seven frames of a sixtieth of a second, 100 times faster.
    let pause = 100.0 * 7.0 / 60.0;
    let design = shuttle_pb();
    let main = design
        .groups
        .iter()
        .find(|(group, _)| *group == Group::Main);
    let engines = main.into_iter().flat_map(|(_, members)| members);
    let flow: f64 = engines
        .map(|&member| design.thrusters[member].engine.flow(1.0))
        .sum();
    println!("{flow} kg/s, {pause:.1} s, {:.1} kg", flow * pause);

    println!("\nExercise 3");
    let mut sketch = Sketch::new(GREEN[0]);
    sketch.line([DVec2::new(0.0, 2.5), DVec2::new(9.0, 2.5)]);
    sketch.ink = RED[0];
    sketch.line([DVec2::new(4.5, 0.0), DVec2::new(4.5, 6.0)]);
    println!("{:?}", column(&sketch));

    println!("\nExercise 4");
    let pages = |choices: usize| {
        if choices <= BUTTONS {
            1
        } else {
            (choices - 1).div_ceil(BUTTONS - 1)
        }
    };
    println!(
        "{:?}",
        [12, 13, 30, 34, 35].map(|choices| (choices, pages(choices)))
    );

    println!("\nExercise 5");
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let world = app.world_mut();
    let ship = world.spawn_empty().id();
    equip(world, ship, &shuttle_pb());
    for group in [None, Some(Group::Main), Some(Group::Hover)] {
        if let Some(mut pilot) = world.get_mut::<Pilot>(ship)
            && let Some(group) = group
        {
            pilot.hold(Control::Fire(group), 1.0);
        }
        advance(world, 0.1);
        let time = lasts(Cockpit { world, ship });
        let text = time.map_or("for ever".to_owned(), |time| Reading(time).to_string());
        println!(
            "{:<6}{text}",
            group.map_or("none".to_owned(), |group| group.to_string())
        );
    }
}
