# Chapter 23 · Capstone: An Orrery You Can Trust

An orrery is a machine with brass planets on arms. Turn the crank, and they move at the right
relative speeds. The name comes from the Earl of Orrery, for whom one was built at the beginning of
the eighteenth century, and such machines became a fashion. People turned the crank forward to see
the next eclipse and back to see the sky of their birthday.

This last chapter of the volume builds one from everything that we have: the real positions, a clock
that runs forward and jumps back, light and shadow, and a camera that flies from Mercury to Neptune.
Then we do what a maker of instruments does at the end. We check it against the sky.

**In this chapter you will learn:**

- how to put the parts of this volume together into a program that people can use
- how to show things that are too small to see, without lying
- how to give a button, a key and a command line one and the same meaning
- how to test a simulator with events that everyone can look up
- what the rest of the error tells you, if you ask it

## There is nothing to see

Suppose that you build a true model, and the Sun is a ball of ten centimeters, a grapefruit. How
large are the planets, and where do they stand?

```text
A model with a Sun of 10 cm     size, mm   distance, m
Mercury                              0.4             5
Earth                                0.9            11
Jupiter                             10.0            57
Neptune                              3.5           321
```

The Earth is a grain of sand eleven meters away. Neptune is a peppercorn in the next street, 321
meters from the grapefruit. Between them there is nothing. No picture in any book has ever shown the
solar system in its true proportions, because on such a page you would see one dot.

So every picture lies, and the question is only whether it says so. Brass orreries make the planets
a thousand times too large. We leave them as they are and add things that do not look like planets:

- a small **ring** with a name says "it is here", and not "it is this large",
- a **line** shows the orbit, and it is a line, not a wire in the sky.

When you come close enough, the ring disappears, and a true globe is in its place.

![The solar system in the simulator, from ten astronomical units away. Except for the stars, everything that you see here is a mark.](../images/screens/ch23-orrery.png)

### Which way does it go?

A line does not tell in which direction the planet moves. A drawing can use an arrow or a dark
piece:

![The outer planets at J2000 seen from the north. The dark lines are the last sixth of their way, and the red points the places closest to the Sun. The orbits are to scale, the planets are not.](../images/ch23-outer-planets.svg)

The simulator does something similar. The orbit is brightest where the planet has just been, and it
gets fainter along the way back. The planet pulls a trail behind it, all the way around:

```rust
/// The number of pieces of an orbit.
const PIECES: i32 = 256;

/// The angles from a body to the corners of its orbit, from half a revolution behind it to
/// half a revolution ahead. Close to the body, where the camera may be, they are dense.
fn corners() -> impl Iterator<Item = f64> {
    (-PIECES / 2..=PIECES / 2).map(|corner| {
        let part = f64::from(corner) / f64::from(PIECES / 2);
        part.powi(3) * PI
    })
}

/// Something that goes around something else.
#[derive(QueryData)]
struct InOrbit {
    entity: Entity,
    state: &'static State,
    orbits: &'static Orbits,
    mass: Option<&'static Mass>,
    is_ship: Has<Ship>,
}

/// Draws the ellipse on which every body would go on, if there were only the one in the
/// middle.
fn draw_orbits(
    eye: Res<Eye>,
    observer: Option<Res<Observer>>,
    orbiting: Query<InOrbit, Without<Landed>>,
    centers: Query<(&State, &Mass, Has<Orbits>)>,
    mut lines: Gizmos<Thin>,
) {
    // The own orbit goes right through the eyes of a pilot.
    let own = observer.and_then(|observer| observer.cockpit());
    for body in orbiting.iter().filter(|body| own != Some(body.entity)) {
        let Ok((center, center_mass, is_planet)) = centers.get(body.orbits.0) else {
            continue;
        };
        let around = StateVector::from(*body.state) - StateVector::from(*center);
        // Both bodies pull: a moon is not much lighter than its planet.
        let mass = center_mass.0 + body.mass.map_or(0.0, |mass| mass.0);
        let orbit = Orbit::from_state(around, GRAVITATIONAL_CONSTANT * mass);
        if !orbit.is_closed() {
            continue;
        }
        // The moons of a planet that is far away would be a spot of ink.
        let size = around.position.length() / center.position.distance(eye.0);
        let visible = if is_planet {
            ((size - 0.02) / 0.05).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if visible == 0.0 {
            continue;
        }
        let color = match (body.is_ship, is_planet) {
            (true, _) => Srgba::rgb(0.45, 0.85, 0.5),
            (false, true) => Srgba::rgb(0.65, 0.65, 0.7),
            (false, false) => Srgba::rgb(0.4, 0.6, 0.95),
        };
        let here = orbit.true_anomaly_at(0.0);
        lines.linestrip_gradient(corners().map(|angle| {
            let place = orbit.state_at_true_anomaly(here + angle).position;
            // Bright behind the body and faint ahead of it: so one sees where it is going.
            let behind = if angle <= 0.0 {
                angle / TAU + 1.0
            } else {
                angle / TAU
            };
            let alpha = visible * (0.1 + 0.7 * behind.powi(2));
            (
                frame::relative(center.position + place, eye.0),
                color.with_alpha(alpha as f32),
            )
        }));
    }
}
```

This is Chapter 7 in one screen. Every frame, the program takes the position and velocity of a body,
computes the six numbers of its orbit, and draws the ellipse. It is the orbit on which the body *would*
go on if all other bodies disappeared at this moment. For a planet, the line hardly changes in a
lifetime. For our Moon you can watch it breathe, because the Sun pulls, too (Chapter 14).

The corners of the line are not evenly spaced. Near the body, where the camera may be, they are
close together, and on the far side they are not. The moons of a distant planet are left out,
because their orbits would lie on top of each other as one bright spot.

## An eclipse is a strict judge

How does one test an orrery? Our tests check many single things: a day has the right length, a
planet is where JPL says, a vertical is a right angle away from the horizon. But a program can have
only right parts and still be wrong, if two of them disagree about which way is left.

We need something in which *everything* takes part. Nature offers it every eighteen months on
average, somewhere on the Earth: a total eclipse of the Sun. On August 12, 2026, the shadow of the
Moon crossed Greenland, Iceland and Spain. Where it was at a given moment depends on

- the place of the Earth around the Sun (Chapter 11),
- the place of the Moon around the Earth (Chapter 12),
- the angle by which the Earth has turned, the direction of its axis and its precession (Chapter
  13),
- three kinds of time (Chapter 3),
- the sizes of the Sun and the Moon (Chapter 21),
- and in our picture the camera, the mesh and the map (Chapters 20 to 22).

The shadow was about 130 kilometers wide and ran over the ground with a kilometer per second, like a
rifle bullet. A mistake of two minutes would move it by its own width. One wrong sign would put it
on another continent.

To find it, we draw a line through the centers of the Sun and the Moon, and ask where it meets the
ball of the Earth:

```rust
/// The dark part of the Moon's shadow, where the Sun is covered entirely.
struct Shadow {
    /// Its middle on the ground.
    place: Place,
    /// Its width in meters, measured across.
    wide: f64,
    /// Its length on the ground, because it falls at an angle.
    long: f64,
}

/// The place where the line through the Sun and the Moon meets the ball of the Earth.
fn shadow(sky: &Sky, date: f64, light: Light) -> Option<Shadow> {
    let [sun, moon] = ["Sun", "Moon"].map(|name| sky.ball(name, date, light));
    let earth = sky.body("Earth");
    let away = (moon.position - sun.position).normalize();
    let middle = -moon.position.dot(away);
    let beside = (moon.position + away * middle).length_squared();
    if beside >= earth.radius.powi(2) {
        return None;
    }
    let way = middle - (earth.radius.powi(2) - beside).sqrt();
    let ground = moon.position + away * way;
    // The shadow gets narrower behind the Moon, because the Sun is larger.
    let narrower = (sun.radius - moon.radius) / sun.position.distance(moon.position);
    let wide = 2.0 * (moon.radius - way * narrower);
    Some(Shadow {
        place: (earth.spin.attitude_at(date).inverse() * ground).into(),
        wide,
        long: wide / -away.dot(ground.normalize()),
    })
}
```

The program for this chapter also looks at two events of a different kind. On June 6, 2012, Venus
passed in front of the Sun, which it does twice in a century or not at all. And on December 21,
2020, Jupiter and Saturn were so close to each other in the sky that some people saw them as one
star.

## In Orbiter

The original has no orrery. It always begins with a ship, and the camera goes where the ship is.
What it does have is a map of the planets inside an instrument, a mode for names and lines in the
sky on the key `F9`, and a window that jumps to another date. And it has eclipses: there is a folder
with scenarios for them. The one for April 8, 2005, lets you stand in the shadow.

We take the two boxes of text in the upper corners from the file `MenuInfoBar.cpp`: on the left what
the camera looks at, from how far and with which field of view, and on the right the date and the
speed of the clock. The list of bodies and the bar at the bottom are ours.

## In Rust

### The program

Here is the whole program, without Bevy itself. After all the chapters it is surprisingly short:

```rust
/// Everything except Bevy itself.
fn program(app: &mut App) {
    app.add_plugins(SimulationPlugin { start: MJD_J2000 })
        .add_plugins(ScriptPlugin::default())
        .add_plugins((ViewPlugin, camera::plugin))
        .add_plugins((
            (stage::plugin, gauge::plugin),
            control::plugin,
            (desk::plugin, questions::plugin),
            films::plugin,
            pictures::plugin,
            sounds::plugin,
            panel::plugin,
            joystick::plugin,
            scripts::plugin,
            launchpad::plugin,
            first_light::plugin,
        ));
    #[cfg(feature = "screenshots")]
    if offscreen::is_wanted() {
        app.add_plugins(offscreen::plugin);
    }
}
```

It is a list of plugins. `SimulationPlugin` is Part IV of this volume, `ViewPlugin` and the camera
are Chapters 20 to 22, and `control` and `panel` belong to this chapter. The others came later: the
Launchpad, the joystick and the stages between them are in Volume 4, Chapter 6. (The lines about
`screenshots` are for the pictures in this book, and the option `--bare` leaves out all text for
them.)

Before that, `main` reads the command line and loads a world:

```rust
/// Reads the scenario of the command line, or the solar system without ships.
fn load(
    world: &World,
    folder: &Path,
    start: &Start,
) -> Result<(Loaded, String), LoadError> {
    let orbiter = extensions::installation(world, folder);
    let flights = world.resource::<Flights>().installation();
    let settings = &world.resource::<Choices>().now;
    let choice = Choice::named(start.scenario.as_deref(), &orbiter, flights.as_ref());
    let file = choice.read(&orbiter, flights.as_ref())?;
    let mut loaded = stage::load(&orbiter, flights.as_ref(), file, settings)?;
    loaded.scenario.date = start.date.or(loaded.scenario.date);
    Ok((loaded, choice.name().to_owned()))
}
```

It reads a scenario, or takes an empty one if nobody has named one. This is a nice property of
Chapter 19: a solar system without ships is only a scenario with nothing in it.

### One wish, many hands

There are many ways to stop the time. You can press `Ctrl`+`P`. You can click the button with the
two bars. You can start with `--paused`. In a grown program, each of these often has its own piece
of code, and after a year they differ.

We give the wish a type:

```rust
/// Something that people can ask for. A button carries its wish as a component.
#[derive(Component, Clone, Debug, PartialEq)]
pub(crate) enum Wish {
    /// The next slower power of ten. C++: `Orbiter::DecWarpFactor`.
    SlowDown,
    /// The next faster one. C++: `Orbiter::IncWarpFactor`.
    SpeedUp,
    /// Stops the time, or lets it go on. C++: `Orbiter::TogglePause`.
    Pause,
    /// To this moment of the real world.
    Now,
    /// To another date.
    Later(Span),
    /// Shows something, or hides it.
    Toggle(Layer),
    /// Travels to a body.
    Visit(Entity),
    /// Something for the ship of the pilot.
    Ship(Order),
    /// Saves the flight. C++: `Orbiter::Quicksave`.
    Save,
    /// Ends the flight. C++: `Orbiter::CloseSession`.
    Leave,
    /// Something that needs more words than fit on a button (Volume 4).
    Work(Work),
}

/// A step in the calendar, forward or back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Span {
    Months(i32),
    Hours(i32),
}

/// The things that can be hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
    Orbits,
    Names,
    Sky,
    Places,
    Forces,
    Axes,
}
```

The last four came later: an `Order` for the ship in Volume 2, and `Save`, `Leave` and `Work` in
Volume 4. And there is one function that fulfills wishes:

```rust
/// Whether the time stands still. C++: `Orbiter::bRunning`, the other way round.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Paused(pub(crate) bool);

/// Does what somebody asks for.
pub(crate) fn grant(world: &mut World, wish: Wish) {
    match wish {
        // As in the original, the speed cannot be changed while the time stands still.
        // During a film it is that of the recording.
        Wish::SlowDown | Wish::SpeedUp
            if world.resource::<Paused>().0 || decides_warp(world) => {}
        Wish::SlowDown => world.resource_mut::<Clock>().slow_down(),
        Wish::SpeedUp => world.resource_mut::<Clock>().speed_up(),
        Wish::Pause => {
            let mut paused = world.resource_mut::<Paused>();
            paused.0 = !paused.0;
        }
        Wish::Now => jump_to(world, now()),
        Wish::Later(span) => {
            let date = world.resource::<Clock>().date();
            jump_to(world, later(date, span));
        }
        Wish::Toggle(layer) => {
            let mut shown = world.resource_mut::<Shown>();
            let layer = layer.of(&mut shown);
            *layer = !*layer;
        }
        Wish::Visit(body) => {
            let now = *world.resource::<CurrentView>();
            world.resource_mut::<Observer>().travel_to(body, &now);
        }
        Wish::Ship(order) => obey(world, order),
        Wish::Save => save(world),
        Wish::Leave => stage::leave(world),
        Wish::Work(work) => work::carry_out(world, work),
    }
}

/// A date after a step in the calendar. Months and hours are those of a clock on the
/// wall, in UTC, but the dates here are in terrestrial time.
fn later(date: f64, span: Span) -> f64 {
    let utc = tt_to_utc(date);
    utc_to_tt(match span {
        Span::Hours(hours) => utc + f64::from(hours) / 24.0,
        // `Date` has no fractions of a second, so only the whole days go through it.
        Span::Months(months) => {
            Date::from_mjd(utc.floor()).plus_months(months).mjd() + utc.fract()
        }
    })
}

impl Layer {
    fn of(self, shown: &mut Shown) -> &mut bool {
        match self {
            Self::Orbits => &mut shown.orbits,
            Self::Names => &mut shown.names,
            Self::Sky => &mut shown.sky,
            Self::Places => &mut shown.places,
            Self::Forces => &mut shown.forces,
            Self::Axes => &mut shown.axes,
        }
    }
}
```

A key makes a wish, and a button carries one with it. `Wish` is a component, so a button is an
entity with a text, a box and a wish. When somebody clicks, one observer takes care of all of them:

```rust
/// A panel at a place in the window.
fn panel(place: Node) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        padding: UiRect::axes(px(8), px(4)),
        ..place
    };
    (Panel, Overlay, node, BackgroundColor(BOX))
}

fn text(text: impl Into<String>) -> impl Bundle {
    let font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    (
        Text::new(text),
        font,
        TextColor(TEXT),
        TextLayout::no_wrap(),
    )
}

/// A button that asks for something when somebody clicks it.
fn button(name: &str, wish: Wish) -> impl Bundle {
    let node = Node {
        padding: UiRect::axes(px(6), px(2)),
        border_radius: BorderRadius::all(px(3)),
        ..default()
    };
    (
        Button,
        wish,
        Hovered::default(),
        node,
        BackgroundColor(Color::NONE),
        children![text(name)],
    )
}

fn grant_on_click(click: On<Activate>, wishes: Query<&Wish>, mut commands: Commands) {
    if let Ok(wish) = wishes.get(click.entity).cloned() {
        commands.queue(move |world: &mut World| grant(world, wish));
    }
}
```

With this, the whole bar at the bottom is a table of names and wishes. And we can test it without a
window. The test makes four wishes and asks the clock for its speed.

`grant` gets the whole `World`. An ordinary system says beforehand what it reads and writes, so that
Bevy can run others beside it. A jump in time touches everything, so it is honest to ask for
everything, and to do it alone. It happens only when somebody clicks.

### Dates

What is one month after January 31? The calendar has no good answer, and different programs give
different ones. Ours stays in February:

```rust
/// The same day and time some months later, or earlier. If that month is too short,
/// it is its last day.
#[must_use]
pub fn plus_months(self, months: i32) -> Self {
    let first = |months: i32| {
        let count = 12 * self.year + self.month - 1 + months;
        Self::new(count.div_euclid(12), count.rem_euclid(12) + 1, 1)
    };
    let (first, next) = (first(months), first(months + 1));
    let length = next.day_number() - first.day_number();
    Self {
        day: self.day.min(length),
        ..first.at(self.hour, self.minute, self.second)
    }
}
```

Everything in the calendar happens in UTC, because this is the time on your wall. The simulation
needs terrestrial time. `later` goes from one to the other and back, so that a year later is also at
the same time of day if there was a leap second in between.

### What you read must be true

The two boxes are written again in every frame. `set_if_neq` changes the text only if it is really
different, and so Bevy does not have to arrange the letters of a text that has not changed. The
distance uses the four digits of the original, with a letter behind them:

```rust
/// A distance in meters, written with four digits and the letter of its unit: `6.371M` for
/// the radius of the Earth, `1.000AU` for the way to the Sun. C++: `DistStr`.
///
/// A precision, as in `{:.6}`, asks for another number of digits.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Distance(pub f64);

/// The distance from which the orbit of the Earth has a radius of one second of arc, in
/// meters. C++: `parsec`.
pub const PARSEC: f64 = 206_264.806_247_096_36 * ASTRONOMICAL_UNIT;

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (unit, letter) = match self.0.abs() {
            // Below a thousand astronomical units.
            size if size < 1e12 => prefix(size),
            size if size < 1e3 * ASTRONOMICAL_UNIT => (ASTRONOMICAL_UNIT, "AU"),
            _ => (PARSEC, "pc"),
        };
        let digits = f.precision().unwrap_or(4);
        write_digits(f, self.0 / unit, digits, unit == 1.0)?;
        f.write_str(letter)
    }
}

/// The unit of a number below 10¹², and its letter.
fn prefix(size: f64) -> (f64, &'static str) {
    match size {
        ..1e3 => (1.0, ""),
        ..1e6 => (1e3, "k"),
        ..1e9 => (1e6, "M"),
        _ => (1e9, "G"),
    }
}

/// So many digits, before and behind the point together.
fn write_digits(
    f: &mut fmt::Formatter<'_>,
    number: f64,
    digits: usize,
    is_plain: bool,
) -> fmt::Result {
    let before_the_point = match number.abs() {
        // The original counts two digits for numbers below ten without a letter.
        ..10.0 if is_plain => 2,
        ..10.0 => 1,
        ..100.0 => 2,
        ..1000.0 => 3,
        _ => 4,
    };
    // Somebody who asks for less than that gets six, as in C.
    let behind = digits.checked_sub(before_the_point).unwrap_or(6);
    write!(f, "{number:.behind$}")
}
```

"Dst 3.146G" means 3.146 million kilometers. The original writes it like this in all its
instruments, and pilots get used to it.

## At work

Now the judge. The example program computes the way of the shadow, and we compare it with the table
that NASA has published for this eclipse. The last two columns are the distance between our shadow
and NASA's:

```text
The shadow of the Moon on 12 August 2026
  time   latitude  longitude   wide   long    from NASA's path, in km
    UT      north       west     km     km   as shown   light travels
 17:30      73.87      28.13    131    321         23              12
 17:40      68.40      26.70    132    306         21              14
 17:46      65.32      25.47    132    303         20              15
 17:50      63.31      24.54    132    304         20              16
 18:00      58.40      21.81    131    314         20              19
 18:10      53.51      18.30    128    342         22              23
 18:20      48.37      13.35    124    413         29              31
 18:28      43.60       6.71    117    618         49              49
```

![The way of the shadow on August 12, 2026. Blue is our program, orange the middle of the path from NASA.](../images/ch23-path.svg)

It crosses the sea west of Iceland at a quarter to six and reaches the coast of Spain at half past.
The first of our two columns is what the simulator shows. It is wrong by 20 to 50 kilometers, less
than half the width of the shadow. At each of these eight places, somebody who trusted our program
would have stood in the dark.

And here is the same thing, eight minutes before Spain, with nothing but balls and a Sun:

```sh
cargo run --release -- --look-at Earth --date 2026-08-12T18:20 --distance 3.4 \
    --direction=-77.7,-52
```

![The shadow of the Moon over the Atlantic Ocean on August 12, 2026, eight minutes before it reaches Spain. The Moon is behind the camera.](../images/screens/ch23-eclipse.png)

The large gray spot is the penumbra, where people see a Sun with a piece missing. The small dark
core is the total eclipse. It is long and thin here because the evening Sun stands low, and the
shadow falls at a flat angle.

### The other two

```text
The same eclipse               published      as shown   light travels
greatest                        17:45:51      17:46:31        17:45:56

Venus, 5 and 6 June 2012       published      as shown   light travels
touches the Sun                 22:09:38      22:03:52        22:09:27
is entirely before it           22:27:34      22:21:43        22:27:17
is closest to its middle        01:29:36      01:23:12        01:29:10
reaches the edge                04:31:39      04:24:40        04:31:03
is gone                         04:49:35      04:42:32        04:48:52
smallest distance                   554"          558"            556"

Jupiter and Saturn, 2020       published      as shown   light travels
closest in December         day 21 18:20  day 21 18:11    day 21 18:21
distance                            6.1'          6.1'            6.1'
```

All of it agrees to some minutes. But look at the middle column. The eclipse is 40 seconds late.
Venus is six minutes early, in all five moments. An error that always has the same sign is not an
accident. It wants to tell us something.

### Light needs time

The simulator shows every body where it *is*. In the real sky we see everything where it *was* when
its light left. The light of the Sun is 8.3 minutes old when it arrives, that of Venus was 2.4
minutes old on that day, and that of the Moon 1.3 seconds. While it travels, the Earth moves on, 30
kilometers every second.

We can put this in. We compute how long the light needs, look where the body was at that time, and
do it once more with the better distance:

```rust
/// How the sky of the Earth is computed.
#[derive(Clone, Copy, PartialEq)]
enum Light {
    /// Everything is seen where it is, as in the simulator.
    Instant,
    /// Everything is seen where it was when its light left.
    Travels,
}

struct Sky {
    system: System,
    almanac: Almanac,
}

impl Sky {
    fn index(&self, name: &str) -> usize {
        self.system.index(name).expect("a body of the solar system")
    }

    fn body(&self, name: &str) -> &CelestialBody {
        &self.system.bodies[self.index(name)]
    }

    /// A body at a date, seen from the center of the Earth.
    fn ball(&self, name: &str, date: f64, light: Light) -> Ball {
        let [body, earth] = [name, "Earth"].map(|name| self.index(name));
        let place = |body: usize, date| self.almanac.states_at(date)[body].position;
        let here = place(earth, date);
        let mut position = place(body, date) - here;
        if light == Light::Travels {
            // The second estimate is good enough: in the error of the first one, which is
            // below a second, nothing moves far.
            for _ in 0..2 {
                let way = position.length() / SPEED_OF_LIGHT;
                position = place(body, date - way / DAY) - here;
            }
        }
        Ball {
            position,
            radius: self.body(name).radius,
        }
    }

    /// The angle between two bodies, in radians.
    fn between(&self, a: &str, b: &str, date: f64, light: Light) -> f64 {
        let [a, b] = [a, b].map(|name| self.ball(name, date, light).position);
        a.cross(b).length().atan2(a.dot(b))
    }
}
```

The last columns of all tables above are made in this way. The eclipse is now right to 5 seconds,
Venus to less than a minute, and the two giant planets met one minute away from the published time.
The old column was not wrong. It answered another question.

The rest has names, too. Our Venus is some hundred kilometers beside its true place, because the
files of the original use a shortened theory (Chapter 11). Our Earth is a ball, and the real one is
flat at the poles by 21 kilometers. And in Chapter 13 we found that our Greenwich is about 14
kilometers too far west. Near Spain the shadow falls so flat that each of these errors is stretched
to three to five times its size.

Should the simulator show the sky with old light? The original does not, and neither do we. A ship
that flies to Jupiter must go where Jupiter is, and the forces of Chapter 14 come from there. An
image in which bodies are not at their places would need two worlds, one for the eyes and one for
the engines. But you should know about it when you compare our sky with your own.

### Things to try

An orrery wants to be played with. Everything here starts with `cargo run --release --` and one of
these:

| Options | What you see |
|---|---|
| `--look-at Sun --distance 2200` | the picture at the beginning of this chapter |
| `--look-at Jupiter --distance 45 --planetarium` | the moons that Galileo found, and the constellations behind them |
| `--look-at Jupiter --from Earth --distance 200 --fov 10 --date 1610-01-07T17:00` | the same moons in the evening on which he found them (Chapter 12) |
| `--look-at Saturn --from Sun` | Saturn in full light, with its shadow hidden behind it |
| `--scenario "Delta-glider/Docked at ISS"` | the space station with a ship at its port, and other ships in orbit |

![Jupiter with the orbits of its four large moons. The brown line is the ecliptic, and the names belong to the constellations.](../images/screens/ch23-moons.png)

Then use the bar at the bottom. `<<` and `>>` change the time warp by a factor of ten, and the
buttons beside them jump through the calendar. With a warp of 100,000, Io needs a second and a half
for a revolution.

## How we know

- **The published events.** The path of the eclipse is from Fred Espenak's tables at NASA, and so
  are the times of the transit. The time of the meeting of the planets is from the public almanacs.
- **The clocks and wishes** have tests of their own: a month later is the same time of day, the
  speed does not change during a pause, and what is shown can be hidden.
- **By hand.** Some things are hard to test with a program. That a drag that begins on the list does
  not turn the camera, for example, is a thing that we have tried.
- **What we do not know.** The pictures are correct in place and light, but not in detail. The
  coasts are from a small drawing, so do not use it to choose your hotel in Spain.

## What it leaves out

- **Light that travels**, as you have seen.
- **An Earth that is flat at the poles.** The original has a ball. We come back to this in Volume 3.
- **Ships in motion.** A scenario with ships works, and they fly on their orbits, but they are only
  marks with names. They have no body and no engines yet.
- **Dates very far away.** The theory of the planets is good for some thousands of years, that of
  our Moon for less. And the rotation of the Earth slows down in a way that nobody can predict
  exactly, so an eclipse in the year 3000 may happen beside the ocean where we show it.

## Summary

- The solar system is empty. A picture of it needs marks, and they should look like marks.
- An orbit is computed again in every frame from position and velocity. Its brightness shows the
  direction.
- Give a wish a type, and let keys, buttons and options make it. Then there is one place that
  fulfills it.
- An eclipse tests all parts of a simulator at the same time. Ours is 20 to 50 kilometers from the
  published path.
- An error with a constant sign has a reason. Here it was the time that light needs.

## The end of the beginning

This was Volume 1. You began with a ball that falls around the Moon in fifty lines. Now you have a
solar system with 33 bodies whose places come from the best theories of the 1980s, a clock that can
run a hundred thousand times faster, ships that stay on their orbits while it does, and a window
through which you can look at all of it.

But nobody can fly yet. The ships fall, and falling is all they do. In Volume 2 they get engines,
tanks, a cockpit and instruments. We begin with the question of how to turn around when there is
nothing to push against.

## Exercises

1. Test the program with an eclipse that has not happened yet: August 2, 2027, over Egypt. According
   to NASA, the middle of the shadow is at 26°53.3′ N, 31°00.8′ E at 10:00 UT. *Hint:* the function
   `shadow` of `ch23_sky.rs`.
2. How long does the darkness last if you stand in the best place? NASA says 138.2 seconds for
   65°10.3′ N, 25°12.3′ W in 2026, and 383.2 seconds for the place in Exercise 1. *Hint:* go through
   the time in small steps and ask `covered_by` whether the Sun is gone. If your answer is some
   seconds too long, think of the mountains of the Moon.
3. In 1676 Ole Rømer noticed that the eclipses of Jupiter's moon Io come too early when Jupiter is
   near and too late when it is far away. By how many minutes? What could he conclude? *Hint:* the
   smallest and the largest distance between the Earth and Jupiter in one year.
4. When does Venus pass in front of the Sun for the next time after 2012? *Hint:* a transit takes
   some hours. Search with steps of a day for dates on which Venus is within a few radii of the Sun,
   and then look closer.
5. The bar at the bottom can go forward by a year, a month, a day and an hour. Add a week. How many
   lines do you need, and why no new kind of `Wish`?
