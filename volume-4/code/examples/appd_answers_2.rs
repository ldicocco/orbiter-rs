// harness: run data
//! Answers to the exercises of Volume 4, Chapter 2.

use std::collections::BTreeMap;

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mesh::Corner;
use orbiter_core::panel::{Hanging, Zoom};
use orbiter_core::vessel::Group;
use orbiter_sim::advance;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::panels::{Act, Console, Panels, refresh};
use orbiter_sim::pilot::{Control, Pilot, SmallThrusters};
use volume_3::flight::{Failure, Flight};

/// The corners of all groups that move, one after the other.
fn corners(world: &World, ship: Entity, console: &Console) -> Vec<Corner> {
    let cockpit = Cockpit { world, ship };
    let dials = cockpit.dials();
    let groups = console.moving().into_iter().flat_map(|(group, added)| {
        let parts = console.elements.iter().flat_map(|element| &element.parts);
        let ends = parts
            .filter(|part| part.group == group)
            .map(|part| part.corners.end);
        let count = ends.max().unwrap_or_default() + added;
        // Any places will do, as long as they differ.
        let place =
            |number: usize| DVec3::new(number as f64, (number * number) as f64, 0.0);
        let corners = (0..count).map(|number| Corner {
            place: place(number),
            ..Corner::default()
        });
        let mut corners: Vec<_> = corners.collect();
        console.arrange(cockpit, &dials, group, &mut corners);
        corners
    });
    groups.collect()
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let scenario = orbiter.read("Scenarios/Delta-glider/DG Mk4 in orbit.scn")?;
    let mut flight = Flight::begin(&orbiter, &scenario.text)?;
    let ship = flight.ship;
    let world = flight.app.world_mut();
    let Panels(panels) = world.get::<Panels>(ship).expect("panels").clone();
    let main = &panels[0];
    let hanging = Hanging {
        size: main.size,
        edge: main.edge,
        window: DVec2::new(1600.0, 900.0),
    };
    let place = hanging.first();

    println!("1. there and back");
    // ANCHOR: there
    let on_panel = place.on_panel(DVec2::new(500.0, 700.0));
    let in_window = place.origin + place.scale * DVec2::new(1085.0, 20.0);
    // ANCHOR_END: there
    println!("   the pointer is at {on_panel:.1} on the panel");
    println!("   the button is at {in_window:.1} in the window");

    println!("\n2. what the tape shows at 12 m/s");
    // ANCHOR: tape
    let edges = [-50.0, 50.0].map(|pixels| 12.0 + pixels * 10.0 / 15.0);
    // ANCHOR_END: tape
    println!("   from {:.1} to {:.1} m/s", edges[0], edges[1]);

    println!("\n4. the panel grows by a half");
    let pointer = DVec2::new(500.0, 700.0);
    let zoom = Zoom {
        factor: 1.5,
        around: pointer,
    };
    let large = hanging.moved(place, DVec2::ZERO, zoom);
    println!(
        "   the corner goes from {:.2} to {:.2}",
        place.origin, large.origin
    );
    println!(
        "   under the pointer is still {:.1}",
        large.on_panel(pointer)
    );

    println!("\n5. what a hand can do on the main panel");
    // ANCHOR: list
    let touched = main
        .console
        .elements
        .iter()
        .flat_map(|element| &element.touch);
    let mut places: Vec<_> = touched
        .map(|(area, act)| (area.right.length() * area.down.length(), act))
        .collect();
    places.sort_by(|(one, _), (other, _)| one.total_cmp(other));
    let mut kinds = BTreeMap::<_, usize>::new();
    for (_, act) in &places {
        let kind = match act {
            Act::Order(_) | Act::Repeat(_) => "orders at once",
            Act::Hold(_) | Act::Wish(..) => "works while held",
            Act::Press(..) | Act::PressBelow(..) | Act::Page(_) => {
                "button of a display"
            }
            Act::Pull(_) => "lever that follows",
            Act::Dim(..) => "knob of a light",
        };
        *kinds.entry(kind).or_default() += 1;
    }
    // ANCHOR_END: list
    for (kind, count) in kinds {
        println!("   {count:>2} x {kind}");
    }
    for (name, place) in [("smallest", places.first()), ("largest", places.last())] {
        if let Some((size, act)) = place {
            let act = match act {
                Act::Pull(grip) => format!("the lever {:?}", grip.lever),
                act => format!("{act:?}"),
            };
            println!("   the {name} one has {size:.0} square units: {act}");
        }
    }

    println!("\n6. a second with the thrusters for the pitch, and a second without");
    if let Some(mut thrusters) = world.get_mut::<SmallThrusters>(ship) {
        *thrusters = SmallThrusters::Turn;
    }
    refresh(world, ship);
    let mut last = corners(world, ship, &main.console);
    for second in ["thrust", "drift"] {
        let mut counts = Vec::new();
        for _ in 0..60 {
            // ANCHOR: pitch
            if second == "thrust"
                && let Some(mut pilot) = world.get_mut::<Pilot>(ship)
            {
                pilot.hold(Control::Fire(Group::PitchUp), 1.0);
            }
            // ANCHOR_END: pitch
            advance(world, 1.0 / 60.0);
            refresh(world, ship);
            let now = corners(world, ship, &main.console);
            counts.push(last.iter().zip(&now).filter(|(a, b)| a != b).count());
            last = now;
        }
        counts.sort_unstable();
        println!(
            "   {second}: {} to {} corners in a picture, {} in the middle",
            counts[0], counts[59], counts[30]
        );
    }
    Ok(())
}
