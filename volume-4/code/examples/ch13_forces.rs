// harness: run data
//! Chapter 13: what the pull of a planet costs, and what the last waves of its field are
//! good for. The times go to the error output, because they are different on every computer.

use std::hint::black_box;

use orbiter_core::files::Installation;
use orbiter_core::flight::Field;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::pull;
use volume_3::flight::Failure;
use volume_4::pulls::field;
use volume_4::stopwatch::fastest;

/// The day of the chapter.
const DATE: f64 = 61_404.0;

/// A hundred places, spread evenly over a ball.
fn places(radius: f64) -> Vec<DVec3> {
    let place = |number: u8| {
        let up = (f64::from(number) + 0.5) / 50.0 - 1.0;
        // The golden angle: no two of them are above each other.
        let (sin, cos) = (f64::from(number) * 2.399_963).sin_cos();
        let aside = (1.0 - up * up).sqrt();
        DVec3::new(aside * cos, up, aside * sin) * radius
    };
    (0..100).map(place).collect()
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let (balls, earth) = field(&orbiter, DATE, 0.1, None)?;
    let mu = balls.bodies[earth].mu;
    let place = places(6.771e6)[0];
    // ANCHOR: trap
    let known = fastest(10_000, || pull(place, mu));
    let one = fastest(10_000, || pull(black_box(place), mu));
    // ANCHOR_END: trap
    let all = fastest(1_000, || balls.acceleration(earth, 0.0, black_box(place)));
    eprintln!("one ball, always at the same place {known:7.1} ns");
    eprintln!("one ball, somewhere                {one:7.1} ns");
    eprintln!(
        "all {} bodies                      {all:7.1} ns",
        balls.bodies.len()
    );

    // ANCHOR: degrees
    let lumps = |degree| -> Result<Field, Failure> {
        let (mut field, _) = field(&orbiter, DATE, 0.1, Some(degree))?;
        // Only the Earth.
        field.bodies.swap(0, earth);
        field.bodies.truncate(1);
        Ok(field)
    };
    let best = lumps(360)?;
    println!("degree   waves   left out at 400 km   at 35,786 km");
    for degree in [2, 5, 10, 20, 50, 100, 200] {
        let field = lumps(degree)?;
        let [near, far] = [6.771e6, 4.2164e7].map(|radius| {
            let error = |place: &DVec3| {
                let [ours, exact] =
                    [&field, &best].map(|it| it.acceleration(0, 0.0, *place));
                ((ours - exact).length() / exact.length()).powi(2)
            };
            let places = places(radius);
            (places.iter().map(error).sum::<f64>() / places.len() as f64).sqrt()
        });
        let [near, far] = [near, far].map(|error| match error {
            // The digits of an f64 end soon after this.
            ..1e-14 => "nothing".to_owned(),
            _ => format!("{error:.0e}"),
        });
        let waves = (degree + 1) * (degree + 2) / 2;
        println!("{degree:6} {waves:7} {near:>20} {far:>14}");
        let time = fastest(100, || field.acceleration(0, 0.0, black_box(place)));
        eprintln!("the Earth with degree {degree:<4}         {time:7.0} ns");
    }
    // ANCHOR_END: degrees
    Ok(())
}
