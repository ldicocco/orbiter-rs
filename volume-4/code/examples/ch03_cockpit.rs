// harness: run data
//! Chapter 3: a cockpit as a room. How large its buttons look, what a hand does with a
//! lever, where the marks of the head-up display lie on their glass, and how exact
//! numbers have to be so that nothing trembles.

use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::camera::{Sitter, Target};
use orbiter_core::files::Installation;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::panel::{Area, Ray};
use orbiter_core::ships::delta_glider;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::panels::cockpit::room;
use orbiter_sim::panels::{
    Act, Chair, Reading, Room, VirtualCockpit, hold, release, touch,
};
use orbiter_sim::pilot::Lever;
use orbiter_sim::vessels::equip;
use orbiter_sim::{SimulationPlugin, advance};

/// The height of the window in pixels, and half of the angle that it shows.
const WINDOW: f64 = 900.0;
const HALF_ANGLE: f64 = 30.0;

/// How many pixels of the window belong to one radian, near its middle.
fn pixels_for_a_radian() -> f64 {
    WINDOW / 2.0 / HALF_ANGLE.to_radians().tan()
}

// ANCHOR: look
/// The line from the eyes to a part of the width and of the height of an area.
fn toward(eyes: DVec3, area: &Area, across: f64, down: f64) -> Ray {
    let place = area.corner + across * area.right + down * area.down;
    Ray {
        from: eyes,
        way: (place - eyes).normalize(),
    }
}

/// How high an area looks from the eyes, in radians.
fn height(eyes: DVec3, area: &Area) -> f64 {
    let [top, bottom] = [0.0, 1.0].map(|down| toward(eyes, area, 0.5, down).way);
    top.angle_between(bottom)
}
// ANCHOR_END: look

fn count(orbiter: &Installation) -> Result<(), Box<dyn std::error::Error>> {
    println!("ship  elements  places to touch  groups  corners  triangles  screens");
    for (name, has_ramjets) in [("DG", false), ("DG-S", true)] {
        let console = room(has_ramjets).console;
        let model = console.mesh.model(orbiter)?;
        let touched = console.elements.iter().map(|element| element.touch.len());
        let corners = model.groups.iter().map(|group| group.corners.len());
        let triangles = model.groups.iter().map(|group| group.triangles.len());
        println!(
            "{name:<6}{:>8}{:>17}{:>8}{:>9}{:>11}{:>9}",
            console.elements.len(),
            touched.sum::<usize>(),
            model.groups.len(),
            corners.sum::<usize>(),
            triangles.sum::<usize>(),
            console.screens.len()
        );
    }
    Ok(())
}

fn sizes(room: &Room) {
    let eyes = room.chairs[0].eyes;
    let touched = room.console.elements.iter().flat_map(|e| &e.touch);
    let areas = touched.map(|(area, act)| (height(eyes, area), area, act));
    let mut areas: Vec<_> = areas.collect();
    areas.sort_by(|(one, ..), (other, ..)| one.total_cmp(other));
    println!("\nhow high the places to touch look from the pilot's seat");
    let picks = [
        ("smallest", 0),
        ("middle", areas.len() / 2),
        ("largest", areas.len() - 1),
    ];
    for (name, number) in picks {
        let (angle, area, act) = &areas[number];
        let away = toward(eyes, area, 0.5, 0.5);
        let away = area.hit(away).map_or(0.0, |(away, _)| away);
        let act = match act {
            Act::Pull(grip) => format!("the lever {:?}", grip.lever),
            act => format!("{act:?}"),
        };
        println!(
            "  {name:<9}{:>5.1}° {:>4.0} pixels, {:.2} m away: {act}",
            angle.to_degrees(),
            angle * pixels_for_a_radian(),
            away
        );
    }
    let ahead = areas.iter().filter(|(_, area, _)| {
        let Ray { way, .. } = toward(eyes, area, 0.5, 0.5);
        let half = HALF_ANGLE.to_radians().tan();
        // The window is 16 to 9.
        let edges = DVec2::new(half * 16.0 / 9.0, half);
        way.z > 0.0 && (way.truncate() / way.z).abs().cmplt(edges).all()
    });
    let high = areas
        .iter()
        .filter(|(_, area, _)| toward(eyes, area, 0.5, 0.5).way.y > 0.0);
    println!(
        "  {} of {} are in the window while the pilot looks straight ahead, and {} above",
        ahead.count(),
        areas.len(),
        high.count()
    );
}

/// A glider in empty space, and its cockpit.
fn ship() -> (App, Entity, Arc<Room>) {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 60_000.0 });
    let world = app.world_mut();
    let ship = world.spawn_empty().id();
    equip(world, ship, &delta_glider(true));
    let VirtualCockpit(room) = world.get(ship).expect("a glider has a cockpit");
    let room = room.clone();
    (app, ship, room)
}

fn pull() {
    let (mut app, ship, room) = ship();
    let world = app.world_mut();
    let eyes = room.chairs[0].eyes;
    // ANCHOR: pull
    let mut touched = room.console.elements.iter().flat_map(|e| &e.touch);
    let lever = touched.find_map(|(area, act)| match act {
        Act::Pull(grip) if grip.lever == Lever::Hover => Some(area),
        _ => None,
    });
    let area = lever.expect("the glider has hover engines");
    println!("\nthe lever for the hover engines goes to the hand");
    touch(world, ship, &room.console, toward(eyes, area, 0.5, 0.95));
    for step in 0..=6 {
        // From the near end of the area forward, and at last beyond its far end.
        let ray = toward(eyes, area, 0.5, 0.95 - 0.2 * f64::from(step));
        hold(world, ship, ray, 0.1);
        advance(world, 0.1);
        let level = Cockpit { world, ship }.read(Reading::Engine(Lever::Hover, 0), 0);
        let place = if area.hit(ray).is_some() {
            "on the area"
        } else {
            "beside it"
        };
        println!(
            "  hand at {:>5.2} of its length, {place:<11}  lever at {:.2}",
            0.95 - 0.2 * f64::from(step),
            level
        );
    }
    release(world, ship);
    // ANCHOR_END: pull
}

fn glass(chair: &Chair) {
    let Some(glass) = &chair.glass else {
        return;
    };
    // ANCHOR: glass
    let middle = glass.corner + 0.5 * (glass.right + glass.down);
    println!("\na mark straight ahead, while the pilot moves the head to the right");
    println!("  head   place on the glass      mark at   painted at");
    for centimeters in [0.0, 2.0, 4.0, 6.0, 8.0] {
        let shift = DVec3::X * centimeters / 100.0;
        let eyes = chair.eyes + shift;
        // The mark is a direction. It has no place of its own.
        let ray = Ray {
            from: eyes,
            way: DVec3::Z,
        };
        let Some((away, place)) = glass.meet(ray) else {
            continue;
        };
        let is_seen = glass.hit(ray).is_some();
        let mark = eyes + away * ray.way;
        // How far to the left the eyes see the mark, and one that is painted in the middle.
        let [mark, painted] = [mark, middle].map(|place| {
            let way = place - eyes;
            way.x.atan2(way.z).to_degrees().abs()
        });
        println!(
            "  {centimeters:.0} cm {:>9.1}% of its width {mark:>8.1}° {painted:>14.1}°   {}",
            100.0 * place.x,
            if is_seen { "on the glass" } else { "beside it" }
        );
    }
    // ANCHOR_END: glass
    let away = middle.distance(chair.eyes);
    let across = 2.0 * (0.5 * glass.down.length() / away).atan();
    println!(
        "  the glass is {:.1} cm away and looks {:.1}° high",
        100.0 * away,
        across.to_degrees()
    );
}

fn steps() {
    // ANCHOR: steps
    println!("\nthe step from one number to the next, in pixels at half a meter");
    let pixel = 0.5 / pixels_for_a_radian();
    println!("  distance from the origin        f32            f64");
    for (name, meters) in [
        ("7 m: in the ship", 7.0_f64),
        ("6700 km: in the orbit", 6.7e6),
        ("1 au: at the Earth", 1.496e11),
        ("30 au: at Neptune", 4.488e12),
    ] {
        let single = meters as f32;
        let single = f64::from(single.next_up() - single);
        let double = meters.next_up() - meters;
        println!(
            "  {name:<22}{:>13.1e}{:>15.1e}",
            single / pixel,
            double / pixel
        );
    }

    println!("\nthe smallest difference that a reversed depth can see");
    // The depth is 0.02 m divided by the distance.
    let nearest = 0.02_f32;
    for meters in [0.5_f32, 10.0, 400e3] {
        let depth = nearest / meters;
        let next = f64::from(nearest) / f64::from(depth.next_down());
        let difference = next - f64::from(nearest) / f64::from(depth);
        println!("  at {meters:>8} m: {difference:.1e} m");
    }
    // ANCHOR_END: steps
}

fn lean(room: &Room) {
    // ANCHOR: lean
    let chair = &room.chairs[0];
    let mut sitter = Sitter::default();
    sitter.lean(chair.leans[1]);
    let at_rest = Target {
        position: DVec3::ZERO,
        attitude: DQuat::IDENTITY,
        radius: 10.0,
        ground: false,
    };
    println!("\nthe pilot leans to the left window");
    for frame in 0..=66 {
        let view = sitter.view(&at_rest, chair.eyes, chair.ahead);
        if frame % 6 == 0 {
            let moved = view.position.distance(chair.eyes);
            let ahead = view.attitude * DVec3::Z;
            let left = ahead.x.atan2(ahead.z).to_degrees().abs();
            println!(
                "  {:.1} s: eyes moved {:>4.1} cm, head turned {left:>4.1}°",
                f64::from(frame) / 60.0,
                100.0 * moved
            );
        }
        sitter.advance(1.0 / 60.0);
    }
    // ANCHOR_END: lean
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    count(&orbiter)?;
    let room = room(true);
    sizes(&room);
    pull();
    glass(&room.chairs[0]);
    steps();
    lean(&room);
    Ok(())
}
