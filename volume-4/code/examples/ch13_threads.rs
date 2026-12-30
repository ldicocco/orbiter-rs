// harness: run data
//! Chapter 13: ships on several threads. The times go to the error output, because they are
//! different on every computer.

use std::collections::BTreeSet;
use std::thread;

use orbiter_core::files::Installation;
use orbiter_core::flight::{Field, Flight};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use volume_3::flight::Failure;
use volume_4::pulls::field;
use volume_4::stopwatch::fastest;

// ANCHOR: threads
/// Moves all ships. Every thread gets a piece of the list.
fn move_all(ships: &[Flight], field: &Field, threads: usize) -> Vec<Flight> {
    let each = |ships: &[Flight]| -> Vec<Flight> {
        ships.iter().map(|ship| ship.after(field)).collect()
    };
    if threads == 1 {
        return each(ships);
    }
    let pieces = ships.chunks(ships.len().div_ceil(threads));
    thread::scope(|scope| {
        let workers: Vec<_> = pieces
            .map(|piece| scope.spawn(move || each(piece)))
            .collect();
        // The pieces come back in the order in which they were given away.
        let moved = workers.into_iter().map(|worker| worker.join());
        moved.flat_map(|piece| piece.expect("no panic")).collect()
    })
}
// ANCHOR_END: threads

// ANCHOR: sum
/// The energy of all ships, when every thread adds up its own piece.
fn energy(ships: &[Flight], mu: f64, threads: usize) -> f64 {
    let pieces = ships.chunks(ships.len().div_ceil(threads));
    pieces
        .map(|piece| piece.iter().map(|ship| ship.state.energy(mu)).sum::<f64>())
        .sum()
}
// ANCHOR_END: sum

fn main() -> Result<(), Failure> {
    const THREADS: [usize; 4] = [1, 2, 4, 8];

    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let (field, earth) = field(&orbiter, 61_404.0, 1.0 / 60.0, Some(10))?;
    let mu = field.bodies[earth].mu;
    let ship = |number: u32| {
        let radius = 6.771e6 + f64::from(number) * 100.0;
        let (sin, cos) = f64::from(number).sin_cos();
        let state = StateVector {
            position: DVec3::new(cos, 0.0, sin) * radius,
            velocity: DVec3::new(-sin, 0.0, cos) * (mu / radius).sqrt(),
        };
        Flight {
            center: earth,
            state,
        }
    };
    let fleet: Vec<_> = (0..4096).map(ship).collect();

    eprint!("ships");
    for threads in THREADS {
        eprint!("{threads:7} thr.");
    }
    eprintln!();
    for count in [1, 4, 16, 64, 256, 1024, 4096] {
        let ships = &fleet[..count];
        eprint!("{count:5}");
        for threads in THREADS {
            let calls = (2048 / count as u32).max(1);
            let time = fastest(calls, || move_all(ships, &field, threads));
            eprint!("{:9.1} us", time / 1e3);
        }
        eprintln!();
    }

    let alone = move_all(&fleet, &field, 1);
    let is_same = |threads: &usize| move_all(&fleet, &field, *threads) == alone;
    let same = THREADS.iter().filter(|threads| is_same(threads)).count();
    println!("{same} of {} flights end at the same places", THREADS.len());
    let sums = THREADS.map(|threads| energy(&alone, mu, threads).to_bits());
    let different = BTreeSet::from(sums).len();
    println!("{different} of {} sums are different", THREADS.len());
    Ok(())
}
