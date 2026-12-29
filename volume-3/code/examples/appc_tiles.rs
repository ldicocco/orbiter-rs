// harness: run
//! The table of levels in Appendix C, for the Vehicle Assembly Building at Cape Canaveral.
//!
//! Run with: `cargo run -p volume-3 --example appc_tiles`

use std::f64::consts::PI;

use orbiter_core::bodies::find;
use orbiter_core::tiles::Tile;

fn main() {
    let [longitude, latitude] = [-80.651_65, 28.584_38];
    let radius = find("Earth").expect("a body of the catalogue").radius;
    println!(
        "level    tiles in all       tile's height     pixel    height data   file"
    );
    println!("                                    km         m              m");
    for level in 4..=21 {
        let tile = Tile::at(longitude, latitude, level);
        let height = PI * radius / f64::from(Tile::rows(level));
        println!(
            "{level:>5} {:>15} {:>19.3} {:>9.2} {:>14.2}   {}",
            2 * u64::from(Tile::rows(level)).pow(2),
            height / 1e3,
            height / 512.0,
            height / 256.0,
            tile.path(),
        );
    }
}
