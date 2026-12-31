//! Everything that one can say about a ship, a planet or a base, as a list to read.
//!
//! Port of: Src/Orbiter/DlgInfo.cpp
//!
//! The window that shows it belongs to the program. A test or a script can read the
//! same list.

use std::fmt;

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::editing::Axes;
use orbiter_core::elements::Orbit;
use orbiter_core::frames::Place;
use orbiter_core::stations::Kind;
use orbiter_core::system::Spin;
use orbiter_core::units::{Distance, Reading, measured};

use crate::Clock;
use crate::air::{Envelope, Nearby};
use crate::bases::SurfaceBase;
use crate::celestials::{Mass, Orbits, Radius, Rotation, Sky};
use crate::displays::Cockpit;
use crate::engines::parts_with;
use crate::forces::Forces;
use crate::ground::Landed;
use crate::loading::VesselClass;
use crate::radio::{Beacon, Stations, Transponder};
use crate::ships::Ship;
use crate::turning::Rigid;
use crate::vessels::{Hull, Tank};

// ANCHOR: section
/// A few facts that belong together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// What they are about.
    pub title: &'static str,
    /// The names and the values.
    pub rows: Vec<(String, String)>,
}

impl Section {
    fn new(title: &'static str) -> Self {
        Self {
            title,
            rows: Vec::new(),
        }
    }

    /// One more fact.
    fn row(mut self, name: impl Into<String>, value: impl fmt::Display) -> Self {
        self.rows.push((name.into(), value.to_string()));
        self
    }

    /// The same, if it is known.
    fn maybe(self, name: impl Into<String>, value: Option<impl fmt::Display>) -> Self {
        match value {
            Some(value) => self.row(name, value),
            None => self,
        }
    }
}

/// Everything about a ship, a body or a base. Of anything else there is nothing to say.
pub fn about(world: &World, thing: Entity) -> Vec<Section> {
    let cockpit = Cockpit { world, ship: thing };
    let thing = world.entity(thing);
    let sections = if thing.contains::<Ship>() {
        about_ship(cockpit)
    } else if let Some(base) = thing.get::<SurfaceBase>() {
        about_base(cockpit, base)
    } else {
        about_body(cockpit)
    };
    let is_full = |section: &Section| !section.rows.is_empty();
    sections.into_iter().filter(is_full).collect()
}
// ANCHOR_END: section

// ANCHOR: ship
/// C++: `DlgInfo::DrawInfoVessel`.
fn about_ship(cockpit: Cockpit) -> Vec<Section> {
    let Cockpit { world, ship } = cockpit;
    let ship = world.entity(ship);
    let class = ship.get::<VesselClass>().map(|class| &class.0);
    let transponder = ship.get::<Transponder>();
    let transponder =
        transponder.map(|radio| format!("{:.2} MHz", radio.0.frequency()));
    let name = Section::new("Designation")
        .row("Name", cockpit.name(cockpit.ship))
        .maybe("Class", class)
        .maybe("Transponder", transponder);

    let kilograms = |mass: f64| format!("{mass:.0} kg");
    let tanks = parts_with::<Tank>(world, cockpit.ship).into_iter();
    let contents = tanks.filter_map(|tank| Some(world.get::<Tank>(tank)?.contents));
    let hull = ship.get::<Hull>();
    let inertia = ship.get::<Rigid>().map(|rigid| {
        let [x, y, z] = rigid.0.inertia.to_array();
        format!("{x:.2} / {y:.2} / {z:.2} m²")
    });
    let body = Section::new("Body")
        .maybe("Mass", ship.get().map(|&Mass(mass)| kilograms(mass)))
        .maybe("Empty mass", hull.map(|hull| kilograms(hull.empty_mass)))
        .row("Propellant", kilograms(contents.sum()))
        .maybe("Size", hull.map(|hull| format!("{:.1} m", hull.size)))
        .maybe("Moments of inertia per mass", inertia);

    let ports = cockpit.ports(cockpit.ship).enumerate();
    let ports = ports.map(|(number, port)| {
        let partner = cockpit
            .docked_to(port)
            .and_then(|other| cockpit.ship_of(other));
        let partner = partner.map_or("free".to_owned(), |ship| {
            format!("docked to {}", cockpit.name(ship))
        });
        let beacon = world.get::<Beacon>(port);
        let beacon =
            beacon.map(|it| format!(", IDS {:.2} MHz", it.channel.frequency()));
        let text = partner + &beacon.unwrap_or_default();
        (format!("Port {}", number + 1), text)
    });
    let ports = Section {
        title: "Docking ports",
        rows: ports.collect(),
    };
    vec![
        name,
        body,
        orbit(cockpit),
        over_ground(cockpit),
        air(cockpit),
        ports,
    ]
}
// ANCHOR_END: ship

/// The orbit of a ship or a body, as seen from the equator of what it goes around.
fn orbit(cockpit: Cockpit) -> Section {
    let Cockpit { world, ship } = cockpit;
    let section = Section::new("Orbit");
    let center = cockpit.center(ship);
    let parts = center.and_then(|center| {
        let body = world.entity(center);
        let parts = body.get_components::<(&Radius, &Rotation)>();
        let (&Radius(radius), &Rotation(spin)) = parts.ok()?;
        Some((center, radius, spin))
    });
    let Some((center, radius, spin)) = parts else {
        return section;
    };
    let section = section.row("Around", cockpit.name(center));
    if world.get::<Landed>(ship).is_some() {
        return section.row("State", "on the ground");
    }
    // A moon pulls its planet, too. A ship does not.
    let own = world
        .get::<Radius>(ship)
        .and_then(|_| cockpit.mu(ship))
        .unwrap_or(0.0);
    let state = cockpit.course(ship, center);
    let (Some(state), Some(mu)) = (state, cockpit.mu(center)) else {
        return section;
    };
    let date = cockpit.clock().date();
    let state = Axes::Equator.view(state, &spin, date);
    let orbit = Orbit::from_state(state, mu + own);
    let altitude = |distance: f64| measured(Distance(distance - radius), "m");
    let highest = orbit.apoapsis_distance();
    let inclination = orbit.elements.inclination.to_degrees();
    section
        .row("Lowest altitude", altitude(orbit.periapsis_distance()))
        .maybe("Highest altitude", highest.map(altitude))
        .maybe("Period", orbit.period().map(period))
        .row(
            "Eccentricity",
            format!("{:.5}", orbit.elements.eccentricity),
        )
        .row("Inclination to the equator", format!("{inclination:.2}°"))
}

/// A time, in the unit that fits.
fn period(seconds: f64) -> String {
    match seconds {
        ..7200.0 => format!("{:.1} min", seconds / 60.0),
        ..172_800.0 => format!("{:.2} h", seconds / 3600.0),
        _ => format!("{:.2} d", seconds / 86_400.0),
    }
}

/// A longitude and a latitude.
fn location(place: Place) -> String {
    let half = |angle: f64, [positive, negative]: [char; 2]| {
        let letter = if angle < 0.0 { negative } else { positive };
        format!("{:.3}°{letter}", angle.to_degrees().abs())
    };
    let latitude = half(place.latitude, ['N', 'S']);
    let longitude = half(place.longitude, ['E', 'W']);
    format!("{latitude} {longitude}")
}

/// Where a ship is over the ground of its body.
fn over_ground(cockpit: Cockpit) -> Section {
    let section = Section::new("Over the ground");
    let Some(around) = cockpit.nearby() else {
        return section;
    };
    let speed = |speed: f64| measured(Reading(speed), "m/s");
    let [heading, pitch, bank] = [
        around.angles.heading,
        around.angles.pitch,
        around.angles.bank,
    ]
    .map(f64::to_degrees);
    section
        .row("Place", location(around.place))
        .row("Altitude", measured(Distance(around.altitude), "m"))
        .row(
            "Height above the ground",
            measured(Distance(around.height()), "m"),
        )
        .row("Speed", speed(around.speed()))
        .row("Climb", speed(around.velocity.y))
        .row("Heading", format!("{:.0}°", heading.rem_euclid(360.0)))
        .row("Pitch", format!("{pitch:+.0}°"))
        .row("Bank", format!("{bank:+.0}°"))
}

/// What the air does to a ship.
fn air(cockpit: Cockpit) -> Section {
    let Cockpit { world, ship } = cockpit;
    let section = Section::new("Air");
    let nearby = world.get::<Nearby>(ship).and_then(|nearby| nearby.0);
    let Some((around, air)) = nearby.and_then(|it| Some((it, it.air?))) else {
        return section;
    };
    let forces = Forces::on(world, ship).unwrap_or_default();
    let newtons = |force: f64| measured(Reading(force), "N");
    let [lift, drag] = [forces.lift, forces.drag].map(|force| force.length());
    let stream = around.stream;
    let pressure = 0.5 * stream.density * stream.velocity.length_squared();
    let angle = (-stream.velocity.y).atan2(stream.velocity.z).to_degrees();
    let ratio = (drag > 0.0).then(|| format!("{:.2}", lift / drag));
    section
        .row("Temperature", format!("{:.1} K", air.temperature))
        .row("Density", format!("{:.4e} kg/m³", air.density))
        .row("Pressure", measured(Reading(air.pressure), "Pa"))
        .row("Dynamic pressure", measured(Reading(pressure), "Pa"))
        .row("Mach number", format!("{:.3}", stream.mach))
        .row("Angle of attack", format!("{angle:+.1}°"))
        .row("Lift", newtons(lift))
        .row("Drag", newtons(drag))
        .maybe("Lift per drag", ratio)
        .row("Weight", newtons(forces.weight.length()))
}

// ANCHOR: body
/// C++: `DlgInfo::DrawInfoCelestialBody`.
fn about_body(cockpit: Cockpit) -> Vec<Section> {
    let world = cockpit.world;
    let body = world.entity(cockpit.ship);
    let parts = body.get_components::<(&Mass, &Radius, &Rotation)>();
    let Ok((&Mass(mass), &Radius(radius), &Rotation(spin))) = parts else {
        return Vec::new();
    };
    let center = body.get::<Orbits>().map(|orbits| cockpit.name(orbits.0));
    let name = Section::new("Designation")
        .row("Name", cockpit.name(cockpit.ship))
        .maybe("Moves around", center);
    let gravity = GRAVITATIONAL_CONSTANT * mass / radius.powi(2);
    let escape = (2.0 * gravity * radius).sqrt();
    let turns = spin.period.is_finite();
    let day = turns.then(|| period(spin.period.abs()));
    let tilt = turns.then(|| format!("{:.2}°", tilt(&spin, cockpit).to_degrees()));
    let physics = Section::new("Body")
        .row("Mass", format!("{mass:.4e} kg"))
        .row("Mean radius", measured(Distance(radius), "m"))
        .row("Gravity on the ground", format!("{gravity:.3} m/s²"))
        .row("Escape velocity", measured(Reading(escape), "m/s"))
        .maybe("Sidereal day", day)
        .maybe("Tilt of the axis to the ecliptic", tilt);
    let air = body.get::<Envelope>().map(|Envelope(air)| {
        let ground = air.on_the_ground();
        Section::new("Air")
            .row(
                "Pressure at mean radius",
                measured(Reading(ground.pressure), "Pa"),
            )
            .row("Density there", format!("{:.4} kg/m³", ground.density))
            .row("Temperature there", format!("{:.1} K", ground.temperature))
            .row("Reaches up to", measured(Distance(air.limit), "m"))
    });
    let sections = [Some(name), Some(physics), air, Some(orbit(cockpit))];
    let sky = in_the_sky(cockpit);
    sections.into_iter().chain([sky]).flatten().collect()
}
// ANCHOR_END: body

/// The angle between the axis of a body and that of the ecliptic, in radians.
fn tilt(spin: &Spin, cockpit: Cockpit) -> f64 {
    spin.equator_at(cockpit.clock().date()).obliquity
}

/// Where a body is in the sky of the Earth: its right ascension and its declination.
fn in_the_sky(cockpit: Cockpit) -> Option<Section> {
    let world = cockpit.world;
    let mut bodies = world.get_resource::<Sky>()?.entities().iter();
    let is_earth = |body: &&Entity| cockpit.name(**body) == "Earth";
    let earth = *bodies
        .find(is_earth)
        .filter(|earth| **earth != cockpit.ship)?;
    let &Rotation(spin) = world.get(earth)?;
    let away = cockpit.motion(cockpit.ship, earth)?;
    let date = world.resource::<Clock>().date();
    let seen = Place::from(Axes::Equator.view(away, &spin, date).position);
    let hours = seen.longitude.to_degrees().rem_euclid(360.0) / 15.0;
    let minutes = hours.fract() * 60.0;
    let declination = seen.latitude.to_degrees();
    let section = Section::new("Seen from the Earth")
        .row("Distance", measured(Distance(seen.radius), "m"))
        .row(
            "Right ascension",
            format!("{:.0} h {minutes:04.1} min", hours.floor()),
        )
        .row("Declination", format!("{declination:+.2}°"));
    Some(section)
}

// ANCHOR: base
/// C++: `DlgInfo::DrawInfoBase`.
fn about_base(
    cockpit: Cockpit,
    SurfaceBase { base, body }: &SurfaceBase,
) -> Vec<Section> {
    let world = cockpit.world;
    let radius = cockpit.radius(*body).unwrap_or(1.0);
    let name = Section::new("Designation")
        .row("Name", &base.name)
        .row("On", cockpit.name(*body))
        .row("Place", location(base.place(radius)));
    let stations = world.get::<Stations>(*body);
    let stations = stations.map_or(&[][..], |Stations(all)| all);
    let is_ours = |name: &String| *name == base.name;
    let radio = |station: &orbiter_core::stations::Station| {
        let name = match &station.kind {
            Kind::Pad { number, base } if is_ours(base) => format!("Pad {number}"),
            Kind::Runway { course, base } if is_ours(base) => {
                format!("Runway {:02.0}", course.to_degrees() / 10.0)
            }
            _ => return None,
        };
        Some((name, format!("{:.2} MHz", station.channel.frequency())))
    };
    let radio = Section {
        title: "Landing aids",
        rows: stations.iter().filter_map(radio).collect(),
    };
    let is_here = |landed: &Landed| {
        let spot = landed.spot.base.as_ref();
        let name = spot.and_then(|spot| spot.split(':').next());
        name.is_some_and(|name| name.eq_ignore_ascii_case(&base.name))
    };
    let ships = world.try_query_filtered::<(&Name, &Landed), With<Ship>>();
    let ships = ships.into_iter().flat_map(|mut ships| {
        let here = ships.iter(world).filter(|(_, landed)| is_here(landed));
        here.map(|(name, _)| (name.to_string(), String::new()))
            .collect::<Vec<_>>()
    });
    let mut guests = Section {
        title: "Ships on the ground",
        rows: ships.collect(),
    };
    // A query promises no order.
    guests.rows.sort();
    vec![name, radio, guests]
}
// ANCHOR_END: base

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::scenario::Spot;

    use super::*;
    use crate::bases::tests::airfield;
    use crate::composites::tests::pair;
    use crate::ground::land;

    fn find<'a>(sections: &'a [Section], title: &str, name: &str) -> &'a str {
        let section = sections.iter().find(|section| section.title == title);
        let rows = &section.expect("a section").rows;
        let row = rows.iter().find(|(other, _)| other == name);
        &row.expect("a row").1
    }

    #[test]
    fn a_ship_says_who_is_at_its_port() {
        let (app, planet, [glider, shuttle]) = pair(DVec3::ZERO);
        let sections = about(app.world(), glider);
        assert_eq!(find(&sections, "Designation", "Name"), "GL-01");
        assert_eq!(
            find(&sections, "Docking ports", "Port 1"),
            "docked to PB-01"
        );
        assert_eq!(find(&sections, "Orbit", "Around"), "Planet");
        assert_eq!(find(&sections, "Orbit", "Lowest altitude"), "6.000 Mm");
        // A shuttle without air has nothing to say about it.
        assert!(sections.iter().all(|section| section.title != "Air"));
        assert_eq!(find(&about(app.world(), shuttle), "Body", "Size"), "3.5 m");
        let planet = about(app.world(), planet);
        assert_eq!(find(&planet, "Body", "Mean radius"), "1.000 Mm");
        assert_eq!(find(&planet, "Designation", "Moves around"), "Star");
    }

    #[test]
    fn a_base_knows_its_guests() {
        let (mut app, field, _) = airfield(0.0);
        let world = app.world_mut();
        let body = world.get::<SurfaceBase>(field).expect("a base").body;
        for (name, base) in [("PB-02", "FIELD:1"), ("PB-01", "Field"), ("PB-03", "")] {
            let spot = Spot {
                base: Some(base.to_owned()),
                ..default()
            };
            let landed = Landed::new(spot, [30.0, 40.0], 1e6);
            land(world, name, body, landed).expect("a planet");
        }
        let sections = about(world, field);
        assert_eq!(find(&sections, "Landing aids", "Pad 1"), "130.00 MHz");
        let guests = sections.last().expect("a section");
        assert_eq!(guests.title, "Ships on the ground");
        let names: Vec<_> = guests.rows.iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["PB-01", "PB-02"]);
    }
}
