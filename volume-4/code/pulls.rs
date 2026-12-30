//! Everything that pulls at a ship, without the simulator around it.

use std::sync::Arc;

use orbiter_core::almanac::Almanac;

use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::files::Installation;
use orbiter_core::flight::{Attractor, Field, Lumps};
use orbiter_core::harmonics::Harmonics;
use orbiter_core::system::{CelestialBody, System};
use volume_3::flight::Failure;

/// All bodies during one step, and which of them is the Earth. It has a field of this
/// degree, or is a ball.
pub fn field(
    orbiter: &Installation,
    date: f64,
    step: f64,
    degree: Option<u32>,
) -> Result<(Field, usize), Failure> {
    let system = System::read(orbiter, "Sol")?;
    let almanac = Almanac::read(orbiter, &system)?;
    let [begin, end] = [date, date + step / DAY].map(|date| almanac.states_at(date));
    let earth = |body: &CelestialBody| body.name == "Earth";
    let center = system.bodies.iter().position(earth).ok_or("no Earth")?;
    let mut earth = system.bodies[center].clone();
    if let (Some((_, most)), Some(degree)) = (&mut earth.shape.field, degree) {
        *most = degree;
    }
    let lumps = Harmonics::read(orbiter, &earth)?.map(|field| Lumps {
        field: Arc::new(field),
        spin: earth.spin,
    });
    let bodies = system.bodies.iter().zip(begin.into_iter().zip(end));
    let mut bodies: Vec<_> = bodies
        .map(|(body, (begin, end))| Attractor {
            mu: GRAVITATIONAL_CONSTANT * body.mass,
            ends: [begin, end],
            lumps: None,
        })
        .collect();
    bodies[center].lumps = lumps.filter(|_| degree.is_some());
    Ok((Field { date, step, bodies }, center))
}
