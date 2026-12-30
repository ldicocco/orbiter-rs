//! A solar system, read from the configuration files.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Celbody.cpp, Src/Orbiter/Element.cpp
//!
//! What only the picture needs is in `looks.rs`, and the surface bases are in `base.rs`.

use std::f64::consts::TAU;
use std::sync::Arc;

use crate::atmosphere::{AirSource, Atmosphere};
use crate::config::{Config, Mistake};
use crate::constants::{DAY, GRAVITATIONAL_CONSTANT, MJD_J2000};
use crate::dates::epoch_to_mjd;
use crate::elements::Elements;
use crate::elevation::Relief;
use crate::files::{FileError, FileProblem, Installation};
use crate::frames::Place;

// ANCHOR: system
/// All bodies of a planetary system. A parent comes before its children.
#[derive(Clone, Debug, PartialEq)]
pub struct System {
    /// The name of the system.
    pub name: String,
    /// The Sun, the planets and the moons.
    pub bodies: Vec<CelestialBody>,
}

/// A star, a planet or a moon, as its file describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct CelestialBody {
    /// The name.
    pub name: String,
    /// The body that it goes around, as an index into [`System::bodies`].
    pub parent: Option<usize>,
    /// The mass, in kilograms.
    pub mass: f64,
    /// The mean radius, in meters.
    pub radius: f64,
    /// Where its place in the sky comes from.
    pub orbit: OrbitSource,
    /// How it turns.
    pub spin: Spin,
    /// How far it is from being a ball.
    pub shape: Shape,
    /// What is known about its air.
    pub air: AirSource,
    /// The heights of its ground, if there are any.
    pub relief: Option<Arc<Relief>>,
}
// ANCHOR_END: system

// ANCHOR: orbit
/// What the file says about the orbit of a body.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrbitSource {
    /// The orbital theory by its name, which in the original is a DLL.
    pub theory: Option<String>,
    /// The error that the theory may make. Without a value it is up to the theory.
    pub error_limit: Option<f64>,
    /// How many seconds apart the theory is asked; in between, a curve will do.
    pub sampling_interval: Option<f64>,
    /// Files from which the theory reads, and in them the names of the body and of the
    /// point from which it is seen. Only the theory `spice` needs them.
    pub kernels: Vec<String>,
    /// See `kernels`.
    pub target: Option<[String; 2]>,
    /// A mean orbit.
    pub elements: Option<EpochElements>,
    /// Whether the mean orbit is all there is.
    pub elliptic: bool,
}

/// Elements and the date for which they hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EpochElements {
    /// The six numbers.
    pub elements: Elements,
    /// The date, as a Modified Julian Date.
    pub epoch: f64,
    /// Whether the reference plane is the equator of the parent. Otherwise it is the
    /// ecliptic.
    pub parent_equator: bool,
}
// ANCHOR_END: orbit

/// The rotation of a body and the slow turn of its axis (Volume 1, Chapter 13).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spin {
    /// The sidereal period of rotation, in seconds; negative if it turns backward.
    pub period: f64,
    /// The angle of rotation at the date `epoch`, in radians.
    pub offset: f64,
    /// The date for which `offset` holds: that of the elements, or J2000 without any.
    pub epoch: f64,
    /// The tilt of the axis against its reference, in radians.
    pub obliquity: f64,
    /// The longitude of the ascending node of the equator at `node_date`, in radians.
    pub node: f64,
    /// The date for which `node` holds, as a Modified Julian Date.
    pub node_date: f64,
    /// The period of the precession, in days; 0 if there is none.
    pub precession_period: f64,
    /// The tilt of the axis of precession against that of the ecliptic, in radians.
    pub precession_obliquity: f64,
    /// The longitude of the ascending node of the plane of precession, in radians.
    pub precession_node: f64,
}

impl Default for Spin {
    fn default() -> Self {
        Self {
            period: f64::INFINITY,
            offset: 0.0,
            epoch: MJD_J2000,
            obliquity: 0.0,
            node: 0.0,
            node_date: MJD_J2000,
            precession_period: 0.0,
            precession_obliquity: 0.0,
            precession_node: 0.0,
        }
    }
}

/// The field of gravity of a body that is not a ball (Volume 1, Chapter 15).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    /// The zonal coefficients J₂, J₃ ...
    pub zonal: Vec<f64>,
    /// A file with a complete field, and how many degrees of it to use.
    pub field: Option<(String, u32)>,
}

// ANCHOR: read
impl System {
    /// The same system, but all its planets have lost their air and their mountains.
    /// The first two volumes of the book compute with it.
    pub fn without_air(mut self) -> Self {
        for body in &mut self.bodies {
            body.air = AirSource::default();
            body.relief = None;
        }
        self
    }

    /// Reads a system, such as `Sol`, and all its bodies. C++: `PlanetarySystem::Read`.
    pub fn read(installation: &Installation, name: &str) -> Result<Self, FileError> {
        let file = installation.read(&format!("Config/{name}.cfg"))?;
        let config = Config::parse(&file.text);
        let mut system = Self {
            name: config
                .get("Name")
                .map_or(name, |item| item.value)
                .to_owned(),
            bodies: Vec::new(),
        };
        system.add_all(installation, &config, "Star", None)?;
        let sun = (!system.bodies.is_empty()).then_some(0);
        if sun.is_none() {
            return Err(FileError {
                path: file.path,
                problem: FileProblem::Without("Star1"),
            });
        }
        system.add_all(installation, &config, "Planet", sun)?;
        Ok(system)
    }

    /// Adds the bodies `Planet1`, `Planet2` ... with their moons, `Earth:Moon1` ...,
    /// and the moons of those, `Earth:Moon1:Moon1` ..., until a number is missing.
    fn add_all(
        &mut self,
        installation: &Installation,
        config: &Config,
        kind: &str,
        parent: Option<usize>,
    ) -> Result<(), FileError> {
        for number in 1.. {
            let key = format!("{kind}{number}");
            let Some(item) = config.get(&key) else { break };
            let index = self.bodies.len();
            let body = CelestialBody::read(installation, item.value, parent)?;
            // Moons are listed with the name of their planet, and moons of moons with the
            // key of theirs.
            let owner = if kind == "Planet" {
                body.name.clone()
            } else {
                key
            };
            self.bodies.push(body);
            if kind != "Star" {
                self.add_all(
                    installation,
                    config,
                    &format!("{owner}:Moon"),
                    Some(index),
                )?;
            }
        }
        Ok(())
    }

    /// The place of a body in the list, by its name.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.bodies
            .iter()
            .position(|body| body.name.eq_ignore_ascii_case(name))
    }
}
// ANCHOR_END: read

// ANCHOR: body
impl CelestialBody {
    /// Reads the file of a body.
    fn read(
        installation: &Installation,
        name: &str,
        parent: Option<usize>,
    ) -> Result<Self, FileError> {
        let file = installation.read(&format!("Config/{name}.cfg"))?;
        let config = Config::parse(&file.text);
        // DIVERGES: the original gives a body without a mass one kilogram, and calls it a
        // "desperate default". Nothing good follows from it.
        for key in ["Mass", "Size"] {
            if config.get(key).is_none() {
                return Err(FileError {
                    path: file.path,
                    problem: FileProblem::Without(key),
                });
            }
        }
        let body = Self::from_config(&config, name, parent)
            .map_err(|mistake| file.wrong(mistake))?;
        // The launchpad of the original writes this file, if somebody chooses another
        // air.
        let choice = installation.read(&format!("Config/{}/Atmosphere.cfg", body.name));
        let module = choice.ok().and_then(|file| {
            let config = Config::parse(&file.text);
            let name = config.get("Module_Atm")?.value.to_owned();
            // Without a model that we know, the planet keeps its own.
            Atmosphere::by_name(&name).is_some().then_some(name)
        });
        let relief = Relief::open(installation, &body.name, body.radius)?;
        Ok(Self {
            air: AirSource {
                module: module.or(body.air.module),
                ..body.air
            },
            relief: relief.map(Arc::new),
            ..body
        })
    }

    /// Reads a body from its file. C++: the constructor of `CelestialBody`.
    pub fn from_config(
        config: &Config,
        name: &str,
        parent: Option<usize>,
    ) -> Result<Self, Mistake> {
        let text = |key| config.get(key).map(|item| item.value.to_owned());
        let or = |key, default| Ok(config.number(key)?.unwrap_or(default));
        let unturned = Spin::default();
        let elements = config
            .flag("HasElements")?
            .then(|| EpochElements::from_config(config))
            .transpose()?;
        Ok(Self {
            name: text("Name").unwrap_or_else(|| name.to_owned()),
            parent,
            mass: or("Mass", 1.0)?,
            radius: or("Size", 1.0)?,
            orbit: OrbitSource {
                theory: text("Module"),
                error_limit: config.number("ErrorLimit")?,
                sampling_interval: config.number("SamplingInterval")?,
                kernels: text("Kernel").map_or_else(Vec::new, |names| {
                    let names = names.split(',').map(str::trim);
                    names
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned)
                        .collect()
                }),
                target: text("Body").zip(text("Origin")).map(<[String; 2]>::from),
                elements,
                elliptic: config.flag("EllipticOrbit")?,
            },
            spin: Spin {
                period: or("SidRotPeriod", unturned.period)?,
                offset: or("SidRotOffset", 0.0)?,
                epoch: elements.map_or(unturned.epoch, |elements| elements.epoch),
                obliquity: or("Obliquity", 0.0)?,
                node: or("LAN", 0.0)?,
                node_date: or("LAN_MJD", unturned.node_date)?,
                precession_period: or("PrecessionPeriod", 0.0)?,
                precession_obliquity: or("PrecessionObliquity", 0.0)?,
                precession_node: or("PrecessionLAN", 0.0)?,
            },
            shape: Shape {
                zonal: config
                    .get("JCoeff")
                    .map(|item| item.all_numbers().collect())
                    .unwrap_or_default(),
                field: text("GravModelPath").zip(
                    config
                        .number("GravCoeffCutoff")?
                        .map(|degree| degree as u32),
                ),
            },
            air: AirSource::from_config(config)?,
            relief: None,
        })
    }
}
// ANCHOR_END: body

impl CelestialBody {
    /// How far the ground is from the center at a longitude and a latitude in degrees.
    pub fn ground_at(&self, position: [f64; 2]) -> f64 {
        let [longitude, latitude] = position.map(f64::to_radians);
        let place = Place {
            longitude,
            latitude,
            radius: self.radius,
        };
        let ground = self.relief.as_ref().map(|relief| relief.ground(place, 0.0));
        self.radius + ground.map_or(0.0, |ground| ground.elevation)
    }

    /// The air around it, if there is any.
    pub fn atmosphere(&self) -> Option<Atmosphere> {
        let gravity = GRAVITATIONAL_CONSTANT * self.mass / self.radius.powi(2);
        self.air.build(gravity)
    }
}

impl EpochElements {
    /// Reads the mean orbit in the file of a body.
    fn from_config(config: &Config) -> Result<Self, Mistake> {
        let or = |key, default| Ok(config.number(key)?.unwrap_or(default));
        Ok(Self {
            elements: Elements {
                semi_major_axis: or("SemiMajorAxis", 1.0)?,
                eccentricity: or("Eccentricity", 0.0)?,
                inclination: or("Inclination", 0.0)?,
                node: or("LongAscNode", 0.0)?,
                periapsis: or("LongPerihelion", 0.0)?,
                mean_longitude: or("MeanLongitude", 0.0)?,
            },
            epoch: epoch_to_mjd(or("Epoch", 2000.0)?),
            parent_equator: config
                .get("ElReference")
                .is_some_and(|item| item.value.eq_ignore_ascii_case("ParentEquator")),
        })
    }
}

impl Spin {
    /// The rate of rotation, in radians per second.
    pub fn rate(&self) -> f64 {
        TAU / self.period
    }

    /// The rate of the precession, in radians per second.
    pub fn precession_rate(&self) -> f64 {
        if self.precession_period == 0.0 {
            0.0
        } else {
            TAU / (self.precession_period * DAY)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_is_what_its_file_says() {
        let file = "\
Name = Vesta
EllipticOrbit = TRUE
HasElements = TRUE
Epoch = 2000
SemiMajorAxis = 3.5e11
Eccentricity = 0.09
Mass = 2.6e20
Size = 2.6e5
JCoeff = 1e-3 -2e-6
SidRotPeriod = 19231.2
";
        let vesta = CelestialBody::from_config(&Config::parse(file), "vesta", Some(0));
        let vesta = vesta.expect("a good file");
        assert_eq!((vesta.name.as_str(), vesta.parent), ("Vesta", Some(0)));
        assert_eq!([vesta.mass, vesta.radius], [2.6e20, 2.6e5]);
        assert_eq!(vesta.shape.zonal, [1e-3, -2e-6]);
        assert_eq!(vesta.spin.period, 19231.2);
        assert_eq!(vesta.spin.precession_rate(), 0.0);
        assert!(vesta.orbit.elliptic && vesta.orbit.theory.is_none());
        let orbit = vesta.orbit.elements.expect("elements");
        assert_eq!(orbit.epoch, MJD_J2000);
        assert_eq!(orbit.elements.semi_major_axis, 3.5e11);
        assert!(!orbit.parent_equator);
    }

    #[test]
    fn a_mistake_is_not_ignored() {
        let file = Config::parse("Mass = 1e20\nSize = large\n");
        let mistake = CelestialBody::from_config(&file, "Vesta", None).unwrap_err();
        assert_eq!(mistake.line, 2);
    }
}
