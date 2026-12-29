//! The COM/NAV MFD: which channels the receivers listen to, and what they hear there.
//!
//! Port of: Src/Orbiter/MfdComms.cpp

use glam::DVec2;

use super::{CELL, GREEN, SIDE, WHITE, YELLOW, page, write};
use crate::radio::{Channel, bars};
use crate::sketch::{Align, Sketch};

// ANCHOR: draw
/// A receiver: its channel, and the name and the strength of what it hears.
pub type Receiver = (Channel, Option<(String, f64)>);

/// Draws the screen. The selected line counts from 0, and the transponder comes after the
/// receivers. C++: `Instrument_Comms::UpdateDraw`.
pub fn draw(
    receivers: &[Receiver],
    transponder: Option<Channel>,
    selected: usize,
) -> Sketch {
    let mut sketch = page("NAV Receiver Stack");
    let ink = |line| {
        if line == selected {
            YELLOW[0]
        } else {
            GREEN[0]
        }
    };
    let mut row = 1.5;
    for (number, (channel, signal)) in receivers.iter().enumerate() {
        sketch.ink = ink(number);
        let text = format!("NAV{}: {channel} MHz", number + 1);
        write(&mut sketch, [0.5, row], Align::Begin, &text);
        let (name, strong) = match signal {
            Some((name, strength)) => (&**name, bars(*strength)),
            None => ("-----------", 0),
        };
        write(&mut sketch, [3.5, row + 1.0], Align::Begin, name);
        if signal.is_some() {
            meter(&mut sketch, [20.5, row], strong);
        }
        row += 2.5;
    }
    if let Some(channel) = transponder {
        let line = [0.5 * CELL.x, SIDE - 0.5 * CELL.x];
        sketch.ink = GREEN[0];
        sketch.line(line.map(|x| DVec2::new(x, row * CELL.y)));
        sketch.ink = WHITE[0];
        write(
            &mut sketch,
            [0.5, row + 0.5],
            Align::Begin,
            "XPDR Transmitter",
        );
        sketch.ink = ink(receivers.len());
        let text = format!("XPDR: {channel} MHz");
        write(&mut sketch, [0.5, row + 2.0], Align::Begin, &text);
    }
    sketch
}
// ANCHOR_END: draw

/// Five boxes, and so many of them are full.
fn meter(sketch: &mut Sketch, [column, row]: [f64; 2], full: usize) {
    let size = DVec2::splat(CELL.x * 2.0 / 3.0);
    for (number, box_column) in (0..5).zip((0..).map(|n| column + f64::from(n))) {
        let low = DVec2::new(box_column * CELL.x, (row + 0.5) * CELL.y - size.y / 2.0);
        let high = low + size;
        let corners = [
            low,
            DVec2::new(high.x, low.y),
            high,
            DVec2::new(low.x, high.y),
        ];
        if number < full {
            sketch.area(corners);
        } else {
            sketch.outline(corners);
        }
    }
}
