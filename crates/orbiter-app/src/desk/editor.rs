//! The scenario editor: makes ships, and puts them where somebody wants them.
//!
//! Port of: Src/Plugin/ScnEditor/Editor.cpp
//! Not ported: pages that a ship brings along; pictures of the ships
//!
//! In the original it is a plugin. What it does to the world is in
//! [`orbiter_sim::editing`].

use std::f64::consts::TAU;

use bevy::prelude::*;
use bevy_egui::egui::{Button, DragValue, Grid, ScrollArea, Slider, TextEdit, Ui};
use orbiter_core::attitude::Leveled;
use orbiter_core::editing::{Above, Axes, Conic, signed_degrees};
use orbiter_core::frames::{Place, turn};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::vessel::classes;
use orbiter_sim::Clock;
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::Rotation;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::docking::DockedTo;
use orbiter_sim::editing::Edit;
use orbiter_sim::engines::parts_with;
use orbiter_sim::loading::VesselClass;
use orbiter_sim::pilot::Focus;
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::Tank;
use orbiter_view::globes::Pictures;
use orbiter_view::input::Tool;

use super::Window;
use super::things::{self, Kind, choose, things};
use crate::control::{Paused, Wish};
use crate::work::Work;

// ANCHOR: editor
/// A page of the editor. C++: the classes `EditorTab_…`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Orbit,
    Motion,
    Ground,
    Attitude,
    Tanks,
    Docking,
    New,
}

/// The scenario editor. C++: `ScnEditor`.
#[derive(Default)]
pub(super) struct Editor {
    /// The ship that somebody has chosen. Otherwise it is that of the pilot.
    ship: Option<Entity>,
    page: Page,
    /// The body for the pages about the motion.
    body: Option<Entity>,
    axes: Axes,
    /// What somebody is typing about the motion of the ship.
    motion: Option<Motion>,
    ground: Ground,
    /// The next port, and the other ship.
    port: usize,
    partner: Option<Entity>,
    other_port: usize,
    new: New,
    /// Whether somebody was asked if the ship shall really go.
    is_sure: bool,
}
// ANCHOR_END: editor

// ANCHOR: motion
/// How a ship moves, in three languages.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Motion {
    ship: Entity,
    body: Entity,
    axes: Axes,
    conic: Conic,
    seen: StateVector,
    above: Above,
}

impl Motion {
    /// Reads it from the world.
    fn read(cockpit: Cockpit, body: Entity, axes: Axes) -> Option<Self> {
        let Cockpit { world, ship } = cockpit;
        let state = cockpit.motion(ship, body)?;
        let Rotation(spin) = world.get(body)?;
        let date = world.resource::<Clock>().date();
        // An orbit in axes that turn would be no orbit.
        let still = if axes == Axes::Ground {
            Axes::Equator
        } else {
            axes
        };
        let conic = Conic::from_state(still.view(state, spin, date), cockpit.mu(body)?);
        Some(Self {
            ship,
            body,
            axes,
            conic,
            seen: axes.view(state, spin, date),
            above: Above::new(Axes::Ground.view(state, spin, date)),
        })
    }

    /// The change that brings the ship there, if there is such an orbit.
    fn edit(&self, cockpit: Cockpit, page: Page) -> Option<Edit> {
        let (axes, seen) = match (page, self.axes) {
            (Page::Orbit, Axes::Ground) => {
                (Axes::Equator, self.conic.state(self.mu(cockpit)?)?)
            }
            (Page::Orbit, axes) => (axes, self.conic.state(self.mu(cockpit)?)?),
            (_, Axes::Ground) => (Axes::Ground, self.above.seen()),
            (_, axes) => (axes, self.seen),
        };
        let Rotation(spin) = cockpit.world.get(self.body)?;
        let date = cockpit.world.resource::<Clock>().date();
        Some(Edit::Fly(self.body, axes.state(seen, spin, date)))
    }

    fn mu(&self, cockpit: Cockpit) -> Option<f64> {
        cockpit.mu(self.body)
    }
}
// ANCHOR_END: motion

/// A place on the ground of a body.
#[derive(Default)]
struct Ground {
    body: Option<Entity>,
    base: Option<Entity>,
    /// The longitude, the latitude and the heading, in degrees.
    place: [f64; 3],
}

/// A ship that somebody wants to make.
#[derive(Default)]
struct New {
    name: String,
    class: String,
    classes: Option<Vec<String>>,
    /// The name of a ship that has just been made.
    awaited: Option<String>,
}

// ANCHOR: show
impl Window for Editor {
    fn size(&self) -> [f32; 2] {
        [400.0, 420.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        self.look_for_new(world);
        let is_there = |ship: &Entity| world.get_entity(*ship).is_ok();
        self.ship = self.ship.filter(is_there);
        let mut wish = self.head(ui, world);
        ui.separator();
        ui.horizontal(|ui| {
            for (page, name) in [
                (Page::Orbit, "Orbit"),
                (Page::Motion, "Motion"),
                (Page::Ground, "Ground"),
                (Page::Attitude, "Attitude"),
                (Page::Tanks, "Tanks"),
                (Page::Docking, "Docking"),
                (Page::New, "New ship"),
            ] {
                ui.selectable_value(&mut self.page, page, name);
            }
        });
        ui.separator();
        if self.page == Page::New {
            return wish.or(self.new_ship(ui, world));
        }
        let ship = self.ship.or(world.resource::<Focus>().0)?;
        let cockpit = Cockpit { world, ship };
        let edit = match self.page {
            Page::Orbit | Page::Motion => self.moving(ui, cockpit),
            Page::Ground => self.standing(ui, cockpit),
            Page::Attitude => attitude(ui, cockpit),
            Page::Tanks => tanks(ui, cockpit),
            Page::Docking => self.docking(ui, cockpit),
            Page::New => None,
        };
        if let Some(edit) = edit {
            // The next picture shows what has become of it.
            self.motion = None;
            wish = Some(Wish::Work(Work::Edit(ship, edit)));
        }
        wish
    }
}
// ANCHOR_END: show

impl Editor {
    /// The ship, and what one can do with it as a whole.
    fn head(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let mut wish = None;
        let mut ship = self.ship.or(world.resource::<Focus>().0);
        ui.horizontal(|ui| {
            if choose(ui, "ship", world, &[Kind::Ships], &mut ship) {
                self.ship = ship;
                self.is_sure = false;
            }
            let class = ship.and_then(|ship| world.get::<VesselClass>(ship));
            ui.weak(class.map_or("", |class| &class.0));
        });
        ui.horizontal(|ui| {
            let paused = world.resource::<Paused>().0;
            if ui.selectable_label(paused, "Pause").clicked() {
                wish = Some(Wish::Pause);
            }
            let question = if self.is_sure {
                "Really?"
            } else {
                "Delete the ship"
            };
            if let Some(ship) = ship
                && ui.button(question).clicked()
            {
                if self.is_sure {
                    wish = Some(Wish::Work(Work::Remove(ship)));
                }
                self.is_sure = !self.is_sure;
            }
            if ui.button("Date…").clicked() {
                wish = Some(Wish::Work(Work::Open(Tool::Time)));
            }
            if ui.button("Save…").clicked() {
                wish = Some(Wish::Work(Work::Open(Tool::Save)));
            }
        });
        wish
    }

    // ANCHOR: moving
    /// The pages for the orbit and for the state. C++: `EditorTab_Elements`,
    /// `EditorTab_Statevec`.
    fn moving(&mut self, ui: &mut Ui, cockpit: Cockpit) -> Option<Edit> {
        let Cockpit { world, ship } = cockpit;
        let center = cockpit.center(ship);
        ui.horizontal(|ui| {
            ui.label("Around");
            self.body = self.body.or(center);
            choose(ui, "around", world, &[Kind::Bodies], &mut self.body);
            for (axes, name) in [
                (Axes::Ecliptic, "ecliptic"),
                (Axes::Equator, "equator"),
                (Axes::Ground, "ground"),
            ] {
                if axes != Axes::Ground || self.page == Page::Motion {
                    ui.radio_value(&mut self.axes, axes, name);
                }
            }
        });
        let body = self.body?;
        let is_current = |motion: &Motion| {
            [motion.ship, motion.body] == [ship, body] && motion.axes == self.axes
        };
        let read = || Motion::read(cockpit, body, self.axes);
        let mut motion = self.motion.filter(is_current).or_else(read)?;
        let radius = cockpit.radius(body)?;
        let mu = cockpit.mu(body);
        Grid::new("motion")
            .num_columns(2)
            .show(ui, |ui| match self.page {
                Page::Orbit => conic(ui, &mut motion.conic, radius, mu),
                _ if self.axes == Axes::Ground => above(ui, &mut motion.above, radius),
                _ => state(ui, &mut motion.seen),
            });
        self.motion = Some(motion);
        let mut edit = None;
        ui.horizontal(|ui| {
            let wanted = motion.edit(cockpit, self.page);
            let apply = ui.add_enabled(wanted.is_some(), Button::new("Put it there"));
            if apply.clicked() {
                edit = wanted;
            }
            if ui.button("As it is now").clicked() {
                self.motion = None;
            }
            // The orbit of another ship is a good beginning.
            let mut other = None;
            ui.label("or like");
            if choose(ui, "like", world, &[Kind::Ships], &mut other)
                && let Some(ship) = other
            {
                let like = Motion::read(Cockpit { world, ship }, body, self.axes);
                self.motion = like.map(|like| Motion {
                    ship: cockpit.ship,
                    ..like
                });
            }
        });
        edit
    }
    // ANCHOR_END: moving

    /// C++: `EditorTab_Landed`.
    fn standing(&mut self, ui: &mut Ui, cockpit: Cockpit) -> Option<Edit> {
        let world = cockpit.world;
        let ground = &mut self.ground;
        ground.body = ground.body.or_else(|| cockpit.center(cockpit.ship));
        Grid::new("standing").num_columns(2).show(ui, |ui| {
            ui.label("Base");
            if choose(ui, "base", world, &[Kind::Bases], &mut ground.base)
                && let Some(base) = ground.base
                && let Some(SurfaceBase { base, body }) = world.get(base)
            {
                ground.body = Some(*body);
                let [longitude, latitude] = base.location;
                ground.place = [longitude, latitude, 0.0];
            }
            ui.end_row();
            let base = ground.base.and_then(|base| world.get::<SurfaceBase>(base));
            if let Some(SurfaceBase { base, body }) = base {
                let radius = cockpit.radius(*body).unwrap_or(1.0);
                ui.label("Pad");
                ui.horizontal_wrapped(|ui| {
                    for pad in base.pads() {
                        if ui.button(pad.number.to_string()).clicked() {
                            let [longitude, latitude] = base.berth(pad.number, radius);
                            ground.place = [longitude, latitude, ground.place[2]];
                        }
                    }
                });
                ui.end_row();
            }
            ui.label("Body");
            if choose(ui, "body", world, &[Kind::Bodies], &mut ground.body) {
                ground.base = None;
            }
            ui.end_row();
            let [longitude, latitude, heading] = &mut ground.place;
            degrees(ui, "Longitude", longitude, 180.0);
            degrees(ui, "Latitude", latitude, 90.0);
            degrees(ui, "Heading", heading, 360.0);
        });
        let [longitude, latitude, heading] = ground.place;
        let set_down = ui.button("Set it down").clicked();
        let body = ground.body.filter(|_| set_down)?;
        Some(Edit::Stand(body, [longitude, latitude], heading))
    }

    /// C++: `EditorTab_Docking`.
    fn docking(&mut self, ui: &mut Ui, cockpit: Cockpit) -> Option<Edit> {
        let Cockpit { world, ship } = cockpit;
        let mut edit = None;
        let ports: Vec<_> = cockpit.ports(ship).collect();
        if ports.is_empty() {
            ui.label("This ship has no docking port.");
            return None;
        }
        for (number, port) in ports.iter().enumerate() {
            let partner = world.get::<DockedTo>(*port);
            let partner = partner.and_then(|DockedTo(port)| cockpit.ship_of(*port));
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.port, number, format!("Port {}", number + 1));
                match partner {
                    Some(partner) => {
                        ui.label(format!(
                            "docked to {}",
                            things::name(world, Some(partner))
                        ));
                        if ui.button("Undock").clicked() {
                            edit = Some(Edit::Undock(number));
                        }
                    }
                    None => {
                        ui.weak("free");
                    }
                }
            });
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Dock it to");
            choose(ui, "partner", world, &[Kind::Ships], &mut self.partner);
            let count = self
                .partner
                .map_or(0, |partner| cockpit.ports(partner).count());
            ui.label("port");
            for number in 0..count {
                let name = (number + 1).to_string();
                ui.radio_value(&mut self.other_port, number, name);
            }
        });
        if let Some(partner) = self.partner.filter(|partner| *partner != ship)
            && ui.button("Dock").clicked()
        {
            edit = Some(Edit::Dock(self.port, partner, self.other_port));
        }
        edit
    }

    /// C++: `EditorTab_New`.
    fn new_ship(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let New {
            name,
            class,
            classes: all,
            awaited,
        } = &mut self.new;
        let all = all.get_or_insert_with(|| {
            let orbiter = world.get_resource::<Pictures>();
            orbiter
                .map(|Pictures(orbiter)| classes(orbiter))
                .unwrap_or_default()
        });
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.add(TextEdit::singleline(name).desired_width(160.0));
            let is_ready = !name.trim().is_empty() && !class.is_empty();
            let make = ui.add_enabled(is_ready, Button::new("Make it"));
            make.clicked().then(|| {
                *awaited = Some(name.trim().to_owned());
                Wish::Work(Work::Create(name.trim().to_owned(), class.clone()))
            })
        })
        .inner
        .or_else(|| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for other in all {
                    ui.selectable_value(class, other.clone(), &*other);
                }
            });
            None
        })
    }

    /// Chooses a ship that has just been made.
    fn look_for_new(&mut self, world: &World) {
        let Some(name) = &self.new.awaited else {
            return;
        };
        let ships = things(world, Kind::Ships);
        if let Some((_, ship)) = ships.into_iter().find(|(other, _)| other == name) {
            self.ship = Some(ship);
            self.page = Page::Orbit;
            self.new.name.clear();
        }
        self.new.awaited = None;
    }
}

// ANCHOR: conic
/// An orbit in six numbers. The two heights and the eccentricity change each other.
fn conic(ui: &mut Ui, conic: &mut Conic, radius: f64, mu: Option<f64>) {
    let highest = conic.highest();
    let mut low = (conic.lowest - radius) / 1e3;
    let changes = kilometers(ui, "Lowest point", &mut low);
    if let Some(highest) = highest {
        let mut high = (highest - radius) / 1e3;
        if kilometers(ui, "Highest point", &mut high) || changes {
            *conic = conic.between(radius + 1e3 * low, radius + 1e3 * high);
        }
    } else if changes {
        conic.lowest = radius + 1e3 * low;
    }
    ui.label("Eccentricity");
    let eccentricity = DragValue::new(&mut conic.eccentricity).speed(0.001);
    ui.add(eccentricity.range(0.0..=100.0).max_decimals(6));
    ui.end_row();
    for (name, angle, limit) in [
        ("Inclination", &mut conic.inclination, 180.0),
        ("Longitude of the node", &mut conic.node, 360.0),
        ("Argument of the lowest point", &mut conic.argument, 360.0),
        ("True anomaly", &mut conic.anomaly, 360.0),
    ] {
        let mut shown = angle.to_degrees();
        if degrees(ui, name, &mut shown, limit) {
            *angle = shown.to_radians();
        }
    }
    let period = highest.zip(mu).map(|(highest, mu)| {
        let half = (conic.lowest + highest) / 2.0;
        format!("{:.1} min", TAU * (half.powi(3) / mu).sqrt() / 60.0)
    });
    ui.weak("Period");
    ui.weak(period.unwrap_or("it never comes back".to_owned()));
    ui.end_row();
}
// ANCHOR_END: conic

/// A position and a velocity along three axes.
fn state(ui: &mut Ui, seen: &mut StateVector) {
    let StateVector { position, velocity } = seen;
    for (name, value) in [
        ("x", &mut position.x),
        ("y", &mut position.y),
        ("z", &mut position.z),
    ] {
        let mut shown = *value / 1e3;
        if kilometers(ui, name, &mut shown) {
            *value = 1e3 * shown;
        }
    }
    for (name, value) in [
        ("Speed along x", &mut velocity.x),
        ("Speed along y", &mut velocity.y),
        ("Speed along z", &mut velocity.z),
    ] {
        speed(ui, name, value);
    }
}

/// A place over the ground, and the motion there.
fn above(ui: &mut Ui, above: &mut Above, radius: f64) {
    let Above { place, velocity } = above;
    for (name, angle, limit) in [
        ("Longitude", &mut place.longitude, 180.0),
        ("Latitude", &mut place.latitude, 90.0),
    ] {
        let mut shown = signed_degrees(*angle);
        if degrees(ui, name, &mut shown, limit) {
            *angle = shown.to_radians();
        }
    }
    let mut height = (place.radius - radius) / 1e3;
    if kilometers(ui, "Height", &mut height) {
        place.radius = radius + 1e3 * height;
    }
    speed(ui, "Speed to the east", &mut velocity.x);
    speed(ui, "Speed to the north", &mut velocity.z);
    speed(ui, "Speed up", &mut velocity.y);
}

// ANCHOR: attitude
/// C++: `EditorTab_Orientation`, `EditorTab_AngularVel`.
// DIVERGES: the original has three angles in the axes of the ecliptic. Here they are those
// of the head-up display, over the horizon below the ship.
fn attitude(ui: &mut Ui, cockpit: Cockpit) -> Option<Edit> {
    let Cockpit { world, ship } = cockpit;
    let Attitude(now) = world.get::<Attitude>(ship)?;
    let away = cockpit.motion(ship, cockpit.center(ship)?)?.position;
    // The axes of the horizon among those of the ecliptic.
    let Rotation(spin) = world.get(cockpit.center(ship)?)?;
    let planet = spin.attitude_at(world.resource::<Clock>().date());
    let horizon = planet * Place::from(planet.inverse() * away).horizon().rotation;
    let mut angles = Leveled::from(horizon.inverse() * now.attitude);
    let mut edit = None;
    Grid::new("angles").num_columns(2).show(ui, |ui| {
        let mut changes = false;
        for (name, angle, limit) in [
            ("Heading", &mut angles.heading, 360.0),
            ("Nose above the horizon", &mut angles.pitch, 90.0),
            ("Bank", &mut angles.bank, 180.0),
        ] {
            let mut shown = angle.to_degrees();
            if degrees(ui, name, &mut shown, limit) {
                *angle = shown.to_radians();
                changes = true;
            }
        }
        if changes {
            edit = Some(Edit::Turn(horizon * DQuat::from(angles)));
        }
        for (name, axis) in [
            ("Turn the nose up", DVec3::X),
            ("Turn the nose to the right", DVec3::Y),
            ("Roll to the right", -DVec3::Z),
        ] {
            ui.label(name);
            ui.horizontal(|ui| {
                for step in [-90.0, -10.0, -1.0, 1.0, 10.0, 90.0_f64] {
                    if ui.button(format!("{step:+}°")).clicked() {
                        let more = turn(axis * step.to_radians());
                        edit = Some(Edit::Turn(now.attitude * more));
                    }
                }
            });
            ui.end_row();
        }
        let mut spins = now.spin.to_array().map(f64::to_degrees);
        let names = ["Spin about x", "Spin about y", "Spin about z"];
        let mut changes = false;
        for (name, spin) in names.into_iter().zip(&mut spins) {
            ui.label(name);
            changes |= ui
                .add(DragValue::new(spin).speed(0.01).suffix(" °/s"))
                .changed();
            ui.end_row();
        }
        if changes {
            edit = Some(Edit::Spin(DVec3::from(spins.map(f64::to_radians))));
        }
    });
    if ui.button("Stop turning").clicked() {
        edit = Some(Edit::Spin(DVec3::ZERO));
    }
    edit
}
// ANCHOR_END: attitude

/// C++: `EditorTab_Propellant`.
fn tanks(ui: &mut Ui, cockpit: Cockpit) -> Option<Edit> {
    let Cockpit { world, ship } = cockpit;
    let tanks = parts_with::<Tank>(world, ship).into_iter();
    let mut edit = None;
    Grid::new("tanks").num_columns(3).show(ui, |ui| {
        let tanks = tanks.filter_map(|tank| world.get::<Tank>(tank));
        for (number, tank) in tanks.enumerate() {
            ui.label(format!("Tank {}", number + 1));
            let mut level = 100.0 * tank.contents / tank.capacity.max(1e-9);
            let slider = Slider::new(&mut level, 0.0..=100.0).suffix("%");
            if ui.add(slider.fixed_decimals(1)).changed() {
                edit = Some(Edit::Fill(Some(number), level / 100.0));
            }
            ui.weak(format!("{:.0} of {:.0} kg", tank.contents, tank.capacity));
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        for (name, level) in [("Fill all", 1.0), ("Half", 0.5), ("Empty all", 0.0)] {
            if ui.button(name).clicked() {
                edit = Some(Edit::Fill(None, level));
            }
        }
    });
    edit
}

// ANCHOR: numbers
/// A row with an angle in degrees. The answer is whether somebody has changed it.
fn degrees(ui: &mut Ui, name: &str, value: &mut f64, limit: f64) -> bool {
    ui.label(name);
    let value = DragValue::new(value).speed(0.05).suffix("°");
    let answer = ui.add(value.range(-limit..=limit).max_decimals(6));
    ui.end_row();
    answer.changed()
}

fn kilometers(ui: &mut Ui, name: &str, value: &mut f64) -> bool {
    ui.label(name);
    let answer = ui.add(
        DragValue::new(value)
            .speed(0.5)
            .suffix(" km")
            .max_decimals(4),
    );
    ui.end_row();
    answer.changed()
}

fn speed(ui: &mut Ui, name: &str, value: &mut f64) {
    ui.label(name);
    ui.add(
        DragValue::new(value)
            .speed(0.5)
            .suffix(" m/s")
            .max_decimals(4),
    );
    ui.end_row();
}
// ANCHOR_END: numbers
