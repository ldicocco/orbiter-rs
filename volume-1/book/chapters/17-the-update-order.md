# Chapter 17 · The Update Order

Two ships fly in formation, one behind the other, and each pilot looks at the other ship. In one
frame, the program moves the first ship and then the second one. The second pilot sees the first
ship where it is *now*. The first one saw the second where it *was*. At eight kilometers per second
and 60 frames per second, a ship moves 128 meters between two frames, and this is the size of the
disagreement.

Every simulation of moving things has to decide who moves first. Orbiter's answer is: nobody. In
this chapter ships come into our world and fall among the planets, and we look at the order in which
everything happens.

**In this chapter you will learn:**

- why every body has two states, and who may read which
- the phases of a step and the reasons for their order
- how a ship falls among bodies that move while it falls
- what a ship must remember so that no digits are lost
- how to prove that no two systems of a schedule race each other

## Nobody goes first

The disagreement sounds like a matter of beauty, so let us make it hurt. We tie the two ships
together with a rubber band. It is 100 meters long at rest, and it pulls when it is longer and
pushes when it is shorter:

```rust
/// A ship that hangs on a rubber band of 100 meters. Its other end is another ship.
#[derive(Component)]
struct Tethered {
    other: Entity,
    /// How far ahead the other ship seems to be, in meters.
    seen: f64,
}

/// The pull of the band, for a ship that sees the other end this far ahead.
fn pull(ahead: f64) -> f64 {
    let stretched = ahead.abs() - 100.0;
    0.01 * stretched * ahead.signum()
}
```

The ships begin 100 meters apart and equally fast. Nothing pulls, nothing should happen. Now we move
them one after the other, as many first programs do:

```rust
/// Moves one ship after the other. Each one looks at where the other is *now*.
fn one_after_the_other(
    clock: Res<Clock>,
    order: Query<Entity, With<Tethered>>,
    mut ships: Query<(&mut Tethered, &mut State, &mut NextState)>,
) {
    for ship in &order {
        let Ok((tethered, ..)) = ships.get(ship) else {
            continue;
        };
        let Ok([mut own, other]) = ships.get_many_mut([ship, tethered.other]) else {
            continue;
        };
        own.0.seen = other.1.position.x - own.1.position.x;
        own.1.velocity.x += pull(own.0.seen) * clock.step();
        let way = own.1.velocity * clock.step();
        own.1.position += way;
        own.2.0 = *own.1;
    }
}
```

```text
One after the other
  the ship behind sees the other one +100.0 m ahead
  the ship in front sees the other one +27.8 m ahead
  after 10 seconds both together are -3.609 m/s faster
```

The ship behind moves first, and overtakes the other one. When the ship in front looks for it, it
sees it 27.8 meters *ahead*:

![Above, ship A has moved when B looks at it. Below, both look at the places from the beginning of the step.](../images/ch17-race.svg)

So the band seems to be much too short, and it pushes. After ten seconds the pair is 3.6 meters per
second slower, although nobody has an engine. Newton's third law says that two bodies pull each
other with equal and opposite forces, and that is why a closed system cannot push itself. In our
program the two forces belong to two different moments. They are not equal any more, and the law is
broken. The faster the ships are, the more it is broken, and it does not help that both have the
same speed.

The cure is to let nobody see a half-finished world:

```rust
/// Moves all ships at once. Each one looks at where the other was at the beginning.
fn all_at_once(
    clock: Res<Clock>,
    states: Query<&State>,
    mut ships: Query<(&mut Tethered, &State, &mut NextState)>,
) {
    for (mut tethered, own, mut next) in &mut ships {
        let Ok(other) = states.get(tethered.other) else {
            continue;
        };
        tethered.seen = other.position.x - own.position.x;
        next.0.velocity.x = own.velocity.x + pull(tethered.seen) * clock.step();
        next.0.position = own.position + next.0.velocity * clock.step();
    }
}
```

```text
All at once
  the ship behind sees the other one +100.0 m ahead
  the ship in front sees the other one -100.0 m ahead
  after 10 seconds both together are +0.000 m/s faster
```

During a step, `State` is what everybody can read and nobody may change. All results go into
`NextState`. At the end, all bodies change over at once. If you know computer graphics, you know the
idea as **double buffering**: draw into a hidden picture, then exchange the two.

Compare the two functions once more. The wrong one was harder to write. A system that changes the
state of one ship while it reads the state of another needs `get_many_mut`, which checks that the
two are not the same, and it has to keep a list of ships on the side, because a query that is being
changed cannot be iterated. Rust does not know anything about physics, but it dislikes shared data
that change. Here this is the same thing.

## In Orbiter

The update of the original's world fits on half a page. This is `PlanetarySystem::Update`, without
its counters:

```cpp
for (i...) bodies      [i]->BeginStateUpdate();
for (i...) supervessels[i]->BeginStateUpdate();
for (i...) stars       [i]->RelTrueAndBaryState();
for (i...) stars       [i]->AbsTrueState();
for (i...) celestials  [i]->Update (force);
for (i...) vessels     [i]->UpdateBodyForces();
for (i...) supervessels[i]->Update(force);
for (i...) vessels     [i]->Update(force);
```

Line by line:

- `BeginStateUpdate` should prepare the second state. In the present version there is nothing to
  prepare, and the function is empty.
- `RelTrueAndBaryState` and `AbsTrueState` are our `Almanac::states_at`: the first goes from the
  moons to the stars and finds the barycenters, the second goes back down and adds up the positions.
- `Update` of the celestial bodies turns them and keeps their precession up to date.
- `UpdateBodyForces` adds up engines, air and wheels for every ship.
- A **supervessel** is what ships become when they are docked to each other. It falls as one body.
- `Update` of the vessels moves all others.

After that, plugins may look at the new states and correct them. Then `FinaliseUpdate` calls
`EndStateUpdate` for every body, and there we find the change-over: `S0` becomes a copy of `S1`.

The rule that nobody reads an unfinished state is only a habit in C++. A comment in `Vesselbase.h`
admits it: "Access is restricted to class instance during update phase to avoid race conditions.
(NOT ENFORCED YET)". In our port the signature of a system tells whether it sees `State` or
`NextState`, and in the next section the schedule says when.

## The phases of a step

We give the loops names:

```rust
/// The schedule that computes one step of the simulation.
///
/// It is not one of Bevy's: its length is that of a frame multiplied by the time warp,
/// and a program without frames runs it as often as it likes. See [`advance`].
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SimStep;

/// The phases of a step, in the order of the original's `PlanetarySystem::Update`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepPhase {
    /// Stars, planets and moons move to the end of the step.
    Celestials,
    /// Engines, air and ground act on every vessel.
    Forces,
    /// Vessels docked to each other move as one body.
    Composites,
    /// Single vessels move.
    Vessels,
    /// The new states become the current ones.
    Publish,
}
```

A **system set** is a name for a group of systems. When the plugin sets up the world, it chains the
five sets, so that each one waits until the one before has finished. A system then only has to say
to which phase it belongs.

![One step of the simulation. Each phase needs the results of the one before.](../images/ch17-order.svg)

Why this order and not another?

- **Celestials first.** Planets and moons do not care about ships, so nothing is missing when they
  move. And ships need to know where they will be. A method like RK8 looks at the pull of the Moon
  at 13 moments of the step. That is only possible if the end is known.
- **Forces before motion.** The push of an engine is a part of the acceleration. In this volume the
  phase is empty.
- **Composites before vessels.** A docked ship does not fall by itself. It goes where the whole
  structure goes.
- **Publish last,** when everybody is ready.

## Falling among moving bodies

After the planets have moved, a system in the first phase makes a note of everything that pulls in
this step:

```rust
/// A body that pulls, while it moves through a step.
#[derive(Clone, Debug)]
pub struct Attractor {
    /// Its gravitational parameter, in m³/s².
    pub mu: f64,
    /// Its states at the beginning and at the end of the step.
    pub ends: [StateVector; 2],
    /// Its lumps, if it is not a ball.
    pub lumps: Option<Lumps>,
}

/// A field that turns with its body.
#[derive(Clone, Debug)]
pub struct Lumps {
    /// The waves of the field.
    pub field: Arc<Harmonics>,
    /// The rotation of the body.
    pub spin: Spin,
}

/// Everything that pulls during a step.
#[derive(Clone, Debug, Default)]
pub struct Field {
    /// The date at the beginning, as a Modified Julian Date.
    pub date: f64,
    /// The length of the step, in seconds.
    pub step: f64,
    /// The bodies. Their order is the order in which their pulls are added.
    pub bodies: Vec<Attractor>,
}
```

An `Attractor` has the two states of its body, at the beginning and at the end. `lumps` is the field
of Chapter 15. A body gets one if its entity has the component `Uneven`, and without it, it is a
ball. This is how the original's option *Nonspherical gravity sources* looks in an ECS: not a flag
that everybody has to ask, but a component that is there or not.

Between the two ends we need a path. Our cubic curve from Chapter 11 is made for this, because it
uses the velocities as well:

```rust
/// The state of a body in the global frame, `time` seconds after the beginning.
// DIVERGES: the original halves the step up to six times and mixes angles and
// distances (`CelestialBody::InterpolatePosition`). It does not use the velocities.
fn state(&self, index: usize, time: f64) -> StateVector {
    let [start, end] = self.bodies[index].ends;
    match time {
        0.0 => start,
        _ if time == self.step => end,
        _ => between([start, end], self.step, time / self.step),
    }
}

/// The state of the body `index` as seen from the body `center`, `time` seconds after
/// the beginning of the step.
pub fn seen(&self, center: usize, index: usize, time: f64) -> StateVector {
    self.state(index, time) - self.state(center, time)
}
```

The original does it differently. It knows that bodies move on circles, more or less. So it averages
the *directions* at the two ends and the *distances* of the two ends, each on its own, and gets a
good guess for the middle of the step. It then takes the half in which the wanted moment lies, and
repeats. After less than one hundredth of the step is left, it goes straight on. `ch17_inside`
compares both with the theory, for the longest step that Orbiter knows, one frame at a warp of
100,000:

```text
The largest error inside a step of 1667 s, in meters
           straight line        halves   cubic curve
Earth               2125         40.68        0.0567
Moon                1003         11.39        0.0006
Phobos            169374        304.33      517.0704
Io                246335        549.36       23.7710
Titan               8601        117.77       14.8900
```

For planets and large moons the curve is far better. For Phobos, which covers 22 degrees of its
circle in this one frame, halving wins. Neither matters much, and the reason is in the next
function:

```rust
/// The acceleration of a ship at `position`, both as seen from the body `center`.
pub fn acceleration(&self, center: usize, time: f64, position: DVec3) -> DVec3 {
    pull(-position, self.bodies[center].mu)
        + self.disturbance(center, time, position)
}

/// What is left of the acceleration without the pull of a ball in the `center`: the
/// tides of all others, and the lumps.
pub fn disturbance(&self, center: usize, time: f64, position: DVec3) -> DVec3 {
    let origin = self.state(center, time).position;
    let sources = self.sources(time, origin).enumerate();
    let tides = sources
        .filter(|(index, _)| *index != center)
        .map(|(_, source)| source.tide(position))
        .sum();
    match &self.bodies[center].lumps {
        Some(Lumps { field, spin }) => {
            let axes = spin.attitude_at(self.date + time / DAY);
            axes * field.sum(axes.inverse() * position).1 + tides
        }
        None => tides,
    }
}
```

A ship near Phobos describes its flight relative to Phobos. If the curve puts Phobos 500 meters
beside its true place, the ship moves along with it and notices nothing. Only the others are seen
from a slightly wrong place, and all that remains of them is a tide.

## What a ship remembers

There is one more reason to describe a flight relative to the nearest body. The global frame has its
origin at the center of the solar system. At the distance of the Earth, two neighboring `f64`
numbers are 0.03 millimeters apart. At normal speed, a ship in a low orbit moves 128 meters per
frame, and its *velocity* changes by 14 centimeters per second. Each addition is rounded to 0.03
millimeters, 60 times per second, for hours. Chapter 3 showed what happens then: the errors march.

The original meets the problem as it does with time. A position has a base and an increment, and
after 100,000 small steps the increment moves to the base. We choose the other way out. A ship
remembers its state relative to the body that it orbits, and there the grain of an `f64` is a
nanometer:

```rust
/// Something that falls, and pulls nobody.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(State, Course)]
pub struct Ship;

/// The state of a ship as seen from the body that it [`Orbits`].
///
/// This is what the ship really remembers, and its [`State`] follows from it. Near the
/// Earth it keeps four more digits. Nobody but the system that moves the ship needs it.
/// C++: `RigidBody::cpos`, `cvel`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Course(pub(crate) StateVector);
```

The global `State` is what all others see, and it is computed anew in every step. Its rounding error
never gets back into the flight.

`Flight` in `orbiter-core` does the physics. It is Chapter 14 in a few lines, with the choice of a
method from Chapter 9:

```rust
/// A ship that falls: the body to which it refers, and its state as seen from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// The body, as an index into [`Field::bodies`]. C++: `RigidBody::cbody`.
    pub center: usize,
    /// The state. C++: `cpos`, `cvel`.
    pub state: StateVector,
}

impl Flight {
    /// The flight of a ship with this state in the global frame at the beginning of the
    /// step. `None` if there is no body at all.
    pub fn new(ship: StateVector, field: &Field) -> Option<Self> {
        let center = field.strongest(0.0, ship.position)?;
        Some(Self {
            center,
            state: ship - field.state(center, 0.0),
        })
    }

    /// The flight at the end of the step. C++: `RigidBody::Update`.
    pub fn after(self, field: &Field) -> Self {
        if field.step == 0.0 {
            return self;
        }
        // The ship does not turn yet, so only the length of the step decides.
        let Plan { method, substeps } = Plan::choose(field.step, 0.0);
        let part = field.step / f64::from(substeps);
        let state = (0..substeps).fold(self.state, |state, number| {
            let begin = f64::from(number) * part;
            let rate = falling(|time, position| {
                field.acceleration(self.center, begin + time, position)
            });
            method.step(state, part, rate)
        });
        Self { state, ..self }
    }

    /// The same flight at the end of the step, as seen from the body that pulls the most.
    /// C++: `VesselBase::UpdateProxies`.
    pub fn from_strongest(self, field: &Field) -> Self {
        let place = self.state.position + field.state(self.center, field.step).position;
        match field.strongest(field.step, place) {
            Some(center) if center != self.center => Self {
                center,
                state: self.state + field.seen(center, self.center, field.step),
            },
            _ => self,
        }
    }
}
```

`from_strongest` looks which body pulls the most at the end of the step. When a ship leaves the
Earth for the Moon, this answer changes on the way, and the ship then describes the same flight as
seen from the Moon. The path has no bend there. The change is a change of words.

The rest is the part that knows the ECS. What a ship and its flight look like there is written once,
and every system that moves ships can use it. Volume 2 will have a second one:

```rust
/// A ship on its way, and what changes when it moves.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Traveler {
    pub(crate) ship: Entity,
    state: &'static State,
    course: &'static mut Course,
    next: &'static mut NextState,
    orbits: Option<&'static Orbits>,
}

/// What a system needs to move ships.
#[derive(SystemParam)]
pub(crate) struct Voyage<'w, 's> {
    gravity: Res<'w, Gravity>,
    worlds: Worlds<'w, 's>,
    commands: Commands<'w, 's>,
}

impl Voyage<'_, '_> {
    /// Everything that pulls during the step.
    pub(crate) fn field(&self) -> &Field {
        &self.gravity.field
    }

    /// The flight of a ship at the beginning of the step. `None` if there is no body at
    /// all.
    pub(crate) fn flight_of(&self, ship: &TravelerItem) -> Option<Flight> {
        let Gravity { entities, field } = &*self.gravity;
        let known = ship.orbits.and_then(|orbits| {
            let center = entities.iter().position(|&body| body == orbits.0)?;
            let state = ship.course.0;
            Some(Flight { center, state })
        });
        // A ship that has just come, or whose planet is gone, looks around.
        known.or_else(|| Flight::new((*ship.state).into(), field))
    }

    /// The flight of a ship that has a state, as seen from a body.
    pub(crate) fn flight_around(
        &self,
        body: Entity,
        state: StateVector,
    ) -> Option<Flight> {
        let center = self.gravity.entities.iter().position(|&it| it == body)?;
        Some(Flight { center, state })
    }

    /// The body around which a ship flies.
    pub(crate) fn neighborhood(&self, flight: &Flight) -> Option<Neighborhood<'_>> {
        self.worlds
            .neighborhood(self.gravity.entities[flight.center])
    }

    /// Notes where a ship is at the end of the step.
    pub(crate) fn end(&mut self, ship: &mut TravelerItem, flight: Flight) {
        let Gravity { entities, field } = &*self.gravity;
        let center = field.bodies[flight.center].ends[1];
        ship.course.0 = flight.state;
        ship.next.0 = (center + flight.state).into();
        let body = Orbits(entities[flight.center]);
        if ship.orbits != Some(&body) {
            self.commands.entity(ship.ship).insert(body);
        }
    }
}
```

```rust
/// A ship that does not stand on the ground, and is no more than a point.
type Flying = (With<Ship>, Without<Landed>, Without<Attitude>);

/// Moves all flying ships to the end of the step.
fn fall(
    integration: Res<Integration>,
    mut voyage: Voyage,
    mut ships: Query<Traveler, Flying>,
) {
    for mut ship in &mut ships {
        if let Some(flight) = voyage.begin(&mut ship) {
            let field = voyage.field();
            let flight = flight.after_any(field, integration.0).from_strongest(field);
            voyage.end(&mut ship, flight);
        }
    }
}
```

A new ship has no `Orbits`. Neither has a ship whose planet has been removed, because Bevy took the
component away. For both, `Flight::new` looks for the strongest body, and the flight goes on. If the
reference has changed, `end` does not write into the world but into a list of `Commands`. Bevy
executes them before the next phase begins. `begin` calls `flight_of`. If the ship hits the ground
in this step, it also turns it into one that stands there. That is why it can answer `None`, and the
ground comes in Chapter 19. (`neighborhood` is a question of ships that feel air or stand on the
ground. It belongs to Volume 3. And `flight_around` is for the ships of recorded flights, in Volume
4.) `Without<Attitude>` leaves out all ships that can turn. There are none in this volume. The
system calls `after_any` and not `after`, which makes a difference only for very long steps. They
have a chapter of their own, the next one.

And to put a ship into the world:

```rust
/// Puts a ship into the world, with a state as seen from a body. Returns `None` if
/// there is no such body.
pub fn launch(
    world: &mut World,
    name: impl Into<Name>,
    body: Entity,
    state: StateVector,
) -> Option<Entity> {
    let center = StateVector::from(*world.get::<State>(body)?);
    let ship = world.spawn((
        name.into(),
        Ship,
        Course(state),
        State::from(center + state),
        Orbits(body),
    ));
    Some(ship.id())
}
```

## One step per frame

In Chapter 16 we saw `advance`. It runs `SimStep` once per frame. Readers who know Bevy may ask why
it is not in `FixedUpdate`, the schedule made for physics. `FixedUpdate` runs in steps of equal
length, as often as they fit into a frame. For a jumping plumber this is right. But at a time warp
of 100,000, one frame covers 28 minutes, and 60 frames 28 hours. Steps of a sixtieth of a second
would mean a hundred thousand of them per frame. So Orbiter makes the step as long as the frame, and
leaves the rest to the integrators.

The price is that a flight depends on the frame rate. One revolution at a warp of 100, on computers
of different speed, compared with the one at 60 frames per second:

```rust
// One revolution at a warp of 100, on computers of different speed.
let radius: f64 = 6.771e6;
let start = StateVector {
    position: DVec3::X * radius,
    velocity: DVec3::new(0.0, 0.6, 0.8) * (mu / radius).sqrt(),
};
let fly = |frames: u32| -> Result<StateVector> {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin {
        start: Date::new(2026, 12, 29).mjd(),
    });
    let world = app.world_mut();
    spawn_system(world, &system, Almanac::read(&orbiter, &system)?);
    let earth = world.resource::<Sky>().entities()[earth];
    let ship = launch(world, "GL-01", earth, start).ok_or("no Earth")?;
    world.resource_mut::<Clock>().set_warp(100.0, 0.0);
    for _ in 0..frames * 56 {
        advance(world, 1.0 / f64::from(frames));
    }
    let state = |body| world.get::<State>(body).copied().unwrap_or_default();
    Ok(StateVector::from(state(ship)) - state(earth).into())
};
```

```text
One revolution at a warp of 100
  the same flight twice: true
   30 frames per second, steps of 3.33 s, Rk4:   0.00 mm
   50 frames per second, steps of 2.00 s, Rk4:   0.01 mm
   60 frames per second, steps of 1.67 s, Rk4:   0.00 mm
   75 frames per second, steps of 1.33 s, Rk4:   0.03 mm
  144 frames per second, steps of 0.69 s, Rk4:   0.03 mm
  240 frames per second, steps of 0.42 s, Rk2: 220.72 mm
```

The same steps give the same flight, to the last bit. Other steps give another one. Mostly the
difference is a few hundredths of a millimeter after 42,000 kilometers. The exception is funny: the *fastest*
computer has the largest error. Its steps are shorter than half a second, and for those the
original's table chooses RK2 with substeps of a tenth of a second (Chapter 9). For the way of 22
centimeters per revolution nobody will complain. But whoever compares two flights should know about
it, and tests and recordings should set a fixed step.

## Two systems at once

Bevy looks at the parameters of all systems and runs two of them at the same time if they do not
disturb each other: many may read the same component, but only one may write. Two systems that would
disturb each other run one after the other. But in *which* order, if nobody has said so? Bevy takes
any. Today it may be the right one, and tomorrow, after an unrelated change, the other.

Such a pair is called **ambiguous**, and it is the most unpleasant kind of error: a race without a
crash. In the first phase we have two systems. One moves the planets and writes `NextState`, the
other one reads it for the attractors. If the second one runs first, all ships fly through the
planets of the previous step, and nothing looks wrong.

Bevy can find these pairs, but one has to ask. We do it in a test:

```rust
#[test]
fn no_two_systems_race() {
    let (mut app, [_, planet, _]) = world();
    launch(app.world_mut(), "GL-01", planet, circle(MU, 7e6));
    app.edit_schedule(SimStep, |schedule| {
        schedule.set_build_settings(ScheduleBuildSettings {
            ambiguity_detection: LogLevel::Error,
            ..default()
        });
    });
    advance(app.world_mut(), 1.0);
}
```

Remove the line `.after(move_celestials)` from the plugin, and the test fails with the words
"conflicting data access" and "indeterminate execution order". This test does not run the physics.
It checks the *plan*, and it finds the error also on a day when the order happens to be right.

What about running many ships in parallel? `fall` could do it, because no ship writes what another
one reads. But is it worth it? On the Mac on which this book is written, one ship among 33 bodies
needs 2 microseconds per frame at normal speed, and 92 at the highest warp. Orbiter's largest
scenario has ten ships. We keep one simple loop, and remember where the door is.

## At work

All numbers in this chapter come from two programs:

```sh
cargo run --release -p volume-1 --example ch17_order
cargo run --release -p volume-1 --example ch17_inside
```

In the first one, the flight takes place in the complete solar system: 33 bodies move, all of them
pull at the ship, and the ship describes everything relative to the Earth. The program contains no
physics at all. It fills the world, launches a ship and calls `advance`.

## How we know

- **Alone with one body** a `Flight` must follow Kepler. After 100 minutes in steps of 20 seconds,
  it is less than a centimeter away.
- **It does not matter to whom a flight refers.** A ship goes around the Moon for two hours, once
  described relative to the Moon and once relative to the Earth, while both move through space at 30
  kilometers per second. The two paths agree within a centimeter:

  ```rust
  #[test]
  fn it_does_not_matter_to_whom_a_flight_refers() {
      // Two hours at the Moon, once relative to the Earth and once to the Moon.
      let from_earth = around_the_moon(0, 360, 20.0);
      let from_moon = around_the_moon(1, 360, 20.0);
      let error = from_earth.position - from_moon.position;
      assert!(error.length() < 0.01, "{}", error.length());
  }
  ```

- **In the world** of the ECS, a ship that goes around a planet with a moon and a star is, after 100
  minutes, between 0.1 and 20 meters from Kepler's orbit. The upper limit tests the ship, the lower
  one tests that the others pull at all.
- **Orphans.** When the planet is removed, the ship falls around the star from the next step on.
- **Order.** One test writes down the phases as they run, one lets Bevy search for ambiguous pairs,
  and one repeats a flight with irregular steps and compares every bit.

## What it leaves out

- **The change of the original's reference.** It changes at the same places as ours, but it
  integrates in the global frame, so there it only matters for the instruments.
- **Forces of the ships themselves.** The phases `Forces` and `Composites` are empty until Volume 2.
- **Very long steps.** At a warp of 100,000 a low orbit has three steps per revolution. The
  integrators divide each of them by ten at most. Is that enough? This is the question of the next
  chapter.

## Summary

- Whoever moves bodies one after the other breaks Newton's third law. During a step, everybody reads
  `State` and writes `NextState`.
- The phases of a step are those of the original: planets and moons, forces, composites, ships,
  publish. Each one needs the one before.
- Inside a step, bodies move on cubic curves between their two states.
- A ship remembers its state relative to the body that pulls the most. There the numbers are small
  and their digits fine. The global state follows from it.
- There is one step per frame, however long it is. The same steps give the same flight, bit by bit.
- Ambiguous pairs of systems are races. Bevy finds them if a test asks.

## Exercises

1. The world asks the almanac for a *date*, a number near 61,000 in days. How many seconds is the
   distance to the next `f64`? How far does the Earth move in this time, and how far does the Moon
   relative to the Earth? Why does a ship near the Earth notice nothing? *Hint:* `f64::next_up`
   gives the neighbor.
2. Change `one_after_the_other` so that the two ships take turns in going first. Does the pair still
   accelerate by itself? What do you see if you look at the distance? *Hint:* the parity of a frame
   counter is enough.
3. A black box should write down the time and the height of a ship in every step. In which phase
   must it run, and must it note `clock.now()` or `clock.next()`? Write it both ways, and compare
   with Kepler. *Hint:* there are two right answers and two wrong ones.
4. Take the comet from Exercise 4 of Chapter 16 and add it to the test for races. What does Bevy
   say? Repair it in two ways: with an order, and with a filter. *Hint:* two queries for
   `&mut NextState` do not disturb each other if no entity can be in both.
5. The Earth has the component `Uneven` if you give it one. Launch two ships into the same orbit in
   two worlds, one with it and one without. How far apart are they after one revolution at normal
   gravity? *Hint:* `Harmonics::zonal` with only $J_2$ is enough, and its size is in Chapter 15.
