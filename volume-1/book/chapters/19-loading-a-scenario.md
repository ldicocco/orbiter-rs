# Chapter 19 · Loading a Scenario

A scenario is the snapshot of a world: a date, a list of ships, a camera, the settings of the
instruments. Orbiter writes one when you leave and offers it as "(Current state)" the next time.
Since it is text, people have written thousands of them with an editor.

In this chapter the port loads its first complete flight of the original. Then it saves one, and
that is harder than it sounds. The file says that the third seat of a glider is taken and that its
left door is half open. We do not know yet what a seat is. How can a program save something that it
does not understand?

**In this chapter you will learn:**

- how to find the place of a ship from what a file says, or from what it does not say
- why reading a flight and beginning it are two steps
- how ships stand on a planet that turns
- how to notice that a ship has flown through the ground between two frames
- how to change a file without damaging what you do not understand

## Where is the ship?

Chapter 10 has read the blocks of a file and the state of ships in space. The 712 ships of the
original's 152 scenarios say where they are in five ways:

- **`RPOS` and `RVEL`**: position and velocity relative to a body. This is our `StateVector`.
- **`ELEMENTS`**: an orbit and a date. The ship has moved on since then, and Chapter 7 tells how
  far.
- **`POS` and `HEADING`**: the ship stands on the ground, at a longitude and a latitude.
- **`BASE Brighton Beach:4`**: it stands on the fourth pad of a surface base.
- **Nothing at all.** 27 ships have no place of their own. They are docked to another ship, or they
  lie in its cargo bay.

The second way becomes a state as soon as we know the date and the mass of the body:

```text
STATUS Orbiting Earth
ELEMENTS 6734914.2 0.00090 74.51300 169.03397 328.28777 438.61137 51985.24000440
```

For the ground there is a new type next to those of Chapter 10. Its angles are in degrees, against
our habit. This is on purpose, and we will see the reason when we write them back.

```rust
/// A place on the ground, as the lines of a scenario give it, with angles in degrees.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    /// `BASE`: a surface base, perhaps with the number of a pad.
    pub base: Option<String>,
    /// `POS`: longitude and latitude.
    pub position: Option<[f64; 2]>,
    /// `HEADING`: where the nose points, from north to east.
    pub heading: Option<f64>,
    /// `ALT`: how high the center of the ship is above the ground, in meters.
    pub altitude: Option<f64>,
}
```

A base needs one more file. `Config/Moon/Base/Brighton.cfg` has the name of the base, its location,
and a list of its buildings and pads. Every body has a folder with such files, or it names other
folders in a list. Some of them count only for a while: a base of 1969 looks different in 1981. If
two folders have a base with the same name, the first one counts.

```rust
/// The folders below `Config` with the files of a body's bases at a date. The file of the
/// body has a list of them. Without one, it is `<Body>/Base`. C++: `Planet::ScanBases`.
fn folders(config: &Config, body: &str, date: f64) -> Vec<String> {
    let Some(list) = config.list("SURFBASE") else {
        return vec![format!("{body}/Base")];
    };
    let entries = list.iter().map(|line| line.entry());
    let folders = entries.filter(|entry| entry.is("DIR"));
    folders
        .filter_map(|entry| folder(entry.value, date).map(str::to_owned))
        .collect()
}

/// The folder in `Earth\1969Base PERIOD - 40222`, if it belongs to this date.
// DIVERGES: a folder with the word `CONTEXT` never counts, because the port does not read
// the entry `Context` of a scenario.
fn folder(value: &str, date: f64) -> Option<&str> {
    let mut words = value.split_ascii_whitespace();
    let is_in_period = words.any(|word| word == "PERIOD").then(|| {
        let mut limit = |usual| {
            let limit = words.next().and_then(|word| word.parse().ok());
            limit.unwrap_or(usual)
        };
        (limit(f64::MIN)..=limit(f64::MAX)).contains(&date)
    });
    let end = value.find("PERIOD").unwrap_or(value.len());
    (is_in_period.unwrap_or(true) && !value.contains("CONTEXT"))
        .then(|| value[..end].trim())
}

/// All bases of a body at a date. What is wrong with a file does not disturb the others.
/// The list can also have bases without a file, such as `Tranquility: 23.47 0.67`.
pub fn bases(
    orbiter: &Installation,
    body: &str,
    date: f64,
) -> Result<Vec<Result<Base, FileError>>, FileError> {
    let own = orbiter.read(&format!("Config/{body}.cfg"))?;
    let config = Config::parse(&own.text);
    let list = config.list("SURFBASE").into_iter().flatten().copied();
    let bare = list.filter_map(|line| {
        let (name, value) = line.text.split_once(':')?;
        let key = name.trim();
        let location = Item { line, key, value }.numbers();
        let base = location.map(|location| Base::bare(key, location));
        Some(base.map_err(|mistake| own.wrong(mistake)))
    });
    let folders = folders(&config, body, date);
    let files = folders.iter().flat_map(|folder| {
        let names = orbiter.names(&format!("Config/{folder}"), "cfg");
        names
            .into_iter()
            .map(move |name| format!("Config/{folder}/{name}"))
    });
    let read = |path: String| {
        let file = orbiter.read(&path)?;
        // The folder of the Moon has files of another kind, too.
        if !file.text.trim_start().starts_with("BASE-V2.0") {
            return Ok(None);
        }
        let base = Base::read(&file.text);
        base.map(Some).map_err(|mistake| file.wrong(mistake))
    };
    let files = files.filter_map(|path| read(path).transpose());
    // Of several bases with the same name, the first one counts. C++: `Planet::AddBase`.
    let mut names = BTreeSet::new();
    let is_new = |base: &Result<Base, _>| match base {
        Ok(base) => names.insert(base.name.to_ascii_lowercase()),
        Err(_) => true,
    };
    Ok(bare.chain(files).filter(is_new).collect())
}
```

`Base::read` is the subject of Volume 3, Chapter 12. Here we need only one answer from it: where
is the pad with this number?

```rust
impl Base {
    /// The place of its center on a body with this radius.
    pub fn place(&self, radius: f64) -> Place {
        let [longitude, latitude] = self.location.map(f64::to_radians);
        Place {
            longitude,
            latitude,
            radius,
        }
    }

    /// Its pads, in the order of their numbers.
    pub fn pads(&self) -> impl Iterator<Item = &Pad> {
        self.objects.iter().filter_map(|object| match object {
            Object::Pad(pad) => Some(pad),
            _ => None,
        })
    }

    /// The longitude and the latitude of a pad, in degrees. For a number that no pad
    /// has it is the center of the base. C++: `Base::Pad_EquPos`.
    pub fn berth(&self, number: usize, radius: f64) -> [f64; 2] {
        let site = Site {
            center: self.location,
            radius,
        };
        let pad = self.pads().find(|pad| pad.number == number);
        pad.map_or(self.location, |pad| {
            let place = site.below(pad.stand.place);
            [place.longitude, place.latitude].map(f64::to_degrees)
        })
    }
}
```

## Two steps

The original reads the file and creates the ships at the same time. If the ninth ship is at a planet
that does not exist, eight others are already flying. We do it in two steps:

![Text becomes a checked structure, and the structure becomes entities. Saving goes the other way.](../images/ch19-loading.svg)

The first one reads everything and touches no world. Its result is a value of the type `Loaded`. If
you have one, then every file was there and every ship has a place. (An `Outfit` is what a ship gets
besides its place, such as fuel. The pilot's instruments also come from the file. All of this is for
Volume 2, and you can read over it here. So are the bases, except for the places of their pads, and
`atlases`, the maps for an instrument. They wait for Volume 3. The rules, the recorded flight and
the fields of bodies that are no balls belong to Volume 4.)

```rust
/// A scenario that has been read and checked, with everything that the world will need.
pub struct Loaded {
    /// What the file says.
    pub scenario: Scenario,
    /// The planetary system.
    pub system: System,
    /// What the file says about the camera.
    pub camera: Option<Setting>,
    /// The views that its author likes.
    pub presets: Vec<Preset>,
    /// Whether the pilot sits behind an instrument panel. C++: `BEGIN_PANEL`.
    pub has_panel: bool,
    /// Whether the pilot sits in a virtual cockpit. C++: `BEGIN_VC`.
    pub has_cockpit: bool,
    /// What it says about the head-up display.
    head_up: Option<Notes>,
    /// What it says about the multifunction displays.
    instruments: Vec<(Side, Notes)>,
    /// The bases on the ground of the bodies.
    pub bases: Vec<Settlement>,
    /// The maps of the bodies, in their order.
    atlases: Vec<Arc<Atlas>>,
    /// Files of bases and maps that could not be read. The rest of the world does without
    /// them.
    pub mistakes: Vec<FileError>,
    almanac: Almanac,
    /// What the ships begin with, in the order of the scenario.
    starts: Vec<(Start, Outfit)>,
    orbiter: Installation,
    /// The rules for which it was read.
    pub(crate) rules: Rules,
    /// What the simulation shall take into account.
    pub(crate) physics: Physics,
    /// The name of the recorded flight that this scenario shows, if it does.
    /// C++: `State::playback`.
    pub film_name: Option<String>,
    /// This flight, if its files are in the same folder as the scenario.
    pub film: Option<Recording>,
    /// How the bodies pull that are no balls, in the order of the bodies.
    fields: Vec<Option<Arc<Harmonics>>>,
    text: String,
}

/// A base and its body, as an index into [`System::bodies`].
pub type Settlement = (usize, Arc<Base>);

/// Where a ship begins. The body is an index into [`System::bodies`].
enum Start {
    Flying {
        body: usize,
        relative: Relative,
    },
    Standing {
        body: usize,
        spot: Spot,
        position: [f64; 2],
    },
}

impl Loaded {
    /// Reads a scenario, such as `Scenarios/Delta-glider/Brighton Beach.scn`, and all
    /// other files that belong to it.
    pub fn read(orbiter: &Installation, path: &str) -> Result<Self, LoadError> {
        Self::from_file(orbiter, orbiter.read(path)?)
    }

    /// The same for a file that has been read already.
    pub fn from_file(
        orbiter: &Installation,
        file: TextFile,
    ) -> Result<Self, LoadError> {
        Self::with_rules(orbiter, file, &Rules::default(), &Physics::default())
    }

    /// The same for the rules that somebody wants.
    pub fn with_rules(
        orbiter: &Installation,
        file: TextFile,
        rules: &Rules,
        physics: &Physics,
    ) -> Result<Self, LoadError> {
        let config = Config::parse(&file.text);
        let wrong = |mistake| file.wrong(mistake);
        let mut scenario = Scenario::from_config(&config).map_err(wrong)?;
        complete(&mut scenario.ships);
        let camera = Setting::read(&config).map_err(wrong)?;
        let name = scenario.system.as_deref().unwrap_or("Sol");
        let system = System::read(orbiter, name)?;
        let almanac = Almanac::read(orbiter, &system)?;
        let (bases, mut mistakes) = settlements(orbiter, &system, scenario.date);
        let atlases = system.bodies.iter().map(|body| {
            let atlas = Atlas::read(orbiter, &body.name);
            Arc::new(atlas.unwrap_or_else(|mistake| {
                mistakes.push(mistake);
                Atlas::default()
            }))
        });
        let atlases = atlases.collect();
        let bodies = system.bodies.iter().filter(|_| physics.uneven_gravity);
        let fields =
            bodies.map(|body| Ok(Harmonics::read(orbiter, body)?.map(Arc::new)));
        let fields = fields.collect::<Result<_, FileError>>()?;
        let starts = scenario
            .ships
            .iter()
            .map(|ship| {
                let start = start(&system, &bases, &scenario.ships, ship)?;
                let outfit = Outfit::read(orbiter, &file, ship, rules.flight_model)?;
                Ok((start, outfit))
            })
            .collect::<Result<_, LoadError>>()?;
        let film_name = film_name(&config, &scenario, &file.path);
        Ok(Self {
            scenario,
            system,
            camera,
            presets: Preset::all(&config),
            has_panel: config.list("PANEL").is_some(),
            has_cockpit: config.list("VC").is_some(),
            head_up: config.list("HUD").map(notes),
            instruments: instruments(&config),
            bases,
            atlases,
            mistakes,
            almanac,
            starts,
            orbiter: orbiter.clone(),
            rules: rules.clone(),
            physics: physics.clone(),
            film: film_name
                .as_deref()
                .and_then(|name| Recording::read(orbiter, name)),
            film_name,
            fields,
            text: file.text,
        })
    }
}
```

`start` answers for each ship how it begins. For a ship without a place, it asks its partners. A
module may be in the cargo bay of a shuttle that is docked to a station, and so it must be possible
to ask the partner of a partner:

```rust
/// Finds out where a ship begins.
fn start(
    system: &System,
    bases: &[Settlement],
    ships: &[scenario::Ship],
    ship: &scenario::Ship,
) -> Result<Start, LoadError> {
    let nowhere = || LoadError::Nowhere(ship.name.clone());
    let host = host(ships, ship).ok_or_else(nowhere)?;
    let index = |body: &str| {
        let unknown = || LoadError::NoSuchBody {
            ship: ship.name.clone(),
            body: body.to_owned(),
        };
        system.index(body).ok_or_else(unknown)
    };
    match &host.place {
        Whereabouts::Orbiting {
            body,
            relative: Some(relative),
        } => Ok(Start::Flying {
            body: index(body)?,
            relative: *relative,
        }),
        Whereabouts::Landed { body, spot } => {
            let body = index(body)?;
            let berth = || {
                // `Brighton Beach:1` is the first pad.
                let base = spot.base.as_deref()?;
                let (name, pad) = base.split_once(':').unwrap_or((base, ""));
                let base = bases.iter().find(|(place, base)| {
                    *place == body && base.name.eq_ignore_ascii_case(name.trim())
                });
                let pad = pad.trim().parse().unwrap_or_default();
                Some(base?.1.berth(pad, system.bodies[body].radius))
            };
            let position = spot.position.or_else(berth);
            let own = match &ship.place {
                Whereabouts::Landed { spot, .. } => spot.clone(),
                _ => Spot::default(),
            };
            Ok(Start::Standing {
                body,
                spot: own,
                position: position.ok_or_else(nowhere)?,
            })
        }
        _ => Err(nowhere()),
    }
}

/// The ship itself, if the file says where it is, or else the nearest of its partners, of
/// their partners, and so on, for which it does.
fn host<'a>(
    ships: &'a [scenario::Ship],
    ship: &'a scenario::Ship,
) -> Option<&'a scenario::Ship> {
    let mut found = vec![ship];
    let mut next = 0;
    while let Some(&ship) = found.get(next) {
        if ship.place.is_complete() {
            return Some(ship);
        }
        next += 1;
        for name in &ship.partners {
            let partner = ships
                .iter()
                .find(|other| other.name.eq_ignore_ascii_case(name));
            found.extend(partner.filter(|new| found.iter().all(|old| old != new)));
        }
    }
    None
}
```

`berth` is the place of a pad, or the center of the base if the scenario names none. `host` goes
through the ships like a wave: first the ship itself, then all its partners, then theirs. The check
`old != new` keeps two docked ships from asking each other forever. This is called a **breadth-first
search**.

Whatever goes wrong here has a name:

```rust
/// Why a flight cannot begin.
#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    /// A file is missing or wrong.
    File(FileError),
    /// A ship is near a body that is not in the system.
    NoSuchBody {
        /// The ship.
        ship: String,
        /// The body.
        body: String,
    },
    /// Neither the lines of this ship nor those of its partners say where it is.
    Nowhere(String),
}

impl From<FileError> for LoadError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::NoSuchBody { ship, body } => {
                write!(f, "the ship `{ship}` is at `{body}`, which does not exist")
            }
            Self::Nowhere(ship) => write!(f, "nobody says where the ship `{ship}` is"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::File(error) => Some(error),
            _ => None,
        }
    }
}
```

The second step fills the world, and nothing can go wrong any more. It uses what we have,
`spawn_system` from Chapter 16 and `launch` from Chapter 17. `Focus` is the ship of the pilot, and
`connect` belongs to the outfit. `settle`, `chart` and `look_around` prepare the bases, the maps and
the air of Volume 3. What you see about a film and about the `Shipyard`, from which more ships can
come during the flight, belongs to Volume 4:

```rust
/// The text from which the world was made.
#[derive(Resource)]
struct Source(String);

impl Loaded {
    /// Fills the world. What was in it before disappears. If the scenario has no date,
    /// the flight begins `now`. C++: `PlanetarySystem::InitState`.
    ///
    /// # Panics
    ///
    /// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
    pub fn spawn(self, world: &mut World, now: f64) {
        clear(world);
        let date = self.scenario.date.unwrap_or(now);
        world.insert_resource(Clock(SimClock::new(date)));
        spawn_system(world, &self.system, self.almanac);
        let bodies = world.resource::<Sky>().entities().to_vec();
        for (body, atlas) in bodies.iter().zip(self.atlases) {
            chart(world, *body, atlas);
        }
        for (body, field) in bodies.iter().zip(self.fields) {
            if let Some(field) = field {
                world.entity_mut(*body).insert(Uneven(field));
            }
        }
        for (body, base) in self.bases {
            settle(world, &self.orbiter, bodies[body], base);
        }
        world.insert_resource(Shipyard {
            orbiter: self.orbiter,
            model: self.rules.flight_model,
        });
        let [mut first, mut focus] = [None; 2];
        let mut bonds = Vec::new();
        let mut in_film = Vec::new();
        for (mut ship, (start, outfit)) in
            self.scenario.ships.into_iter().zip(self.starts)
        {
            if ship.notes.get(IN_FILM).is_some() {
                in_film.push(ship.name.clone());
                // Whoever saves the world during the film gets a flight like any other.
                ship.notes.remove(IN_FILM);
            }
            let has_focus = self.scenario.focus.as_ref() == Some(&ship.name);
            let entity = match start {
                Start::Flying { body, relative } => {
                    let mu = GRAVITATIONAL_CONSTANT * self.system.bodies[body].mass;
                    let state = relative.state_at(date, mu);
                    launch(world, ship.name, bodies[body], state)
                }
                Start::Standing {
                    body,
                    spot,
                    position,
                } => {
                    let radius = self.system.bodies[body].ground_at(position);
                    let landed = Landed::new(spot, position, radius);
                    land(world, ship.name, bodies[body], landed)
                }
            };
            let Some(entity) = entity else { continue };
            world.entity_mut(entity).insert(VesselClass(ship.class));
            bonds.push(outfit.deliver(world, entity, ship.notes));
            first = first.or(Some(entity));
            focus = focus.or(has_focus.then_some(entity));
        }
        // If there is no ship with this name, the pilot sits in the first one.
        world.insert_resource(Focus(focus.or(first)));
        world.insert_resource(Source(self.text));
        connect(world, bonds, self.head_up, self.instruments);
        look_around(world);
        if let Some(film) = self.film {
            show(world, film, &|ship| in_film.iter().any(|name| name == ship));
        }
    }
}
```

`spawn` takes `self`, not `&self`. A flight is used up when it begins. The compiler makes sure that
nobody starts the same one twice.

## Standing still at 1700 kilometers per hour

A ship on the ground does not fall. It does not rest either: at the equator, the ground moves by 465
meters per second. What does not change is the place in the axes of the planet, and this is what a
component remembers:

```rust
/// A ship that stands on the body that it [`Orbits`]. C++: `FLIGHTSTATUS_LANDED`.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Ship)]
pub struct Landed {
    /// The place, as a scenario describes it.
    pub spot: Spot,
    /// The place of its center in the axes of the body, which turn with it.
    pub(crate) place: DVec3,
    /// The distance of the ground from the center of the body.
    pub(crate) ground: f64,
}

impl Landed {
    /// A ship that stands at a longitude and a latitude, in degrees, where the ground has
    /// this distance from the center of the body.
    pub fn new(spot: Spot, [longitude, latitude]: [f64; 2], radius: f64) -> Self {
        let place = Place {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            radius: radius + spot.altitude.unwrap_or(0.0),
        };
        Self {
            place: place.into(),
            ground: radius,
            spot,
        }
    }

    /// A ship that comes down at a date, with a state as seen from the body.
    pub fn touching(ship: StateVector, spin: &Spin, radius: f64, date: f64) -> Self {
        let to_ground = spin.attitude_at(date).inverse();
        let place = Place::from(to_ground * ship.position);
        let speed = to_ground * ship.velocity - spin.velocity_of_ground(place.into());
        let speed = place.horizon().direction_from_parent(speed);
        let position = [place.longitude, place.latitude].map(f64::to_degrees);
        let spot = Spot {
            position: Some(position),
            // The nose stays where the ship was flying. East is x, and north is z.
            heading: Some(speed.x.atan2(speed.z).to_degrees().rem_euclid(360.0)),
            ..default()
        };
        Self::new(spot, position, radius)
    }

    /// The state at a date, as seen from the center of the body.
    pub fn state_at(&self, spin: &Spin, date: f64) -> StateVector {
        let attitude = spin.attitude_at(date);
        StateVector {
            position: attitude * self.place,
            velocity: attitude * spin.velocity_of_ground(self.place),
        }
    }
}
```

The ground has a height, which is zero everywhere in this volume.

`state_at` is Chapter 13. The attitude of the body turns the place into the axes of space, and the
rotation gives the speed. Then the system that moves the ships on the ground is short:

```rust
/// Turns all ships on the ground to the end of the step.
fn stand(
    clock: Res<Clock>,
    gravity: Res<Gravity>,
    bodies: Query<&Rotation>,
    mut ships: Query<(&Landed, &Orbits, &mut Course, &mut NextState), With<Ship>>,
) {
    for (landed, orbits, mut course, mut next) in &mut ships {
        let Some(center) = gravity.next_state(orbits.0) else {
            continue;
        };
        if let Ok(Rotation(spin)) = bodies.get(orbits.0) {
            course.0 = landed.state_at(spin, clock.next_date());
            next.0 = (center + course.0).into();
        }
    }
}
```

It writes `NextState` for ships, and so does `fall` from the last chapter. Our test for races would
complain. But the query of `fall` now contains `Without<Landed>`, and so no ship can be in both.
Bevy sees this and is content. It may even run the two at the same time. `With<Ship>` seems to be
unnecessary, because `Landed` requires a `Ship`. But Bevy does not draw this conclusion. Without the
filter, a system that moves only comets would seem to be in a race with `stand`.

Note that `stand` also keeps the `Course` up to date. On the day when the ship gets engines, it
takes off by losing a component. Its state relative to the body is there, including the push of 465
meters per second for which people build launch sites near the equator.

## Through the ground

What if a ship comes down? In the original, it touches the ground with its wheels or legs. These are
springs, and they push it up. If the pilot was too fast, they push too hard, and the ship jumps.
That is a subject for Volume 3. But already now ships may have an orbit that meets the ground, and
we cannot let them fly through the planet.

To look at the height once per frame is not enough:

![A ship whose next frame is on the other side of the planet. The program has to look at the way between, not only at its ends.](../images/ch19-touchdown.svg)

At a warp of 100,000 a step is 28 minutes. In this time a ship can go in on one side, pass the
lowest point of its orbit deep in the rock, and come out on the other side. Both ends of the step
are in good order. This is a well-known mistake in games, where bullets fly through thin walls. It
is called **tunneling**.

We can do better, because we know the orbit. If its periapsis is above the ground, nothing can
happen. If not, the ship is above the ground now and below it at the time of the periapsis. The
moment of the impact is somewhere in between. We look at the middle. If the ship is still above the
ground, the moment is in the second half, and else in the first. `begin` from Chapter 17 asks this
question for every ship and every step:

```rust
/// The seconds until a falling ship reaches the surface of a ball, and its state in this
/// moment, if this happens within `time`. The way there is a Kepler orbit.
// DIVERGES: the original has no such moment. Its ships are pushed up by springs.
pub fn touchdown(
    ship: StateVector,
    mu: f64,
    radius: f64,
    time: f64,
) -> Option<(f64, StateVector)> {
    let distance = ship.position.length();
    if distance <= radius {
        return Some((0.0, ship));
    }
    // The elements of an orbit cannot describe a ship that falls straight down. It gets a
    // little speed to the side, which is taken away again at the end.
    let smallest = (1e-6 * mu * distance).sqrt();
    let is_straight = ship.angular_momentum().length() < smallest;
    let aside = ship.position.any_orthogonal_vector().normalize() * smallest / distance;
    let orbit = Orbit::from_state(
        StateVector {
            velocity: ship.velocity + if is_straight { aside } else { DVec3::ZERO },
            ..ship
        },
        mu,
    );
    if orbit.periapsis_distance() >= radius {
        return None;
    }
    // The ship is above the ground now, and below it at the periapsis. If it is still
    // climbing, it begins to fall at the apoapsis.
    let lowest = orbit.time_to_periapsis(0.0);
    let highest = orbit.period().map_or(0.0, |period| lowest - period / 2.0);
    let (mut above, mut below) = (highest.max(0.0), lowest);
    if below < 0.0 || above > time {
        return None;
    }
    // Every round halves the interval. Fifty make less than a nanosecond of a day.
    for _ in 0..50 {
        let middle = (above + below) / 2.0;
        if orbit.state_at(middle).position.length() > radius {
            above = middle;
        } else {
            below = middle;
        }
    }
    let mut end = orbit.state_at(above);
    if is_straight {
        let up = ship.position / distance;
        end = StateVector {
            position: up * radius,
            velocity: up * end.velocity.dot(end.position.normalize()),
        };
    }
    (above <= time).then_some((above, end))
}

impl Flight {
    /// When and how the ship reaches the ground of the body to which it refers, if this
    /// happens during the step.
    pub fn touchdown(&self, field: &Field, radius: f64) -> Option<(f64, StateVector)> {
        touchdown(self.state, field.bodies[self.center].mu, radius, field.step)
    }
}
```

This is **bisection**, the simplest way to solve an equation. Newton's method from Chapter 6 needs
far fewer rounds than fifty. But this one cannot fail, and it runs only for ships that are about to
crash.

A ship that falls straight down needs a detour. Its orbit is a line with an eccentricity of 1, and
the elements do not know which way is up. A thousandth of the speed of a circular orbit, to the
side, makes it an ellipse. At the end we take it away again.

What happens to the ship? It stands. It gets the component `Landed` and turns with the planet, with
its nose in the direction of the flight. That it may have arrived with seven kilometers per second
does not matter in this volume. This is not realistic, and Volume 3 has more to say about hard
landings.

## Saving what you do not understand

Now to the glider with the seats. The original asks every class of ship to write its own lines. The
code is in the DLL of the ship. We do not have it, and the port does not even know most of the
words. In the original's scenarios there are 92 different ones about ships, and 10 of them are about
places.

There are two bad solutions. One writes only what it understands, and the seats are lost. The other
one collects unknown lines in a list and writes them at the end, and then comments and the order are
lost, and so are the blocks for the camera and the instruments.

A good solution is to look at it from the other side. We do not write a new file. We *change the old
one*. The world remembers the text from which it was made. When it is saved, we compare what the
text says with what is true now, and exchange only the lines that are wrong:

```rust
impl Scenario {
    /// Writes this scenario into the text of an older one, and changes only what is not
    /// the same any more: the date, the places of the ships that have moved, and the
    /// notes about them. Every other line stays as it is, also those that nobody here
    /// understands.
    // DIVERGES: the original writes a new file from everything that it knows.
    pub fn write_into(&self, text: &str) -> Result<String, Mistake> {
        let config = Config::parse(text);
        let old = Self::from_config(&config)?;
        let mut page = Page::new(text);

        let ships = config.list("SHIPS").unwrap_or_default();
        if let Some(last) = ships.last().filter(|line| !line.is("END")) {
            // The file breaks off in a ship. It needs an end before anything can follow.
            page.append(*last, "END\n");
            return self.write_into(&page.finish());
        }

        if let Some(date) = self.date.filter(|_| self.date != old.date) {
            let line = format!("  Date MJD {date}\n");
            let environment = config.list("ENVIRONMENT").unwrap_or_default();
            let mut lines = environment.iter();
            if let Some(old) = lines.rfind(|line| line.entry().is("Date")) {
                page.replace(*old, &line);
            } else if let Some(last) = config.last_of("ENVIRONMENT") {
                page.append(last, &line);
            } else {
                let system = self.system.iter();
                let system: String =
                    system.map(|name| format!("  System {name}\n")).collect();
                page.end +=
                    &format!("BEGIN_ENVIRONMENT\n{system}{line}END_ENVIRONMENT\n");
            }
        }

        if let Some(focus) = self.focus.as_ref().filter(|_| self.focus != old.focus) {
            let line = format!("  Ship {focus}\n");
            let block = config.list("FOCUS").unwrap_or_default();
            if let Some(old) = block.iter().find(|line| line.entry().is("Ship")) {
                page.replace(*old, &line);
            } else if let Some(last) = config.last_of("FOCUS") {
                page.append(last, &line);
            } else {
                page.end += &format!("BEGIN_FOCUS\n{line}END_FOCUS\n");
            }
        }

        let blocks = ships.split_inclusive(|line| line.is("END"));
        // An `END` without a ship is no block.
        let blocks = blocks.filter(|block| !block[0].is("END"));
        for (before, block) in old.ships.iter().zip(blocks) {
            let now = self.ships.iter().find(|ship| ship.name == before.name);
            let Some(now) = now else {
                for line in block {
                    page.replace(*line, "");
                }
                continue;
            };
            let [first, inside @ .., last] = block else {
                continue;
            };
            let mut new = now.notes.0.clone();
            for line in inside {
                let entry = line.entry();
                if line.is_about_places() {
                    if now.place != before.place {
                        page.replace(*line, "");
                    }
                    continue;
                }
                let note = new
                    .iter()
                    .position(|note| entry.is(&note.key))
                    .map(|index| new.remove(index));
                match note {
                    Some(note) if note.value == entry.value => {}
                    Some(note) => page.replace(*line, &note.to_string()),
                    None => page.replace(*line, ""),
                }
            }
            if now.place != before.place {
                page.append(*first, &now.place.to_string());
            }
            page.insert(*last, &Notes(new).to_string());
        }

        let is_new = |ship: &&Ship| old.ships.iter().all(|old| old.name != ship.name);
        let new = self.ships.iter().filter(is_new).map(|ship| {
            let Ship {
                name,
                class,
                place,
                notes,
                ..
            } = ship;
            format!("{name}:{class}\n{place}{notes}END\n")
        });
        let new: String = new.collect();
        match config.last_of("SHIPS") {
            _ if new.is_empty() => {}
            Some(last) => page.append(last, &new),
            None => page.end += &format!("\nBEGIN_SHIPS\n{new}END_SHIPS\n"),
        }
        Ok(page.finish())
    }
}

/// A text whose lines can be exchanged, by the numbers that [`Config`] has given them.
struct Page {
    lines: Vec<String>,
    /// What comes after the last line.
    end: String,
    /// Files from Windows have two characters at the end of a line.
    line_end: &'static str,
}

impl Page {
    fn new(text: &str) -> Self {
        Self {
            lines: text.split_inclusive('\n').map(str::to_owned).collect(),
            end: String::new(),
            line_end: if text.contains("\r\n") { "\r\n" } else { "\n" },
        }
    }

    fn replace(&mut self, line: Line, new: &str) {
        self.lines[line.number - 1] = new.replace('\n', self.line_end);
    }

    fn insert(&mut self, line: Line, new: &str) {
        let new = new.replace('\n', self.line_end);
        self.lines[line.number - 1].insert_str(0, &new);
    }

    fn append(&mut self, line: Line, new: &str) {
        let line = &mut self.lines[line.number - 1];
        if !line.ends_with('\n') {
            line.push_str(self.line_end);
        }
        line.push_str(&new.replace('\n', self.line_end));
    }

    fn finish(self) -> String {
        let mut text = self.lines.concat();
        if !(self.end.is_empty() || text.is_empty() || text.ends_with('\n')) {
            text += self.line_end;
        }
        text + &self.end.replace('\n', self.line_end)
    }
}
```

This was cheap, because Chapter 10 kept the number of every line for the messages about mistakes.
Now the same number tells where to write.

How do we know that this is right? Two sentences describe it completely:

1. If you write what you have read, the text does not change. Not a space.
2. If you read what you have written, you get what you wrote.

There is one exception to the first law. If a file breaks off in the middle of a ship, that ship
gets its missing `END`, because nothing new could follow it otherwise.

```rust
#[test]
fn writing_what_was_read_changes_nothing() {
    let windows = FLIGHT.replace('\n', "\r\n");
    for text in [FLIGHT, &windows, "", "nothing useful"] {
        assert_eq!(read(text).write_into(text).as_deref(), Ok(text));
    }
}

#[test]
fn reading_what_was_written_gives_the_same() {
    let mut flight = read(FLIGHT);
    flight.date = Some(61_403.123_456_789_01);
    let place = |state: f64| Whereabouts::Orbiting {
        body: "Moon".to_owned(),
        relative: Some(Relative::State(StateVector {
            position: DVec3::new(state, -0.1, 1e-9),
            velocity: DVec3::splat(1.0 / 3.0),
        })),
    };
    // One ship moves, one is gone, one takes off, and a new one appears.
    flight.ships[0].place = place(1.0 / 7.0);
    flight.ships.remove(1);
    flight.ships[1].place = place(1e7 / 7.0);
    flight.ships.push(Ship {
        name: "New".to_owned(),
        class: "Class".to_owned(),
        place: place(2.0),
        partners: Vec::new(),
        notes: Notes::default(),
    });
    // Notes come, change and go.
    flight.ships[0].notes.set("arot", "0.5 0 0");
    flight.ships[0].notes.set("PRPLEVEL", "0:1");
    flight.ships[1].notes.remove("AROT");
    for text in [FLIGHT, &FLIGHT.replace('\n', "\r\n"), ""] {
        let written = flight.write_into(text).expect("a flight");
        let ends = |end| written.matches(end).count();
        let windows = text.contains('\r');
        assert_eq!(ends("\r\n"), if windows { ends("\n") } else { 0 });
        assert_eq!(read(&written), flight);
        // What we do not understand is still there, with its comment.
        assert!(written.contains("SEAT warm"));
        assert_eq!(written.contains("; and more"), !text.is_empty());
    }
}
```

People who study such pairs of functions call them **lenses**, and the two sentences are the *laws*
of a lens. A lens looks at a small part of something large, and it can exchange this part without
touching the rest. Whenever a program edits a file that belongs to somebody else, these laws are
good tests.

For the second law, no digit may get lost. The original writes positions in millimeters. This sounds
like plenty, but Exercise 1 shows what becomes of it after a day. An `f64` has up to 17 digits, and
most numbers need fewer. Rust's `{}` finds the shortest text that is read as the same number again.
The standard library of C++ has been able to do this only since 2017.

```rust
/// The lines of a scenario. `{}` writes a number with as many digits as are necessary to
/// read the same `f64` again. C++: `Vessel::WriteDefault`.
// DIVERGES: the original writes positions in millimeters.
impl fmt::Display for Whereabouts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => Ok(()),
            Self::Landed { body, spot } => {
                writeln!(f, "  STATUS Landed {body}")?;
                write!(f, "{spot}")
            }
            Self::Orbiting { body, relative } => {
                writeln!(f, "  STATUS Orbiting {body}")?;
                match relative {
                    None => Ok(()),
                    Some(Relative::State(StateVector { position, velocity })) => {
                        let [x, y, z] = position.to_array();
                        writeln!(f, "  RPOS {x} {y} {z}")?;
                        let [x, y, z] = velocity.to_array();
                        writeln!(f, "  RVEL {x} {y} {z}")
                    }
                    Some(Relative::Orbit(EpochElements {
                        elements, epoch, ..
                    })) => {
                        write!(f, "  ELEMENTS {}", elements.semi_major_axis)?;
                        write!(f, " {}", elements.eccentricity)?;
                        for angle in [
                            elements.inclination,
                            elements.node,
                            elements.periapsis,
                            elements.mean_longitude,
                        ] {
                            write!(f, " {}", angle.to_degrees())?;
                        }
                        writeln!(f, " {epoch}")
                    }
                }
            }
        }
    }
}

impl fmt::Display for Spot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(base) = &self.base {
            writeln!(f, "  BASE {base}")?;
        }
        if let Some([longitude, latitude]) = self.position {
            writeln!(f, "  POS {longitude} {latitude}")?;
        }
        if let Some(heading) = self.heading {
            writeln!(f, "  HEADING {heading}")?;
        }
        if let Some(altitude) = self.altitude {
            writeln!(f, "  ALT {altitude}")?;
        }
        Ok(())
    }
}
```

And this is why the angles of a `Spot` are in degrees. If we made radians of 48.1 degrees and then
degrees again, the result might be 48.10000000000001, and the line would be "changed" although the
ship has not moved.

What is left is to ask the world. The date and the places of the ships are compared by `write_into`.
For everything else that a scenario says about a ship, its `ShipNotes` do: each part of the outfit
has a function that writes its lines. If a part would write the same as at the beginning of the
flight, its old lines stay.

```rust
/// The part of the world that belongs in a scenario.
fn current(world: &mut World) -> Scenario {
    let mut ships = world.query_filtered::<(
        Entity,
        &Name,
        Option<&VesselClass>,
        Option<&ShipNotes>,
        &Course,
        &Orbits,
        Option<&Landed>,
    ), With<Ship>>();
    let mut ships: Vec<_> = ships
        .iter(world)
        .filter_map(|(entity, name, class, notes, course, orbits, landed)| {
            let body = world.get::<Name>(orbits.0)?.to_string();
            let place = match landed {
                Some(landed) => Whereabouts::Landed {
                    body,
                    spot: landed.spot.clone(),
                },
                None => Whereabouts::Orbiting {
                    body,
                    relative: Some(Relative::State(course.0)),
                },
            };
            Some(scenario::Ship {
                name: name.to_string(),
                class: class.map_or(name.as_str(), |class| &class.0).to_owned(),
                place,
                partners: Vec::new(),
                notes: notes.cloned().unwrap_or_default().now(world, entity),
            })
        })
        .collect();
    // A query promises no order, and new ships come into the file in the order of this
    // list.
    ships.sort_by(|a, b| a.name.cmp(&b.name));
    let focus = world.resource::<Focus>().0;
    let focus = focus.and_then(|ship| world.get::<Name>(ship));
    let focus = focus.map(ToString::to_string);
    Scenario {
        system: None,
        date: Some(world.resource::<Clock>().date()),
        ships,
        focus,
        // Nobody changes it during a flight, and so its line stays as it is.
        script: None,
    }
}
```

And with this, saving is a comparison and nothing else:

```rust
/// The world as the text of a scenario: the text from which it was made, with the date,
/// the places of the ships and the displays as they are now. C++: `Orbiter::SaveScenario`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn save(world: &mut World) -> Result<String, Mistake> {
    let scenario = current(world);
    let text = world
        .get_resource::<Source>()
        .map_or("", |source| &source.0);
    let text = scenario.write_into(text)?;
    Ok(with_displays(world, &text))
}
```

`with_displays` does the same for the instruments of the pilot: it exchanges their blocks if they
show something else now.

## At work

*Delta-glider/Brighton Beach* has ships on the Earth, the Moon and Mars, and three stations in
orbit:

```sh
cargo run --release -p volume-1 --example ch19_scenario -- data
```

```text
Scenarios/Delta-glider/Brighton Beach.scn, MJD 52006.7485

GL-01    DeltaGlider      stands on Earth at 23.00° north, -82.40° east
GL-02    DeltaGlider      stands on Mars at 12.74° north, -135.43° east
GL-NT    DeltaGlider      stands on Moon at 41.13° north, -33.44° east
ISS      ProjectAlpha_ISS 360.3 km above Earth, once around in 91.7 min
Luna-OB1 Wheel            500.0 km above Moon, once around in 158.3 min
Mir      Mir              301.8 km above Earth, once around in 90.4 min
PB-01    ShuttlePB        stands on Moon at 41.12° north, -33.45° east
SH-02    ShuttleA         stands on Moon at 41.13° north, -33.43° east
```

A negative longitude is west. The program lets an hour go by and saves:

```rust
for _ in 0..360 {
    advance(app.world_mut(), 10.0);
}
let text = save(app.world_mut())?;
```

These are all lines that have changed, the old ones first:

```text
An hour later, saved:
-   Date MJD 52006.7485132526
-   ELEMENTS 6734914.2 0.00090 74.51300 169.03397 328.28777 438.61137 51985.24000440
-   ELEMENTS 6671000 0.0006 3.5 0 0 0 51544.5
-   ELEMENTS 2238013.8 0.00000 89.99990 0.00019 0.00019 297.04727 51985.24000440
-   AROT 0.00 0.00 -159.44

+   Date MJD 52006.79017991926
+   NAV 0
+   RPOS -505475.3142109482 6486451.154482273 -1732753.5932225252
+   RVEL 7543.404889719321 177.24195391385453 -1511.672951839591
+   RPOS 6648614.88072985 -30213.594447563395 -493988.4610405364
+   RVEL 573.8093019818659 470.8794341019944 7698.81704126753
+   RPOS 765185.0928192011 -2103136.290095647 -32.96773636333615
+   RVEL 1390.847187359895 506.12756801825486 0.008614909042322951
+   AROT 0 -0 -159.440000012407
93 lines before, 97 after
loaded again: the same, to the last bit
```

The date, a radio and the three stations. The line `NAV 0` belongs to the display on the left
(Volume 2, Chapter 14): it now says to which of the receivers it listens. Five ships stand where
they stood. The elements became states, because after an hour under the pull of Sun and Moon the old
ellipse is not right any more. `Luna-OB1` is a wheel that turns by ten degrees per second. In an
hour it has turned exactly a hundred times, so its `AROT` is the same again, except for the eighth
digit behind the point. (How ships turn is the beginning of Volume 2.) The last line is the one that
counts.

Then a stone is thrown at a height of 400 kilometers, with a quarter of the necessary speed. Ten
minutes later it is a line in a file:

```text
A flight that ends early:
Stone:Stone
  STATUS Landed Earth
  POS -116.51230148290033 2.185580416940974
  HEADING 60.47898931163588
END
```

And four broken files:

```text
Flights that cannot begin:
Brighton Beach.scn: line 42: `ELEMENTS far away 0.00090 74.51300 169.03397 328.28777 438.61137 51985.24000440`: expected 7 numbers, found 0
the ship `Luna-OB1` is at `Mond`, which does not exist
nobody says where the ship `GL-02` is
Solaris.cfg: not found
```

## How we know

- **All flights.** One test loads each of the 152 scenarios, lets it fly for three steps, saves it,
  loads the saved text and compares the states of all ships. They are equal, bit by bit:

  ```rust
  #[test]
  #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
  fn every_scenario_survives_being_saved() {
      let orbiter = &Installation::new(data());
      let paths = scenarios(&data().join("Scenarios"), "Scenarios");
      assert!(paths.len() > 100);
      let check = |path: &String| {
          let file = orbiter.read(path).expect("a text");
          let mut app = world(orbiter, file.clone());
          for _ in 0..3 {
              advance(app.world_mut(), 0.7);
          }
          let text = save(app.world_mut()).expect("a scenario");
          let copy = TextFile {
              text: text.clone(),
              ..file
          };
          let mut again = world(orbiter, copy);
          assert_eq!(ships(&mut app), ships(&mut again), "{path}");
          // The displays are open as before, so nothing about them has to change.
          let twice = save(again.world_mut()).expect("a scenario");
          assert_eq!(displays(&text), displays(&twice), "{path}");
      };
      std::thread::scope(|scope| {
          for some in paths.chunks(paths.len().div_ceil(4)) {
              scope.spawn(|| some.iter().for_each(check));
          }
      });
  }
  ```

- **The two laws** hold for texts from Windows and from Linux, for an empty file, and for one that
  is no scenario at all.
- **Falling.** A stone falls from 20 meters in the time that Galileo's law gives. Ellipses and
  hyperbolas end at the surface with the energy with which they began. Whoever flies past does not
  land.
- **Tunneling.** A ship falls onto a planet that turns in an hour. Once we watch it in steps of a
  second, and once in a single step of 20 minutes. Both times it lies at the same place and moves
  with the ground:

  ```rust
  #[test]
  fn what_falls_down_stays_there() {
      // The first world is watched in small steps, the second one in a single long one.
      for (step, count) in [(1.0, 1200), (1200.0, 1)] {
          let (mut app, planet, ship) = fall(50e3);
          for _ in 0..count {
              advance(app.world_mut(), step);
          }
          let landed = app.world().get::<Landed>(ship).expect("on the ground");
          assert_eq!(landed.spot.base, None);
          let place = landed.place;
          // It has the speed of the ground, which turns a third of a circle in this
          // time.
          let state = seen(&app, ship, planet);
          assert!((state.position.length() - 1e6).abs() < 1e-3);
          let equator = std::f64::consts::TAU * 1e6 / 3600.0;
          assert!(state.velocity.length() < 1.000_001 * equator);
          let spin = app.world().get::<Rotation>(planet).expect("a body").0;
          let date = app.world().resource::<Clock>().date();
          assert_near(
              state.position,
              (spin.attitude_at(date) * place).into(),
              1e-9,
          );
          // The formula for a free fall from 50 to 0 kilometers gives 16.503 seconds.
          // At this moment the place was under the ship.
          let then = MJD_J2000 + 16.503 / 86_400.0;
          assert_near(spin.attitude_at(then) * place, [1e6, 0.0, 0.0], 1e-5);
      }
  }
  ```

## What it leaves out

- **Docking.** Docked ships are two entities that fall side by side, at the same place. In Volume 2
  they become one body, and get the right distance.
- **Hills, legs and buildings.** In this volume all ground is a smooth ball, a ship is a point, and
  a pad is only a place. Volume 3 changes that.
- **How a ship is turned.** Behind `AROT` and `VROT` stand an attitude and a spin. They are the
  first thing in Volume 2.
- **The other blocks.** Focus and camera come with the picture in Chapter 23. The instruments wait
  for Volume 2. Their lines are safe until then.
- **Bases for certain stories.** A folder with bases can also be marked with the word `CONTEXT`. It
  counts only for scenarios that say the same word. We ignore these folders.

## Summary

- A scenario gives the place of a ship as a state, an orbit, a point on the ground or a base. If it
  says nothing, the ship is where its partner is.
- Loading has two steps. The first one reads and checks everything and touches no world. The second
  one cannot fail.
- A landed ship is a component with a place in the axes of the planet. The planet turns it.
- Between two frames, a ship can fly through a planet. Its orbit tells when it reaches the ground,
  and bisection finds the moment.
- Saving changes the old text and only where it is wrong. Its two laws are: writing what was read
  changes nothing, and reading what was written gives the same.

## Exercises

1. Round the numbers after `RPOS` to three decimals and those after `RVEL` to four, as the original
   does. Load this and the exact text, and let both fly for a day. How far apart are the stations?
   Which of the two lines is to blame? *Hint:* an error of the speed changes the period.
2. Let the scenario fly for two hours. Then do it again, but save after an hour, load, and fly the
   second hour. Is the ISS at the same place? And as seen from the Earth? *Hint:* the new clock
   begins at a date with a fraction, and Exercise 1 of Chapter 17 tells how fine a date is.
3. Count the first words of all lines about ships in all scenarios. How many are about places, and
   what part of a file does the port understand? *Hint:* a `BTreeMap` counts and sorts at the same
   time.
4. Which ship does the pilot sit in? The block `FOCUS` has a line `Ship GL-NT`. Read it and find the
   class of this ship, without the field `focus` of our `Scenario`. *Hint:* `Config::list`, and
   everything from Chapter 10.
5. Drop a stone from a tower at the equator, 100 meters high. The top of the tower moves faster than
   its foot. How far to the east does the stone land? Compare with the formula
   $\frac{1}{3}\omega g t^3$. *Hint:* `touchdown` gives the place in the axes that do not turn. The
   foot of the tower has moved, too.
