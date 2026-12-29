//! The Align Planes MFD: where and how long to push so that the ship flies in the plane of
//! its target.
//!
//! Port of: Src/Orbiter/MfdAlign.cpp
//! Not ported: a plane from two typed numbers; the modes for a ship on the ground and on its
//!   way up (Volume 3)

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::DVec2;

use super::chart::{Chart, onto};
use super::{CELL, GREEN, SIDE, WHITE, YELLOW, page, write};
use crate::elements::Orbit;
use crate::gravity::StateVector;
use crate::maneuvers::{Crossing, Node, steady_turn};
use crate::sketch::{Align, Ink, Sketch};
use crate::units::{Reading, signed};

// ANCHOR: facts
/// What the instrument has to know about the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The name of the reference body.
    pub reference: &'a str,
    /// Its mean radius, in meters.
    pub radius: f64,
    /// Its gravitational parameter.
    pub mu: f64,
    /// The time, in seconds.
    pub time: f64,
    /// The ship, relative to the body.
    pub ship: StateVector,
    /// Its mass, in kilograms.
    pub mass: f64,
    /// The thrust of all main engines together, in newtons.
    pub thrust: f64,
    /// The name of the target, and its state in the same way.
    pub target: Option<(&'a str, StateVector)>,
}

/// Which of the two nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The ship comes up through the plane of the target.
    Ascending,
    /// It goes down through it.
    Descending,
}

/// The burn at a node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burn {
    /// Where it is.
    pub node: Node,
    /// The change of velocity, in m/s.
    pub cost: f64,
    /// How long the main engines need for it, in seconds.
    pub length: f64,
}

impl Burn {
    /// The seconds until the engines have to start. Half of the burn is before the node.
    pub fn start(&self) -> f64 {
        self.node.time - self.length / 2.0
    }
}

/// What has to be done, and what the instrument remembers from its last look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// The orbits of the ship and of the target.
    orbits: [Orbit; 2],
    /// The angle between their planes.
    pub tilt: f64,
    /// How fast it changes, in radians per second.
    pub rate: f64,
    /// The burn at the ascending and at the descending node.
    pub burns: [Option<Burn>; 2],
    /// Where the ship should be burning at this moment.
    pub burning: Option<Side>,
    time: f64,
}
// ANCHOR_END: facts

// ANCHOR: plan
impl Plan {
    /// Computes both burns. The `last` plan is from half a second ago.
    pub fn new(facts: &Facts, last: Option<&Self>) -> Option<Self> {
        let (_, target) = facts.target?;
        let own = Orbit::from_state(facts.ship, facts.mu);
        let other = target.angular_momentum();
        let Crossing {
            tilt,
            ascending,
            descending,
        } = Crossing::new(&own, facts.ship, other);
        let burn = |node: Node| {
            // The pilot holds the ship at a right angle to the orbit during the whole burn.
            let cost = steady_turn(node.speed, tilt);
            Burn {
                node,
                cost,
                length: cost * facts.mass / facts.thrust,
            }
        };
        let burns = [ascending.map(burn), descending.map(burn)];
        // The node that is less than a quarter of the way ahead or behind.
        let near = |side: Option<Burn>| {
            side.is_some_and(|burn| {
                let ahead = burn.node.ahead;
                !(FRAC_PI_2..TAU - FRAC_PI_2).contains(&ahead)
            })
        };
        let near = match burns {
            [ascending, _] if near(ascending) => Some((Side::Ascending, ascending?)),
            [_, descending] if near(descending) => {
                Some((Side::Descending, descending?))
            }
            _ => None,
        };
        // Once begun, the burn may go on until the other node is nearer.
        let was_burning = |side| last.is_some_and(|last| last.burning == Some(side));
        let burning = near.and_then(|(side, burn)| {
            // Behind a node the next time there is nearly a revolution away.
            let after = own.period().map_or(f64::INFINITY, |t| t - burn.node.time);
            let away = burn.node.time.min(after);
            (away < burn.length / 2.0 || was_burning(side)).then_some(side)
        });
        let pause = last.map_or(0.0, |last| facts.time - last.time);
        let rate = match last {
            Some(last) if pause > 0.0 => (tilt - last.tilt) / pause,
            // The pilot has pressed a button while the time stood still.
            Some(last) => last.rate,
            None => 0.0,
        };
        Some(Self {
            orbits: [own, Orbit::from_state(target, facts.mu)],
            tilt,
            rate,
            burns,
            burning,
            time: facts.time,
        })
    }
}
// ANCHOR_END: plan

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_OPlaneAlign::UpdateDraw`.
pub fn draw(facts: &Facts, plan: Option<&Plan>) -> Sketch {
    let mut sketch = page("Align plane");
    let mut text = |column: f64, row: f64, ink: Ink, text: &str| {
        sketch.ink = ink;
        write(&mut sketch, [column + 0.5, row], Align::Begin, text);
    };
    text(13.5, 0.0, WHITE[1], "Ref");
    text(17.0, 0.0, WHITE[0], facts.reference);
    text(13.5, 1.0, WHITE[1], "Tgt");
    let name = facts.target.map_or("[None]", |(name, _)| name);
    text(17.0, 1.0, WHITE[0], name);
    let Some(plan) = plan else {
        text(0.0, 3.0, GREEN[0], "No target orbit selected.");
        text(0.0, 4.0, GREEN[0], "Use Shift-T to select a target.");
        return sketch;
    };

    for (column, heading) in [(0.0, "Current"), (12.0, "Target"), (24.0, "Relative")] {
        text(column, 2.5, GREEN[0], heading);
    }
    let angle = |angle: f64| format!("{:7.2}°", angle.to_degrees());
    for (orbit, column) in plan.orbits.iter().zip([0.0, 12.0]) {
        let elements = orbit.elements;
        let inclination = angle(elements.inclination);
        text(column, 3.7, GREEN[0], &format!("Inc{inclination}"));
        text(
            column,
            4.7,
            GREEN[0],
            &format!("LAN{}", angle(elements.node)),
        );
    }
    text(24.0, 3.7, GREEN[0], &format!("RInc{}", angle(plan.tilt)));
    let rate = plan.rate.to_degrees();
    text(24.0, 4.7, GREEN[0], &format!("R {rate:+7.3}°/s"));

    // The next node is always in the first line.
    let names = [
        (Side::Ascending, "AN", "NML-"),
        (Side::Descending, "DN", "NML+"),
    ];
    let mut burns: Vec<_> = names
        .into_iter()
        .zip(plan.burns)
        .filter_map(|(name, burn)| Some((name, burn?)))
        .collect();
    burns.sort_by(|(_, one), (_, other)| one.node.time.total_cmp(&other.node.time));
    let number = |value: f64| signed(format_args!("{:.3}", Reading(value)));

    text(0.0, 7.0, GREEN[0], "Node encounter");
    text(3.0, 8.0, GREEN[0], "dA[°] TtN[s]");
    text(
        0.0,
        15.5,
        GREEN[0],
        &format!("Thrust [{}N]", Reading(facts.thrust)),
    );
    for (column, heading) in [
        (4.0, "Dir"),
        (10.0, "dV[m/s]"),
        (19.0, "BT[s]"),
        (26.0, "TtB[s]"),
    ] {
        text(column, 16.5, GREEN[0], heading);
    }
    for (((side, name, direction), burn), row) in burns.into_iter().zip([0.0, 1.0]) {
        let ahead = burn.node.ahead.to_degrees();
        let time = number(burn.node.time);
        text(
            0.0,
            9.2 + row,
            GREEN[0],
            &format!("{name}{ahead:6.1}{time}"),
        );
        let row = 17.7 + row;
        let cost = signed(Reading(burn.cost));
        text(0.0, row, GREEN[0], &format!("{name}  {direction} {cost}"));
        text(18.0, row, GREEN[0], &number(burn.length));
        if plan.burning == Some(side) {
            text(26.0, row, YELLOW[0], "[BURN]");
        } else {
            text(25.0, row, GREEN[0], &number(burn.start()));
        }
    }
    if plan.orbits[0].periapsis_distance() < facts.radius {
        text(0.0, 12.0, YELLOW[1], "Orbit goes through");
        text(0.0, 13.0, YELLOW[1], "the surface.");
    }

    for column in [[0.0, 11.0], [12.0, 23.0], [24.0, 35.0]] {
        rule(&mut sketch, column, 3.6);
    }
    for column in [[3.0, 8.0], [9.0, 15.0]] {
        rule(&mut sketch, column, 9.1);
    }
    for column in [[4.0, 8.0], [10.0, 17.0], [19.0, 25.0], [26.0, 32.0]] {
        rule(&mut sketch, column, 17.6);
    }
    dial(&mut sketch, facts.ship, plan);
    sketch
}
// ANCHOR_END: draw

/// A line under a heading, between two columns.
fn rule(sketch: &mut Sketch, columns: [f64; 2], row: f64) {
    sketch.ink = GREEN[1];
    sketch.line(columns.map(|column| DVec2::new(column + 0.5, row) * CELL));
}

// ANCHOR: dial
/// The own orbit from above, with the ship `P` and the line in which the planes meet.
fn dial(sketch: &mut Sketch, ship: StateVector, plan: &Plan) {
    const RADIUS: f64 = 0.2 * SIDE;
    let center = DVec2::new(SIDE - RADIUS - 3.0 * CELL.x, 0.48 * SIDE);
    let chart = Chart {
        view: onto(ship),
        scale: RADIUS / ship.position.length(),
    };
    let place = chart.place(ship.position) - SIDE / 2.0;
    sketch.ink = GREEN[0];
    sketch.circle(center, RADIUS);
    sketch.line([center, center + place]);
    let size = CELL.x / crate::sketch::Words::ADVANCE;
    sketch.write("P", center + 1.12 * place, Align::Middle, size);
    // On the screen the flight goes to the left, against the hands of a clock.
    let turned = |angle: f64| DVec2::from_angle(-angle).rotate(place);
    sketch.ink = YELLOW[0];
    let nodes = plan.burns.iter().zip(["AN", "DN"]);
    for (node, name) in
        nodes.filter_map(|(burn, name)| Some((burn.as_ref()?.node, name)))
    {
        let end = turned(node.ahead);
        sketch.line([center, center + end]);
        sketch.write(name, center + 1.15 * end, Align::Middle, size);
    }
}
// ANCHOR_END: dial

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;

    const MU: f64 = 3.986e14;
    const RADIUS: f64 = 6.771e6;

    /// Two circles whose planes differ by `degrees`. The ship is so many degrees behind the
    /// place where it comes up through the plane of the target.
    fn facts(degrees: f64, behind: f64) -> Facts<'static> {
        let speed = (MU / RADIUS).sqrt();
        let (sin, cos) = behind.to_radians().sin_cos();
        let state = |tilt: f64| {
            // The node is at x, and the flight goes from x to z.
            let ahead = DVec3::new(0.0, tilt.sin(), tilt.cos());
            StateVector {
                position: RADIUS * (DVec3::X * cos - ahead * sin),
                velocity: speed * (DVec3::X * sin + ahead * cos),
            }
        };
        Facts {
            reference: "Earth",
            radius: 6.371e6,
            mu: MU,
            time: 0.0,
            ship: state(degrees.to_radians()),
            mass: 1000.0,
            thrust: 1000.0,
            target: Some(("ISS", state(0.0))),
        }
    }

    #[test]
    fn the_burn_begins_half_its_length_before_the_node() {
        let facts = facts(1.0, 10.0);
        let plan = Plan::new(&facts, None).unwrap();
        let [ascending, descending] = plan.burns.map(Option::unwrap);
        assert!((ascending.node.ahead.to_degrees() - 10.0).abs() < 1e-6);
        assert!((descending.node.ahead.to_degrees() - 190.0).abs() < 1e-6);
        // One degree of 7.67 km/s, with one meter per second in every second.
        assert!((ascending.cost - 133.9).abs() < 0.05, "{}", ascending.cost);
        assert_eq!(ascending.length, ascending.cost);
        let period = TAU * (RADIUS.powi(3) / MU).sqrt();
        let start = period / 36.0 - 133.9 / 2.0;
        assert!((ascending.start() - start).abs() < 0.05);
        assert_eq!(plan.burning, None);
    }

    #[test]
    fn a_burn_that_has_begun_goes_on() {
        // Four degrees are 62 seconds, and half of the burn takes 67.
        let first = Plan::new(&facts(1.0, 4.0), None).unwrap();
        assert_eq!(first.burning, Some(Side::Ascending));
        // Behind the node most of the tilt is gone, and the rest needs less time.
        let late = Facts {
            time: 100.0,
            ..facts(0.2, -4.0)
        };
        let second = Plan::new(&late, Some(&first)).unwrap();
        assert_eq!(second.burning, Some(Side::Ascending));
        assert_eq!(Plan::new(&late, None).unwrap().burning, None);
        assert!((second.rate.to_degrees() + 0.008).abs() < 1e-9);
        // Far behind it the other node is the nearer one.
        let gone = Plan::new(&facts(0.2, -100.0), Some(&second)).unwrap();
        assert_eq!(gone.burning, None);
    }
}
