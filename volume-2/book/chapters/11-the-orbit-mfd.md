# Chapter 11 · The Orbit MFD

You press the main engine key for thirty seconds and let it go. The ship is quiet again, the stars
stand still, and out of the window nothing has changed. But something has: your orbit is a different
one, and an hour from now you will be thousands of kilometers higher than you would have been. How
can you see that?

If a pilot of Orbiter could keep only one instrument, it would be the one of this chapter. It draws
the orbit and prints a list of eighteen numbers, and it answers the most important question of space
flight: if I do nothing from now on, where will I be? Hold the engine key and watch the ellipse
grow. Many people have understood orbits in this moment.

We have everything for it. The orbit from a position and a velocity is from Volume 1, Chapter 7, and
the screen with its buttons is from the last chapter. What is left is a drawing.

**In this chapter you will learn:**

- what the drawing and the eighteen numbers mean, and which of them a pilot really reads
- why the ellipse is a statement about now, and not about the future
- how to show orbits in different planes on one flat screen
- what the number after the `G` says, and why it is red long before you reach the Moon
- how to write a mode with choices: a body, a target, a plane

## The screen

![The Orbit MFD for a ship on its way up to the ISS, drawn by the functions of this chapter. The ship is green, the target yellow.](../images/ch11-screen.svg)

The gray circle is the Earth in its true size. The green ellipse is your orbit, and the green line
from the center ends at your ship. Three kinds of marks are on the ellipse:

- The filled disc is the *periapsis*, the lowest point, and the ring opposite it is the *apoapsis*,
  the highest.
- The filled square is the *ascending node*. There the ship goes from the south side of the
  reference plane to the north side. The empty square is the descending node, and the dashed line
  connects both.
- Everything in yellow is the same for the target.

The list next to it has the elements of Volume 1, Chapter 7, and values that come from them.
Eighteen numbers look like a lot. Most of the time a pilot looks at six of them:

| Line | Meaning | The question behind it |
|---|---|---|
| `PeA` or `PeR` | altitude of the periapsis, or its distance from the center | Will I hit the air? |
| `ApA` or `ApR` | the same for the apoapsis | Was the burn long enough? |
| `PeT`, `ApT` | seconds until the ship is there | When is the next burn? |
| `Ecc` | eccentricity | Is the orbit a circle? |
| `Inc` | inclination | Am I in the right plane? |

The button `DST` changes between distances from the center and altitudes above the surface. If you
forget it, you make an error of 6371 kilometers.

The others are for special moments. `SMa` and `SMi` are half the length and half the width of the
ellipse, `T` is the time for one revolution. `Rad` or `Alt` is where the ship is now, and `Vel` is
its speed. `LAN`, `LPe` and `AgP` are angles that say how the ellipse lies in space. The last four
say in different ways where the ship is on it: `TrA` is the angle from the periapsis, and `MnA` the
angle that grows evenly with the time. `TrL` and `MnL` are the same two, counted from the reference
direction.

## Now, not later

Where do the numbers come from? The instrument takes the position and the velocity of the ship,
relative to the body in the middle, and computes the one orbit that goes through this place with
this velocity. It does this anew for every picture. It has no memory.

Such an orbit is called *osculating*, from the Latin word for kissing. It touches the real path at
the place where the ship is now, with the same direction and the same speed. The ship would follow
it if from now on only this body pulled, as a perfect sphere, and if no engine ran.

As long as this is nearly true, the ellipse stands still. When it moves, you learn something. While
an engine runs, it changes many times in a minute. When the Moon pulls at the ship, it changes
slowly, without any engine. And when nothing seems to happen, but `ApA` gets smaller with every
revolution, you have found the uppermost air (Volume 3).

## A flat picture of space

An orbit is a flat curve, but it lies in a plane that is tilted in space. Two orbits lie in two
planes. A screen is flat too, and so we have to choose from where we look.

![The same two orbits, seen from above the equator and from above the ship's own orbit.](../images/ch11-planes.svg)

The button `PRJ`, for *projection*, chooses one of three planes. We look down on it from above, so
that the plane is the screen:

- the reference plane, which is the ecliptic or the equator,
- the plane of the ship's orbit,
- the plane of the target's orbit.

Only in its own plane does an orbit show its true shape. In every other one it looks narrower. A
circle that is tilted by the angle $i$ becomes an ellipse whose width is $\cos i$ times its length.
How can you tell such a false ellipse from a true one? Look at the body in the middle. For a tilted
circle it is in the center of the ellipse. For a true ellipse it is in a focus.

To look down on a plane, we turn everything until the plane lies flat. For the reference plane there
is nothing to turn, because our coordinates belong to it: x and z are in the plane, and y is up. For
the orbit of a ship, the direction that has to go up is the one at a right angle to the orbit, and
this is the direction of the angular momentum. With our left-handed axes it is
$\mathbf{h} = \mathbf{v} \times \mathbf{r}$ (Volume 1, Chapter 5). So we need a turn that takes
$\mathbf{h}$ to the y axis.

There are many such turns, because afterwards we could still turn the picture on the screen. The
best one is the shortest. It turns around the line in which both planes meet, and this is the line
of nodes. So the nodes stay where they are when you press `PRJ`, and the rest of the picture folds
around them.

The rest is simple. A point has x, y and z after the turn. We draw it at x and z and forget y.

## Whose orbit?

An ellipse needs a body in its focus. Near the Earth there is no doubt. But on the way to the Moon,
whose orbit should the instrument show?

The number after the `G` at the bottom is a help. It is the share of the reference body in the
attraction of all bodies:

$$
G = \frac{m/r^2}{\sum_i m_i/r_i^2}
$$

The strengths are simply added, without their directions. If another body pulls more strongly than
the reference body, the number turns red.

![How much of the attraction comes from whom, on a straight line from the Earth to the Moon.](../images/ch11-shares.svg)

Follow the curves from the left to the right, and you find a surprise. Between 259,000 and 356,000
kilometers, the strongest body is neither the Earth nor the Moon. It is the Sun. Should you now look
at your orbit around the Sun? No. The Sun pulls the ship and the Earth in nearly the same way, so
both fall together, and between them this pull is not noticed. That is why the Moon goes around the
Earth, although the Sun attracts it more than twice as strongly.

So the red number is a warning and not an order. It says: look at who else is here. For the choice
itself we have the rule of Volume 1, Chapter 14, and the button `AR`, for *automatic reference*,
uses it.

## In Orbiter

`Instrument_Orbit` in `MfdOrbit.cpp` has nine buttons. `UpdateDraw` turns the states of ship and
target into the frame that `FRM` has chosen, computes the elements, chooses the scale so that the
largest distance fits on the screen, and draws. The points of an ellipse come from its equation, for
a hyperbola as well, and matrices turn them.

An open orbit has no apoapsis and no period, and the original prints `N/A` for them, *not
available*. The hyperbola ends where the screen ends.

The button `HUD` copies the reference to the head-up display. Then the direction of flight there is
the one relative to the same body. This is important when you arrive at the Moon, because prograde
relative to the Moon and prograde relative to the Earth are not the same direction.

## In Rust

As with the head-up display, what is on the screen is decided by a function without any world around
it. It gets the settings and the facts, and returns a drawing. These are the facts:

```rust
/// What the instrument has to know about the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The name of the reference body.
    pub reference: &'a str,
    /// Its mean radius, in meters.
    pub radius: f64,
    /// Its gravitational parameter.
    pub mu: f64,
    /// The attitude of its equator in the global axes. C++: `RotObliq`.
    pub equator: DQuat,
    /// How much of the attraction comes from it.
    pub share: Share,
    /// The ship, relative to it, in the global axes.
    pub ship: StateVector,
    /// The name of the target, and its state in the same way.
    pub target: Option<(&'a str, StateVector)>,
}

/// The part of a body in the attraction of all bodies. C++: `GetGravityContribution`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    /// From 0 to 1.
    pub part: f64,
    /// Whether no other body has more.
    pub is_largest: bool,
}

impl Share {
    /// The share of a body that attracts with the strength `own`, if these are the
    /// strengths of all bodies. Their directions do not count.
    pub fn new(own: f64, all: impl IntoIterator<Item = f64>) -> Self {
        let [sum, largest] = all.into_iter().fold([0.0; 2], |[sum, most], pull| {
            [sum + pull, f64::max(most, pull)]
        });
        Self {
            part: if sum > 0.0 { own / sum } else { 0.0 },
            is_largest: own >= largest,
        }
    }
}
```

And this is the function, from the title to the list:

```rust
/// Draws the screen. C++: `Instrument_Orbit::UpdateDraw`.
pub fn draw(settings: &Settings, facts: &Facts) -> Sketch {
    let turn = match settings.frame {
        Frame::Ecliptic => DQuat::IDENTITY,
        Frame::Equator => facts.equator.inverse(),
    };
    let seen = |StateVector { position, velocity }| {
        let state = StateVector {
            position: turn * position,
            velocity: turn * velocity,
        };
        (Orbit::from_state(state, facts.mu), state)
    };
    let (own, ship) = seen(facts.ship);
    let target = facts.target.map(|(name, state)| (name, seen(state)));

    let mut sketch = page(&format!("Orbit: {}", facts.reference));
    // The columns from the right side.
    let right = SIDE / CELL.x;
    let mut head = |column: f64, text: &str, ink| {
        sketch.ink = ink;
        write(&mut sketch, [right - column, 0.0], Align::Begin, text);
    };
    let frame = match settings.frame {
        Frame::Ecliptic => "ECL",
        Frame::Equator => "EQU",
    };
    head(15.0, "Frm", WHITE[1]);
    head(11.5, frame, WHITE[0]);
    if settings.show != Show::List {
        let (view, name) = match (settings.view, &target) {
            (View::Frame, _) => (DQuat::IDENTITY, frame),
            (View::Target, Some((_, (_, state)))) => (onto(*state), "TGT"),
            (View::Ship | View::Target, _) => (onto(ship), "SHP"),
        };
        head(7.0, "Prj", WHITE[1]);
        head(3.5, name, WHITE[0]);
        let other = target.iter().map(|(_, (orbit, state))| (orbit, *state));
        let chart = Chart::new(view, [(&own, ship)].into_iter().chain(other));
        chart.body(&mut sketch, facts.radius, WHITE[1]);
        chart.orbit(&mut sketch, &own, ship, GREEN[0]);
        if let Some((_, (orbit, state))) = &target {
            chart.orbit(&mut sketch, orbit, *state, YELLOW[0]);
        }
    }
    let Share { part, is_largest } = facts.share;
    sketch.ink = if is_largest { GREEN[0] } else { RED[0] };
    let row = SIDE / CELL.y - 1.5;
    let share = format!("G {part:.2}");
    write(&mut sketch, [right / 2.0, row], Align::Middle, &share);

    if settings.show != Show::Drawing {
        let below = match settings.from {
            From::Center => 0.0,
            From::Surface => facts.radius,
        };
        let mut list = |title: &str, orbit: &Orbit, state, column, ink| {
            sketch.ink = ink;
            let rows = (0..).map(|row| 1.5 + f64::from(row));
            let lines = lines(orbit, state, below, settings.from);
            for (line, row) in [title.to_owned()].into_iter().chain(lines).zip(rows) {
                write(&mut sketch, [column, row], Align::Begin, &line);
            }
        };
        list("--OSC.EL.--", &own, ship, 0.5, GREEN[0]);
        if let Some((name, (orbit, state))) = &target {
            let title = format!("{name:-^11.11}");
            list(&title, orbit, *state, right - 11.5, YELLOW[0]);
        }
    }
    sketch
}
```

The look at another plane is a value of type `DQuat`, a turn as in Chapter 1. For the reference
plane it is `IDENTITY`, the turn that does nothing. For an orbit it comes from the function `onto`.
The library `glam` has the shortest turn between two directions already, so there is not much left:

```rust
/// A map of the space around a body, which is in the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
    /// Turns the axes of the orbits into those of the map: x to the right, z up, and y
    /// toward the pilot.
    pub view: DQuat,
    /// Units of the screen for a meter.
    pub scale: f64,
}

/// The largest distance that is on the screen, from its middle.
pub(super) const RADIUS: f64 = SIDE * 4.0 / 9.0;

impl Chart {
    /// A map on which all these orbits have room.
    pub fn new<'a>(
        view: DQuat,
        orbits: impl IntoIterator<Item = (&'a Orbit, StateVector)>,
    ) -> Self {
        let farthest = orbits
            .into_iter()
            .map(|(orbit, state)| {
                // An open orbit goes to infinity. The part around the periapsis is enough.
                let near = 2.0 * orbit.periapsis_distance();
                let far = orbit.apoapsis_distance();
                far.unwrap_or(near.max(state.position.length()))
            })
            .fold(0.0, f64::max);
        Self {
            view,
            scale: RADIUS / farthest,
        }
    }

    /// The place on the screen.
    pub fn place(&self, point: DVec3) -> DVec2 {
        let seen = self.view * point * self.scale;
        DVec2::new(seen.x, -seen.z) + SIDE / 2.0
    }

    /// The line from the middle of the screen to its edge, in the direction of a point.
    pub fn ray(&self, point: DVec3) -> [DVec2; 2] {
        let center = DVec2::splat(SIDE / 2.0);
        let direction = (self.place(point) - center).normalize_or_zero();
        [center, center + RADIUS * direction]
    }
}

/// Turns an orbit into the plane of the screen, around the line in which both planes meet.
/// C++: `IRotMatrix`.
pub fn onto(state: StateVector) -> DQuat {
    let normal = state.angular_momentum().try_normalize();
    normal.map_or(DQuat::IDENTITY, |normal| {
        DQuat::from_rotation_arc(normal, DVec3::Y)
    })
}
```

The type `Chart` will also draw the orbits of the next chapters. For the path itself we ask the
orbit for its place at 97 angles:

```rust
impl Chart {
    /// Draws the orbit itself.
    pub fn path(&self, sketch: &mut Sketch, orbit: &Orbit) {
        sketch.line(self.points(orbit));
    }

    /// Draws an orbit on which nobody flies yet.
    pub fn dashed_path(&self, sketch: &mut Sketch, orbit: &Orbit) {
        sketch.dashed(self.points(orbit), 4.0);
    }

    /// The points of an orbit on the screen. C++: `UpdateEllipse`, `UpdateHyperbola`.
    fn points(&self, orbit: &Orbit) -> impl Iterator<Item = DVec2> {
        const POINTS: i32 = 96;
        let steps = (0..=POINTS).map(|step| f64::from(step) / f64::from(POINTS));
        let e = orbit.elements.eccentricity;
        let farthest = orbit.apoapsis_distance();
        let fits = farthest.is_some_and(|distance| distance <= self.limit());
        // From one edge of the screen to the other, if the orbit leaves it.
        let edge = (orbit.semi_latus_rectum / self.limit() - 1.0) / e;
        let end = edge.clamp(-1.0, 1.0).acos();
        steps.map(move |part| {
            let angle = if fits {
                // Equal steps of the eccentric anomaly are close together where the
                // curve is sharp.
                true_from_eccentric((part - 0.5) * TAU, e)
            } else {
                (2.0 * part - 1.0) * end
            };
            self.place(orbit.state_at_true_anomaly(angle).position)
        })
    }

    /// Farther away nothing is on the screen, in meters.
    fn limit(&self) -> f64 {
        0.75 * SIDE / self.scale
    }

    /// The place on an orbit at an angle from the periapsis, but not outside of the screen.
    fn on(&self, orbit: &Orbit, angle: f64) -> DVec2 {
        let radius = orbit.radius(angle);
        let point = orbit.state_at_true_anomaly(angle).position;
        self.place(if (0.0..self.limit()).contains(&radius) {
            point
        } else {
            // On an open orbit there are directions without a place. There the radius is
            // negative.
            point * (self.limit() / radius)
        })
    }
}
```

Why the *eccentric* anomaly for an ellipse? With equal steps of the true anomaly, the points would
be close together near the periapsis and far apart at the other end. With equal steps of the
eccentric anomaly they lie as if on a circle that was pressed flat. There they are closest where the
curve is sharpest.

The list is a table of names and values. A value that does not exist is a `None`, and only at the
end does it become the text ` N/A`:

```rust
/// The eighteen numbers. C++: `Instrument_Orbit::DisplayElements`.
fn lines(orbit: &Orbit, now: StateVector, below: f64, from: From) -> [String; 18] {
    let Orbit { elements, .. } = orbit;
    let [low, high, here] = match from {
        From::Center => ["PeR", "ApR", "Rad"],
        From::Surface => ["PeA", "ApA", "Alt"],
    };
    let e = elements.eccentricity;
    let half_width = elements.semi_major_axis.abs() * (1.0 - e * e).abs().sqrt();
    let anomaly = orbit.true_anomaly_at(0.0);
    let mean = orbit.mean_anomaly_at(0.0);
    // An open orbit goes through its mean anomaly only once.
    let mean_degrees = if orbit.is_closed() {
        angle(mean)
    } else {
        signed(Reading(mean.to_degrees())) + "°"
    };
    let far = orbit.apoapsis_distance().map(|distance| distance - below);
    let longitude = orbit.is_closed().then(|| angle(elements.periapsis + mean));
    let number = |value: Option<f64>| value.map(|value| signed(Reading(value)));
    let or_not = |text: Option<String>| text.unwrap_or_else(|| " N/A".to_owned());
    [
        ("SMa", or_not(length(elements.semi_major_axis))),
        ("SMi", or_not(length(half_width))),
        (low, or_not(length(orbit.periapsis_distance() - below))),
        (high, or_not(far.and_then(length))),
        (here, or_not(length(now.position.length() - below))),
        ("Ecc", eccentricity(e)),
        ("T  ", or_not(number(orbit.period()))),
        ("PeT", or_not(number(Some(orbit.time_to_periapsis(0.0))))),
        ("ApT", or_not(number(orbit.time_to_apoapsis(0.0)))),
        ("Vel", or_not(number(Some(now.velocity.length())))),
        ("Inc", angle(elements.inclination)),
        ("LAN", angle(elements.node)),
        ("LPe", angle(elements.periapsis)),
        ("AgP", angle(elements.periapsis - elements.node)),
        ("TrA", angle(anomaly)),
        ("TrL", angle(elements.periapsis + anomaly)),
        ("MnA", mean_degrees),
        ("MnL", or_not(longitude)),
    ]
    .map(|(name, value)| name.to_owned() + &value)
}

/// A distance, if it still means something.
fn length(distance: f64) -> Option<String> {
    let is_near = distance.abs() < 1e5 * ASTRONOMICAL_UNIT;
    is_near.then(|| signed(Distance(distance)))
}

/// Between 0 and 360 degrees.
fn angle(radians: f64) -> String {
    format!("{:7.2}°", radians.rem_euclid(TAU).to_degrees())
}

fn eccentricity(e: f64) -> String {
    match e {
        ..1e2 => format!(" {e:.4}"),
        ..1e3 => format!(" {e:.3}"),
        ..1e4 => format!(" {e:.2}"),
        ..1e5 => format!(" {e:.1}"),
        _ => format!(" {e:.3e}"),
    }
}
```

**The mode** in `orbiter-sim` connects this with the world. It has three fields: the settings, a
reference and a target. The method `facts` looks up what the drawing needs:

```rust
/// The Orbit MFD. C++: `Instrument_Orbit`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OrbitMode {
    settings: Settings,
    /// The body that the pilot has chosen, or none for the one around which the ship flies.
    // DIVERGES: the original keeps the body of the first moment until somebody presses
    // `AR`.
    reference: Option<Entity>,
    target: Option<Entity>,
}

impl OrbitMode {
    fn reference(&self, cockpit: Cockpit) -> Option<Entity> {
        self.reference.or_else(|| cockpit.center(cockpit.ship))
    }

    /// Looks up everything that the drawing needs.
    fn facts<'w>(&self, cockpit: Cockpit<'w>) -> Option<Facts<'w>> {
        let reference = self.reference(cockpit)?;
        let Rotation(spin) = cockpit.world.get(reference)?;
        let target = self.target.and_then(|target| {
            let state = cockpit.motion(target, reference)?;
            Some((cockpit.name(target), state))
        });
        Some(Facts {
            reference: cockpit.name(reference),
            radius: cockpit.radius(reference)?,
            mu: cockpit.mu(reference)?,
            equator: spin.equator_at(cockpit.clock().date()).rotation(),
            share: share(cockpit, reference),
            ship: cockpit.motion(cockpit.ship, reference)?,
            target,
        })
    }
}

/// The part of a body in the attraction of all bodies at the ship.
/// C++: `PlanetarySystem::GetGravityContribution`.
fn share(cockpit: Cockpit, reference: Entity) -> Share {
    let pull = |body: Entity| {
        let mass = cockpit.mass(body)?;
        let away = cockpit.motion(body, cockpit.ship)?.position;
        Some(mass / away.length_squared())
    };
    let sky = cockpit.world.get_resource::<Sky>();
    let bodies = sky.map_or(&[][..], Sky::entities).iter().copied();
    Share::new(pull(reference).unwrap_or(0.0), bodies.filter_map(pull))
}
```

Every step can fail. The ship may be alone in the world, or the chosen body may be gone. The `?`
after each step ends the method with `None`, and then the screen says `no data`. A target that has
disappeared is no failure. It is just not drawn.

> [!NOTE]
> **Different from the original.** There the instrument keeps the reference that it had at the
> beginning, until you press `AR`. If you fly to the Moon and forget it, you look at an orbit around
> the Earth with a red number. Here the reference changes by itself, as long as you have not chosen
> one with `REF`. `AR` goes back to this.

The buttons are one `match`, and four of its arms take a setting to its next value:

```rust
impl Instrument for OrbitMode {
    fn about(&self) -> About {
        About {
            name: "Orbit",
            kind: "Orbit",
            key: 'O',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 9] = [
            Button::new("REF", 'R', ["Orbit reference", ""]),
            Button::new("AR", 'A', ["Auto reference", ""]),
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("NT", 'N', ["Unselect target", ""]),
            Button::new("MOD", 'M', ["Display mode", ""]),
            Button::new("FRM", 'F', ["Reference frame", "ECL/EQU"]),
            Button::new("PRJ", 'P', ["Projection plane", ""]),
            Button::new("DST", 'D', ["Distance display", "Radius/Altitude"]),
            Button::new("HUD", 'H', ["Copy data to HUD", ""]),
        ];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        match self.facts(cockpit) {
            Some(facts) => draw(&self.settings, &facts),
            None => nothing("Orbit"),
        }
    }

    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let cockpit = Cockpit { world, ship };
        let settings = &mut self.settings;
        match key {
            'R' => return Answer::Ask("REFERENCE", cockpit.bodies()),
            'A' => self.reference = None,
            'T' => {
                let reference = self.reference(cockpit);
                let targets = reference.map(|center| cockpit.around(center));
                return Answer::Ask("TARGET", targets.unwrap_or_default());
            }
            'N' => {
                self.target = None;
                if settings.view == View::Target {
                    settings.view = View::Frame;
                }
            }
            'M' => {
                settings.show = match settings.show {
                    Show::Both => Show::List,
                    Show::List => Show::Drawing,
                    Show::Drawing => Show::Both,
                }
            }
            'F' => {
                settings.frame = match settings.frame {
                    Frame::Ecliptic => Frame::Equator,
                    Frame::Equator => Frame::Ecliptic,
                }
            }
            'P' => {
                settings.view = match settings.view {
                    View::Frame => View::Ship,
                    View::Ship if self.target.is_some() => View::Target,
                    View::Ship | View::Target => View::Frame,
                }
            }
            'D' => {
                settings.from = match settings.from {
                    From::Center => From::Surface,
                    From::Surface => From::Center,
                }
            }
            'H' => {
                let reference = self.reference;
                world.resource_mut::<HeadUp>().show_orbit(reference);
            }
            _ => return Answer::Ignored,
        }
        Answer::Done
    }

    fn choose(&mut self, key: char, choice: Entity) {
        match key {
            'R' => {
                self.reference = Some(choice);
                self.target = self.target.filter(|target| *target != choice);
            }
            _ => self.target = Some(choice),
        }
    }

    /// C++: `Instrument_Orbit::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        let word = |key| notes.get(key).unwrap_or_default().to_ascii_lowercase();
        self.reference = notes.get("REF").and_then(find);
        let target = notes.get("TARGET").and_then(find);
        self.target = target.filter(|target| Some(*target) != self.reference);
        self.settings = Settings {
            frame: match &*word("FRAME") {
                "equator" => Frame::Equator,
                _ => Frame::Ecliptic,
            },
            view: match &*word("PROJ") {
                "ship" => View::Ship,
                "target" if self.target.is_some() => View::Target,
                _ => View::Frame,
            },
            from: match notes.get("ALT") {
                Some(_) => From::Surface,
                None => From::Center,
            },
            ..self.settings
        };
    }

    fn write(&self, notes: &mut Notes, name: &dyn Fn(Entity) -> String) {
        let Settings {
            frame, view, from, ..
        } = self.settings;
        let view = match view {
            View::Frame => "Frame",
            View::Ship => "Ship",
            View::Target => "Target",
        };
        let frame = match frame {
            Frame::Ecliptic => "Ecliptic",
            Frame::Equator => "Equator",
        };
        notes.set("PROJ", view);
        notes.set("FRAME", frame);
        notes.put("ALT", (from == From::Surface).then_some(""));
        notes.put("REF", self.reference.map(name));
        notes.put("TARGET", self.target.map(name));
    }
}
```

`REF` and `TGT` return early. They answer with a question, and the display from the last chapter
shows the list. A key that this mode does not know is `Ignored`. The functions `read` and `write`
translate the settings from the words of a scenario and back. As targets you get everything that
moves around the same body, with the nearest first.

## At work

The scenario `to-the-station.scn` is the beginning of a journey that will take three chapters. A
ShuttlePB is in an orbit 300 kilometers high, and the Space Station is higher and ahead:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/to-the-station.scn
```

![A screenshot of the program: the cockpit of the ShuttlePB with the Orbit MFD on the left. The station is the yellow orbit.](../images/screens/ch11-cockpit.png)

Try the buttons. Look at the station's orbit with `PRJ`, and at its numbers with `MOD`. Then hold
the main engine key and watch the green ellipse.

Without a window we can do the same. The program `ch11_orbit_mfd` loads the scenario of Chapter 7,
presses `MOD` once, and prints the words of the display at their places:

```text
Orbit: Earth         Frm EQU

--OSC.EL.--              ----Mir----
SMa 8.371M               SMa 8.371M
SMi 8.371M               SMi 8.371M
PeA 2.000M               PeA 2.000M
ApA 2.000M               ApA 2.000M
Alt 2.000M               Alt 2.000M
Ecc 0.0000               Ecc 0.0000
T   7.622k               T   7.622k
PeT 6.111k               PeT 6.111k
ApT 2.300k               ApT 2.300k
Vel 6.900k               Vel 6.900k
Inc  23.44°              Inc  23.44°
LAN   0.00°              LAN   0.00°
LPe   0.00°              LPe   0.00°
AgP   0.00°              AgP   0.00°
TrA  71.38°              TrA  71.38°
TrL  71.38°              TrL  71.38°
MnA  71.38°              MnA  71.38°
MnL  71.38°    G 1.00    MnL  71.38°
```

The ship and Mir are 200 meters apart, and with four digits their orbits are the same. This
instrument shows orbits. It does not show neighbors. For the last kilometers a pilot needs another
one (Chapter 14).

Now the main engine burns for half a minute, in the direction of flight:

```text
main engine on
time       SMa     PeA     ApA     Alt     Ecc     Vel
 0 s    8.371M  2.000M  2.000M  2.000M  0.0000  6.900k
 5 s    8.676M  2.000M  2.609M  2.000M  0.0351  7.021k
10 s    9.010M  2.000M  3.278M  2.000M  0.0709  7.141k
15 s    9.379M  2.000M  4.016M  2.000M  0.1075  7.262k
20 s    9.787M  2.000M  4.832M  2.000M  0.1447  7.383k
25 s    10.24M  2.000M  5.740M  2.000M  0.1826  7.504k
30 s    10.75M  2.000M  6.756M  2.000M  0.2212  7.626k
```

Compare `PeA`, `ApA` and `Alt`. The ship is at an altitude of 2000 kilometers before the burn and
after it, because half a minute is short. The periapsis is there, too. But the apoapsis moves up,
more than 100 kilometers per second of burning. The place where you push stays, and the opposite
side of the orbit moves. This is the rule of Chapter 7, and here you see it happen.

The last flight has no engine at all. A ship falls away from the Earth, up to the distance of the
Moon, but the Moon is somewhere else. For six days, only gravity works:

```text
no engine
day        Rad     SMa     PeR     ApR     Ecc     Inc  G
  0     6.600M  200.0M  6.600M  393.4M  0.9670   5.00°  1.00
  1     201.1M  199.8M  6.634M  393.0M  0.9668   5.00°  0.63
  2     292.3M  199.6M  6.703M  392.5M  0.9664   4.98°  0.44 red
  3     348.3M  199.5M  6.750M  392.3M  0.9662   4.95°  0.36 red
  4     380.3M  199.5M  6.772M  392.3M  0.9661   4.92°  0.32 red
  5     392.2M  199.6M  6.779M  392.3M  0.9660   4.89°  0.31 red
  6     385.3M  199.5M  6.779M  392.3M  0.9660   4.86°  0.31 red
```

If there were only the Earth, all columns except `Rad` would always have the same numbers. But the
Sun and the Moon pull a little, and so the ellipse changes from day to day. The periapsis is 179
kilometers higher after six days. If you had planned to come back to the air of the Earth at this
point, you would miss it. `Inc` changes, too, by 0.14 degrees.

And look at `G`. It is red from the second day on, down to 0.31. Nevertheless the ellipse around the
Earth is a good description of this flight during all six days.

## How we know

**The elements** are those of Volume 1, and there they are compared with the original's own code,
with 13 digits.

**The shape.** A test draws an orbit in its own plane, measures the distances of all points of the
drawing from the middle, and compares the smallest and the largest with the periapsis and the
apoapsis. It also turns the direction of the node and asks whether it has stayed where it was.

**The list.** A test writes the numbers for a circle 400 kilometers high, and for the same ship with
one and a half times the speed. The second one is a hyperbola, and it must have `N/A` in the right
lines.

**The frame.** The orbits in `to-the-station.scn` are written in the ecliptic, because this is the
way of all scenarios. They were computed from other numbers, relative to the equator: an inclination
of 51.10 degrees for the ship and of 51.64 for the station. When the display shows these numbers
with `FRM` at `EQU`, everything between the file and the screen has worked, and also the tilted axis
of the Earth. You can check it in the screenshot.

## What it leaves out

- The real path. An ellipse is honest only near the present. The original draws a path under all
  forces in another mode, for flights to the Moon (Chapter 17).
- Typing a name. You choose from a list.
- Saving the settings with a flight. `write` is ready for it, but nobody calls it before Volume 4
  (Chapter 6).
- Forgotten targets. If you change to another ship, your target stays the same, even if it is the
  ship in which you now sit. Then the display shows one orbit twice.

## Summary

- The Orbit MFD computes the osculating orbit from position and velocity, anew for every picture. It
  says where you will be if nothing disturbs you.
- Read `PeA` and `ApA` first, then `PeT` and `ApT`. Mind whether the display counts from the center
  or from the surface.
- Only in its own plane does an orbit show its true shape. The shortest turn from one plane to
  another leaves the line of nodes in place.
- `G` is the share of the reference body in all attraction. Red means that another body pulls more.
  It does not mean that the reference is wrong.
- The drawing is a function of settings and facts, and the mode in the simulation only looks up the
  facts.

## Exercises

1. The ship is in a circular orbit 2000 kilometers high. What do `PeA` and `ApA` show after a push
   of 100 m/s forward? After 726 m/s forward, and after 726 m/s backward? Compare with the table of
   the burn. *Hint: `Orbit::from_state`.*
2. A circular orbit is tilted by 51.6 degrees. How much narrower does it look with `PRJ` at the
   equator? At what tilt is it half as wide as long, and what do you see at 90 degrees?
3. At what distance from the Earth do the Earth and the Sun pull a ship with the same strength? *Hint:
   near the Earth, the distance to the Sun is always about the same.*
4. A ship passes its periapsis, 2000 kilometers high, with 1.5 times the speed of a circular orbit.
   What does `PeT` show half an hour before and half an hour after? How fast will the ship be far
   away? *Hint: far away, only the kinetic energy is left.*
5. In the table of the six days, the Sun pulls more than twice as strongly as the Earth. Why does
   the ellipse hardly change? Compute how differently the Sun pulls the ship and the Earth, and
   compare this with the pull of the Earth.
