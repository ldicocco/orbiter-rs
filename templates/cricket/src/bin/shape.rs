//! Makes the mesh of the Cricket, `add-on/Meshes/Cricket.msh`, without a program for
//! drawing: every part is a line that turns around an axis, as on a potter's wheel.
//!
//! `cargo run -p cricket --bin shape > templates/cricket/add-on/Meshes/Cricket.msh`
//!
//! New: the ships of the original were drawn by hand.

use std::f64::consts::TAU;

use orbiter_core::glam::{DAffine3, DQuat, DVec2, DVec3};
use orbiter_core::mesh::{Corner, MeshGroup, Model, Paint};

// ANCHOR: turn
/// The surface that a line makes when it turns around the z axis. A point of the line is a
/// distance along the axis and one from it, and the outside is on the right of the line.
fn turn(label: &str, material: usize, line: &[[f64; 2]], place: DAffine3) -> MeshGroup {
    const SIDES: u16 = 32;
    let around =
        |side: u16| DVec2::from_angle(TAU * f64::from(side) / f64::from(SIDES));
    let mut group = MeshGroup {
        label: Some(label.to_owned()),
        material: Some(material),
        ..MeshGroup::default()
    };
    for (belt, ends) in (0_u16..).zip(line.windows(2)) {
        let [from, to] = [ends[0], ends[1]].map(DVec2::from);
        // The belts have corners of their own, so that there is an edge between two belts.
        let outside = (from - to).perp().normalize();
        for side in 0..=SIDES {
            let DVec2 { x, y } = around(side);
            let turned = |point: DVec2| DVec3::new(point.y * x, point.y * y, point.x);
            group.corners.extend([from, to].map(|point| Corner {
                place: rounded(place.transform_point3(turned(point))),
                normal: rounded(place.transform_vector3(turned(outside))),
                picture: DVec2::ZERO,
            }));
        }
        let first = belt * 2 * (SIDES + 1);
        for side in 0..SIDES {
            let [a, b, c, d] = [0, 1, 2, 3].map(|corner| first + 2 * side + corner);
            group.triangles.extend([[a, b, c], [c, b, d]]);
        }
    }
    group
}

/// A tenth of a millimeter is enough, and the file is smaller.
fn rounded(v: DVec3) -> DVec3 {
    // Adding zero makes a plain zero of a negative one.
    (v * 1e4).round() / 1e4 + DVec3::ZERO
}
// ANCHOR_END: turn

// ANCHOR: cricket
/// The whole ship. The hatch is a part of its own, because it moves.
fn cricket() -> Model {
    /// The front end of the hull, its shoulders, and the back.
    const HULL: [[f64; 2]; 9] = [
        [1.5, 0.0],
        [1.45, 0.3],
        [1.3, 0.55],
        [1.05, 0.78],
        [0.7, 0.94],
        [0.3, 1.0],
        [-0.9, 1.0],
        [-1.2, 0.8],
        [-1.2, 0.0],
    ];
    const NOZZLE: [[f64; 2]; 4] =
        [[-1.2, 0.12], [-1.7, 0.4], [-1.7, 0.36], [-1.2, 0.08]];
    const LID: [[f64; 2]; 4] = [[0.04, 0.0], [0.04, 0.36], [0.0, 0.42], [-0.03, 0.42]];
    const DISC: [[f64; 2]; 2] = [[0.0, 0.0], [0.0, 0.36]];
    const GLASS: [[f64; 2]; 3] = [[0.12, 0.0], [0.08, 0.2], [0.0, 0.3]];

    // The hatch is on the right side, and what is behind it is dark.
    let right = |x| {
        let turned = DQuat::from_rotation_arc(DVec3::Z, DVec3::X);
        DAffine3::from_rotation_translation(turned, DVec3::new(x, 0.0, 0.2))
    };
    let window = DAffine3::from_rotation_translation(
        DQuat::from_rotation_arc(DVec3::Z, DVec3::new(0.0, 0.7, 0.5).normalize()),
        DVec3::new(0.0, 0.8, 0.95),
    );
    Model {
        groups: vec![
            turn("hull", 0, &HULL, DAffine3::IDENTITY),
            turn("hatch", 1, &LID, right(1.02)),
            turn("lock", 2, &DISC, right(1.005)),
            turn("window", 3, &GLASS, window),
            turn("nozzle", 2, &NOZZLE, DAffine3::IDENTITY),
        ],
        materials: vec![
            paint("white", [0.85, 0.86, 0.88], 20.0),
            paint("orange", [0.95, 0.42, 0.05], 20.0),
            paint("dark", [0.03, 0.03, 0.04], 5.0),
            paint("glass", [0.05, 0.12, 0.25], 80.0),
        ],
        textures: Vec::new(),
    }
}
// ANCHOR_END: cricket

fn paint(name: &str, [r, g, b]: [f64; 3], sharpness: f64) -> Paint {
    Paint {
        name: name.to_owned(),
        diffuse: [r, g, b, 1.0],
        ambient: [r, g, b, 1.0],
        specular: [0.5, 0.5, 0.5, 1.0],
        sharpness,
        emissive: [0.0, 0.0, 0.0, 1.0],
    }
}

fn main() {
    print!("{}", cricket());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_what_this_program_makes() {
        let file = include_str!("../../add-on/Meshes/Cricket.msh");
        assert!(
            file == cricket().to_string(),
            "run the program `shape` again"
        );
    }

    // ANCHOR: test_front
    #[test]
    fn every_triangle_shows_its_front_to_the_outside() {
        for group in &cricket().groups {
            for &corners in &group.triangles {
                let corners = corners.map(|corner| group.corners[usize::from(corner)]);
                let [a, b, c] = corners.map(|corner| corner.place);
                let front = (b - a).cross(c - a);
                let outside: DVec3 = corners.iter().map(|corner| corner.normal).sum();
                assert!(front.dot(outside) >= 0.0, "{:?} {a} {b} {c}", group.label);
            }
        }
    }
    // ANCHOR_END: test_front
}
