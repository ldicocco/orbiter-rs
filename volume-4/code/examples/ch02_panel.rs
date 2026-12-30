// harness: run
//! Chapter 2: what lives on the panels of a Delta-glider, how a pointer finds it, and how
//! few corners move when a hand has pulled a lever.

use std::collections::BTreeMap;

use bevy::prelude::*;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mesh::Corner;
use orbiter_core::panel::{Hanging, Ray, Zoom};
use orbiter_core::ships::delta_glider;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::panels::{Console, Panels, hold, refresh, release, touch};
use orbiter_sim::vessels::equip;
use orbiter_sim::{SimulationPlugin, advance};

// ANCHOR: corners
/// The corners of all groups that move, as they are now. The files of the meshes are not
/// needed here.
fn corners(
    world: &World,
    ship: Entity,
    console: &Console,
) -> BTreeMap<usize, Vec<Corner>> {
    let cockpit = Cockpit { world, ship };
    let dials = cockpit.dials();
    let groups = console.moving().into_iter().map(|(group, added)| {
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
        (group, corners)
    });
    groups.collect()
}

/// How many corners are not where they were.
fn changes(
    old: &BTreeMap<usize, Vec<Corner>>,
    new: &BTreeMap<usize, Vec<Corner>>,
) -> usize {
    let pairs = old.values().flatten().zip(new.values().flatten());
    pairs.filter(|(old, new)| old != new).count()
}
// ANCHOR_END: corners

/// A ship in empty space, and its panels.
fn ship(has_ramjets: bool) -> (App, Entity, Panels) {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 60_000.0 });
    let world = app.world_mut();
    let ship = world.spawn_empty().id();
    equip(world, ship, &delta_glider(has_ramjets));
    let panels = world.get::<Panels>(ship).expect("a glider has panels");
    let panels = panels.clone();
    (app, ship, panels)
}

fn main() {
    println!("ship  panel     elements  places to touch  corners that can move");
    for (name, has_ramjets) in [("DG", false), ("DG-S", true)] {
        let (app, ship, Panels(panels)) = ship(has_ramjets);
        for (panel, place) in panels.iter().zip(["main", "overhead"]) {
            let touched = panel
                .console
                .elements
                .iter()
                .map(|element| element.touch.len());
            let moving = corners(app.world(), ship, &panel.console);
            println!(
                "{name:<6}{place:<9}{:>9}{:>17}{:>23}",
                panel.console.elements.len(),
                touched.sum::<usize>(),
                moving.values().map(Vec::len).sum::<usize>()
            );
        }
    }

    let (mut app, ship, Panels(panels)) = ship(true);
    let main = &panels[0];

    println!(
        "\nthe gear lever at (109, 480) on a panel that is pulled up, in three windows"
    );
    let lever = DVec2::new(109.0, 480.0);
    for (window, zoom) in [
        ([1280.0, 720.0], 1.0),
        ([1600.0, 900.0], 1.0),
        ([1600.0, 900.0], 1.5),
    ] {
        let hanging = Hanging {
            size: main.size,
            edge: main.edge,
            window: DVec2::from(window),
        };
        let zoom = Zoom {
            factor: zoom,
            around: DVec2::new(0.0, window[1]),
        };
        // As far up as it goes.
        let up = DVec2::new(0.0, -main.size.y);
        let place = hanging.moved(hanging.first(), up, zoom);
        let seen = place.origin + lever * place.scale;
        let back = place.on_panel(seen);
        println!(
            "  {:>4} x {:<4} scale {:.3}  origin ({:>4.0}, {:>4.0})  lever ({:>4.0}, {:>4.0})  \
             back ({:.0}, {:.0})",
            window[0],
            window[1],
            place.scale,
            place.origin.x,
            place.origin.y,
            seen.x,
            seen.y,
            back.x,
            back.y
        );
    }

    // ANCHOR: click
    println!("\na hand moves the gear lever, and 60 pictures per second follow");
    let world = app.world_mut();
    let ray = Ray::onto(lever);
    refresh(world, ship);
    let mut last = corners(world, ship, &main.console);
    let mut counts = BTreeMap::<usize, usize>::new();
    println!(
        "  something is there: {}",
        touch(world, ship, &main.console, ray)
    );
    hold(world, ship, ray, 0.0);
    release(world, ship);
    for picture in 0..60 * 10 {
        advance(world, 1.0 / 60.0);
        refresh(world, ship);
        let now = corners(world, ship, &main.console);
        let count = changes(&last, &now);
        if count > 0 {
            println!(
                "  after {:>5.2} s: {count:>2} corners",
                f64::from(picture + 1) / 60.0
            );
        }
        *counts.entry(count).or_default() += 1;
        last = now;
    }
    for (corners, pictures) in counts {
        println!("  {pictures:>3} pictures with {corners} new corners");
    }
    // ANCHOR_END: click
}
