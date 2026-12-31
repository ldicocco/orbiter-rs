//! The tests of the bases: against the original's own shapes, and on files written for
//! them.
//!
//! New: the original has no tests.

use orbiter_golden::{Value, assert_near, cases, number, numbers, section};

use super::shapes::{Land, Part, gather};
use super::*;
use crate::mesh::Corner;

/// The base of a golden case, with one object, and the land of the oracle.
fn case(case: &Value) -> (Base, impl Fn(Place) -> f64, f64) {
    let text = case["text"].as_str().expect("a text");
    let sphere = case["sphere"].as_bool().expect("a flag");
    let [longitude, latitude] = numbers(&case["location"]);
    let mut base = Base::read(&format!(
        "Name = Golden\nLocation = {longitude} {latitude}\nMapObjectsToSphere = {sphere}\n\
         BEGIN_OBJECTLIST\n{text}END_OBJECTLIST\n"
    ))
    .expect("a base");
    assert_eq!(base.strange, []);
    if let [Object::Pad(pad)] = &mut base.objects[..] {
        pad.number = 37;
    }
    let steep = number(&case["steep"]);
    let height = move |place: Place| {
        steep * (4000.0 * place.longitude).sin() * (3000.0 * place.latitude).cos()
    };
    (base, height, number(&case["radius"]))
}

fn golden_part(group: &Value) -> Part {
    let corners = cases(&group["corners"]).iter().map(|corner| {
        let [x, y, z, nx, ny, nz, u, v] = numbers(corner);
        Corner {
            place: DVec3::new(x, y, z),
            normal: DVec3::new(nx, ny, nz),
            picture: DVec2::new(u, v),
        }
    });
    let triangles = cases(&group["triangles"])
        .iter()
        .map(|triangle| numbers::<3>(triangle).map(|corner| corner as u16));
    Part {
        corners: corners.collect(),
        triangles: triangles.collect(),
        ..Part::default()
    }
}

/// The corners that triangles use.
fn used(part: &Part) -> Vec<Corner> {
    let used = part.triangles.iter().flatten();
    used.map(|&corner| part.corners[usize::from(corner)])
        .collect()
}

/// The sum of all areas as numbers, as vectors, and multiplied with their places. Two
/// shapes that are cut into triangles in different ways have the same.
fn measures(part: &Part) -> [DVec3; 3] {
    let triangles = part.triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(|corner| part.corners[usize::from(corner)].place);
        let area = (b - a).cross(c - a) / 2.0;
        let middle = (a + b + c) / 3.0;
        [DVec3::splat(area.length()), area, middle * area.length()]
    });
    triangles.fold([DVec3::ZERO; 3], |sum, new| {
        [0, 1, 2].map(|i| sum[i] + new[i])
    })
}

/// Which attributes have to agree.
#[derive(Clone, Copy, PartialEq)]
enum Compare {
    All,
    AllButNormals,
}

#[track_caller]
fn assert_same(ours: &Part, golden: &Part, compare: Compare, what: &str) {
    let [own, other] = [used(ours), used(golden)];
    let is_same = |a: &Corner, b: &Corner| {
        a.place.distance(b.place) < 2e-3
            && a.picture.distance(b.picture) < 1e-3
            && (compare == Compare::AllButNormals || a.normal.distance(b.normal) < 2e-3)
    };
    for (some, all) in [(&own, &other), (&other, &own)] {
        for corner in some {
            assert!(all.iter().any(|c| is_same(corner, c)), "{what}: {corner:?}");
        }
    }
    let [own, other] = [measures(ours), measures(golden)];
    let size = other[0].x;
    for (own, other) in own.into_iter().zip(other) {
        // The golden numbers have the seven digits of an `f32`.
        let size = size.max(other.length());
        assert!(own.distance(other) < 1e-4 * size, "{what}: {own} {other}");
    }
}

// ANCHOR: test_shapes
#[test]
fn buildings_pads_and_runways_have_the_triangles_of_the_original() {
    for golden in cases(&section("base", "objects")) {
        let (base, height, radius) = case(golden);
        let land = Land::new(&base, radius, &height);
        let parts = base.objects[0].parts(&land);
        let is_pad = matches!(base.objects[0], Object::Pad(_));
        let is_barrel = golden["text"].as_str().unwrap().starts_with("HANGAR3");
        for (index, group) in cases(&golden["groups"]).iter().enumerate() {
            // Where the light is different on purpose, see `DIVERGES`.
            let compare = if is_pad || (is_barrel && index == 1) {
                Compare::AllButNormals
            } else {
                Compare::All
            };
            let what = format!("{} {index}", golden["text"]);
            assert_same(&parts[index], &golden_part(group), compare, &what);
        }
    }
}
// ANCHOR_END: test_shapes

#[test]
fn trains_have_the_rails_and_cabins_of_the_original() {
    for golden in cases(&section("base", "trains")) {
        let (base, height, radius) = case(golden);
        let land = Land::new(&base, radius, &height);
        let Object::Train(train) = &base.objects[0] else {
            panic!("a train");
        };
        let groups: Vec<_> = cases(&golden["groups"]).iter().map(golden_part).collect();
        let (rail, cabins) = groups.split_last().expect("a rail");
        assert_same(&train.rail(&land), rail, Compare::All, "rail");
        let places = train.cabins(&train.track(&land), 0.0);
        assert_eq!(places.len(), cabins.len());
        for (place, cabin) in places.into_iter().zip(cabins) {
            assert_same(&train.cabin().moved(place), cabin, Compare::All, "cabin");
        }
    }
}

// ANCHOR: test_way
/// The original adds up steps of 2 ms, in numbers with seven digits.
#[test]
fn cabins_are_where_the_original_has_them() {
    for golden in cases(&section("base", "trains")) {
        let (base, ..) = case(golden);
        let Object::Train(train) = &base.objects[0] else {
            panic!("a train");
        };
        let length = number(&golden["length"]);
        for moment in cases(&golden["way"]) {
            let [time, distance] = numbers(moment);
            let error = (train.distance(length, time) - distance).abs();
            assert!(error < 1.0, "{error} m after {time} s");
        }
    }
}
// ANCHOR_END: test_way

#[test]
fn panels_follow_the_sun() {
    for golden in cases(&section("base", "panels")) {
        let (base, height, radius) = case(golden);
        let land = Land::new(&base, radius, &height);
        let Object::Panels(panels) = &base.objects[0] else {
            panic!("panels");
        };
        let part = panels.part(numbers(&golden["sun"]).into(), &land);
        let group = golden_part(&cases(&golden["groups"])[0]);
        assert_same(&part, &group, Compare::AllButNormals, "panels");
    }
}

#[test]
fn runway_lights_are_where_the_original_has_them() {
    for golden in cases(&section("base", "lights")) {
        let (base, height, radius) = case(golden);
        let land = Land::new(&base, radius, &height);
        let Object::RunwayLights(lights) = &base.objects[0] else {
            panic!("runway lights");
        };
        let viewer = lights::Viewer {
            eye: numbers(&golden["eye"]).into(),
            look: numbers(&golden["look"]).into(),
            sun: number(&golden["sun"]),
            time: number(&golden["time"]),
        };
        let lamps = lights.lamps(&land, &viewer);
        let is_red = |lamp: &lights::Lamp| lamp.color[1] == 0.0;
        for lamp in cases(&golden["lamps"]) {
            let [x, z, red] = numbers(lamp);
            let found = lamps.iter().find(|own| {
                own.place.x.hypot(own.place.z) > 0.0
                    && (own.place.x - x).hypot(own.place.z - z) < 0.01
                    && is_red(own) == (red == 1.0)
            });
            assert!(found.is_some(), "{x} {z} {red}: {viewer:?}");
        }
        // Our red bar is made of 16 lamps.
        assert_eq!(lamps.len(), cases(&golden["lamps"]).len() + 16);
    }
}

// ANCHOR: test_strange
#[test]
fn what_nobody_knows_does_not_stop_the_reader() {
    let base = Base::read(
        "BASE-V2.0\nName = Test\nLocation = 10 20\nBEGIN_OBJECTLIST\n\
         BLOCK ; a house\nPOS 1 2 3\nCOLOR red\nEND\n\
         PYRAMID\nPOS 1 2 3\nEND\n\
         LPAD1\nEND\nLPAD2\nNAV 120\nEND\nEND_OBJECTLIST",
    )
    .expect("a base");
    let strange: Vec<_> = base.strange.iter().map(|(_, text)| &**text).collect();
    assert_eq!(strange, ["COLOR red", "PYRAMID", "POS 1 2 3"]);
    assert_eq!(base.objects.len(), 3);
    let numbers: Vec<_> = base.pads().map(|pad| pad.number).collect();
    assert_eq!(numbers, [1, 2]);
}
// ANCHOR_END: test_strange

#[test]
fn a_point_in_the_base_is_over_its_place_on_the_globe() {
    let site = Site {
        center: [-80.0, 28.0],
        radius: 6.371e6,
    };
    let point = DVec3::new(3000.0, 0.0, 4000.0);
    let frame = site.frame(12.0);
    let from_center = frame.point_to_parent(point);
    // On the plane, this far from the middle, the globe is lower by this much.
    let height = from_center.length() - site.radius - 12.0;
    assert_near([height], [site.fall(point)], 1e-3);
    assert_near([height], [25e6 / (2.0 * site.radius)], 1e-3);
    // The angles of the original are those of a flat map: a good approximation.
    let [below, exact] = [site.below(point), Place::from(from_center)];
    let north = (below.latitude - exact.latitude).abs() * site.radius;
    let east = (below.longitude - exact.longitude).abs() * site.radius;
    assert!(north < 1.0 && east < 2.0, "{north} m and {east} m");
}

#[test]
fn only_folders_of_the_right_time_count() {
    let folder = |text| super::folder(text, 40_000.0);
    assert_eq!(folder("Earth\\Base"), Some("Earth\\Base"));
    assert_eq!(
        folder("Earth\\1969Base PERIOD - 40222"),
        Some("Earth\\1969Base")
    );
    assert_eq!(folder("Earth\\1981Base PERIOD 44606 -"), None);
    assert_eq!(
        folder("Earth\\My Base PERIOD 39000 41000"),
        Some("Earth\\My Base")
    );
    assert_eq!(folder("Earth\\Fiction CONTEXT 2001"), None);
}

#[test]
fn a_body_has_bases_with_and_without_files() {
    let root = std::env::temp_dir().join("orbiter-rs-test-bases");
    let folder = root.join("Config/Rock/Towns");
    std::fs::create_dir_all(&folder).expect("a folder");
    let write = |name: &str, text| std::fs::write(root.join(name), text).expect(name);
    write(
        "Config/Rock.cfg",
        "BEGIN_SURFBASE\nOutpost: 10 -20\nDIR Rock\\Towns\nNowhere: 1\nEND_SURFBASE",
    );
    write(
        "Config/Rock/Towns/A.cfg",
        "BASE-V2.0\nName = A\nLocation = 1 2",
    );
    write("Config/Rock/Towns/B.cfg", "Something else");
    write("Config/Rock/Towns/C.cfg", "BASE-V2.0\nName = C");
    // There is an outpost already.
    write(
        "Config/Rock/Towns/D.cfg",
        "BASE-V2.0\nName = OUTPOST\nLocation = 3 4",
    );

    let found = bases(&Installation::new(&root), "Rock", 0.0).expect("a body");
    let names = |base: &Result<Base, _>| base.as_ref().map(|b| b.name.clone()).ok();
    let names: Vec<_> = found.iter().map(names).collect();
    let [outpost, a] = ["Outpost", "A"].map(|name| Some(name.to_owned()));
    // `Nowhere` has only one number, and C does not say where it is.
    assert_eq!(names, [outpost, None, a, None]);
    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn a_wrong_number_does_not_fill_the_memory() {
    let base = Base::read(
        "BASE-V2.0\nName = A\nLocation = 1 2\nBEGIN_OBJECTLIST\n\
         RUNWAY\nEND1 0 0 0\nEND2 1000 0 0\nNRWSEG 4e9\nRWSEG1 4e9 1 0 1 0 1\nEND\n\
         RUNWAYLIGHTS\nEND1 0 0 0\nEND2 1000 0 0\nCOUNT1 4e9\nEND\n\
         SOLARPLANT\nGRID 200 4e9\nEND\nEND_OBJECTLIST",
    )
    .expect("a base");
    let [
        Object::Runway(runway),
        Object::RunwayLights(lights),
        Object::Panels(panels),
    ] = &*base.objects
    else {
        panic!("three objects, not {:?}", base.objects);
    };
    assert_eq!((runway.pieces.len(), lights.count), (1000, 1000));
    // More corners than a triangle can name.
    assert_eq!(panels.grid, [200, 1000]);
    let part = panels.part(DVec3::Y, &Land::new(&base, 6e6, &|_| 0.0));
    let largest = part.triangles.iter().flatten().max();
    assert!(largest.is_some_and(|corner| usize::from(*corner) < part.corners.len()));
}

#[test]
fn parts_with_the_same_picture_are_joined() {
    let part = |picture: &str, lies_flat| {
        let mut part = Part {
            picture: Some(picture.to_owned()),
            lies_flat,
            ..Part::default()
        };
        part.fan([Corner::default(); 4]);
        part
    };
    let parts = [part("Wall", false), part("road", true), part("wall", false)];
    let parts = gather(parts);
    let sizes: Vec<_> = parts
        .iter()
        .map(|p| (p.lies_flat, p.corners.len()))
        .collect();
    assert_eq!(sizes, [(true, 4), (false, 8)]);
    assert_eq!(parts[1].triangles[2..], [[4, 5, 6], [4, 6, 7]]);
}
