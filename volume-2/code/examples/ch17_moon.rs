// harness: run data
//! Chapter 17: to the Moon in three days, planned with two pieces, improved with the
//! forecast, and flown.

use orbiter_core::autopilot::Direction;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::forecast::{Visit, aim};
use volume_2::flight::Failure;
use volume_2::voyage::{Plan, TO_THE_MOON, Voyage};

/// How long the way to the Moon shall be.
const DAYS: f64 = 3.0;

/// The altitude above the Moon and the days until then.
fn describe(voyage: &Voyage, visit: &Visit) -> String {
    let normal = voyage.goal_at(voyage.date()).angular_momentum();
    let side = if visit.momentum.dot(normal) > 0.0 {
        "behind"
    } else {
        "ahead"
    };
    let altitude = visit.orbit.periapsis_distance() - voyage.radius(voyage.goal);
    let days = visit.date - voyage.date();
    format!("{:>9.1} {side:<6} {days:>7.3}", altitude / 1e3)
}

/// Prints a plan and where it leads.
fn show(voyage: &Voyage, name: &str, plan: Plan) {
    let visit = describe(voyage, &voyage.fly(plan)[0]);
    // The longitude of the burn, as the Transfer MFD counts it.
    let (_, orbit) = voyage.around(voyage.home);
    let place = orbit.elements.periapsis + orbit.true_anomaly_at(plan.wait);
    let place = place.to_degrees().rem_euclid(360.0);
    let Plan { wait, change } = plan;
    println!("{name:<12} {wait:>8.3} {place:>9.2} {change:>7.1} {visit}");
}

/// Prints what a plan costs, and what happens if the ship does not brake.
fn compare(voyage: &Voyage, plan: Plan) {
    let [visit, home] = voyage.fly(plan);
    let distance = home.orbit.periapsis_distance() - voyage.radius(voyage.home);
    println!(
        "{:>4.2} {:>11.1} {:>11.1} {:>26.0} {:>6.2}",
        visit.date - voyage.date(),
        plan.change,
        voyage.capture(&visit.orbit),
        distance / 1e3,
        home.date - voyage.date(),
    );
}

/// Prints the plans that a pilot can make with the buttons of the instrument: whole degrees
/// and whole meters per second.
fn by_hand(voyage: &Voyage, first: Plan) {
    let (_, orbit) = voyage.around(voyage.home);
    for place in 219..=223 {
        let anomaly = f64::from(place).to_radians() - orbit.elements.periapsis;
        let Some(wait) = orbit.time_to(anomaly, 0.0) else {
            continue;
        };
        let miss = |change| voyage.miss(&voyage.fly(Plan { wait, change })[0]);
        if let Some(change) = aim(first.change, 1.0, 1e3, miss) {
            let change = change.round();
            let visit = describe(voyage, &voyage.fly(Plan { wait, change })[0]);
            println!("{place:>3}° {change:>5} m/s {visit}");
        }
    }
}

/// Prints where the ship is and what the forecast says now.
fn report(voyage: &Voyage, start: f64, what: &str) {
    let [earth, moon] = [voyage.home, voyage.goal]
        .map(|body| voyage.around(body).0.position.length() / 1e3);
    let (motion, _) = voyage.around(voyage.home);
    let [visit, _] = voyage.predict(motion, voyage.date());
    println!(
        "{what:<18} {:>7.3} {earth:>8.0} {moon:>8.0} {:>7.0} {}",
        voyage.date() - start,
        voyage.flight.mass(),
        describe(voyage, &visit),
    );
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let mut voyage =
        Voyage::begin(&Installation::new(folder), TO_THE_MOON, ["Earth", "Moon"])?;
    let start = voyage.date();

    println!("              wait, s  place, °     m/s  altitude, km       days");
    let guess = voyage.two_pieces(DAYS);
    show(&voyage, "two pieces", guess);
    let plan = voyage.search(guess).ok_or("no way to the Moon")?;
    show(&voyage, "search", plan);

    println!("\ndays  leave, m/s  brake, m/s  above the Earth again, km   days");
    for days in [2.0, 2.5, 3.0, 3.5, 4.0] {
        let plan = voyage.search(voyage.two_pieces(days));
        compare(&voyage, plan.ok_or("no way to the Moon")?);
    }
    println!("aimed at the Moon and at the Earth:");
    compare(&voyage, voyage.free_return(plan).ok_or("no way home")?);

    println!("\nwhat an error of the burn does");
    for (seconds, speed) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let wrong = Plan {
            wait: plan.wait + seconds,
            change: plan.change + speed,
        };
        let visit = describe(&voyage, &voyage.fly(wrong)[0]);
        println!("{seconds:>4} s {speed:>4} m/s {visit}");
    }

    println!("\nwith whole degrees and whole meters per second");
    by_hand(&voyage, plan);

    // ANCHOR: flight
    println!(
        "\nwhat                  days  Earth km  Moon km      kg  altitude, km       days"
    );
    let (_, orbit) = voyage.around(voyage.home);
    let mut after = orbit.state_at(plan.wait);
    after.velocity += plan.change * after.velocity.normalize();
    let axis = Orbit::from_state(after, orbit.mu).elements.semi_major_axis;
    let time = voyage.duration(plan.change);
    voyage.flight.point(Direction::Prograde);
    voyage.coast(start + (plan.wait - time / 2.0) / DAY);
    let begin = voyage.date();
    voyage.burn_to(voyage.home, axis);
    let burned = (voyage.date() - begin) * DAY;
    report(&voyage, start, "after the burn");
    voyage.coast(start + 0.1);
    let push = voyage.correct().ok_or("no correction")?;
    report(&voyage, start, &format!("pushed {push:.2} m/s"));
    for days in [1.0, 2.0, 2.8] {
        voyage.coast(start + days);
        report(&voyage, start, "on the way");
    }
    // ANCHOR_END: flight

    // ANCHOR: capture
    let circle = voyage.radius(voyage.goal) + voyage.altitude;
    let (_, orbit) = voyage.around(voyage.goal);
    let change = voyage.capture(&orbit);

    let lowest = voyage.date() + orbit.time_to_periapsis(0.0) / DAY;
    voyage.flight.point(Direction::Retrograde);
    voyage.coast(lowest - voyage.duration(change) / 2.0 / DAY);
    let before = voyage.date();
    voyage.burn_to(voyage.goal, circle);
    // ANCHOR_END: capture
    let (motion, orbit) = voyage.around(voyage.goal);
    println!("\nleaving: {:.1} m/s in {burned:.0} s", plan.change);
    println!(
        "braking: {change:.1} m/s in {:.0} s",
        (voyage.date() - before) * DAY
    );
    let altitude = |distance: f64| (distance - voyage.radius(voyage.goal)) / 1e3;
    println!(
        "around the Moon: {:.1} to {:.1} km high, {:.0} m/s, {:.1} minutes, {:.0} kg left",
        altitude(orbit.periapsis_distance()),
        altitude(orbit.apoapsis_distance().unwrap_or(f64::INFINITY)),
        motion.velocity.length(),
        orbit.period().unwrap_or(f64::INFINITY) / 60.0,
        voyage.flight.mass(),
    );

    Ok(())
}
