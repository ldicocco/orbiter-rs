// harness: run data timeout=600
//! Chapter 18: the windows to Mars for twenty years, a map of all flights in one of
//! them, and the cheapest flight from a low orbit around the Earth to one around Mars.

use orbiter_core::autopilot::Direction;
use orbiter_core::constants::DAY;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::maneuvers::Escape;
use orbiter_sim::predictions::Prediction;
use volume_2::crossing::{Offer, Route, steer, trim};
use volume_2::flight::Failure;
use volume_2::voyage::{TO_MARS, Voyage};

/// The circles at the Earth and at Mars, in meters above the ground.
const ALTITUDES: [f64; 2] = [400e3, 300e3];

fn day(date: f64) -> String {
    let Date {
        year, month, day, ..
    } = Date::from_mjd(date);
    format!("{year}-{month:02}-{day:02}")
}

// ANCHOR: windows
/// Prints the cheapest flight of each window, and returns that of the second one.
fn windows(route: &Route) -> Option<Offer> {
    /// The Earth overtakes Mars once in this time, in days.
    const BETWEEN: f64 = 780.0;
    let first = Date::new(2025, 11, 20).mjd();
    let offers = (0..10).map(|number| {
        let begin = first + BETWEEN * f64::from(number);
        route.cheapest(begin..begin + BETWEEN, |offer| offer.burns.iter().sum())
    });
    let offers: Vec<_> = offers.collect::<Option<_>>()?;
    println!("                          leave with   burn  arrive with   burn    sum");
    println!("start       arrival     days    km/s    m/s         km/s    m/s    m/s");
    for offer in &offers {
        let [start, arrival] = offer.dates;
        let [leave, arrive] = offer.excess.map(|speed| speed.length() / 1e3);
        let [first, second] = offer.burns;
        println!(
            "{}  {} {:>5.0} {leave:>7.2} {first:>6.0} {arrive:>12.2} {second:>6.0} {:>6.0}",
            day(start),
            day(arrival),
            arrival - start,
            first + second,
        );
    }
    offers.get(1).copied()
}
// ANCHOR_END: windows

// ANCHOR: map
/// Prints the first burn for many pairs of dates, in steps of 100 m/s: a 0 is less than 3.6
/// kilometers per second, a 1 is less than 3.7, and so on.
fn map(route: &Route, best: &Offer) {
    let [start, arrival] = best.dates;
    let starts = route.days(start - 80.0..start + 80.0, 2.5);
    let arrivals = route.days(arrival - 120.0..arrival + 150.0, 10.0);
    for end in arrivals.into_iter().rev() {
        let marks = starts.iter().map(|start| {
            let steps = route
                .offer(*start, end)
                .map_or(f64::INFINITY, |offer| (offer.burns[0] - 3_500.0) / 100.0);
            match steps {
                0.0..10.0 => char::from(b'0' + steps as u8),
                _ => '.',
            }
        });
        println!("{}  {}", day(end.0), marks.collect::<String>());
    }
    let [first, last] = [starts.first(), starts.last()].map(|day| day.map(|day| day.0));
    let [first, last] = [first, last].map(|date| day(date.unwrap_or(start)));
    println!("{:>22} {:>53}", first, last);
}
// ANCHOR_END: map

/// Prints where the ship is, and how it would pass Mars without any further burn.
fn report(voyage: &Voyage, start: f64, push: f64) -> Option<()> {
    let [home, goal] = [voyage.home, voyage.goal]
        .map(|body| voyage.around(body).0.position.length() / 1e9);
    let world = voyage.flight.app.world();
    let (motion, _) = voyage.around(voyage.home);
    let here = (voyage.home, motion);
    let mut ship = Prediction::new(world, here, voyage.date(), None)?;
    let visit = ship.visit(world, voyage.goal, start + 330.0)?;
    let altitude = visit.orbit.periapsis_distance() - voyage.radius(voyage.goal);
    println!(
        "{:>7.2} {push:>9.2} {home:>9.3} {goal:>9.3} {:>14.0} {:>9.2}",
        voyage.date() - start,
        altitude / 1e3,
        visit.date - start,
    );
    Some(())
}

// ANCHOR: fly
/// Leaves the Earth so that the right velocity remains.
fn leave(voyage: &mut Voyage, offer: &Offer) -> Option<()> {
    let start = voyage.date();
    let [excess, _] = offer.excess;
    let (_, orbit) = voyage.around(voyage.home);
    let radius = orbit.elements.semi_major_axis;
    let Escape { burn, angle } = Escape::new(orbit.mu, radius, excess.length());
    let wait = orbit.time_to(orbit.anomaly_toward(excess) - angle, 0.0)?;
    let time = voyage.duration(burn);
    println!(
        "\nburn of {burn:.1} m/s in {wait:.0} s, for {time:.0} s, {:.0}° before \
         the way out",
        angle.to_degrees()
    );
    voyage.flight.point(Direction::Prograde);
    voyage.coast(start + (wait - time / 2.0) / DAY);
    // With this semi-major axis, the speed far away is the right one.
    voyage.burn_to(voyage.home, -orbit.mu / excess.length_squared());
    Some(())
}
// ANCHOR_END: fly

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let mut voyage = Voyage::begin(&orbiter, TO_MARS, ["Earth", "Mars"])?;
    let route = Route::new(&voyage, ALTITUDES).ok_or("two planets")?;

    let offer = windows(&route).ok_or("no window")?;
    println!();
    map(&route, &offer);

    // ANCHOR: flight
    let place = route.beside(&offer);
    let (sun, circle) = (route.sun, route.harbors[1].radius);
    let start = voyage.date();
    leave(&mut voyage, &offer).ok_or("no way out")?;
    println!("   days push, m/s  Earth Gm   Mars Gm  passes Mars, km   on day");
    report(&voyage, start, 0.0).ok_or("no forecast")?;
    voyage.coast(start + 1.0);
    for days in [3.0, 100.0, 200.0] {
        voyage.cruise(start + days, 600.0);
        let push = steer(&voyage, sun, offer.dates[1], place).ok_or("no way")?;
        voyage.flight.push(push);
        report(&voyage, start, push.length()).ok_or("no forecast")?;
    }
    voyage.cruise(offer.dates[1] - 2.0, 600.0);
    let push = trim(&voyage, &offer, circle).ok_or("no way")?;
    voyage.flight.push(push);
    report(&voyage, start, push.length()).ok_or("no forecast")?;
    // ANCHOR_END: flight

    // The burn into the circle, as at the Moon.
    voyage.cruise(offer.dates[1] - 0.2, 600.0);
    let (_, orbit) = voyage.around(voyage.goal);
    let change = voyage.capture(&orbit);
    let lowest = voyage.date() + orbit.time_to_periapsis(0.0) / DAY;
    voyage.flight.point(Direction::Retrograde);
    voyage.coast(lowest - voyage.duration(change) / 2.0 / DAY);
    voyage.burn_to(voyage.goal, circle);
    let (motion, orbit) = voyage.around(voyage.goal);
    let altitude = |distance: f64| (distance - voyage.radius(voyage.goal)) / 1e3;
    println!(
        "\nbraked by {change:.1} m/s on {}; around Mars: {:.1} to {:.1} km high, {:.0} m/s, {:.0} kg",
        day(voyage.date()),
        altitude(orbit.periapsis_distance()),
        altitude(orbit.apoapsis_distance().unwrap_or(f64::INFINITY)),
        motion.velocity.length(),
        voyage.flight.mass(),
    );
    Ok(())
}
