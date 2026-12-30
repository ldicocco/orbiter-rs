// harness: run data
//! Chapter 6: which flights there are, and what one can know about them before the start.

use bevy::prelude::*;
use orbiter_core::catalog::{Folder, Preview};
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::files::Installation;

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    // ANCHOR: list
    let root = Folder::read(&orbiter, "Scenarios");
    for folder in &root.folders {
        println!("{:>4}  {}", folder.all().len(), folder.name);
    }
    let all = root.all();
    println!("{:>4}  in all", all.len());
    // ANCHOR_END: list

    // ANCHOR: strangers
    println!("\nflights with ships that cannot do everything:");
    for name in &all {
        let path = format!("Scenarios/{name}.scn");
        let preview = Preview::read(&orbiter, &path, &orbiter)?;
        if !preview.strangers.is_empty() {
            println!("  {name}: {:?}", preview.strangers);
        }
    }
    // ANCHOR_END: strangers

    let path = "Scenarios/Delta-glider/Docked at ISS.scn";
    let preview = Preview::read(&orbiter, path, &orbiter)?;
    println!("\n{path}");
    let date = preview.date.map(|date| Date::from_mjd(tt_to_utc(date)));
    if let (Some(date), Some(ship)) = (date, preview.ship) {
        println!("  begins on {date} in {ship}");
    }
    for paragraph in preview.description {
        let mark = if paragraph.is_heading { "#" } else { " " };
        let words: String = paragraph.runs.into_iter().map(|run| run.text).collect();
        println!("  {mark} {words}");
    }
    Ok(())
}
