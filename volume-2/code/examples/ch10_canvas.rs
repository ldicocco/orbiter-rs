// harness: run
//! Chapter 10: a line as numbers, a mode of our own for the displays, and how often it is
//! drawn. With the name of a file as its argument, the program saves a picture of it (PNG).

use std::fs::File;
use std::io::BufWriter;

use bevy::prelude::*;
use orbiter_core::canvas::Canvas;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::glam::DVec2;
use orbiter_core::mfd::{self, Button, FRAME, GREEN, Knob, RED, WHITE};
use orbiter_core::scenario::Notes;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::sketch::{Align, Mark, Sketch};
use orbiter_core::vessel::Group;
use orbiter_sim::displays::{
    About, Answer, Cockpit, Displays, Instrument, Side, press, refresh,
};
use orbiter_sim::pilot::{Control, Focus, Pilot};
use orbiter_sim::vessels::{Parts, Tank, equip};
use orbiter_sim::{Clock, SimulationPlugin, advance};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: mode
/// A mode of our own: what is in the tanks.
#[derive(Default)]
struct Fuel {
    in_percent: bool,
}

impl Instrument for Fuel {
    fn about(&self) -> About {
        About {
            name: "Fuel",
            kind: "Fuel",
            key: 'F',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 1] =
            [Button::new("UNT", 'U', ["Unit", "kg / percent"])];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let mut sketch = mfd::page("Fuel");
        let parts = cockpit.world.get::<Parts>(cockpit.ship);
        let parts = parts.into_iter().flat_map(|parts| parts.iter());
        let tanks = parts.filter_map(|part| cockpit.world.get::<Tank>(part));
        for (tank, row) in tanks.zip((1..).map(|row| 3.0 * f64::from(row))) {
            let level = tank.contents / tank.capacity;
            let text = if self.in_percent {
                format!("{:.0} %", 100.0 * level)
            } else {
                format!("{:.1} kg", tank.contents)
            };
            sketch.ink = if level < 0.1 { RED[0] } else { GREEN[0] };
            mfd::write(&mut sketch, [35.0, row], Align::End, &text);
            // A bar with a frame around it.
            let bar = |width: f64| {
                [[0.0, 0.0], [width, 0.0], [width, 1.0], [0.0, 1.0]].map(|corner| {
                    (DVec2::from(corner) + DVec2::new(2.0, row)) * mfd::CELL
                })
            };
            sketch.area(bar(20.0 * level));
            sketch.ink = WHITE[1];
            sketch.outline(bar(20.0));
        }
        sketch
    }

    fn press(&mut self, key: char, _world: &mut World, _ship: Entity) -> Answer {
        match key {
            'U' => {
                self.in_percent = !self.in_percent;
                Answer::Done
            }
            _ => Answer::Ignored,
        }
    }
}
// ANCHOR_END: mode

// ANCHOR: line
/// A line on a small canvas, and the green light of every pixel in percent.
fn print_a_line() {
    let mut sketch = Sketch::new(GREEN[0]);
    sketch.line([DVec2::new(1.0, 1.5), DVec2::new(13.0, 5.0)]);
    let mut canvas = Canvas::new([14, 7]);
    canvas.draw(&sketch, 1.0);
    for row in 0..7 {
        for column in 0..14 {
            let light = canvas.pixel(column, row).map_or(0, |ink| ink.0[1]);
            print!("{:4.0}", f64::from(light) / 2.55);
        }
        println!();
    }
}
// ANCHOR_END: line

/// The words on a display.
fn words(world: &World, side: Side) -> Vec<String> {
    let picture = world.resource::<Displays>().at(side).picture();
    let marks = picture.into_iter().flat_map(Sketch::marks);
    let words = marks.filter_map(|(_, mark)| match mark {
        Mark::Words(words) => Some(words.text.to_string()),
        _ => None,
    });
    words.collect()
}

fn main() -> Result<(), Failure> {
    print_a_line();

    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let world = app.world_mut();
    let ship = world.spawn_empty().id();
    equip(world, ship, &shuttle_pb());
    world.insert_resource(Focus(Some(ship)));

    // ANCHOR: use
    // The list of modes gets one more, and the left display shows it.
    let mut displays = world.resource_mut::<Displays>();
    displays.offer::<Fuel>();
    let mut notes = Notes::default();
    notes.set("TYPE", "Fuel");
    displays.at_mut(Side::Left).open(&notes, &|_| None);
    // ANCHOR_END: use

    println!("\nmain engine on");
    let frame = 1.0 / 60.0;
    let fly = |world: &mut World, warp: f64, seconds: f64| {
        world.resource_mut::<Clock>().set_warp(warp, 0.0);
        let mut pictures = 0;
        let mut last = None;
        let mut time = 0.0;
        while time < seconds {
            if let Some(mut pilot) = world.get_mut::<Pilot>(ship) {
                pilot.hold(Control::Fire(Group::Main), 1.0);
            }
            advance(world, frame);
            refresh(world, frame);
            let picture = world.resource::<Displays>().at(Side::Left).picture();
            if picture != last.as_ref() {
                pictures += 1;
                last = picture.cloned();
            }
            time += frame;
        }
        pictures
    };
    // ANCHOR: count
    println!(
        "{:>6}{:>10}{:>22}",
        "warp", "pictures", "in 10 s, the last:"
    );
    for warp in [0.1, 1.0, 10.0, 100.0] {
        let pictures = fly(world, warp, 10.0);
        let words = words(world, Side::Left).join(" | ");
        println!("{warp:>6}{pictures:>10}      {words}");
    }
    // ANCHOR_END: count

    println!("\nbuttons");
    let left = |knob| (Side::Left, knob);
    for (side, knob) in [
        left(Knob::Function(0)),
        left(Knob::Menu),
        left(Knob::Select),
        left(Knob::Power),
    ] {
        press(world, side, knob, false);
        refresh(world, 0.0);
        let mut words = words(world, side);
        if knob == Knob::Select {
            // Without the keys, the list fits into a line.
            words.retain(|word| !word.starts_with('['));
        }
        println!("{:<13}{}", format!("{knob:?}"), words.join(" | "));
    }

    if let Some(path) = std::env::args().nth(1) {
        for knob in [Knob::Power, Knob::Function(0)] {
            press(world, Side::Left, knob, false);
        }
        refresh(world, 0.0);
        let mfd = world.resource::<Displays>().at(Side::Left);
        save(&mfd::frame(mfd.picture().cloned(), mfd.labels()), &path)?;
    }
    Ok(())
}

// ANCHOR: save
/// Saves a display with two pixels for every unit.
fn save(display: &Sketch, path: &str) -> Result<(), Failure> {
    const SCALE: f64 = 2.0;
    let size = (FRAME * SCALE).as_uvec2();
    let mut canvas = Canvas::new(size.into());
    canvas.draw(display, SCALE);
    let file = BufWriter::new(File::create(path)?);
    let mut encoder = png::Encoder::new(file, size.x, size.y);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header()?.write_image_data(canvas.bytes())?;
    Ok(())
}
// ANCHOR_END: save
