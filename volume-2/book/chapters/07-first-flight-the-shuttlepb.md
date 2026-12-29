# Chapter 7 · First Flight: The ShuttlePB

You have a ship with engines, a tank, keys and a hull. What you do not have yet is a feeling for it.
If you press "forward" in a car, you know where you will be in ten seconds. If you press "forward"
in an orbit, where will you be in an hour?

This chapter adds very little code. It is for flying. You will turn the ship, burn in four
directions, and try to visit a space station that is only 200 meters away. The visit will fail, and
that is the most interesting part.

**In this chapter you will learn:**

- how the smallest ship of Orbiter is made, in one look
- what a burn forward, backward, outward or inward does to an orbit
- why a push along the path counts more than a push across it
- why the straight way to a station does not lead there
- how to test a flight without a pilot

## The ship

![The ShuttlePB from the right, from behind and from above, drawn from its mesh and the numbers in its source code.](../images/ch07-views.svg)

The ShuttlePB is the ship that everybody meets first. It is in the original as an example for people
who want to write a ship of their own. It has one main engine, one hover engine, fourteen small
thrusters, one docking port on its back, and one seat.

Nothing about it is new to you. The numbers in the picture are those of the function `shuttle_pb` in
Chapter 3. The spins, forces and torques come from Chapters 2 to 5, and the flaps from Chapter 6. A
complete ship is a value of type `Design`, and that is all.

But look at the numbers with the eyes of a pilot. The exhaust leaves the engine with 50 kilometers
per second, ten times faster than from any chemical engine. A full tank is worth 45.8 kilometers per
second. In the orbit of this chapter, that is enough to stop dead and to start again, three times.
The main engine pushes the full ship with 24 m/s², about two and a half times its weight on the
ground, and the nearly empty one with 60 m/s².

So this is a ship from the far future, and it forgives everything. Whatever you do wrong today, you
can undo it.

## Sitting down

Start the program with the scenario of this chapter:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/first-flight.scn
```

![A screenshot of the program: the ShuttlePB from behind, with the Earth below and the station Mir ahead on the right.](../images/screens/ch07-start.png)

You are 2000 kilometers above the Earth, in a circular orbit. The nose points forward, along the
green line of your orbit. The station Mir is 200 meters ahead and a little to the right. All this
comes from a few lines of a text file:

```text
PB-01:ShuttlePB
  STATUS Orbiting Earth
  ELEMENTS 8371010 0 0 0 0 71 61516.5
  AROT 0 71 90
  VROT -0.04723 0 0
  PRPLEVEL 0:1
END
Mir:Mir
  STATUS Orbiting Earth
  ELEMENTS 8371010 0 0.000274 161 161 71.001369 61516.5
  AROT 0 71 90
END
```

`ELEMENTS` are the six orbital elements of Volume 1, Chapter 7, and the date for which they are
right. `AROT` is the attitude of Chapter 1, as three angles. `VROT` is a spin in degrees per second.
Without it, the nose would always point to the same star, and a quarter of an hour later it would no
longer point forward. With it, the ship turns once per revolution, and the Earth stays below it.

There is no instrument yet. Chapter 9 builds the first one. For this flight, a few lines in the
lower right corner have to be enough:

| Line | What it says |
|---|---|
| `Alt`, `Vel` | the altitude in meters, and the speed around the Earth in meters per second |
| `Low`, `High` | the lowest and the highest altitude of the orbit, if you do nothing |
| `Main`, `Fuel` | the level of the main engine, and what is left in the tank |
| `Thrusters` | whether the small thrusters turn the ship or move it |
| `Autopilot` | the programs that are on (Chapter 8) |

`2.000M` is 2.000 million meters, and `6.900k` is 6900. `Low` and `High` are the two numbers to
watch today. They show you at once what a burn is doing.

These are the keys. If your keyboard has no numeric pad, hold the space bar and use the letters of
Appendix D.

| Key | What it does |
|---|---|
| `Num 2`, `Num 8` | nose up, nose down |
| `Num 1`, `Num 3` | nose left, nose right |
| `Num 4`, `Num 6` | bank left, bank right |
| `Num /` | the small thrusters turn or move the ship |
| `Num +` | main engine, full thrust while you hold it |
| `Num *` | main engine off |
| `T`, `R` | faster and slower time |
| `Ctrl`+`P` | pause |

## First lesson: turning

Tap `Num 2` as shortly as you can. The nose rises, and it goes on rising. Nothing in space will stop
it. Now tap `Num 8` just as shortly. If your two taps were equally long, the ship stands still. They
were not, so it still turns a little.

Try to turn the nose up by 90 degrees and to stop there. You will need a few attempts, and you will
find the rule by yourself: start the turn, wait, and stop it with the same tap in the other
direction. The length of the tap decides how fast you turn, and the waiting decides how far. A tap
of 0.2 seconds and a rest of about 9 seconds are a good quarter of a turn.

It gets really difficult when all three axes turn at the same time. If that happens, load the
scenario again. Chapter 8 has an autopilot whose only task is to stop a tumbling ship.

## Second lesson: four burns

Now the engine. For every experiment, start again from the scenario, turn the nose to the right
direction, and hold `Num +` for 41 seconds. That makes 1000 meters per second.

![Four burns of 1000 m/s from the same place on a circular orbit 2000 km high, computed. The dashed circle is the orbit without a burn.](../images/ch07-burns.svg)

1. **Forward.** Watch `High`. It climbs quickly, and `Low` stays at 2000 kilometers. The orbit rises
   everywhere except where you are, and most on the other side of the Earth. You see nothing of this
   out of the window. After the burn you are as high as before, and it takes nearly two hours to get
   to the highest point.
2. **Backward.** Turn the nose by 180 degrees first. Now `Low` sinks, and it does not stop at zero.
   Your path leads into the ground. You have 28 minutes to do something about it.
3. **Outward**, away from the Earth. You rise at first. But on the other side of the orbit you come
   down below your old path. The orbit is shifted more than it is enlarged.
4. **Inward.** The mirror image of number 3.

So the burn does not decide where you go. It decides *which orbit* you are on, and you always come
back to the place of the burn. The way to change something here is to push over there, half an orbit
away. This is why flying in space consists of short burns and long waits, and why `T` is one of the
most important keys. A burn takes seconds, and the waiting takes an hour.

### Along and across

Why does the same push do so much in one direction and so little in the other?

The size of an orbit depends on the energy alone (Volume 1, Chapter 5), and the energy depends on
the speed. A push along the path adds to the speed directly: 6900 m/s become 7900. A push across the
path is one side of a right triangle, and the new speed is the longest side:

$$
\sqrt{v^2 + \Delta v^2} - v \approx \frac{\Delta v^2}{2v}.
$$

```text
a push across 6900 m/s makes 72.1 m/s, and by the short formula 72.5
```

A thousand meters per second across the path make the ship only 72 m/s faster. The rest turns the
velocity without changing its length. If the push is smaller, the difference is even larger, because
of the square: 10 m/s across the path change the speed by 7 millimeters per second.

This gives a rule that all following chapters use: **to change the size of an orbit, push along
it.** Pushing across it changes its shape and its direction.

## Third lesson: a visit

The station is 200 meters ahead. What could be easier? Press `Num /`, so that the small thrusters
move the ship, and hold `Num 6` for five seconds. This is "forward" in this mode. Your ship is now
0.8 m/s faster than the station, about as fast as somebody who strolls. In 250 seconds you will be
there.

Here is what happens, as numbers from our program:

```text
a visit to the station: the small thrusters push forward for 5 s
time    Mir ahead   above   right
  0 s      198.0 m   0.0 m  40.0 m
 50 s      158.1 m  -1.8 m  40.0 m
100 s      118.4 m  -6.9 m  39.9 m
150 s       79.3 m -15.3 m  39.7 m
200 s       41.0 m -27.0 m  39.5 m
250 s        3.8 m -41.9 m  39.2 m
```

The distance shrinks as planned. But the station sinks! After 250 seconds you are beside it, and it
is 42 meters lower than you. You did not push upward, and nothing else did.

![The way of the ship, as seen from the station, with a dot every 50 seconds. A faster approach is straighter.](../images/ch07-visit.svg)

You know the reason already. It is the first experiment, only smaller. You have pushed forward, so
your orbit is now higher than that of the station everywhere except where you pushed. On a map of
the Earth, the difference between the two orbits is far too thin to be drawn. For somebody who wants
to park, it is the height of a house with twelve floors.

There are two ways out. You can be quick, like the blue curve in the picture: at 4 m/s you are there
before the orbits have time to separate. But then you also have to brake from 4 m/s, close to a
station with people in it. Or you can understand the curves and use them. Real spacecraft do that,
and so will we in Chapter 13.

The last column changes, too. The orbit of the station is tilted against yours by a tiny angle. If
you wait without touching anything, the station comes closer from the right, and after half an hour
it is nearly straight ahead:

```text
waiting      nose    Mir ahead   above   right
  0 min     0.00°      200.0 m   0.0 m  40.0 m
 10 min     0.00°      200.0 m   0.0 m  35.2 m
 20 min     0.00°      200.0 m   0.0 m  22.0 m
 30 min     0.00°      200.0 m   0.0 m   3.5 m
```

A little later it is on the left.

## In Orbiter

The original ShuttlePB is one C++ file with 344 lines, and nearly half of them are one function,
`clbkSetClassCaps`. Orbiter calls it once when a ship is created. The function calls `SetEmptyMass`,
`CreateThruster`, `SetDockParams` and so on, about 60 calls one after the other. Our `Design` holds
the same facts as data. The difference shows when somebody else is interested in them: the figures
of this book, the tests and the program read the same table, and none of them has to create a ship
for that.

The original puts the pilot's eye 80 centimeters above the center of mass, and so do we. For now,
the camera looks from outside. It moves into the seat in Chapter 9, together with the first
instrument.

## In Rust

The box with these lines is the only new part of the program. It is a system that reads the world
and writes a text:

```rust
/// The ship in which the pilot sits.
#[derive(QueryData)]
struct Flown {
    name: &'static Name,
    state: &'static State,
    orbits: &'static Orbits,
    parts: &'static Parts,
    small: &'static SmallThrusters,
    autopilot: &'static Autopilot,
    devices: Devices,
    landed: Has<Landed>,
}

/// Where the ship is, where its orbit goes, and what its engines do.
///
/// New: the original has this on the glass in front of the pilot and on its screens.
fn write_ship(
    focus: Res<Focus>,
    ships: Query<Flown>,
    centers: Query<(&Name, &State, &Radius, &Mass)>,
    gauges: Gauges,
    text: Single<(&mut Text, &ChildOf), With<ShipText>>,
    mut boxes: Query<&mut Visibility>,
) {
    let write = || {
        let ship = ships.get(focus.0?).ok()?;
        let (center, middle, radius, mass) = centers.get(ship.orbits.0).ok()?;
        let state = StateVector::from(*ship.state) - StateVector::from(*middle);
        let height = |distance: f64| Distance(distance - radius.0).to_string();
        let orbit = Orbit::from_state(state, GRAVITATIONAL_CONSTANT * mass.0);
        let path = if ship.landed {
            format!("on {center}")
        } else {
            format!(
                "Low {:>7}  High {:>7}",
                height(orbit.periapsis_distance()),
                orbit.apoapsis_distance().map_or("-".to_owned(), height),
            )
        };
        let programs = ship.autopilot.programs().map(|program| program.to_string());
        Some(format!(
            "{} ({center})\nAlt {:>7}  Vel {:>7}\n{path}\n\
             Main {:>5.0}%  Fuel {:>5.0}%\n{}Thrusters {}\nAutopilot {}",
            ship.name,
            height(state.position.length()),
            Distance(state.velocity.length()).to_string(),
            100.0 * gauges.main_engine(ship.parts),
            100.0 * gauges.fuel(ship.parts),
            ship.devices.rows(),
            ship.small,
            programs.collect::<Vec<_>>().join(", "),
        ))
    };
    let news = write();
    let (mut text, parent) = text.into_inner();
    // Without a ship there is no box.
    if let Ok(mut visibility) = boxes.get_mut(parent.0) {
        visibility.set_if_neq(match news {
            Some(_) => Visibility::Inherited,
            None => Visibility::Hidden,
        });
    }
    text.set_if_neq(Text(news.unwrap_or_default()));
}
```

The closure `write` returns an `Option`, and each `?` in it is a question that may have no answer.
Is there a ship with a pilot? Does it orbit something that has a mass? If one answer is no, there is
nothing to write, and the box disappears. Without the closure there would be a nest of `if let`.
(`Devices` writes about the wheels, the air brake and the trim, for the flights of Volume 3.)

`Low` and `High` come from `Orbit::from_state` of Volume 1. The system computes the whole orbit from
place and velocity in every frame, during a burn as well. That is a handful of formulas. So the
numbers in the box change while the engine runs, and you can stop when they are what you want.

> [!NOTE]
> **Different from the original.** Orbiter has no such box. It shows these numbers on the head-up
> display and on the screens in the cockpit. The box stays in our program for everybody who looks at
> a ship from outside.

## At work

The scenario of this chapter is also a test. The example loads the same file as the program, with
the Sun, the Moon and all planets, but without a window:

```rust
/// Loads the scenario.
fn begin(orbiter: &Installation) -> Result<Self, Failure> {
    let own = Installation::new(concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios"));
    let loaded = Loaded::from_file(orbiter, own.read("first-flight.scn")?)?;
    let start = loaded.scenario.date.ok_or("a date")?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start });
    loaded.spawn(app.world_mut(), start);
    let world = app.world();
    let ship = world.resource::<Focus>().0.ok_or("a ship")?;
    let earth = world.get::<Orbits>(ship).ok_or("an orbit")?.0;
    Ok(Self { app, ship, earth })
}
```

Then it plays the pilot. A list says which key to hold, and for how long:

```rust
/// Holds one control after the other.
fn fly(&mut self, program: &[Hands]) {
    /// The length of a step, in seconds.
    const STEP: f64 = 0.05;
    for &(control, seconds) in program {
        for _ in 0..(seconds / STEP).round() as u32 {
            let pilot = self.app.world_mut().get_mut::<Pilot>(self.ship);
            if let (Some(mut pilot), Some(control)) = (pilot, control) {
                pilot.hold(control, 1.0);
            }
            advance(self.app.world_mut(), STEP);
        }
    }
}
```

```rust
/// A tap on a key, in seconds.
const TAP: f64 = 0.2;
/// The burn, in seconds.
const LONG: f64 = 41.25;

/// The four experiments: how to turn, and where the push goes, forward and up.
const EXPERIMENTS: [(&str, &[Hands], [f64; 2]); 4] = [
    ("forward", &[], [1.0, 0.0]),
    (
        "backward",
        &[(UP, TAP), (NOTHING, 18.45), (DOWN, TAP)],
        [-1.0, 0.0],
    ),
    (
        "outward",
        &[(UP, TAP), (NOTHING, 9.15), (DOWN, TAP)],
        [0.0, 1.0],
    ),
    (
        "inward",
        &[(DOWN, TAP), (NOTHING, 9.15), (UP, TAP)],
        [0.0, -1.0],
    ),
];
```

There is no shortcut into the physics here. `Pilot::hold` is the same function that your keys call.
The small thrusters turn the ship, it needs its 9 seconds, and only then the main engine burns.

## How we know

What should come out of such a burn? Theory has an answer for an ideal push: at one instant, the
velocity changes by 1000 m/s in the right direction, and from then on only the Earth pulls. The
example computes this with the formulas of Volume 1, for the moment in the middle of the burn:

```rust
let mut flight = Flight::begin(&orbiter)?;
// A push without any duration, in the middle of the burn.
let before = flight.seen(flight.ship, flight.earth);
let orbit = Orbit::from_state(before, flight.mu());
let mut theory = orbit.state_at(30.0 + LONG / 2.0);
let (forward, up) = (theory.velocity.normalize(), theory.position.normalize());
theory.velocity += 1000.0 * (ahead * forward + outward * up);

flight.fly(turn);
let turning: f64 = turn.iter().map(|(_, seconds)| seconds).sum();
flight.fly(&[(NOTHING, 30.0 - turning)]);
let nose = flight.nose();
flight.fly(&[(BURN, LONG)]);
let flown = flight.seen(flight.ship, flight.earth);
```

And this is the comparison, in degrees, kilometers and minutes:

```text
                          flown                  in theory
burn       nose     low     high  period      low     high  period
forward     0.0   2000.1   9550.1  222.03   2000.0   9551.2  222.05
backward  180.0  -1547.0   1999.9   88.88  -1547.2   2000.0   88.88
outward    90.2    932.8   3406.5  130.92    940.4   3418.7  131.15
inward    -90.2    932.8   3406.5  130.92    940.4   3418.7  131.15
```

Forward and backward agree within about one kilometer. That is what remains of 41 seconds of
burning, during which the ship travels nearly 300 kilometers, and of the pull of everything that is
not the Earth.

The other two are 12 kilometers off at the top. Look at the column with the nose. The turn was a tap
of 0.2 seconds and a wait of 9.15 seconds, and that makes 90.2 degrees and not 90. The nose looks *backward*
by a fifth of a degree, so 3.5 of the 1000 m/s push against the direction of flight. Theory with
90.2 degrees gives 933.5 and 3408.0 kilometers, and the difference is down to one and a half
kilometers. You have just seen what the rule is worth: a tiny part of the push, but along the path,
does more than all the rest that is not ideal. This is why real missions measure their direction
very carefully before a burn.

You will not fly so exactly, and you do not have to. Do the four experiments with your own hands,
write down `Low` and `High`, and compare them with the table.

## What it leaves out

- The view from the seat, the horizon, and marks for the direction of flight (Chapter 9).
- Autopilots, which turn and hold the ship for you (Chapter 8).
- Landing. In this volume the Earth has no air, and its surface only stops what falls on it (Volume
  3).
- Docking. The port on the back is there, but nothing happens when two ports meet (Chapter 14).

## Summary

- A complete ship is one value of type `Design`.
- To turn: tap, wait, and tap the other way.
- After a burn you always come back to where you burned. The effect is largest on the other side of
  the orbit.
- Forward raises the other side, and backward lowers it. Outward and inward shift the orbit
  sideways.
- To change the size of an orbit, push along it. Across it, only the square of the push counts.
- Two ships near each other are on two orbits. The straight way from one to the other is not
  straight.
- A flight can be written down as a list of keys and seconds, and tested without a window.

## Exercises

1. How long do you have to burn forward from this orbit to leave the Earth for good? Compute it, and
   then try it: `High` shows a line when you are free. *Hint:* the speed to escape is $\sqrt{2}$
   times the circular speed. The formula for the time of a burn is in Chapter 4.
2. You want to come home, and the air begins at 100 kilometers. How strong must the burn backward
   be, at least? *Hint:* the lowest point of the new orbit is at 100 kilometers, and the highest one
   is where you are.
3. After the first experiment you change your mind. You want your old circular orbit back. Where do
   you burn, when, in which direction, and how strongly? Fly it. *Hint:* where do the old and the
   new orbit touch?
4. Fly to the station again with 0.8 m/s, and this time arrive at its height. *Hint:* on the way you
   rise by 42 meters in 250 seconds. Give the ship a second, much smaller push before it leaves. In
   which direction?
5. Write a ship of your own without a line of Rust: a class file with a mass, a tank, engines and
   the mesh of the ShuttlePB. Put it into the folder `Config/Vessels` of the original's files, and
   change the word `ShuttlePB` in the scenario to its name. *Hint:* Volume 1, Appendix F lists the
   words that a class file knows.
