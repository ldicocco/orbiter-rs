//! Every configuration file and every scenario of the original can be read.

use std::path::{Path, PathBuf};

use orbiter_core::almanac::Almanac;
use orbiter_core::archive::TileSource;
use orbiter_core::base::{Base, bases};
use orbiter_core::clouds::{CloudMap, Shading};
use orbiter_core::config::Config;
use orbiter_core::constants::{GRAVITATIONAL_CONSTANT, MJD_J2000};
use orbiter_core::e15::E15;
use orbiter_core::elp82::Elp82;
use orbiter_core::ephemeris::{Ephemeris, Sampled};
use orbiter_core::files::{Installation, decode};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::harmonics::Harmonics;
use orbiter_core::looks::Looks;
use orbiter_core::scenario::{Relative, Scenario, Whereabouts};
use orbiter_core::stars::Star;
use orbiter_core::system::System;
use orbiter_core::tass17::Tass17;
use orbiter_core::tiles::Layer;
use orbiter_core::vsop87::Vsop87;
use orbiter_golden::{
    Value, assert_near, cases, gravity_file, horizons, number, numbers, section,
};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

/// All files below a folder with this extension.
fn files(folder: &Path, extension: &str) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .expect("a readable folder")
        .map(|entry| entry.expect("a readable folder").path())
        .flat_map(|path| {
            if path.is_dir() {
                files(&path, extension)
            } else {
                vec![path]
            }
        })
        .filter(|path| {
            path.extension()
                .is_some_and(|other| other.eq_ignore_ascii_case(extension))
        })
        .collect()
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_solar_system_is_complete() {
    let system = System::read(&Installation::new(data()), "Sol")
        .unwrap_or_else(|error| panic!("{error}"));
    for (index, body) in system.bodies.iter().enumerate() {
        assert!(body.mass > 1e12 && body.radius > 1e3, "{}", body.name);
        assert!(body.parent.is_none_or(|parent| parent < index));
        // Something must say where the body is.
        let orbit = &body.orbit;
        assert!(
            index == 0 || orbit.theory.is_some() || orbit.elements.is_some(),
            "{}",
            body.name
        );
    }
    let parent = |name| {
        let body = &system.bodies[system.index(name).expect(name)];
        body.parent
            .map(|parent| system.bodies[parent].name.as_str())
    };
    assert_eq!(parent("Sun"), None);
    assert_eq!(parent("Earth"), Some("Sun"));
    assert_eq!(parent("Moon"), Some("Earth"));
    assert_eq!(parent("Titan"), Some("Saturn"));
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn every_scenario_can_be_read() {
    let system = System::read(&Installation::new(data()), "Sol").expect("a system");
    let scenarios = files(&data().join("Scenarios"), "scn");
    assert!(scenarios.len() > 100);
    for path in scenarios {
        let bytes = std::fs::read(&path).expect("a readable file");
        let text = decode(&bytes);
        let scenario = Scenario::from_config(&Config::parse(&text))
            .unwrap_or_else(|mistake| panic!("{}: {mistake}", path.display()));
        for ship in scenario.ships {
            let body = match &ship.place {
                Whereabouts::Unknown => continue,
                Whereabouts::Landed { body, .. } => body,
                Whereabouts::Orbiting { body, relative } => {
                    if let Some(Relative::State(state)) = relative {
                        assert!(state.position.length() > 1e3, "{}", ship.name);
                    }
                    body
                }
            };
            assert!(
                system.index(body).is_some(),
                "{}: {} is at {body}",
                path.display(),
                ship.name
            );
        }
    }
}

#[track_caller]
fn assert_state(ours: StateVector, golden: &Value, tolerance: f64) {
    let [x, y, z, vx, vy, vz] = numbers(golden);
    assert_near(ours.position, [x, y, z], tolerance);
    assert_near(ours.velocity, [vx, vy, vz], tolerance);
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_planets_are_where_the_original_has_them() {
    let orbiter = Installation::new(data());
    for case in cases(&section("planets", "vsop")) {
        let name = case["name"].as_str().expect("a name");
        let theory = Vsop87::read(&orbiter, name, Some(number(&case["limit"])))
            .unwrap_or_else(|error| panic!("{error}"))
            .unwrap_or_else(|| panic!("no theory for {name}"));
        assert_eq!(theory.len() as f64, number(&case["terms"]), "{name}");
        for (date, state) in cases(&case["mjd"]).iter().zip(cases(&case["state"])) {
            assert_state(theory.state_at(number(date)), state, 1e-12);
        }
        let interval = number(&case["interval"]);
        let mut sampled = Sampled::new(theory, MJD_J2000, interval);
        for (state, step) in cases(&case["fast"]).iter().zip(0_u32..) {
            let seconds = f64::from(step) * interval / 3.0;
            // The curve takes differences of large numbers, which costs some digits.
            assert_state(sampled.state_at(seconds), state, 1e-10);
        }
    }
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_moon_is_where_the_original_has_it() {
    let orbiter = Installation::new(data());
    for case in cases(&section("dynamics", "elp82")) {
        let limit = number(&case["prec"]);
        let moon = Elp82::read(&orbiter, Some(limit))
            .unwrap_or_else(|error| panic!("{error}"));
        for golden in cases(&case["samples"]) {
            let state = moon.state_at(number(&golden["mjd"]));
            let [x, y, z, vx, vy, vz] = numbers(&golden["r"]);
            assert_near(state.position, [x, y, z], 1e-9);
            // The original has a mistake in the velocity, see `elp82.rs`.
            assert_near(state.velocity, [vx, vy, vz], 1e-7);
        }
    }
}

/// The golden cases of a theory for one moon: dates and states. The other cases of the
/// oracle, with the mode `fast`, are about the original's way to connect samples.
fn asked_by_date(theory: &str, moon: i32) -> Vec<(f64, Value)> {
    let cases_of_moon: Vec<_> = cases(&section("ephemeris", "cases"))
        .iter()
        .filter(|case| {
            case["theory"] == theory && case["ksat"] == moon && case["mode"] == "ephem"
        })
        .flat_map(|case| cases(&case["t"]).iter().zip(cases(&case["r"])))
        .map(|(date, state)| (number(date), state.clone()))
        .collect();
    assert!(!cases_of_moon.is_empty());
    cases_of_moon
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_moons_of_jupiter_and_saturn_are_where_the_original_has_them() {
    let orbiter = Installation::new(data());
    // The original counts days from the year -4712 and loses two digits with it, which
    // are 40 microseconds. This is the tolerance.
    let assert_moon = |theory: &dyn Ephemeris, name: &str, moon: i32| {
        for (date, state) in asked_by_date(name, moon) {
            assert_state(theory.state_at(date), &state, 3e-9);
        }
    };
    let of_jupiter = ["Io", "Europa", "Ganymede", "Callisto"];
    for (name, number) in of_jupiter.iter().zip(1..) {
        let moon = E15::read(&orbiter, name).expect("a good file").expect(name);
        assert_moon(&moon, "galsat", number);
    }
    let of_saturn = [
        "Mimas",
        "Enceladus",
        "Tethys",
        "Dione",
        "Rhea",
        "Titan",
        "Hyperion",
        "Iapetus",
    ];
    for (name, number) in of_saturn.iter().zip(0..) {
        let moon = Tass17::read(&orbiter, name)
            .expect("a good file")
            .expect(name);
        assert_moon(&moon, "satsat", number);
    }
}

/// The system of the original with all its theories.
fn sol() -> (System, Almanac) {
    let orbiter = Installation::new(data());
    let system =
        System::read(&orbiter, "Sol").unwrap_or_else(|error| panic!("{error}"));
    let almanac = Almanac::read(&orbiter, &system);
    (system, almanac.unwrap_or_else(|error| panic!("{error}")))
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn planets_go_around_the_barycenter_with_their_moons() {
    let (system, almanac) = sol();
    // The original has formulas of its own, which leave out what is small.
    for (planet, theory, moon, meters) in [
        ("Jupiter", "galsat", 0, 350.0),
        ("Saturn", "satbary", -1, 3200.0),
    ] {
        let planet = system.index(planet).expect(planet);
        for (date, golden) in asked_by_date(theory, moon) {
            let states = almanac.states_at(date);
            let [x, y, z, ..]: [f64; 6] = numbers(&golden);
            let family = || {
                let bodies = system.bodies.iter().zip(&states).enumerate();
                bodies.filter(|(index, (body, _))| {
                    *index == planet || body.parent == Some(planet)
                })
            };
            let mass: f64 = family().map(|(_, (body, _))| body.mass).sum();
            let moment: DVec3 = family()
                .map(|(_, (body, state))| state.position * body.mass)
                .sum();
            let from_barycenter = states[planet].position - moment / mass;
            let error = from_barycenter - DVec3::new(x, y, z);
            assert!(error.length() < meters, "{}", error.length());
        }
    }
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn moons_with_a_theory_are_where_jpl_has_them() {
    let (system, almanac) = sol();
    for (name, kilometers) in [
        ("Moon", 50.0),
        ("Io", 1100.0),
        ("Europa", 500.0),
        ("Ganymede", 2200.0),
        ("Callisto", 3100.0),
        ("Mimas", 2100.0),
        ("Enceladus", 1300.0),
        ("Tethys", 400.0),
        ("Dione", 600.0),
        ("Rhea", 800.0),
        ("Titan", 400.0),
        ("Iapetus", 1000.0),
    ] {
        let moon = system.index(name).expect(name);
        let planet = system.bodies[moon].parent.expect("a planet");
        for (date, truth) in horizons("centuries", name) {
            let states = almanac.states_at(date);
            let error = states[moon] - states[planet] - StateVector::from(truth);
            assert!(
                error.position.length() < kilometers * 1e3,
                "{name} at {date}"
            );
        }
    }
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn every_field_of_gravity_can_be_read() {
    let orbiter = Installation::new(data());
    let system = System::read(&orbiter, "Sol").expect("a system");
    let fields: Vec<_> = system
        .bodies
        .iter()
        .filter_map(|body| {
            let field = Harmonics::read(&orbiter, body)
                .unwrap_or_else(|error| panic!("{error}"));
            field.map(|field| (body, field))
        })
        .collect();
    // What a body has besides the pull of a ball is a small part of it.
    for (body, field) in &fields {
        let mu = GRAVITATIONAL_CONSTANT * body.mass;
        let place = DVec3::new(0.6, 0.0, 0.8) * body.radius * 2.0;
        let (_, besides) = field.sum(place);
        let share = besides.length() / pull(-place, mu).length();
        assert!((1e-7..0.05).contains(&share), "{}: {share:e}", body.name);
    }
    let names: Vec<_> = fields.iter().map(|(body, _)| body.name.as_str()).collect();
    for name in ["Earth", "Moon", "Mars", "Jupiter", "Saturn"] {
        assert!(names.contains(&name), "{name} is a ball");
    }
}

/// The golden file has the first ten degrees of the Earth's field, so that the tests of
/// `harmonics.rs` can do without the original's files.
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_golden_field_is_that_of_the_original() {
    let orbiter = Installation::new(data());
    let system = System::read(&orbiter, "Sol").expect("a system");
    for (number, name) in ["Earth", "Moon"].into_iter().enumerate() {
        let body = &system.bodies[system.index(name).expect(name)];
        let (file, _) = body.shape.field.as_ref().expect("a file");
        let file = orbiter
            .read(&format!("GravityModels/{file}"))
            .unwrap_or_else(|error| panic!("{error}"));
        let ours = Harmonics::parse(&file.text, 10).expect("a good file");
        let golden = Harmonics::parse(&gravity_file(number), 10).expect("a good file");
        let place = DVec3::new(0.48, 0.6, 0.64) * body.radius * 1.1;
        assert_eq!(ours.sum(place), golden.sum(place), "{name}");
    }
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn every_map_and_every_star_can_be_read() {
    let orbiter = Installation::new(data());
    let system = System::read(&orbiter, "Sol").expect("a system");
    let looks: Vec<_> = system
        .bodies
        .iter()
        .map(|body| {
            let looks = Looks::read(&orbiter, &body.name);
            (
                body.name.as_str(),
                looks.unwrap_or_else(|error| panic!("{error}")),
            )
        })
        .collect();
    for (name, looks) in &looks {
        if let Some(map) = &looks.map {
            assert_eq!(map.pixels.len(), map.width * map.height, "{name}");
            assert!((1.9..2.1).contains(&(map.width as f64 / map.height as f64)));
        }
    }
    let with = |has: fn(&Looks) -> bool| -> Vec<_> {
        let looks = looks.iter().filter(|(_, looks)| has(looks));
        looks.map(|(name, _)| *name).collect()
    };
    assert_eq!(with(|looks| looks.rings.is_some()), ["Saturn", "Uranus"]);
    let plain = with(|looks| looks.map.is_none());
    let expected = [
        "Sun",
        "Vesta",
        "Mimas",
        "Enceladus",
        "Tethys",
        "Dione",
        "Rhea",
    ];
    assert_eq!(plain, expected);

    let (_, bytes) = orbiter
        .read_bytes("Config/CSphere/Data/star.bin")
        .unwrap_or_else(|error| panic!("{error}"));
    let stars = Star::read(&bytes);
    assert_eq!(stars.len(), 117_955);
    assert!(stars.is_sorted_by_key(|star| star.magnitude));
    assert!(
        stars
            .iter()
            .all(|star| (star.direction.length() - 1.0).abs() < 1e-12)
    );
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn clouds_have_maps() {
    let orbiter = Installation::new(data());
    let map = |name: &str| {
        let map = CloudMap::read(&orbiter, name, 4096);
        map.unwrap_or_else(|error| panic!("{error}"))
    };
    let widths = |map: &CloudMap| -> Vec<_> {
        map.sizes.iter().map(|size| 4 * size.columns).collect()
    };
    let venus = map("Venus").expect("clouds");
    assert_eq!(widths(&venus), [2048, 1024, 512, 256, 128, 64]);
    assert_eq!(venus.opacity(DVec3::X), 1.0);
    let colors = venus.colors.expect("yellow clouds");
    assert!(colors.pixels.iter().all(|[red, _, blue, _]| red >= blue));
    assert_eq!(map("Mars"), None);

    // Those of the Earth are not part of the repository of the original.
    if TileSource::open(&orbiter, "Earth", Layer::Cloud).is_empty() {
        return;
    }
    let earth = map("Earth").expect("clouds");
    assert_eq!(widths(&earth), [4096, 2048, 1024, 512, 256, 128, 64]);
    assert_eq!(earth.colors, None);
    // All sizes show the same.
    let mean = |size: &Shading| {
        let opacities = size.blocks.iter().flat_map(|block| block.unpack());
        let sum: f64 = opacities.map(f64::from).sum();
        sum / 255.0 / (16 * size.blocks.len()) as f64
    };
    let means: Vec<_> = earth.sizes.iter().map(mean).collect();
    assert!(
        means.iter().all(|mean| (mean - means[0]).abs() < 0.01),
        "{means:?}"
    );
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn every_base_can_be_read() {
    let orbiter = Installation::new(data());
    let system = System::read(&orbiter, "Sol").expect("a system");
    let all = |body: &str| {
        let bases = bases(&orbiter, body, 51_982.0);
        let bases = bases.unwrap_or_else(|error| panic!("{error}"));
        let base = |base: Result<Base, _>| base.unwrap_or_else(|e| panic!("{e}"));
        bases.into_iter().map(base).collect::<Vec<_>>()
    };
    let bases: Vec<_> = system.bodies.iter().map(|body| all(&body.name)).collect();
    for base in bases.iter().flatten() {
        assert_eq!(base.strange, [], "{}", base.name);
        assert!(!base.objects.is_empty(), "{}", base.name);
    }
    let moon = &bases[system.index("Moon").expect("a moon")];
    let brighton = moon.iter().find(|base| base.name == "Brighton Beach");
    assert_eq!(brighton.expect("a base").pads().count(), 6);
}
