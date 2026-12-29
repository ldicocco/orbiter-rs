// harness: run tiles
//! Appendix D: the numbers in the answers to the exercises of Chapter 12.

use std::env::args;

use orbiter_core::base::shapes::{Form, Land, Part};
use orbiter_core::base::{Base, Object, Site, Stand, bases};
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::system::System;
use volume_3::flight::Failure;

// ANCHOR: ride
/// The seconds that a train needs for its slow zone if it is this slow at the stop, and
/// for the way between both zones.
fn ride(length: f64, slowest: f64) -> [f64; 2] {
    const TOP: f64 = 50.0;
    const ZONE: f64 = 200.0;
    const STOP: f64 = 10.0;
    let growth = (TOP - slowest) / (ZONE - STOP);
    [(TOP / slowest).ln() / growth, (length - 2.0 * ZONE) / TOP]
}
// ANCHOR_END: ride

// ANCHOR: paint
/// Gives the front and the back of a barrel a picture. Its width is half a picture, as on
/// the other buildings.
fn paint(front: &mut Part, stand: &Stand) {
    for corner in &mut front.corners {
        // Back into the axes of the building.
        let away = corner.place - stand.place;
        let (sin, cos) = stand.turn.sin_cos();
        let x = away.x * cos + away.z * sin;
        let across = 0.5 + x / stand.size.x;
        // The top of a picture is 0.
        corner.picture = DVec2::new(across, 1.0 - away.y / stand.size.y);
    }
}
// ANCHOR_END: paint

// ANCHOR: gap
/// How far the lowest corner of the ground below a building is under its middle.
fn gap(site: &Site, stand: &Stand, height: impl Fn(Place) -> f64) -> f64 {
    let half = stand.size / 2.0;
    let ground = |x: f64, z: f64| {
        let corner = stand.turned(DVec3::new(x * half.x, 0.0, z * half.z));
        height(site.below(stand.place + corner))
    };
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let lowest = corners
        .map(|(x, z)| ground(x, z))
        .into_iter()
        .reduce(f64::min);
    ground(0.0, 0.0) - lowest.unwrap_or_default()
}
// ANCHOR_END: gap

fn main() -> Result<(), Failure> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;

    println!("Exercise 1");
    for name in ["Earth", "Moon", "Mars", "Phobos"] {
        let body = &system.bodies[system.index(name).ok_or("a body")?];
        let reach = (2.0 * body.radius).sqrt();
        println!("  {name:<6}  {reach:5.0} m");
    }

    println!("Exercise 2");
    let brighton = bases(&orbiter, "Moon", MJD_J2000)?
        .into_iter()
        .flatten()
        .find(|base| base.name == "Brighton Beach")
        .ok_or("Brighton Beach")?;
    let train = brighton.objects.iter().find_map(|object| match object {
        Object::Train(train) => Some(train),
        _ => None,
    });
    let train = train.ok_or("a train")?;
    let length = train.ends[0].distance(train.ends[1]);
    println!("  the rail has {length:.1} m");
    for slowest in [1.0, 0.1, 0.01] {
        let [zone, between] = ride(length, slowest);
        println!(
            "  slowest {slowest:4} m/s: {:.1} s, {zone:.1} s in each slow zone",
            2.0 * zone + between
        );
    }

    println!("Exercise 3");
    let text = "Name = Shed\nLocation = 0 0\nBEGIN_OBJECTLIST\nHANGAR3\nPOS 100 0 50\n\
                SCALE 40 15 40\nROT 30\nTEX1 Fcd01\nEND\nEND_OBJECTLIST";
    let base = Base::read(text)?;
    let land = Land::new(&base, 1.738e6, &|_| 0.0);
    if let [Object::Building(shed)] = &base.objects[..] {
        let mut front = base.objects[0].parts(&land).swap_remove(0);
        paint(&mut front, &shed.stand);
        for corner in &front.corners[..7] {
            println!("  {:.3}", corner.picture.max(DVec2::ZERO));
        }
    }

    println!("Exercise 4");
    let mut gaps = Vec::new();
    for body in &system.bodies {
        let Some(relief) = &body.relief else { continue };
        for base in bases(&orbiter, &body.name, MJD_J2000)?
            .into_iter()
            .flatten()
        {
            let site = Site {
                center: base.location,
                radius: body.radius,
            };
            for object in &base.objects {
                if let Object::Building(building) = object
                    && !matches!(building.form, Form::Tank(_))
                {
                    let gap = gap(&site, &building.stand, |place| relief.height(place));
                    gaps.push((gap, base.name.clone(), building.stand));
                }
            }
        }
    }
    gaps.sort_by(|(a, ..), (b, ..)| b.total_cmp(a));
    for (gap, base, stand) in &gaps[..5] {
        let DVec3 { x, z, .. } = stand.place;
        let size = stand.size;
        println!(
            "  {gap:4.1} m  {base}, a house of {} by {} m at {x} {z}",
            size.x, size.z
        );
    }
    let bad = gaps.iter().filter(|(gap, ..)| *gap > 1.0).count();
    println!("  {bad} of {} are more than a meter in the air", gaps.len());

    println!("Exercise 5");
    let text = "BASE-V2.0\nName = Top of the World\nLocation = 86.925 27.988\n\
                BEGIN_OBJECTLIST\nHANGAR2\nPOS 0 0 0\nSCALE 12 8 15\nEND\n\
                TANK\nPOS 20 0 0\nSCALE 3 6 3\nHIGHT 5\nEND\n\
                LAPD1\nPOS 60 0 0\nEND\nLPAD1\nPOS 60 0 90\nEND\nEND_OBJECTLIST";
    let base = Base::read(text)?;
    println!("  {}: {} objects", base.name, base.objects.len());
    for (line, text) in &base.strange {
        println!("  line {line}: `{text}` means nothing");
    }
    Ok(())
}
