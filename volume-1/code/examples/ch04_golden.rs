// harness: run last-digits=3,6-7
//! Compares the library with the original, and shows what a tolerance can and cannot see.
//!
//! Run with: `cargo run -p volume-1 --example ch04_golden`

use std::f64::consts::TAU;

use orbiter_core::frames::{Course, Place};
use orbiter_core::glam::DVec3;
use orbiter_golden::{Value, cases, number, numbers, section};

/// The size of the last binary digit, relative to a number of size 1.
const LAST_DIGIT: f64 = f64::EPSILON / 2.0;

// ANCHOR: difference
fn relative_difference(ours: f64, golden: f64) -> f64 {
    let scale = ours.abs().max(golden.abs());
    if scale == 0.0 {
        0.0
    } else {
        (ours - golden).abs() / scale
    }
}
// ANCHOR_END: difference

fn places(case: &Value) -> [Place; 2] {
    [["lng1", "lat1"], ["lng2", "lat2"]].map(|[longitude, latitude]| Place {
        longitude: number(&case[longitude]),
        latitude: number(&case[latitude]),
        radius: 1.0,
    })
}

/// One golden vector, with all its digits.
fn one_case(courses: &Value) {
    let case = &cases(courses)[0];
    let [from, to] = places(case);
    let course = from.course_to(to);
    println!("The first course: angle and bearing, in radians");
    println!(
        "  original  {:.17}  {:.17}",
        number(&case["dist"]),
        number(&case["dir"])
    );
    println!("  port      {:.17}  {:.17}", course.angle, course.bearing);
}

/// How many results have the same bits, and how far the others are.
fn agreement(astro: &Value) {
    let frames = section("math", "frames");
    let pairs = |ours: DVec3, golden: &Value| {
        let golden = numbers::<3>(golden);
        ours.to_array().into_iter().zip(golden).collect::<Vec<_>>()
    };
    let to_place: Vec<_> = cases(&frames)
        .iter()
        .flat_map(|case| {
            let place = Place {
                longitude: number(&case["lng"]),
                latitude: number(&case["lat"]),
                radius: number(&case["rad"]),
            };
            pairs(place.into(), &case["loc"])
        })
        .collect();
    let courses: Vec<_> = cases(&astro["orthodome"])
        .iter()
        .flat_map(|case| {
            let [from, to] = places(case);
            let course = from.course_to(to);
            let angle = (course.angle, number(&case["dist"]));
            let bearing = (course.bearing, number(&case["dir"]));
            // On one parallel the original is wrong, and the port is not.
            let same_parallel = from.latitude == to.latitude;
            [angle]
                .into_iter()
                .chain((!same_parallel).then_some(bearing))
        })
        .collect();
    let states: Vec<_> = {
        use orbiter_core::gravity::StateVector;
        cases(&section("math", "calculate"))
            .iter()
            .map(|case| {
                let state = StateVector {
                    position: numbers(&case["R"]).into(),
                    velocity: numbers(&case["V"]).into(),
                };
                let mu = number(&case["mu"]);
                (state.eccentricity(mu).length(), number(&case["e"]))
            })
            .collect()
    };
    println!(
        "{:<34}{:>8}{:>8}{:>12}",
        "results", "all", "equal", "largest"
    );
    for (name, pairs) in [
        ("x, y, z of a place", to_place),
        ("courses", courses),
        ("eccentricity of an orbit", states),
    ] {
        let differences = pairs
            .iter()
            .map(|&(ours, golden)| relative_difference(ours, golden) / LAST_DIGIT);
        let equal = differences.clone().filter(|&d| d == 0.0).count();
        let largest = differences.fold(0.0, f64::max);
        println!("{name:<34}{:>8}{equal:>8}{largest:>12.1}", pairs.len());
    }
}

type CourseTo = fn(Place, Place) -> Course;

/// Mistakes that a port could contain, and how large they look.
fn mistakes(courses: &Value) {
    let broken: [(&str, CourseTo); 4] = [
        ("nothing wrong", |from, to| from.course_to(to)),
        ("f32 on the way", |from, to| {
            let point = DVec3::from(to).to_array().map(|x| f64::from(x as f32));
            from.course_to(Place::from(DVec3::from(point)))
        }),
        ("a radius of 6371 instead of 6371.01", |from, to| {
            let course = from.course_to(to);
            Course {
                angle: course.angle * 6371.01 / 6371.0,
                ..course
            }
        }),
        ("east and west exchanged", |from, to| {
            let course = from.course_to(to);
            Course {
                bearing: TAU - course.bearing,
                ..course
            }
        }),
    ];
    println!("{:<38}{:>20}", "mistake", "largest difference");
    for (name, course_to) in broken {
        let largest = cases(courses)
            .iter()
            .map(|case| (places(case), case))
            .filter(|([from, to], _)| from.latitude != to.latitude)
            .flat_map(|([from, to], case)| {
                let course = course_to(from, to);
                [(course.angle, "dist"), (course.bearing, "dir")]
                    .map(|(ours, key)| relative_difference(ours, number(&case[key])))
            })
            .fold(0.0, f64::max);
        println!("{name:<38}{largest:>20.1e}");
    }
}

/// How many numbers survive being written and read again.
fn digits() {
    const COUNT: usize = 100_000;
    let mut random = Random(1);
    let numbers: Vec<_> = (0..COUNT)
        .map(|_| {
            let scale = f64::from(random.bits(5));
            random.number() * scale.exp2()
        })
        .collect();
    println!("Of {COUNT} numbers, written and read again:");
    for digits in 15..=17 {
        let same = numbers
            .iter()
            .filter(|&&number| {
                format!("{number:.*e}", digits - 1).parse() == Ok(number)
            })
            .count();
        println!("  with {digits} digits {same:>6} come back unchanged");
    }
}

// ANCHOR: sums
/// The rounding error of a long sum, in units of its last digit. The exact sum is computed
/// with integers: all numbers between 1/2 and 1 are multiples of 2^-53.
fn sums() {
    const UNIT: f64 = f64::EPSILON / 2.0;
    let error = |numbers: &mut dyn Iterator<Item = f64>| {
        let (rounded, exact) =
            numbers.fold((0.0, 0_u128), |(rounded, exact), number| {
                (rounded + number, exact + (number / UNIT) as u128)
            });
        // Both are whole numbers of units, and their difference is small.
        let difference = ((rounded / UNIT) as i128 - exact as i128) as f64;
        difference * UNIT / rounded / LAST_DIGIT
    };
    // ANCHOR_END: sums
    println!("{:>10}{:>16}{:>16}", "numbers", "random", "all equal");
    for exponent in 2..=6 {
        const SERIES: u32 = 100;
        let count = 10_usize.pow(exponent);
        let mut random = Random(1);
        let square: f64 = (0..SERIES)
            .map(|_| error(&mut (0..count).map(|_| random.number())).powi(2))
            .sum();
        let equal = error(&mut std::iter::repeat_n(0.7, count));
        println!(
            "{count:>10}{:>16.1}{:>16.1}",
            (square / f64::from(SERIES)).sqrt(),
            equal.abs()
        );
    }
}

/// A linear congruential generator: the same numbers in every run.
struct Random(u64);

impl Random {
    /// The upper bits are the good ones.
    fn bits(&mut self, count: u32) -> u32 {
        (self.next() >> (64 - count)) as u32
    }

    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }

    /// A number between 1/2 and 1 with 53 random binary digits.
    fn number(&mut self) -> f64 {
        f64::from_bits(0.5_f64.to_bits() | self.next() >> 12)
    }
}

fn main() {
    let astro = section("math", "astro");
    let courses = &astro["orthodome"];
    one_case(courses);
    println!();
    agreement(&astro);
    println!();
    mistakes(courses);
    println!();
    digits();
    println!();
    sums();
}
