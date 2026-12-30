//! The window with a large map.
//!
//! Port of: Src/Orbiter/DlgMap.cpp
//! Not ported: landmarks from the files of markers
//!
//! The map itself is the one of the instrument ([`orbiter_core::mfd::map`]).

use bevy::prelude::*;
use bevy_egui::egui::{
    Align2, Color32, FontId, Mesh, Painter, Pos2, Sense, Shape, Slider, Stroke, Ui,
    Vec2 as Size,
};
use orbiter_core::glam::DVec2;
use orbiter_core::mfd::map::{Night, OrbitLine, Show, View};
use orbiter_core::sketch::{Align, Ink, Mark, Sketch, Words};
use orbiter_sim::celestials::Orbits;
use orbiter_sim::displays::map::MapMode;
use orbiter_sim::displays::{Cockpit, Instrument};
use orbiter_sim::ships::Ship;
use orbiter_view::camera::Observer;

use super::Window;
use super::things::{Kind, choose, name};
use crate::control::Wish;

// ANCHOR: map
/// A map of the size of the window. C++: `DlgMap`.
#[derive(Default)]
pub(super) struct Map {
    mode: MapMode,
}

/// Points of the window for a unit of the drawing. The letters of the instrument would
/// be too small here.
const SCALE: f64 = 1.4;

impl Window for Map {
    fn size(&self) -> [f32; 2] {
        [760.0, 470.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let focus = world.resource::<orbiter_sim::pilot::Focus>().0;
        let cockpit = Cockpit {
            world,
            ship: focus.unwrap_or(Entity::PLACEHOLDER),
        };
        if self.mode.body(cockpit).is_none() {
            self.mode.reference = nearest_body(world);
        }
        self.mode.observe(cockpit);
        self.choices(ui, cockpit);
        let room = ui.available_size() - Size::new(0.0, 40.0);
        let (response, painter) = ui.allocate_painter(room, Sense::click_and_drag());
        let corner = response.rect.min;
        self.mode.view.screen = DVec2::new(room.x.into(), room.y.into()) / SCALE;

        // The hand on the map.
        let units = |size: Size| DVec2::new(size.x.into(), size.y.into()) / SCALE;
        if response.dragged() {
            self.mode.is_tracking = false;
            self.mode.view.drag(units(response.drag_delta()));
        }
        if let Some(at) = response.hover_pos() {
            let at = units(at - corner);
            let turned = f64::from(ui.input(|input| input.smooth_scroll_delta().y));
            if turned != 0.0 {
                self.mode.view.zoom_at(at, (turned / 150.0).exp());
            }
            if response.double_clicked() {
                self.mode.target = self.mode.pick(cockpit, at, 12.0);
            }
        }

        painter.rect_filled(response.rect, 0.0, Color32::BLACK);
        let Some((chart, captions)) = self.mode.chart(cockpit) else {
            ui.label("There is no map of this body.");
            return None;
        };
        paint(&painter.with_clip_rect(response.rect), &chart, corner);
        for caption in captions {
            ui.colored_label(color(caption.ink), caption.lines.join("   "));
        }
        None
    }
}

/// The body around which the target of the camera goes, or the target itself.
fn nearest_body(world: &World) -> Option<Entity> {
    let target = world.resource::<Observer>().target()?;
    let is_ship = world.get::<Ship>(target).is_some();
    let center = world.get::<Orbits>(target).filter(|_| is_ship);
    Some(center.map_or(target, |orbits| orbits.0))
}
// ANCHOR_END: map

impl Map {
    /// The row above the map.
    fn choices(&mut self, ui: &mut Ui, cockpit: Cockpit) {
        let world = cockpit.world;
        ui.horizontal(|ui| {
            let mut body = self.mode.body(cockpit);
            if choose(ui, "body", world, &[Kind::Bodies], &mut body) {
                self.mode.reference = body;
                self.mode.target = None;
            }
            ui.label("Target");
            self.targets(ui, cockpit);
            ui.checkbox(&mut self.mode.is_tracking, "Follow the ship");
            let zoom = Slider::new(&mut self.mode.view.zoom, 1.0..=View::LARGEST);
            ui.add(zoom.logarithmic(true).show_value(false).text("zoom"));
            ui.menu_button("Show", |ui| show(ui, &mut self.mode.show));
        });
    }

    /// Everything that is on the map, by its name. The map moves to what somebody chooses.
    fn targets(&mut self, ui: &mut Ui, cockpit: Cockpit) {
        let mut target = self.mode.target;
        let list = bevy_egui::egui::ComboBox::from_id_salt("target");
        let list = list
            .selected_text(name(cockpit.world, target))
            .height(320.0);
        list.show_ui(ui, |ui| {
            ui.selectable_value(&mut target, None, "–");
            for (name, thing) in self.mode.things(cockpit) {
                ui.selectable_value(&mut target, Some(thing), name);
            }
        });
        if target != self.mode.target {
            self.mode.target = target;
            let place = target.and_then(|target| self.mode.place(cockpit, target));
            if let Some(place) = place {
                self.mode.is_tracking = false;
                self.mode.view.center = [place.longitude, place.latitude];
            }
        }
    }
}

/// What is on the map. C++: `DlgMap::TabDispprm`.
fn show(ui: &mut Ui, show: &mut Show) {
    ui.horizontal(|ui| {
        ui.label("Orbits:");
        for (line, name) in [
            (OrbitLine::Track, "track on the ground"),
            (OrbitLine::Plane, "plane"),
            (OrbitLine::Off, "none"),
        ] {
            ui.radio_value(&mut show.orbit, line, name);
        }
    });
    ui.horizontal(|ui| {
        ui.label("Night:");
        for (night, name) in [
            (Night::Line, "line"),
            (Night::Shade, "shade"),
            (Night::Both, "both"),
            (Night::Off, "none"),
        ] {
            ui.radio_value(&mut show.night, night, name);
        }
    });
    for (is_on, name) in [
        (&mut show.horizon, "How far one sees from a ship"),
        (&mut show.grid, "Grid"),
        (&mut show.coasts, "Coasts"),
        (&mut show.contours, "Craters and mountains"),
        (&mut show.bases, "Bases"),
        (&mut show.beacons, "Radio beacons"),
        (&mut show.moons, "Moons"),
    ] {
        ui.checkbox(is_on, name);
    }
}

// ANCHOR: paint
fn color(Ink([red, green, blue]): Ink) -> Color32 {
    Color32::from_rgb(red, green, blue)
}

/// Draws a sketch into a window. Its upper left corner is at `corner`.
fn paint(painter: &Painter, sketch: &Sketch, corner: Pos2) {
    let point = |at: DVec2| {
        let at = (at * SCALE).as_vec2();
        corner + Size::new(at.x, at.y)
    };
    for (ink, mark) in sketch.marks() {
        let color = color(ink);
        match mark {
            Mark::Line(points) => {
                let points = points.iter().copied().map(point).collect();
                painter.add(Shape::line(points, Stroke::new(1.0, color)));
            }
            Mark::Area(corners) => {
                painter.add(area(corners.iter().copied().map(point).collect(), color));
            }
            Mark::Words(Words {
                text,
                at,
                align,
                size,
            }) => {
                let anchor = match align {
                    Align::Begin => Align2::LEFT_CENTER,
                    Align::Middle => Align2::CENTER_CENTER,
                    Align::End => Align2::RIGHT_CENTER,
                };
                // A capital is about seven tenths as high as its font.
                let font = FontId::proportional((size * SCALE / 0.7) as f32);
                painter.text(point(*at), anchor, text, font, color);
            }
        }
    }
}

/// An area that goes there on one side and back on the other, as the day on the map
/// does. It is cut into a strip of narrow pieces, because `egui` fills only what has no
/// dents.
fn area(corners: Vec<Pos2>, color: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    let half = corners.len() / 2;
    let there = corners[..half].iter();
    for (one, other) in there.zip(corners.iter().rev()) {
        mesh.colored_vertex(*one, color);
        mesh.colored_vertex(*other, color);
    }
    for left in (0..mesh.vertices.len() as u32)
        .step_by(2)
        .skip(1)
        .map(|right| right - 2)
    {
        mesh.add_triangle(left, left + 1, left + 2);
        mesh.add_triangle(left + 1, left + 2, left + 3);
    }
    mesh
}
// ANCHOR_END: paint

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strip_covers_the_whole_area() {
        // A dent from above.
        let there = [(0.0, 0.0), (10.0, 6.0), (20.0, 0.0)];
        let back = [(20.0, 10.0), (10.0, 10.0), (0.0, 10.0)];
        let corners = there.into_iter().chain(back).map(|(x, y)| Pos2::new(x, y));
        let mesh = area(corners.collect(), Color32::WHITE);
        let size = |triangle: &[u32]| {
            let [a, b, c] =
                [0, 1, 2].map(|corner| mesh.vertices[triangle[corner] as usize].pos);
            let (one, other) = (b - a, c - a);
            0.5 * (one.x * other.y - one.y * other.x).abs()
        };
        let sum: f32 = mesh.indices.chunks(3).map(size).sum();
        assert_eq!(sum, 200.0 - 60.0);
    }
}
