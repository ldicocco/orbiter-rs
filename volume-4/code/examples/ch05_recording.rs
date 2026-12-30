// harness: run data timeout=300 last-digits=3-15,17-38
//! Chapter 5: the original has recorded a launch of the Space Shuttle. Ours starts from the
//! same pad with the same load, and this program compares the two flights.

use std::f64::consts::PI;

use orbiter_core::files::Installation;
use orbiter_sim::stack::Stage;
use volume_3::flight::Failure;
use volume_4::launch::Launch;

const SCENARIO: &str = "Scenarios/2026 Edition/Space Shuttle to ISS.scn";
const FLIGHT: &str = "Flights/Space Shuttle to ISS/Atlantis";
/// The main engines of the recording start at this time, and four seconds later the
/// boosters.
const LIFTOFF: f64 = 90.17 + 4.0;

// ANCHOR: read
/// A file of a recording: rows with the time after liftoff and some numbers.
struct Track<const N: usize>(Vec<(f64, [f64; N])>);

impl<const N: usize> Track<N> {
    fn read(orbiter: &Installation, kind: &str) -> Result<Self, Failure> {
        let text = orbiter.read(&format!("{FLIGHT}.{kind}"))?.text;
        // The lines at the beginning are words.
        let rows = text.lines().filter_map(|line| {
            let mut numbers = line.split_whitespace().map(|word| word.parse().ok());
            let time: f64 = numbers.next()??;
            let row: Option<Vec<f64>> = numbers.collect();
            Some((time - LIFTOFF, row?.try_into().ok()?))
        });
        Ok(Self(rows.collect()))
    }

    /// The numbers at a moment, on a straight line between two rows.
    fn at(&self, moment: f64) -> Option<[f64; N]> {
        let next = self.0.partition_point(|(time, _)| *time < moment);
        let [(before, from), (after, to)] = *self.0.get(next.checked_sub(1)?..=next)?
        else {
            return None;
        };
        let part = (moment - before) / (after - before);
        let mut numbers = from;
        for (number, goal) in numbers.iter_mut().zip(to) {
            *number += part * (goal - *number);
        }
        Some(numbers)
    }
}
// ANCHOR_END: read

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    // The distance from the center of the Earth, the longitude and the latitude, and
    // how fast these three change.
    let places = Track::<6>::read(&orbiter, "pos")?;
    // The bank, the pitch and the heading.
    let attitudes = Track::<3>::read(&orbiter, "att")?;

    println!(
        "              nose          heading          altitude             speed
                   rec.   ours     rec.   ours      rec.    ours        rec.   ours"
    );
    let mut launch = Launch::begin(&orbiter, SCENARIO, 0.02, |_| ())?;
    let mut news = Vec::new();
    let (mut was_on, mut stage) = (true, Stage::Pad);
    let mut least = f64::INFINITY;
    let mut times = (1..=13).map(|number| 40.0 * f64::from(number)).peekable();
    while let Some(now) = launch.next() {
        let is_on = now.level > 0.0;
        if now.stage != stage {
            news.push((now.time, format!("it flies {}", now.stage)));
        } else if is_on != was_on && stage > Stage::Pad {
            let engines = if is_on { "start" } else { "stop" };
            news.push((now.time, format!("the engines {engines}")));
        }
        (was_on, stage) = (is_on, now.stage);
        if is_on && stage.has_tank() && now.time > 0.0 {
            least = least.min(now.level);
        }
        if times.next_if(|time| now.time >= *time).is_none() {
            continue;
        }
        let (Some(place), Some(attitude)) =
            (places.at(now.time), attitudes.at(now.time))
        else {
            break;
        };
        let around = launch.flight.around();
        let [radius, _, latitude, up, east, north] = place;
        let level = [east * radius * latitude.cos(), north * radius];
        let speed = level[0].hypot(level[1]).hypot(up);
        let [_, pitch, heading] = attitude.map(f64::to_degrees);
        println!(
            "{:>4.0} s {pitch:>8.1}° {:>5.1}° {heading:>5.1}° {:>5.1}° {:>7.1} {:>7.1} km \
             {speed:>7.0} {:>6.0} m/s",
            now.time,
            now.pitch,
            around.angles.heading.rem_euclid(2.0 * PI).to_degrees(),
            (radius - around.place.radius + now.altitude) / 1e3,
            now.altitude / 1e3,
            now.speed,
        );
    }

    println!("\nour flight");
    for (time, text) in news {
        println!("{time:>7.1} s  {text}");
    }
    println!("  the main engines go down to {:.0}%", 100.0 * least);

    // ANCHOR: events
    println!("\nthe recording");
    let events = orbiter.read(&format!("{FLIGHT}.atc"))?.text;
    for line in events.lines() {
        let Some((time, event)) = line.split_once(' ') else {
            continue;
        };
        let time = time.parse::<f64>()? - LIFTOFF;
        // The first line names all engines. Much later, somebody flies by hand.
        let is_wanted =
            ["JET ", "ENG 0:", "ENG 3:"].map(|word| event.starts_with(word));
        if (-3.9..3000.0).contains(&time) && is_wanted.contains(&true) {
            println!("{time:>7.1} s  {event}");
        }
    }
    // ANCHOR_END: events
    Ok(())
}
