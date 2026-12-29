// harness: run data
//! Reads all surface bases of the Solar System, and says what is in them.

use std::collections::BTreeMap;

use orbiter_core::base::shapes::{Form, Land, gather};
use orbiter_core::base::trains::Rail;
use orbiter_core::base::{Base, Object, PadForm, bases};
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::system::System;
use volume_3::flight::Failure;

// ANCHOR: name
/// The word for an object in the files.
fn word(object: &Object) -> &'static str {
    match object {
        Object::Building(building) => match building.form {
            Form::Block => "BLOCK",
            Form::Barn => "HANGAR",
            Form::Gable(_) => "HANGAR2",
            Form::Barrel => "HANGAR3",
            Form::Tank(_) => "TANK",
        },
        Object::Pad(pad) => match pad.form {
            PadForm::Octagon => "LPAD1",
            PadForm::Square => "LPAD2",
            PadForm::Target => "LPAD2A",
        },
        Object::Runway(_) => "RUNWAY",
        Object::RunwayLights(_) => "RUNWAYLIGHTS",
        Object::BeaconRow(_) => "BEACONARRAY",
        Object::Train(train) => match train.rail {
            Rail::Ground => "TRAIN1",
            Rail::Hanging(_) => "TRAIN2",
        },
        Object::Panels(_) => "SOLARPLANT",
        Object::Scenery(_) => "MESH",
    }
}
// ANCHOR_END: name

fn main() -> Result<(), Failure> {
    let orbiter = Installation::new(std::env::args().nth(1).unwrap_or("data".into()));
    let system = System::read(&orbiter, "Sol")?;
    let mut all: Vec<(&str, f64, Base)> = Vec::new();
    for body in &system.bodies {
        for base in bases(&orbiter, &body.name, MJD_J2000)? {
            all.push((&body.name, body.radius, base?));
        }
    }

    println!("Base                  Body   Objects  Solid  Triangles  Pictures");
    let (large, small): (Vec<_>, Vec<_>) =
        all.iter().partition(|(.., base)| base.objects.len() > 1);
    for (body, radius, base) in large {
        let sea = |_: Place| 0.0;
        let land = Land::new(base, *radius, &sea);
        let parts = gather(base.objects.iter().flat_map(|object| object.parts(&land)));
        let triangles: usize = parts.iter().map(|part| part.triangles.len()).sum();
        let solid = base
            .objects
            .iter()
            .filter(|object| object.is_solid())
            .count();
        println!(
            "{:<20}  {body:<5}  {:7}  {solid:5}  {triangles:9}  {:8}",
            base.name,
            base.objects.len(),
            parts.len(),
        );
    }
    println!("and {} bases with one object.", small.len());

    let mut counts = BTreeMap::new();
    for object in all.iter().flat_map(|(.., base)| &base.objects) {
        *counts.entry(word(object)).or_insert(0) += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|&(word, count)| (-count, word));
    println!("\nObjects of each kind:");
    for (word, count) in counts {
        println!("{count:5}  {word}");
    }

    println!("\nLines that mean nothing:");
    let mut strange = BTreeMap::new();
    for (.., base) in &all {
        for (line, text) in &base.strange {
            let lines = strange.entry((&base.name, text)).or_insert_with(Vec::new);
            lines.push(line.to_string());
        }
    }
    if strange.is_empty() {
        println!("none");
    }
    for ((base, text), lines) in strange {
        println!("{base}, line {}: {text}", lines.join(", "));
    }
    Ok(())
}
