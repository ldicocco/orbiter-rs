// harness: run
//! Appendix E: answers to the exercises of Chapter 14.

use orbiter_core::docking::{Approach, Capture, Site, mated};
use orbiter_core::frames::turn;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::radio::{BEACON_RANGE, TRANSPONDER_RANGE, bars, strength};
use orbiter_core::rigid::Turning;
use orbiter_core::ships::delta_glider;
use orbiter_core::vessel::Port;

// ANCHOR: nose
/// Two Delta-gliders, nose to nose.
fn nose_to_nose() {
    let nose = delta_glider(false).ports[0];
    let frame = mated(&nose, &nose);
    println!("the center of the other one: {:.3}", frame.origin);
    for (name, axis) in [("right", DVec3::X), ("up", DVec3::Y), ("ahead", DVec3::Z)] {
        println!("  its {name:<5} is our {:.0}", frame.rotation * axis);
    }
}
// ANCHOR_END: nose

/// The time of an approach with a hundredth of the distance per second, and with 5 cm/s for
/// the last five meters.
fn duration(distance: f64) -> f64 {
    const LAST: f64 = 5.0;
    const SLOWEST: f64 = 0.05;
    100.0 * (distance / LAST).ln() + LAST / SLOWEST
}

// ANCHOR: late
/// What the turn of a Delta-glider around its center does to its port, 20 meters before
/// another one.
fn turn_after_moving() {
    let own = delta_glider(false).ports[0];
    let other = Port {
        place: DVec3::Z * 30.076 + DVec3::Y * own.place.y,
        direction: DVec3::NEG_Z,
        up: DVec3::Y,
        channel: None,
    };
    let still = StateVector::default();
    let other = Site::new(&other, still, Turning::default());
    println!("nose, °  offset, m  after the turn");
    for degrees in [0.0_f64, 1.0, 3.0, 10.0] {
        let turned = turn(DVec3::Y * degrees.to_radians());
        let start = Turning {
            attitude: turned,
            spin: DVec3::ZERO,
        };
        let before = Approach::new(&Site::new(&own, still, start), &other);
        // Now the pilot moves the ship until the cross is in the middle, and then turns it.
        let aside = turned * before.offset.extend(0.0);
        let moved = StateVector {
            position: aside,
            ..still
        };
        let after = Site::new(&own, moved, Turning::default());
        let after = Approach::new(&after, &other);
        println!(
            "{degrees:>7} {:>10.2} {:>15.2}",
            before.offset.x, after.offset.x
        );
    }
}
// ANCHOR_END: late

fn main() {
    println!("Exercise 1");
    nose_to_nose();

    println!("\nExercise 2");
    for distance in [250.0, 1000.0] {
        println!("from {distance} m: {:.0} s", duration(distance));
    }

    println!("\nExercise 3");
    turn_after_moving();

    println!("\nExercise 4\n   away     beam  transponder");
    for (name, distance) in [("20 km", 20e3), ("2 km", 2e3), ("100 m", 100.0)] {
        let [beam, ship] =
            [BEACON_RANGE, TRANSPONDER_RANGE].map(|range| strength(range, distance));
        println!("{name:>7} {beam:>8.0} {ship:>12.0}  bars: {}", bars(ship));
    }

    println!("\nExercise 5\nwarp  always, m/s  never, m/s");
    // Fifty pictures per second.
    for warp in [1.0, 10.0, 100.0, 1000.0] {
        let step = warp / 50.0;
        let reach = Capture::REACH;
        println!("{warp:>4} {:>12} {:>11}", reach / step, 2.0 * reach / step);
    }
}
