// harness: run data
//! Chapter 11: the Orbit MFD as a page of text, an ellipse that breathes while an engine
//! burns, elements that change without an engine, and the share of the Earth.

use bevy::prelude::*;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::mfd::{CELL, Knob};
use orbiter_core::sketch::{Align, Mark, Sketch};
use orbiter_core::vessel::Group;
use orbiter_sim::displays::{Displays, Side, press, refresh};
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::{Control, Focus, Pilot};
use orbiter_sim::{SimulationPlugin, advance};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: page
/// The words of a display, each at its column and its row.
fn page(screen: &Sketch) -> String {
    let mut rows = vec![vec![' '; 37]; 21];
    for (_, mark) in screen.marks() {
        let Mark::Words(words) = mark else { continue };
        let column = (words.left() / CELL.x).floor().max(0.0) as usize;
        let row = (words.at.y / CELL.y).floor() as usize;
        let places = rows.get_mut(row).into_iter().flatten().skip(column);
        for (place, letter) in places.zip(words.text.chars()) {
            *place = letter;
        }
    }
    let rows = rows.into_iter().map(String::from_iter);
    rows.map(|row| row.trim_end().to_owned() + "\n").collect()
}
// ANCHOR_END: page

/// A flight with a display.
struct Flight(App);

impl Flight {
    fn begin(
        orbiter: &Installation,
        name: &str,
        text: String,
    ) -> Result<Self, Failure> {
        let file = TextFile {
            path: name.into(),
            text,
        };
        let loaded = Loaded::from_file(orbiter, file)?;
        let start = loaded.scenario.date.ok_or("a date")?;
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start });
        loaded.spawn(app.world_mut(), start);
        Ok(Self(app))
    }

    /// Flies for a while, and perhaps burns.
    fn fly(&mut self, steps: u32, step: f64, control: Option<Control>) {
        let world = self.0.world_mut();
        let ship = world.resource::<Focus>().0;
        for _ in 0..steps {
            let pilot = ship.and_then(|ship| world.get_mut::<Pilot>(ship));
            if let (Some(mut pilot), Some(control)) = (pilot, control) {
                pilot.hold(control, 1.0);
            }
            advance(world, step);
        }
    }

    fn press(&mut self, knob: Knob) {
        press(self.0.world_mut(), Side::Left, knob, false);
    }

    /// The left screen as it is now.
    fn screen(&mut self) -> Option<&Sketch> {
        refresh(self.0.world_mut(), 1.0);
        self.0
            .world()
            .resource::<Displays>()
            .at(Side::Left)
            .picture()
    }

    /// The numbers of the ship behind some of the names in the list.
    fn values<const N: usize>(&mut self, names: [&str; N]) -> [String; N] {
        let page = self.screen().map(page).unwrap_or_default();
        names.map(|name| {
            let mut left = page.lines().map(|line| line.chars().take(12));
            let value = left.find_map(|line| {
                let line = String::from_iter(line);
                Some(line.strip_prefix(name)?.trim().to_owned())
            });
            value.unwrap_or_default()
        })
    }
}

/// A ship that falls away from the Earth to the place where the Moon will be.
const FAR: &str = "\
BEGIN_ENVIRONMENT
  Date MJD 61516.5
END_ENVIRONMENT
BEGIN_MFD Left
  TYPE Orbit
  REF Earth
END_MFD
BEGIN_SHIPS
PB-01:ShuttlePB
  STATUS Orbiting Earth
  ELEMENTS 200000000 0.967 5 0 0 0 61516.5
END
END_SHIPS
";

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    // ANCHOR: list
    let scenario = include_str!("../scenarios/first-flight.scn").to_owned();
    let mut flight = Flight::begin(&orbiter, "first-flight.scn", scenario)?;
    // The button MOD: only the list, without the drawing.
    flight.press(Knob::Function(4));
    print!("{}", flight.screen().map(page).unwrap_or_default());
    // ANCHOR_END: list

    println!("\nmain engine on");
    const NAMES: [&str; 6] = ["SMa", "PeA", "ApA", "Alt", "Ecc", "Vel"];
    println!("time  {}", NAMES.map(|name| format!("{name:>8}")).concat());
    for seconds in (0..=30).step_by(5) {
        if seconds > 0 {
            flight.fly(50, 0.1, Some(Control::Fire(Group::Main)));
        }
        let values = flight.values(NAMES).map(|value| format!("{value:>8}"));
        println!("{seconds:>2} s  {}", values.concat());
    }

    println!("\nno engine");
    let mut flight = Flight::begin(&orbiter, "far.scn", FAR.to_owned())?;
    const FAR_NAMES: [&str; 6] = ["Rad", "SMa", "PeR", "ApR", "Ecc", "Inc"];
    println!(
        "day   {}  G",
        FAR_NAMES.map(|name| format!("{name:>8}")).concat()
    );
    for day in 0..=6 {
        if day > 0 {
            flight.fly(8640, 10.0, None);
        }
        let values = flight.values(FAR_NAMES).map(|value| format!("{value:>8}"));
        let share = flight.screen().and_then(|screen| {
            screen.marks().find_map(|(ink, mark)| match mark {
                Mark::Words(words) if words.align == Align::Middle => {
                    let is_red = ink == orbiter_core::mfd::RED[0];
                    let color = if is_red { " red" } else { "" };
                    Some(words.text.trim_start_matches("G ").to_owned() + color)
                }
                _ => None,
            })
        });
        println!(
            "{day:>3}   {}  {}",
            values.concat(),
            share.unwrap_or_default()
        );
    }
    Ok(())
}
