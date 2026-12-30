//! The window of the camera.
//!
//! Port of: Src/Orbiter/DlgCamera.cpp
//! Not ported: buttons that turn and move the camera, which mouse and keys do

use bevy::prelude::*;
use bevy_egui::egui::{DragValue, Grid, Slider, Ui};
use orbiter_core::camera::{Aperture, GroundObserver, Preset, Tied, TrackMode};
use orbiter_core::editing::signed_degrees;
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::{Orbits, Radius};
use orbiter_view::camera::{Observer, Tie};
use orbiter_view::saving::Presets;

use super::Window;
use super::things::{self, Kind, choose};
use crate::control::{Order, Wish};
use crate::work::Work;

// ANCHOR: camera
/// Where the camera is, and what it looks at. C++: `DlgCamera`.
#[derive(Default)]
pub(super) struct Camera {
    /// The second body, for the two modes that need one.
    other: Option<Entity>,
    /// Where somebody wants to stand.
    ground: Ground,
}

/// A place on a body.
#[derive(Default)]
struct Ground {
    body: Option<Entity>,
    base: Option<Entity>,
    /// The longitude and the latitude in degrees, and the height in meters.
    place: [f64; 3],
}

impl Window for Camera {
    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let observer = world.resource::<Observer>();
        let mut wish = None;
        ui.horizontal(|ui| {
            ui.label("It looks at");
            let mut target = observer.target();
            let kinds = [Kind::Ships, Kind::Bodies];
            if choose(ui, "target", world, &kinds, &mut target) {
                wish = target.map(Wish::Visit);
            }
        });
        ui.separator();
        wish = wish.or(self.follow(ui, world, observer));
        ui.separator();
        wish = wish.or(self.stand(ui, world, observer));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Field of view");
            let mut field = 2.0 * observer.aperture.half_angle().to_degrees();
            let slider = Slider::new(&mut field, 10.0..=90.0).suffix("°");
            if ui.add(slider.fixed_decimals(0)).changed() {
                let aperture = Aperture::new(field.to_radians() / 2.0);
                wish = Some(Wish::Work(Work::Widen(aperture)));
            }
        });
        ui.separator();
        wish.or(presets(ui, world))
    }
}
// ANCHOR_END: camera

impl Camera {
    // ANCHOR: follow
    /// How the camera follows its target.
    fn follow(
        &mut self,
        ui: &mut Ui,
        world: &World,
        observer: &Observer,
    ) -> Option<Wish> {
        let mut wish = None;
        let is_inside = observer.cockpit().is_some();
        if ui.radio(is_inside, "from the cockpit").clicked() && !is_inside {
            wish = Some(Wish::Ship(Order::Cockpit));
        }
        let mode = match observer.tie {
            Tie::Track(tracker, other) => {
                self.other = other.or(self.other);
                Some(tracker.mode())
            }
            Tie::Ground(..) | Tie::Cockpit(_) => None,
        };
        // Whoever has chosen nothing looks toward the body in the middle.
        let center = observer
            .target()
            .and_then(|target| world.get::<Orbits>(target));
        let other = self.other.or(center.map(|orbits| orbits.0));
        for (wanted, name) in [
            (TrackMode::TargetRelative, "turning with it"),
            (
                TrackMode::AbsoluteDirection,
                "always from the same direction",
            ),
            (TrackMode::GlobalFrame, "in the axes of the ecliptic"),
        ] {
            if ui.radio(mode == Some(wanted), name).clicked() {
                wish = Some(Wish::Work(Work::Follow(wanted, None)));
            }
        }
        for (wanted, name) in [
            (TrackMode::TargetTo, "with this behind it:"),
            (TrackMode::TargetFrom, "as seen from this:"),
        ] {
            ui.horizontal(|ui| {
                let is_on = mode == Some(wanted);
                let is_wanted = ui.radio(is_on, name).clicked();
                let mut other = other;
                let kinds = [Kind::Bodies, Kind::Ships];
                let changes = choose(ui, name, world, &kinds, &mut other);
                if changes {
                    self.other = other;
                }
                if is_wanted || changes && is_on {
                    wish = Some(Wish::Work(Work::Follow(wanted, other)));
                }
            });
        }
        wish
    }
    // ANCHOR_END: follow

    // ANCHOR: stand
    /// A place on the ground from which the camera looks.
    fn stand(
        &mut self,
        ui: &mut Ui,
        world: &World,
        observer: &Observer,
    ) -> Option<Wish> {
        let ground = &mut self.ground;
        let is_there = if let Tie::Ground(body, stands) = observer.tie {
            let place = [stands.longitude, stands.latitude].map(signed_degrees);
            ui.label(format!(
                "It stands on {} at {:.4}°, {:.4}°, {:.0} m high.",
                things::name(world, Some(body)),
                place[0],
                place[1],
                stands.altitude,
            ));
            true
        } else {
            ui.label("From the ground");
            false
        };
        Grid::new("ground").num_columns(2).show(ui, |ui| {
            ui.label("Base");
            if choose(ui, "base", world, &[Kind::Bases], &mut ground.base) {
                let base = ground.base.and_then(|base| world.get::<SurfaceBase>(base));
                if let Some(SurfaceBase { base, body }) = base {
                    let radius =
                        world.get::<Radius>(*body).map_or(1.0, |radius| radius.0);
                    let place = base.place(radius);
                    let [east, north] =
                        [place.longitude, place.latitude].map(signed_degrees);
                    ground.body = Some(*body);
                    ground.place = [east, north, 100.0];
                }
            }
            ui.end_row();
            ui.label("Body");
            if choose(ui, "body", world, &[Kind::Bodies], &mut ground.body) {
                ground.base = None;
            }
            ui.end_row();
            let [longitude, latitude, height] = &mut ground.place;
            for (name, value, limit, unit) in [
                ("Longitude", longitude, 180.0, "°"),
                ("Latitude", latitude, 90.0, "°"),
            ] {
                ui.label(name);
                let value = DragValue::new(value).speed(0.01).suffix(unit);
                ui.add(value.range(-limit..=limit).max_decimals(5));
                ui.end_row();
            }
            ui.label("Height");
            ui.add(DragValue::new(height).range(1.0..=1e8).suffix(" m"));
            ui.end_row();
        });
        let mut wish = None;
        ui.horizontal(|ui| {
            let [longitude, latitude, altitude] = ground.place;
            let stands = GroundObserver {
                longitude: longitude.to_radians(),
                latitude: latitude.to_radians(),
                altitude,
                heading: None,
            };
            let body = ground.body;
            if ui.button("Stand there").clicked() {
                wish = body.map(|body| Wish::Work(Work::Stand(body, stands)));
            }
            if is_there {
                let looks = matches!(
                    observer.tie,
                    Tie::Ground(_, GroundObserver { heading: None, .. })
                );
                let mut stays = looks;
                if ui
                    .checkbox(&mut stays, "It keeps looking at its target")
                    .changed()
                {
                    wish = Some(Wish::Work(Work::LetGo(!stays)));
                }
            }
        });
        wish
    }
    // ANCHOR_END: stand
}

// ANCHOR: presets
/// The views that somebody wants to have again.
fn presets(ui: &mut Ui, world: &World) -> Option<Wish> {
    let mut wish = None;
    let Presets(all) = world.resource::<Presets>();
    for (number, preset) in all.iter().enumerate() {
        ui.horizontal(|ui| {
            if ui.button(describe(preset)).clicked() {
                wish = Some(Wish::Work(Work::Recall(number)));
            }
            if ui.small_button("✖").on_hover_text("Forget it").clicked() {
                wish = Some(Wish::Work(Work::ForgetView(number)));
            }
        });
    }
    if ui.button("Remember this view").clicked() {
        wish = Some(Wish::Work(Work::KeepView));
    }
    wish
}

/// A view in a few words. C++: `CameraMode::GetDescr`.
fn describe(Preset(setting): &Preset) -> String {
    let target = setting.target.as_deref().unwrap_or("–");
    let from = match &setting.mode {
        _ if !setting.external => "from the cockpit".to_owned(),
        Tied::Track(mode, other) => match (mode, other) {
            (TrackMode::TargetTo, Some(other)) => format!("with {other} behind"),
            (TrackMode::TargetFrom, Some(other)) => format!("from {other}"),
            (TrackMode::TargetRelative, _) => "turning with it".to_owned(),
            _ => "among the stars".to_owned(),
        },
        Tied::Ground(body, _) => format!("from the ground of {body}"),
    };
    let field = 2.0 * setting.aperture.half_angle().to_degrees();
    format!("{target}, {from}, {field:.0}°")
}
// ANCHOR_END: presets
