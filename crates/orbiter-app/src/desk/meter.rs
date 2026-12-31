//! How long the last frames have taken.
//!
//! Port of: Src/Plugin/Framerate/Framerate.cpp

use bevy::prelude::*;
use bevy_egui::egui::{self, Align2, Color32, FontId, Grid, Sense, Shape, Ui, pos2};
use orbiter_sim::Clock;

use super::Window;
use crate::control::Wish;
use crate::gauge::{Gauge, Part};

// ANCHOR: meter
/// The performance meter. C++: `Framerate::OnDraw`.
// DIVERGES: the original draws rates. Here are durations, because they can be added up, and
// because a frame that everybody sees is long.
#[derive(Default)]
pub(super) struct Meter;

impl Meter {
    /// The parts with a curve, and its color.
    const CURVES: [(Part, Color32); 3] = [
        (Part::Frame, Color32::from_rgb(235, 235, 235)),
        (Part::World, Color32::from_rgb(255, 170, 60)),
        (Part::Picture, Color32::from_rgb(90, 180, 255)),
    ];
}

impl Window for Meter {
    fn size(&self) -> [f32; 2] {
        [420.0, 330.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let gauge = world.get_resource::<Gauge>()?;
        let typical = gauge.of(Part::Frame).within(0.5)?;
        let rate = 1.0 / typical;
        let clock = world.get_resource::<Clock>();
        let warp = clock.map_or(1.0, |clock| clock.warp());
        ui.label(format!(
            "{rate:.0} frames per second, and each is {:.3} s for the ship",
            warp * typical
        ));
        curves(ui, gauge);
        Grid::new("times")
            .num_columns(4)
            .striped(true)
            .show(ui, |ui| {
                for title in ["In milliseconds", "typical", "99 %", "worst"] {
                    ui.strong(title);
                }
                ui.end_row();
                for part in Part::ALL {
                    let times =
                        [0.5, 0.99, 1.0].map(|share| gauge.of(part).within(share));
                    let [Some(typical), Some(most), Some(worst)] = times else {
                        continue;
                    };
                    let color = Self::CURVES.iter().find(|(other, _)| *other == part);
                    let color =
                        color.map_or(ui.visuals().text_color(), |(_, color)| *color);
                    ui.colored_label(color, part.to_string());
                    for seconds in [typical, most, worst] {
                        ui.label(format!("{:.2}", 1e3 * seconds));
                    }
                    ui.end_row();
                }
            });
        None
    }
}

/// Draws the last frames from the left to the right.
fn curves(ui: &mut Ui, gauge: &Gauge) {
    /// Pictures per second that people know from their screens.
    const RATES: [f64; 3] = [120.0, 60.0, 30.0];
    let size = egui::vec2(ui.available_width(), 150.0);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let paint = ui.painter_at(area);
    paint.rect_filled(area, 2.0, ui.visuals().extreme_bg_color);
    let worst = gauge.of(Part::Frame).within(1.0).unwrap_or(0.0);
    let top = (1.1 * worst).clamp(0.02, 0.2);
    let height = |seconds: f64| area.bottom() - (seconds / top) as f32 * area.height();
    let faint = ui.visuals().weak_text_color();
    for rate in RATES {
        let y = height(1.0 / rate);
        if y > area.top() {
            paint.hline(area.x_range(), y, (0.5, faint));
            let name = format!("{rate} per second");
            let corner = pos2(area.right() - 4.0, y);
            paint.text(
                corner,
                Align2::RIGHT_BOTTOM,
                name,
                FontId::proportional(10.0),
                faint,
            );
        }
    }
    for (part, color) in Meter::CURVES {
        let times = gauge.of(part).iter();
        // With `--times` the gauge remembers more than the window can show.
        let old = times.len().saturating_sub(Gauge::FRAMES);
        let times = times.skip(old);
        let step = area.width() / Gauge::FRAMES as f32;
        let places = (0_u16..).map(|number| area.left() + step * f32::from(number));
        let points = places
            .zip(times)
            .map(|(x, seconds)| pos2(x, height(seconds)));
        paint.add(Shape::line(points.collect(), (1.0, color)));
    }
}
// ANCHOR_END: meter
