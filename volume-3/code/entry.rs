//! Ways through the air for a ship as a point: a capsule that falls, and a glider that
//! stays high.

use std::f64::consts::E;

use orbiter_core::glam::DVec2;

use super::path::{Flight, GRAVITY, RADIUS, density, gravity};
use super::wing::{WING, delta_glider};

// ANCHOR: capsule
/// What the air does to a capsule: accelerations along and across its path. It has 350
/// kilograms for each square meter of drag area, and perhaps some lift.
pub fn capsule(lift_over_drag: f64) -> impl Fn(&Flight) -> DVec2 {
    move |now| DVec2::new(-1.0, lift_over_drag) * now.dynamic_pressure() / 350.0
}
// ANCHOR_END: capsule

/// What the air does to a Delta-glider that holds its nose high and leans just enough not
/// to climb.
pub fn glider() -> impl Fn(&Flight) -> DVec2 {
    let wing = delta_glider(25f64.to_radians(), 20.0);
    move |now| {
        let force = now.dynamic_pressure() * WING.area / 12_000.0;
        let climb = now.speed * now.angle.sin();
        let needed = gravity(now.altitude)
            - now.speed.powi(2) / (RADIUS + now.altitude)
            - (climb + 40.0) * 0.03;
        let lift = force * wing.lift;
        DVec2::new(-force * wing.drag, needed.clamp(-lift, lift))
    }
}

// ANCHOR: heat
/// The heat that hot air gives to a round nose, in W/m²: the formula of Sutton and Graves
/// for the air of the Earth.
pub fn heat(density: f64, speed: f64, nose: f64) -> f64 {
    1.7415e-4 * (density / nose).sqrt() * speed.powi(3)
}
// ANCHOR_END: heat

// ANCHOR: passage
/// What a flight through the air was like.
#[derive(Clone, Copy, Debug)]
pub struct Passage {
    /// The last moment, near the ground or out of the air again.
    pub end: Flight,
    /// The largest push of the air in units of g, and the speed at this moment.
    pub load: [f64; 2],
    /// The most heat per second at a nose with a radius of a meter, in W/m².
    pub heat: f64,
    /// All of this heat, in J/m².
    pub total: f64,
}

/// Flies from the edge of the air to a height of 10 kilometers, or out of the air again.
pub fn pass(entry: Flight, push: impl Fn(&Flight) -> DVec2) -> Passage {
    const STEP: f64 = 0.1;
    let start = Passage {
        end: entry,
        load: [0.0; 2],
        heat: 0.0,
        total: 0.0,
    };
    let path = entry.fly(STEP, &push);
    let path = path.take_while(|now| (10e3..=120.001e3).contains(&now.altitude));
    path.fold(start, |so_far, now| {
        let load = push(&now).length() / GRAVITY;
        let heat = heat(density(now.altitude), now.speed, 1.0);
        Passage {
            end: now,
            load: if load > so_far.load[0] {
                [load, now.speed]
            } else {
                so_far.load
            },
            heat: so_far.heat.max(heat),
            total: so_far.total + heat * STEP,
        }
    })
}
// ANCHOR_END: passage

impl Passage {
    /// Whether the ship has left the air again.
    pub fn is_out(&self) -> bool {
        self.end.altitude > 100e3
    }
}

// ANCHOR: corridor
/// The flattest and the steepest angle at which a capsule with this speed comes down with
/// not more than so many g, in degrees.
pub fn corridor(speed: f64, lift_over_drag: f64, most: f64) -> [f64; 2] {
    // On a flat path the lift holds the capsule down, on a steep one it pulls it out.
    let is_out = |degrees| {
        pass(Flight::entry(speed, degrees), capsule(-lift_over_drag)).is_out()
    };
    let is_soft = |degrees| {
        let passage = pass(Flight::entry(speed, degrees), capsule(lift_over_drag));
        passage.is_out() || passage.load[0] < most
    };
    [border(is_out), border(is_soft)]
}

/// The angle at which something that is true for flat paths becomes wrong.
fn border(is_true: impl Fn(f64) -> bool) -> f64 {
    let [mut flat, mut steep] = [0.5, 15.0];
    while steep - flat > 1e-3 {
        let middle = (flat + steep) / 2.0;
        if is_true(middle) {
            flat = middle;
        } else {
            steep = middle;
        }
    }
    (flat + steep) / 2.0
}
// ANCHOR_END: corridor

// ANCHOR: formula
/// The largest load in units of g on a straight path through air that becomes thinner
/// by the factor e over `layer` meters: the formula of Allen and Eggers.
pub fn hardest(speed: f64, degrees: f64, layer: f64) -> f64 {
    speed * speed * degrees.to_radians().sin() / (2.0 * E * layer) / GRAVITY
}
// ANCHOR_END: formula

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_formula
    #[test]
    fn a_steep_capsule_obeys_the_formula() {
        const LAYER: f64 = 7.1e3;
        let push = |now: &Flight| {
            let density = 1.225 * (-now.altitude / LAYER).exp();
            DVec2::NEG_X * 0.5 * density * now.speed * now.speed / 350.0
        };
        // So fast and so steep that gravity has no time to bend the path.
        for degrees in [30.0, 45.0, 60.0] {
            let [load, speed] = pass(Flight::entry(11e3, degrees), push).load;
            let formula = hardest(11e3, degrees, LAYER);
            assert!((load / formula - 1.0).abs() < 0.03, "{load} and {formula}");
            assert!((speed / 11e3 - (-0.5f64).exp()).abs() < 0.01, "{speed}");
        }
    }
    // ANCHOR_END: test_formula
}
