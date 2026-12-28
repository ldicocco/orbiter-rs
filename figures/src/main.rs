//! Draws the figures of the four volumes and the manual.
//!
//! Run with `cargo run -p figures`, or `python3 tools/build_book.py figures`. A name (or
//! its beginning) as an argument draws only the figures that start with it. The files are
//! the same on every machine and are kept in git, so that GitHub can show them.
//!
//! The program warns if a label seems to be cut off or to cover another one. It estimates
//! the widths of the letters, so look at the figure before you believe it.

mod canvas;
mod contour;
mod instruments;
mod manual;
mod orbit;
mod plot;
mod shapes;
mod volume_1;
mod volume_2;
mod volume_3;
mod volume_4;

use std::collections::HashSet;
use std::path::Path;
use std::{env, fs, io};

use canvas::Canvas;

/// The file name (`chNN-subject`) and the function that draws the figure.
type Figure = (&'static str, fn() -> Canvas);

const BOOKS: [(&str, &[Figure]); 7] = [
    ("volume-1", volume_1::FIGURES),
    ("volume-2", volume_2::FIGURES),
    ("volume-3", volume_3::FIGURES),
    ("volume-4", volume_4::FIGURES),
    ("manual", manual::PROGRAM),
    ("manual", manual::INSTRUMENTS),
    ("manual", manual::MISSIONS),
];

fn main() -> io::Result<()> {
    let only = env::args().nth(1).unwrap_or_default();
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut drawn = 0;
    for (book, figures) in BOOKS {
        let folder = repository.join(book).join("book/images");
        fs::create_dir_all(&folder)?;
        let mut names = HashSet::new();
        for (name, draw) in figures {
            assert!(names.insert(name), "{book} has two figures called {name}");
            if name.starts_with(&only) {
                let canvas = draw();
                for complaint in canvas.complaints() {
                    eprintln!("{book}/{name}: {complaint}");
                }
                fs::write(folder.join(name).with_extension("svg"), canvas.into_svg())?;
                drawn += 1;
            }
        }
    }
    println!("drew {drawn} figures");
    Ok(())
}
