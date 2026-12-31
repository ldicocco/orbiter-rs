// harness: run data
//! Chapter 6: reads every mesh of the original, looks at its triangles and its normals, and
//! moves the landing gear of the Delta-glider.

use std::path::Path;
use std::{env, fs, io};

use orbiter_core::files::{FileError, FileProblem, Installation};
use orbiter_core::glam::DVec3;
use orbiter_core::mesh::{MeshGroup, Model};
use orbiter_core::ships::{delta_glider, shuttle_pb};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: find
/// The names of all mesh files below a folder, sorted, and with a `/` on every computer.
fn meshes(folder: &Path, prefix: &str) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            names.extend(meshes(&path, &format!("{prefix}{name}/"))?);
        } else if let Some(name) = name.strip_suffix(".msh") {
            names.push(format!("{prefix}{name}"));
        }
    }
    names.sort();
    Ok(names)
}
// ANCHOR_END: find

// ANCHOR: front
/// For every triangle with an area: whether the side that its corners call the front is the
/// one to which its normals point.
fn fronts(group: &MeshGroup) -> impl Iterator<Item = bool> {
    group.triangles.iter().filter_map(|triangle| {
        let [a, b, c] = triangle.map(|corner| group.corners[usize::from(corner)]);
        let front = (b.place - a.place).cross(c.place - a.place);
        let normals = a.normal + b.normal + c.normal;
        (front.length() > 1e-8).then(|| front.dot(normals) > 0.0)
    })
}
// ANCHOR_END: front

fn percent(answers: &[bool]) -> f64 {
    let yes = answers.iter().filter(|&&answer| answer).count();
    100.0 * yes as f64 / answers.len() as f64
}

fn main() -> Result<(), Failure> {
    let folder = env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(&folder);

    println!(
        "{:<27}{:>7}{:>11}{:>9}{:>9}{:>9}",
        "mesh", "groups", "triangles", "pictures", "missing", "front, %"
    );
    let (mut files, mut triangles) = (0, 0);
    let mut all_fronts = Vec::new();
    let mut broken = Vec::new();
    for name in meshes(&Path::new(&folder).join("Meshes"), "")? {
        let model = match Model::load(&orbiter, &name) {
            Ok(model) => model,
            Err(FileError {
                problem: FileProblem::Wrong(mistake),
                ..
            }) => {
                broken.push(format!("{name}.msh, {mistake}"));
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        files += 1;
        let count: usize = model.groups.iter().map(|g| g.triangles.len()).sum();
        triangles += count;
        let fronts: Vec<_> = model.groups.iter().flat_map(fronts).collect();
        all_fronts.extend(&fronts);
        // Only the ships and stations with names of their own.
        if !(name.contains('/') && !name.contains('_')
            || ["ShuttlePB", "ISS", "Mir", "Wheel", "Carina"].contains(&&*name))
        {
            continue;
        }
        let pictures = model.textures.iter().flatten();
        let missing = pictures
            .clone()
            .filter(|picture| !matches!(orbiter.texture(picture), Ok(Some(_))));
        println!(
            "{name:<27}{:>7}{count:>11}{:>9}{:>9}{:>9.1}",
            model.groups.len(),
            pictures.count(),
            missing.count(),
            percent(&fronts),
        );
    }
    let share = percent(&all_fronts);
    println!("\n{files} files with {triangles} triangles, front {share:.1} %");
    for file in broken {
        println!("not a mesh: {file}");
    }

    // ANCHOR: gear
    // The lowest corner of two wheels while they come out.
    let glider = Model::load(&orbiter, "DG/deltaglider")?;
    let gear = delta_glider(true).animations;
    print!("\n{:<13}", "state");
    let states = [0.0, 0.25, 0.5, 0.75, 1.0];
    for state in states {
        print!("{state:>16}");
    }
    println!();
    for (name, group) in [("nose wheel", 101), ("left wheel", 100)] {
        let corners = &glider.groups[group].corners;
        let lowest = corners
            .iter()
            .map(|corner| corner.place)
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap_or_default();
        print!("{name:<13}");
        for state in states {
            let changes = gear.changes(&[state, 0.0]);
            let change = gear.of_group(&changes, [0, group]);
            let DVec3 { x, y, z } = change.transform_point3(lowest);
            print!("{:>16}", format!("{x:.1} {y:.1} {z:.1}"));
        }
        println!();
    }
    // ANCHOR_END: gear

    let flaps = shuttle_pb().animations;
    println!(
        "\n{} parts move the two flaps of the ShuttlePB",
        flaps.parts.len()
    );
    Ok(())
}
