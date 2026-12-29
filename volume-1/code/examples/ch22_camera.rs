// harness: run data
//! Chapter 22: one camera in all its modes, a telescope and a journey.

use std::error::Error;

use orbiter_core::almanac::Almanac;
use orbiter_core::camera::{
    Aperture, GroundObserver, Heading, Stop, Target, TrackMode, Tracker, View, journey,
};
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::system::System;

/// The solar system at one moment.
struct Moment<'a> {
    system: &'a System,
    almanac: &'a Almanac,
    date: f64,
}

impl Moment<'_> {
    /// A body as a camera sees it.
    fn target(&self, name: &str) -> Target {
        let index = self.system.index(name).expect("a body of the solar system");
        let body = &self.system.bodies[index];
        Target {
            position: self.almanac.states_at(self.date)[index].position,
            attitude: body.spin.attitude_at(self.date),
            radius: body.radius,
            ground: true,
        }
    }
}

/// Where a camera is, as seen from the center of its target: the direction among the stars, and
/// the place on the ground below it. All angles are in degrees.
fn describe(view: &View, target: &Target) -> String {
    let offset = view.position - target.position;
    let sky = Place::from(offset);
    let ground = Place::from(target.attitude.inverse() * offset);
    // How far the axis of the target leans to the right in the picture.
    let axis = view.attitude.inverse() * target.attitude * DVec3::Y;
    let [longitude, latitude, east, north, lean] = [
        sky.longitude,
        sky.latitude,
        ground.longitude,
        ground.latitude,
        axis.x.atan2(axis.y),
    ]
    // Adding zero makes 0 of -0.
    .map(|angle| angle.to_degrees().round() + 0.0);
    format!("{longitude:>7.0} {latitude:>5.0} {east:>9.0} {north:>5.0} {lean:>7.0}")
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let moment = |date| Moment {
        system: &system,
        almanac: &almanac,
        date,
    };
    let date = utc_to_tt(Date::new(2026, 12, 29).mjd());
    let [now, later] = [date, date + 0.25].map(moment);
    let [earth, earth_later] = [&now, &later].map(|moment| moment.target("Earth"));
    let moon_later = later.target("Moon");

    // ANCHOR: modes
    println!("A camera looks at the Earth, four radii away");
    println!("                          among the   above the ground   axis leans");
    println!("                          stars       east   north       right");
    let mut start = Tracker::new(4.0, Heading::default());
    let view = start.follow(&earth, None);
    println!("{:<22} {}", "at midnight", describe(&view, &earth));
    println!("six hours later");
    for (name, mode) in [
        ("  tied to the target", TrackMode::TargetRelative),
        ("  absolute direction", TrackMode::AbsoluteDirection),
        ("  global frame", TrackMode::GlobalFrame),
        ("  target to the Moon", TrackMode::TargetTo),
        ("  target from the Moon", TrackMode::TargetFrom),
    ] {
        let mut tracker = start;
        // The key F2 keeps the direction. After it, the mode decides.
        tracker.set_mode(mode, &earth);
        let view = tracker.follow(&earth_later, Some(moon_later.position));
        println!("{name:<22} {}", describe(&view, &earth_later));
    }
    // ANCHOR_END: modes

    // ANCHOR: ground
    let brandenburg_gate = GroundObserver {
        longitude: 13.3777_f64.to_radians(),
        latitude: 52.5163_f64.to_radians(),
        altitude: 2.0,
        heading: None,
    };
    println!("\nThe Moon from Berlin");
    println!("   UT   height   direction");
    for hour in [0, 3, 6, 9, 12] {
        let moment = moment(date + f64::from(hour) / 24.0);
        let [earth, moon] = ["Earth", "Moon"].map(|name| moment.target(name));
        let view = brandenburg_gate.view(&earth, 0.0, moon.position);
        let place = Place {
            longitude: brandenburg_gate.longitude,
            latitude: brandenburg_gate.latitude,
            radius: earth.radius,
        };
        let forward = earth.attitude.inverse() * view.attitude * DVec3::Z;
        let DVec3 {
            x: east,
            y: up,
            z: north,
        } = place.horizon().direction_from_parent(forward);
        println!(
            "{hour:>2}:00 {:>8.0} {:>11.0}",
            up.asin().to_degrees(),
            east.atan2(north).to_degrees().rem_euclid(360.0)
        );
    }
    // ANCHOR_END: ground

    // ANCHOR: zoom
    println!(
        "\nThe Earth, always equally large in a picture with 900 lines, and the Moon"
    );
    println!("field of view   distance   Earth    Moon");
    println!("                in radii  pixels  pixels");
    let moon = now.target("Moon");
    for degrees in [90.0_f64, 50.0, 20.0, 10.0] {
        let aperture = Aperture::new(degrees.to_radians() / 2.0);
        // So far away that the Earth fills a third of the height.
        let distance = 3.0 / aperture.half_angle().tan();
        // From the side opposite to the Moon, so that it is behind the Earth.
        let way = earth.position.distance(moon.position) + distance * earth.radius;
        let size =
            |radius: f64, distance| 2.0 * aperture.pixels(radius, distance, 900.0);
        println!(
            "{degrees:>13.0} {distance:>10.1} {:>7.0} {:>7.1}",
            size(earth.radius, distance * earth.radius),
            size(moon.radius, way)
        );
    }
    // ANCHOR_END: zoom

    // ANCHOR: journey
    let stop = |target: &Target| {
        let tracker = Tracker::new(4.0, Heading::default());
        Stop {
            view: tracker.tied(TrackMode::GlobalFrame).follow(target, None),
            scale: tracker.distance * target.radius,
        }
    };
    let jupiter = now.target("Jupiter");
    let (from, to) = (stop(&earth), stop(&jupiter));
    println!("\nFrom the Earth to Jupiter in three seconds");
    println!("time     to the Earth    to Jupiter");
    println!("   s               km            km");
    for step in 0..=6 {
        let view = journey(&from, &to, f64::from(step) / 6.0);
        let [behind, ahead] =
            [earth, jupiter].map(|body| view.position.distance(body.position) / 1e3);
        println!(
            "{:>4.1} {behind:>16.0} {ahead:>13.0}",
            f64::from(step) / 2.0
        );
    }
    // ANCHOR_END: journey
    Ok(())
}
