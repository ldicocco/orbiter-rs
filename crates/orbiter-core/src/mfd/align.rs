//! The Align Planes MFD: where and how long to push so that the ship flies in the plane
//! of its target, and when to launch for it.
//!
//! Port of: Src/Orbiter/MfdAlign.cpp

use std::f64::consts::{FRAC_PI_2, TAU};

use glam::{DVec2, DVec3};

use super::chart::{Chart, onto};
use super::{CELL, GREEN, SIDE, WHITE, YELLOW, page, write};
use crate::elements::{Elements, Orbit};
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
    /// What the ship is doing.
    pub phase: Phase,
    /// Whether the instrument has found this out itself.
    pub is_auto: bool,
    /// The direction from the center of the body to its north pole.
    pub pole: DVec3,
}

/// What a ship is doing. C++: `Instrument_OPlaneAlign::Mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// It flies in an orbit.
    #[default]
    Orbit,
    /// It is on the way up, and its orbit still goes through the ground.
    /// C++: `BALLISTIC`.
    Ascent,
    /// It stands on the ground and waits for its launch. C++: `SURFACE`.
    Ground,
}

/// Which of the two nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The ship comes up through the plane of the target.
    Ascending,
    /// It goes down through it.
    Descending,
    /// It never goes through it, and this is where it is nearest.
    Closest,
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
    /// The burn for a ship on the ground that never comes into the plane.
    pub closest: Option<Burn>,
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
        let own = facts.orbit();
        let other = target.angular_momentum();
        let crossing = match facts.phase {
            Phase::Ground => Crossing::from_ground(facts.ship, facts.pole, other),
            _ => Crossing::new(&own, facts.ship, other),
        };
        let tilt = crossing.tilt;
        let burn = |node: Node| {
            // The pilot holds the ship at a right angle to the orbit during the whole
            // burn.
            let cost = steady_turn(node.speed, tilt);
            Burn {
                node,
                cost,
                length: cost * facts.mass / facts.thrust,
            }
        };
        let burns =
            [crossing.ascending, crossing.descending].map(|node| node.map(burn));
        let closest = crossing.closest.map(burn);
        let near = match (facts.phase, burns) {
            (Phase::Ground, _) => next(burns, closest),
            // The node that is less than a quarter of the way ahead or behind.
            (_, [Some(burn), _]) if is_near(&burn) => Some((Side::Ascending, burn)),
            (_, [_, Some(burn)]) if is_near(&burn) => Some((Side::Descending, burn)),
            _ => None,
        };
        // Once begun, the burn may go on until the other node is nearer.
        let was_burning = |side| last.is_some_and(|last| last.burning == Some(side));
        let burning = near.and_then(|(side, burn)| {
            // Behind a node the next time there is nearly a revolution away.
            let period = own.period().filter(|_| facts.phase != Phase::Ground);
            let after = period.map_or(f64::INFINITY, |t| t - burn.node.time);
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
            closest,
            burning,
            time: facts.time,
        })
    }
}

/// Whether a node is less than a quarter of the way ahead or behind.
fn is_near(burn: &Burn) -> bool {
    !(FRAC_PI_2..TAU - FRAC_PI_2).contains(&burn.node.ahead)
}
// ANCHOR_END: plan

/// The burn that comes first on the ground.
fn next(burns: [Option<Burn>; 2], closest: Option<Burn>) -> Option<(Side, Burn)> {
    let [ascending, descending] = burns;
    let burns = [
        (Side::Ascending, ascending),
        (Side::Descending, descending),
        (Side::Closest, closest),
    ];
    let burns = burns
        .into_iter()
        .filter_map(|(side, burn)| Some((side, burn?)));
    burns.min_by(|(_, one), (_, other)| one.node.time.total_cmp(&other.node.time))
}

// ANCHOR: ascent
impl Facts<'_> {
    /// The orbit of the ship. As long as it climbs, the lowest point of its orbit is
    /// deep inside of the body, and the ship would never come around. So this point is
    /// lifted to the ground: the engines will do the same.
    fn orbit(&self) -> Orbit {
        let orbit = Orbit::from_state(self.ship, self.mu);
        let is_low = orbit.periapsis_distance() < self.radius;
        match orbit.apoapsis_distance() {
            Some(highest) if self.phase == Phase::Ascent && is_low => {
                let semi_major_axis = (highest + self.radius) / 2.0;
                let elements = Elements {
                    semi_major_axis,
                    eccentricity: 1.0 - self.radius / semi_major_axis,
                    ..orbit.elements
                };
                Orbit::new(elements, self.mu)
            }
            _ => orbit,
        }
    }
}
// ANCHOR_END: ascent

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
    let phase = match facts.phase {
        Phase::Orbit => "Orbit",
        Phase::Ascent => "Ballist",
        Phase::Ground => "Surface",
    };
    let who = if facts.is_auto { "Auto" } else { "Mode" };
    text(0.0, 1.0, WHITE[1], who);
    text(5.0, 1.0, WHITE[0], phase);
    let Some(plan) = plan else {
        text(0.0, 3.0, GREEN[0], "No target orbit selected.");
        text(0.0, 4.0, GREEN[0], "Use Shift-T to select a target");
        text(0.0, 5.0, GREEN[0], "or Shift-E to define a custom");
        text(0.0, 6.0, GREEN[0], "orbit.");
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
    let [ascending, descending] = plan.burns;
    let names = [
        ((Side::Ascending, "AN", "NML-"), ascending),
        ((Side::Descending, "DN", "NML+"), descending),
        ((Side::Closest, "CE", " 90°"), plan.closest),
    ];
    let mut burns: Vec<_> = names
        .into_iter()
        .filter_map(|(name, burn)| Some((name, burn?)))
        .collect();
    burns.sort_by(|(_, one), (_, other)| one.node.time.total_cmp(&other.node.time));
    let number = |value: f64| signed(format_args!("{:.3}", Reading(value)));
    let is_on_ground = facts.phase == Phase::Ground;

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
        (26.0, if is_on_ground { "TtL[s]" } else { "TtB[s]" }),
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
            let order = if is_on_ground { "[LAUNCH]" } else { "[BURN]" };
            text(26.0, row, YELLOW[0], order);
        } else {
            text(25.0, row, GREEN[0], &number(burn.start()));
        }
    }
    let warning = if plan.closest.is_some() {
        ["The target's plane", "is never above you."]
    } else if facts.phase == Phase::Orbit
        && plan.orbits[0].periapsis_distance() < facts.radius
    {
        ["Orbit goes through", "the surface."]
    } else {
        [""; 2]
    };
    for (line, row) in warning.into_iter().zip([12.0, 13.0]) {
        text(0.0, row, YELLOW[1], line);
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
    let [ascending, descending] = plan.burns;
    let nodes = [(ascending, "AN"), (descending, "DN"), (plan.closest, "CE")];
    for (node, name) in nodes
        .into_iter()
        .filter_map(|(burn, name)| Some((burn?.node, name)))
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

    /// Two circles whose planes differ by `degrees`. The ship is so many degrees behind
    /// the place where it comes up through the plane of the target.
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
            phase: Phase::Orbit,
            is_auto: true,
            pole: DVec3::Y,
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

    // ANCHOR: test_launch
    #[test]
    fn on_the_ground_it_is_a_launch_clock() {
        // A site on the equator that turns once in a day of 86,400 seconds, and a target
        // whose plane it meets in 100 seconds.
        let rate = TAU / 86_400.0;
        let site = StateVector {
            position: 6.371e6 * DVec3::X,
            velocity: 6.371e6 * rate * DVec3::Z,
        };
        let node = DVec3::X * (100.0 * rate).cos() + DVec3::Z * (100.0 * rate).sin();
        let normal = DVec3::Y * 0.9 - node.cross(DVec3::Y) * 0.4;
        let target = StateVector {
            position: RADIUS * node,
            velocity: 7672.0 * node.cross(normal.normalize()),
        };
        let facts = |thrust: f64, phase| Facts {
            ship: site,
            target: Some(("ISS", target)),
            thrust,
            phase,
            ..facts(0.0, 0.0)
        };
        let plan = |facts: &Facts| Plan::new(facts, None).unwrap();
        let strong = plan(&facts(1e6, Phase::Ground));
        let burn = next(strong.burns, None).unwrap().1;
        assert!((burn.node.time - 100.0).abs() < 1e-6, "{burn:?}");
        assert_eq!(strong.burning, None);
        // The other chance comes half a day later.
        let times = strong.burns.map(|burn| burn.unwrap().node.time);
        assert!(((times[0] - times[1]).abs() - 43_200.0).abs() < 1e-6);
        // Weak engines need so long that the countdown is over.
        let weak = plan(&facts(100.0, Phase::Ground));
        assert!(weak.burning.is_some());
        let shows = |facts: &Facts, word: &str| {
            let sketch = draw(facts, Some(&plan(facts)));
            sketch.marks().any(|(_, mark)| {
                matches!(mark, crate::sketch::Mark::Words(words) if words.text == word)
            })
        };
        assert!(shows(&facts(100.0, Phase::Ground), "[LAUNCH]"));
        assert!(shows(&facts(1e6, Phase::Ground), "TtL[s]"));
    }

    #[test]
    fn on_the_way_up_the_orbit_ends_at_the_ground() {
        let mut facts = facts(1.0, 10.0);
        facts.ship.velocity *= 0.5;
        let real = facts.orbit();
        assert!(real.periapsis_distance() < facts.radius);
        facts.phase = Phase::Ascent;
        let orbit = facts.orbit();
        assert!((orbit.periapsis_distance() - facts.radius).abs() < 1e-3);
        let [one, other] =
            [real, orbit].map(|orbit| orbit.apoapsis_distance().unwrap());
        assert!((one - other).abs() < 1e-3);
    }
    // ANCHOR_END: test_launch
}
