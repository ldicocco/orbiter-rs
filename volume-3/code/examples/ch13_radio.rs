// harness: run data timeout=60 last-digits=10-14
//! The shortest way over a globe, and what a receiver hears on the way to a runway.

use std::f64::consts::{PI, TAU};

use orbiter_core::base::Base;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec2;
use orbiter_core::stations::{Fix, Leg};
use orbiter_sim::radio::Receivers;
use volume_3::flight::{Failure, Start};
use volume_3::path::RADIUS;

fn main() -> Result<(), Failure> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);

    // ANCHOR: ways
    println!("the shortest way to some bases, from Cape Canaveral");
    println!("                 shortest   sets out   arrives    always the same");
    let place = |[longitude, latitude]: [f64; 2]| Place {
        longitude: longitude.to_radians(),
        latitude: latitude.to_radians(),
        radius: RADIUS,
    };
    let base = |name: &str| -> Result<Place, Failure> {
        let path = format!("Config/Earth/Base/{name}.cfg");
        Ok(place(Base::read(&orbiter.read(&path)?.text)?.location))
    };
    let home = base("Canaveral")?;
    for name in ["Habana", "Edwards", "Kourou", "Baikonur", "Tanegashima"] {
        let there = base(name)?;
        let way = Fix::new(home, there);
        let back = Fix::new(there, home).bearing.to_degrees();
        let [length, course] = steady(home, there);
        println!(
            "{name:12}{:>10.0} km{:>9.1}°{:>9.1}°{:>9.0} km{:>7.1}°",
            way.distance / 1e3,
            way.bearing.to_degrees(),
            (back + 180.0).rem_euclid(360.0),
            length / 1e3,
            course.to_degrees(),
        );
    }
    // ANCHOR_END: ways

    // ANCHOR: digits
    println!("\na place in the north, by the arc cosine and by the arc tangent");
    for meters in [1e6, 1e3, 10.0, 1.0, 0.1] {
        let there = Place {
            latitude: home.latitude + meters / RADIUS,
            ..home
        };
        let turn = there.longitude - home.longitude;
        let [(sine, cosine), (other_sine, other_cosine)] =
            [home, there].map(|place| place.latitude.sin_cos());
        let angle = (sine * other_sine + cosine * other_cosine * turn.cos()).acos();
        let way = Fix::new(home, there).distance;
        println!("{meters:>10} m{:>18.6} m{way:>18.6} m", angle * RADIUS);
    }
    // ANCHOR_END: digits

    // ANCHOR: hear
    println!("\nat a height of 3 km, along the axis of the runway to the northwest");
    println!("            112.70 MHz                   134.20 MHz");
    for ahead in [
        200.0, 60.0, 35.0, 25.0, 10.0, 1.0, -4.0, -10.0, -25.0, -35.0,
    ] {
        let flight = Start {
            place: before_the_runway(1e3 * ahead),
            altitude: 3e3,
            notes: "NAVFREQ 94 524",
            ..Start::default()
        }
        .begin(&orbiter)?;
        let cockpit = flight.cockpit();
        let channels: &Receivers = cockpit.world.get(flight.ship).ok_or("radios")?;
        let heard = channels.0.iter().take(2).map(|&channel| {
            let signal = cockpit.signal(channel);
            signal.map_or("nothing".to_owned(), |signal| {
                let name = signal.sender.name(cockpit);
                let name = name.trim_end_matches(" Cape Canaveral");
                let place = signal.sender.station(cockpit).map(|one| one.place);
                let fix = place.and_then(|place| cockpit.fix(place));
                let leg = fix.and_then(|fix| fix.leg(COURSE.to_radians()));
                let leg = match leg {
                    Some(Leg::To) => "ahead",
                    Some(Leg::From) => "behind",
                    None => "beside",
                };
                let where_to = format!("{name} {leg}");
                format!("{where_to:<17}{:>8.1}", signal.strength)
            })
        });
        let heard: Vec<_> = heard.collect();
        println!("{ahead:>6.0} km   {:<29}{}", heard[0], heard[1]);
    }
    // ANCHOR_END: hear
    Ok(())
}

/// The way with a constant course: its length in meters, and the course. It is straight
/// on a map by Mercator, which stretches the parallels and the meridians equally.
fn steady(from: Place, to: Place) -> [f64; 2] {
    let map = |place: Place| DVec2::new(place.longitude, place.latitude.tan().asinh());
    let mut way = map(to) - map(from);
    // Not the long way around the globe.
    way.x = (way.x + PI).rem_euclid(TAU) - PI;
    let course = way.x.atan2(way.y);
    let north = to.latitude - from.latitude;
    [
        north / course.cos() * RADIUS,
        course.rem_euclid(std::f64::consts::TAU),
    ]
}

/// The course of the runway at Cape Canaveral, from the southeast to the northwest.
const COURSE: f64 = 330.2;

/// A place on the axis of the runway, so many meters before its beginning, in degrees.
fn before_the_runway(ahead: f64) -> [f64; 2] {
    // The beginning of the runway: where the transmitter stands.
    const BEGINNING: [f64; 2] = [-80.682_594, 28.596_924];
    let [longitude, latitude] = BEGINNING;
    let (east, north) = (COURSE + 180.0).to_radians().sin_cos();
    let angle = (ahead / RADIUS).to_degrees();
    [
        longitude + angle * east / latitude.to_radians().cos(),
        latitude + angle * north,
    ]
}
