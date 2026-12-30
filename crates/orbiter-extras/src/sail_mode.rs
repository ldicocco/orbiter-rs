//! The instrument of the solar sail: where the light comes from, and how much it pushes.
//!
//! New: the sail of the original has only the instruments that all ships have.

use std::f64::consts::FRAC_PI_2;

use bevy::prelude::*;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mfd::{self, Button, GREEN, SIDE, WHITE, YELLOW};
use orbiter_core::sketch::{Align, Sketch};
use orbiter_core::units::Reading;
use orbiter_core::units::signed;
use orbiter_sim::animations::AnimationStates;
use orbiter_sim::displays::{About, Answer, Cockpit, Instrument};
use orbiter_sim::radiation::Sunshine;

use crate::sail::{BEST_TILT, Paddles, angles, load};

// ANCHOR: mode
/// A mode of the displays that only a sail has.
#[derive(Clone, Copy, Debug, Default)]
pub struct SailMode;

impl Instrument for SailMode {
    fn about(&self) -> About {
        About {
            name: "Solar sail",
            kind: "SolarSail",
            key: 'W',
        }
    }

    fn is_for(&self, cockpit: Cockpit) -> bool {
        cockpit.world.get::<Paddles>(cockpit.ship).is_some()
    }

    fn buttons(&self) -> &[Button] {
        &[]
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let mut sketch = mfd::page("Solar sail");
        let ship = cockpit.world.entity(cockpit.ship);
        let parts = ship.get_components::<(&Sunshine, &AnimationStates)>();
        if let (Ok((light, states)), Some(mass)) = (parts, cockpit.mass(cockpit.ship)) {
            let (force, _) = load(light.0, angles(states));
            dial(&mut sketch, light.0);
            numbers(&mut sketch, light.0, force, mass);
        }
        sketch
    }

    fn press(&mut self, _key: char, _world: &mut World, _ship: Entity) -> Answer {
        Answer::Ignored
    }
}
// ANCHOR_END: mode

/// The angle between the light and a line that stands on the sail, in radians.
fn tilt(light: DVec3) -> f64 {
    light.x.hypot(light.y).atan2(light.z.abs())
}

/// The sail from behind, and on it the place where a stick on its middle points to the Sun.
/// At the edge the light only grazes it.
fn dial(sketch: &mut Sketch, light: DVec3) {
    const CENTER: DVec2 = DVec2::new(SIDE / 2.0, SIDE * 0.58);
    const RADIUS: f64 = SIDE * 0.34;
    sketch.ink = WHITE[1];
    sketch.circle(CENTER, RADIUS);
    for axis in [DVec2::X, DVec2::Y] {
        sketch.line([CENTER - RADIUS * axis, CENTER + RADIUS * axis]);
    }
    sketch.ink = GREEN[1];
    sketch.circle(CENTER, RADIUS * BEST_TILT / FRAC_PI_2);
    if light == DVec3::ZERO {
        sketch.ink = YELLOW[0];
        mfd::write(sketch, [18.0, 12.0], Align::Middle, "no light");
        return;
    }
    // Down on the screen is where y becomes less.
    let toward_sun = DVec2::new(-light.x, light.y).normalize_or_zero();
    let place = CENTER + toward_sun * (RADIUS * tilt(light) / FRAC_PI_2);
    sketch.ink = YELLOW[0];
    sketch.circle(place, 6.0);
    // A point in the circle says that the Sun is behind.
    if light.z > 0.0 {
        sketch.circle(place, 1.0);
    }
}

fn numbers(sketch: &mut Sketch, light: DVec3, force: DVec3, mass: f64) {
    sketch.ink = GREEN[0];
    let mut line = |row: f64, text: String| {
        mfd::write(sketch, [0.5, row], Align::Begin, &text);
    };
    line(1.0, format!("Light {:.2} µPa", light.length() * 1e6));
    line(2.0, format!("Tilt  {:.1}°", tilt(light).to_degrees()));
    line(3.0, format!("Push {}N", signed(Reading(force.length()))));
    let push = force.length() / mass * 1e3;
    line(4.0, format!("Acc   {push:.2} mm/s²"));
}

#[cfg(test)]
mod tests {
    use orbiter_core::sketch::Mark;

    use super::*;

    #[test]
    fn it_shows_where_the_sun_is() {
        let words = |light: DVec3| {
            let mut sketch = mfd::page("Solar sail");
            dial(&mut sketch, light);
            let (force, _) = load(light, [0.0; 4]);
            numbers(&mut sketch, light, force, 100.0);
            let words = sketch.marks().filter_map(|(_, mark)| match mark {
                Mark::Words(words) => Some(words.text.clone()),
                _ => None,
            });
            words.collect::<Vec<_>>().join("\n")
        };
        let slanted = words(DVec3::new(1.0, 0.0, -1.0) * 3e-6);
        assert!(slanted.contains("Light 4.24 µPa"), "{slanted}");
        assert!(slanted.contains("Tilt  45.0°"), "{slanted}");
        assert!(words(DVec3::ZERO).contains("no light"));
    }
}
