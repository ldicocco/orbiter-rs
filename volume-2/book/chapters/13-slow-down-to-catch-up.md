# Chapter 13 · Slow Down to Catch Up

On June 3, 1965, James McDivitt tried to fly his Gemini capsule to the burnt-out stage of its own
rocket. It was not far away, a bit more than a hundred meters by his estimate. He pointed the nose
at it and pushed. The stage did not come closer. He pushed again, and the distance grew. When nearly
half of the propellant was gone, he gave up.

He was an excellent pilot. The stage did not make it easy: it still blew off gas, and there was no
radar on board. But he also flew as every pilot flies, and as you would walk to a door. In space
this leads away from the door. Half a year later, Gemini 6A met Gemini 7 and came as close as 30
centimeters, with the same capsule and with other rules.

These rules are the subject of this chapter. The strangest one is the title: if you want to catch up
with somebody, brake.

**In this chapter you will learn:**

- why a ship that pushes forward falls behind
- how to choose an orbit that arrives at the right time
- what motion looks like from a window of the station
- how to come closer in the last kilometers, and what each way costs
- how the Sync Orbit MFD finds the meeting
- how to compute a push that arrives at a given place at a given time

## The race around the planet

Your ship and the station fly on the same circle, and the station is ahead by an angle $\theta$.
Both have the same speed, so the distance never changes.

You push forward. The place of the burn stays on your orbit and the opposite side rises (Chapter 7).
The orbit is larger now, and by Kepler's third law a larger orbit takes longer. After one revolution
you are back at the place of the burn, but later than before. The station has gained on you.

So do the opposite. Brake, and your orbit becomes smaller and quicker. If a revolution takes less
time by just the part that the station is ahead, both of you are at the same place afterward:

![The station is 40 degrees ahead. The ship brakes, takes a shorter orbit, and is back after one revolution at the same time as the station.](../images/ch13-phasing.svg)

You do not have to do it in one revolution. If you take $k$ of them, each one has to gain only a
part of the angle, and the new period is

$$
T' = T\left(1 - \frac{\theta}{2\pi k}\right).
$$

From the period follows the size of the orbit, $a' \propto T'^{\thinspace 2/3}$, and from the size the speed
at the place of the burn, by the vis-viva equation. At the end you undo the burn, with the same
number of meters per second forward.

Patience is cheap, and near a planet you often have no choice. The orbit in the picture is 3900
kilometers high. The Space Station flies at 407, and there is not much room below it. A program of
this chapter makes a table for a station that is 40 degrees ahead:

```text
the station is 40.0° ahead
revolutions  burn, m/s  lowest, km  hours
          1     -320.2        -620    1.4
          2     -150.6        -103    2.9
          3      -98.4          67    4.5
          4      -73.1         152    6.0
          5      -58.2         203    7.5
          6      -48.3         236    9.1
```

With one or two revolutions the way leads through the ground. With three it leads through the air.
Five is the first number that is high enough. It takes seven and a half hours.

For small differences there is a simple rule. If your orbit is smaller by $\Delta a$ in its mean
radius, you gain on each revolution the distance

$$
\Delta s = 3\pi\thinspace \Delta a,
$$

nearly ten times the difference in height. Real flights to the station use it all the time. A
capsule waits in a low orbit, about a hundred kilometers too low, and lets the station come closer
by itself, eight degrees per revolution.

## Seen from the station

In the last kilometers the picture of two orbits around the Earth does not help anymore. Two huge
ellipses that differ by a few hundred meters look the same. It is better to sit at a window of the
station and to look at the ship.

The station goes around the Earth with $n = 2\pi/T$ radians per time, and its window turns with it.
So we are in a turning frame, with two forces that a turning observer sees (Volume 1, Chapter 14).
Let $x$ be the distance forward along the orbit and $y$ the distance away from the Earth.

- A ship at a larger distance from the Earth is pulled down less, and the centrifugal force pulls it
  out more. On the orbit of the station both are equal. Outside of it the second one wins, by
  $3n^2 y$.
- A ship that moves in a turning frame feels the Coriolis acceleration, at a right angle to its
  motion and twice $n$ times its speed. If it moves forward it is lifted, and if it moves up it is
  held back.

This is all, as long as the ship is much nearer to the station than to the center of the Earth:

$$
\ddot x = -2 n \dot y, \qquad \ddot y = 3 n^2 y + 2 n \dot x.
$$

George Hill found these equations in 1878 for the Moon, and William Clohessy and Robert Wiltshire
used them in 1960 for satellites. At a right angle to the plane of the orbit there is only
$\ddot z = -n^2 z$. The ship swings from one side to the other like a pendulum, once in each
revolution.

They have a solution without any steps in time, which is in Appendix A. Here is what it says about a
ship that leaves the station with one meter per second:

![Where a ship goes in one revolution if it leaves the station with 1 m/s in four directions. The dots are a quarter of a revolution apart.](../images/ch13-pushes.svg)

Follow the ship that is pushed forward. It moves ahead for ten minutes. The Coriolis acceleration
lifts it, and holds it back as it climbs. After that it still climbs, but it does not get ahead any
more, and begins to fall behind. After one revolution it is 16.6 kilometers *behind* the station.

A ship that is pushed up or down makes a loop and comes back by itself. That is strange, but very
useful.

## Why pointing at it fails

Now we can repeat the attempt of 1965. A ship is at rest, 500 meters behind the station. Every five
minutes its pilot points the nose at the station and pushes with a quarter of a meter per second:

![Two ways from a place 500 meters behind the station. The dots are pushes toward it, five minutes apart.](../images/ch13-aiming.svg)

It looks good for ten minutes. A third of the way is done. But each push also lifts the orbit, and
the ship climbs away over the station's head. The pilot sees the station below and points the nose
down, too. This is too late and too little. After 40 minutes the ship is three kilometers away, and
two meters per second are spent.

The other way costs 0.14 m/s. It is one push, straight down to the Earth. The ship sinks a little,
moves forward because it is lower, and swings up again. After half a revolution it is at the
station, and it was never aimed there.

## Three ways to come closer

![Three ways from 3 km behind the station to the station. The faster, the more expensive.](../images/ch13-approaches.svg)

- **Push backward.** The ship sinks, overtakes from below, and comes up. It takes one revolution and
  costs a third of a meter per second. This is the race around the planet once more, seen from a
  window.
- **Push toward the Earth.** Half a revolution, and about five times the price. This way is safe. If
  the engine does not start again at the other end, the ship swings back to the place where it came
  from. Exercise 4 compares both.
- **Fly straight.** A quarter of an hour. But the Coriolis acceleration pushes all the time, and the
  engine has to hold the ship on the line. That costs more than ten meters per second. Within a
  hundred meters it is the normal way, because there is not much time in which the orbit could do
  something.

## In Orbiter

The instrument for the race is *Sync Orbit*, in `MfdSync.cpp`. It draws both orbits and compares
arrival times:

![The Sync Orbit MFD, drawn by the functions of this chapter, four minutes after the ship has braked. After five revolutions, ship and station are at the axis at the same time.](../images/ch13-screen.svg)

- `Ref` is the *reference axis*, a line from the center of the Earth. It is the place where you want
  to meet. The button `MOD` chooses it: a crossing of the two orbits, the lowest or the highest
  point of your orbit (`Sh`) or of the target's (`Tg`), or any direction that you turn by hand
  with `R-` and `R+`. `RAnm` is its angle from your lowest point.
- `DLng` says how far the target is ahead. Below it are the distance and the relative speed.
- The list on the right has the seconds until your ship is at the axis, `Sh-ToR`, and until the
  target is there, `Tg-ToR`, for this and the following revolutions. The two times that are closest
  to each other are yellow, and `DTmin` is the difference between them.
- `RInc` is the angle between the planes. It is red if it is more than one degree. Then use the
  Align MFD first.

To fly the race, choose `Sh apoapsis`, because you brake at the place that becomes your highest
point. Hold the engine backward and look at the two times in the last row of the list. When they are
the same, stop. One second of `DTmin` is 7.7 kilometers.

The original has a small mistake here. The time until the target is at the axis has to be between
zero and one period. If it is too small, the program adds a period. If it is too large, it should
subtract one, but it adds one in this case as well. This happens nearly never, so nobody noticed. We
write `rem_euclid`, which has no cases.

## In Rust

The maneuvers are in a module `rendezvous` of `orbiter-core`. The race is a formula:

```rust
/// An orbit on which a ship gets back to the place of its burn at the same time as another
/// ship, which was ahead of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phasing {
    /// The change of speed, in m/s: negative is backward. The same burn in the other
    /// direction ends the race.
    pub burn: f64,
    /// The distance of the opposite side from the center, in meters.
    pub opposite: f64,
    /// The time until both meet, in seconds.
    pub time: f64,
}

impl Phasing {
    /// For two ships on the same circle, after so many revolutions of the one behind. The
    /// other one is ahead of it by the angle `lead`. If that is more than 232 degrees for
    /// each revolution, no orbit is short enough, and `burn` is not a number.
    pub fn new(mu: f64, radius: f64, lead: f64, revolutions: u32) -> Self {
        let speed = (mu / radius).sqrt();
        let part = 1.0 - lead / (TAU * f64::from(revolutions));
        let axis = radius * part.powf(2.0 / 3.0);
        Self {
            burn: (mu * (2.0 / radius - 1.0 / axis)).sqrt() - speed,
            opposite: 2.0 * axis - radius,
            time: f64::from(revolutions) * part * TAU * radius / speed,
        }
    }
}
```

A negative `lead` works, too. Then the target is behind, and the burn is forward.

**Where do two orbits cross?** In the original this takes more than twenty lines: a quadratic
equation for the sine of the angle, two solutions, and a test to find out which cosine belongs to
which. There is a simpler way to see it. The equation of an orbit from Volume 1, Chapter 7, turned
around, is

$$
\frac{1}{r} = \frac{1 + e\cos\nu}{p}.
$$

So $1/r$ is a wave that goes once around the circle. The second orbit has another wave with the same
length. The difference of two such waves is a wave again, and we look for the angles where it is
zero. This is one arc cosine:

```rust
/// The angles from the periapsis of the first orbit where both have the same distance from
/// the center. The periapsis of the second orbit is at the angle `turn`.
pub fn crossings(one: &Orbit, other: &Orbit, turn: f64) -> Option<[f64; 2]> {
    // On an orbit, 1/r is a wave around the circle. So is the difference of two of them:
    // height · cos(angle - top) + shift.
    let [p, q] = [one, other].map(|orbit| 1.0 / orbit.semi_latus_rectum);
    let [e, f] = [one, other].map(|orbit| orbit.elements.eccentricity);
    let (sin, cos) = turn.sin_cos();
    let (along, across) = (e * p - f * q * cos, -f * q * sin);
    let (height, top) = (along.hypot(across), across.atan2(along));
    let away = (-(p - q) / height).acos();
    // If one orbit is inside of the other, the arc cosine is not a number.
    away.is_finite().then_some([top + away, top - away])
}
```

If one orbit is inside of the other, the wave never reaches zero, and `acos` gets a number outside
of its range. The result is not a number, and the function returns `None`.

**Which times are closest?** The original has two loops, one in the other, and two variables for the
best pair. An iterator over all pairs says the same without variables that change:

```rust
let periods = [period, other_period];
let race = Self {
    angle,
    first,
    periods,
    best: [0, 0],
};
let counts = 0..settings.length;
let pairs = counts
    .clone()
    .flat_map(|ship| counts.clone().map(move |target| [ship, target]));
let gap = |pair: &[u32; 2]| race.gap(*pair).abs();
let best = pairs.min_by(|one, other| gap(one).total_cmp(&gap(other)));
Ok(Self {
    best: best.unwrap_or_default(),
    ..race
})
```

**Seen from the window.** For the last kilometers we need the motion relative to the station. The
places are in the frame of the simulation, and we have to turn them into the axes of the window:

```rust
/// The axes of a ship in an orbit: x forward along the orbit, y away from the planet, and z
/// to the normal side. The matrix turns these axes into those of space.
pub fn orbit_axes(ship: StateVector) -> DMat3 {
    let up = ship.position.normalize();
    let normal = ship.angular_momentum().normalize();
    DMat3::from_cols(up.cross(normal), up, normal)
}

/// The motion of a ship as its target on a circular orbit sees it. The axes are
/// those of [`orbit_axes`] for the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relative {
    /// Where the ship is, in meters. Along the orbit this is the length of the arc.
    pub position: DVec3,
    /// How fast this changes, in m/s.
    pub velocity: DVec3,
}

impl Relative {
    /// From the motions of both around the planet.
    pub fn new(target: StateVector, ship: StateVector) -> Self {
        let radius = target.position.length();
        let to_axes = orbit_axes(target).transpose();
        let [place, motion] = [ship.position, ship.velocity].map(|v| to_axes * v);
        let distance = place.length();
        let climb = place.dot(motion) / distance;
        // The angles forward and to the side, as seen from the center, and their changes.
        let flat = place.x.hypot(place.y);
        let ahead = place.x.atan2(place.y);
        let ahead_rate = (motion.x * place.y - place.x * motion.y) / flat.powi(2);
        let aside = place.z.atan2(flat);
        let aside_rate = (motion.z - climb * place.z / distance) / flat;
        // The target turns around the planet, and it climbs if its orbit is not a circle.
        let rate = target.angular_momentum().length() / radius.powi(2);
        let rise = target.position.dot(target.velocity) / radius;
        Self {
            position: DVec3::new(radius * ahead, distance - radius, radius * aside),
            velocity: DVec3::new(
                radius * (ahead_rate - rate) + rise * ahead,
                climb - rise,
                radius * aside_rate + rise * aside,
            ),
        }
    }
}
```

There is a trick in this function. The simple way would be to subtract both places and to turn the
result. But an orbit is round. A ship ten kilometers behind on the same orbit would seem to be seven
meters below the station, and at a thousand kilometers the numbers would mean nothing. So we measure
around the circle: `x` is an angle times the radius, and `y` is the difference of the distances
from the center. Then a ship on the same orbit has $y = 0$, however far away it is.

The solution of Clohessy and Wiltshire is one function:

```rust
impl Relative {
    /// Where the ship is later, if no engine burns. The target flies around the planet with
    /// `rate` radians per second. These are the equations of Clohessy and Wiltshire.
    pub fn after(self, rate: f64, time: f64) -> Self {
        let DVec3 { x, y, z } = self.position;
        let DVec3 { x: u, y: v, z: w } = self.velocity / rate;
        let turned = rate * time;
        let (sin, cos) = turned.sin_cos();
        let rest = 1.0 - cos;
        Self {
            position: DVec3::new(
                x - 6.0 * (turned - sin) * y + (4.0 * sin - 3.0 * turned) * u
                    - 2.0 * rest * v,
                (4.0 - 3.0 * cos) * y + 2.0 * rest * u + sin * v,
                z * cos + w * sin,
            ),
            velocity: rate
                * DVec3::new(
                    -6.0 * rest * y + (4.0 * cos - 3.0) * u - 2.0 * sin * v,
                    3.0 * sin * y + 2.0 * sin * u + cos * v,
                    w * cos - z * sin,
                ),
        }
    }
}
```

And now the question of the pilot. Not "where will I be?", but "how do I have to push to be *there*
in ten minutes?" The solution is linear in the velocity, so we can turn it around. First let the
ship drift without any velocity and look how far the goal is away from the end of this way. This
distance has to come from the velocity. Forward and up are mixed, so these are two equations for two
unknown numbers:

```rust
impl Relative {
    /// The velocity that the ship needs here to be at the `goal` after `time` seconds. A
    /// push to the side has no effect at all after half a revolution or a whole one.
    pub fn velocity_to(self, goal: DVec3, rate: f64, time: f64) -> DVec3 {
        let turned = rate * time;
        let (sin, cos) = turned.sin_cos();
        let still = Self {
            velocity: DVec3::ZERO,
            ..self
        };
        // How far the goal is from the place where the ship would drift without any motion.
        let miss = rate * (goal - still.after(rate, time).position);
        // Two equations with two unknown numbers: forward and up depend on each other.
        let (a, b) = (4.0 * sin - 3.0 * turned, 2.0 * (1.0 - cos));
        let all = a * sin + b * b;
        DVec3::new(
            (sin * miss.x + b * miss.y) / all,
            (a * miss.y - b * miss.x) / all,
            miss.z / sin,
        )
    }
}
```

These few lines are the core of every automatic approach.

> [!NOTE]
> **Different from the original.** Orbiter computes the angle between both orbits from their
> elements, which is not exact if the planes are different. We let both ships look at the same line
> in space. If one of the orbits is open, our display says so.

## At work

The program `ch13_rendezvous` flies the scenario `behind-the-station.scn`: a ShuttlePB in the orbit
of the Space Station, 40 degrees behind it. It uses the pilot program from the last chapter, which
gets a new ability. It can push in any direction with the small thrusters, while the nose stays
where it is:

```rust
impl Flight {
    /// Changes the velocity with the small thrusters, which push in all directions. The
    /// ship can point anywhere while they do it.
    pub fn push(&mut self, change: DVec3) {
        let attitude = self.app.world().get::<Attitude>(self.ship);
        let Attitude(Turning { attitude, .. }) = attitude.expect("a ship");
        let [x, y, z] = (attitude.inverse() * change).to_array();
        let mass = self.mass();
        let mut orders = [
            (x, [Group::Right, Group::Left]),
            (y, [Group::Up, Group::Down]),
            (z, [Group::Forward, Group::Back]),
        ]
        .map(|(speed, [plus, minus])| {
            let group = if speed < 0.0 { minus } else { plus };
            // The seconds for which this group has to burn.
            (group, speed.abs() * mass / self.cockpit().thrust(group))
        });
        // As the pilot does with a key: now the small thrusters move the ship.
        let mut ship = self.app.world_mut().entity_mut(self.ship);
        ship.insert(SmallThrusters::Move);
        const STEP: f64 = 0.1;
        while orders.iter().any(|(_, rest)| *rest > 0.0) {
            let pilot = self.app.world_mut().get_mut::<Pilot>(self.ship);
            let mut pilot = pilot.expect("a pilot");
            for (group, rest) in &mut orders {
                pilot.hold(Control::Fire(*group), (*rest / STEP).clamp(0.0, 1.0));
                *rest -= STEP;
            }
            advance(self.app.world_mut(), STEP);
        }
    }
}
```

The race looks at the numbers of the Sync Orbit MFD. The main engine brakes until ten seconds are
left, and the small thrusters do the rest:

```rust
/// What the Sync Orbit MFD shows for the highest point of the own orbit.
fn race(flight: &Flight) -> Race {
    let (ship, mu) = flight.motion(flight.ship);
    let (station, _) = flight.motion(flight.station);
    let settings = Settings {
        axis: Axis::OwnApoapsis,
        ..Settings::default()
    };
    Race::new(&settings, mu, [ship, station]).expect("two closed orbits")
}

/// Brakes until both will be at the same place after so many revolutions, and flies there.
fn catch_up(flight: &mut Flight, revolutions: u32) {
    let meeting = [revolutions - 1; 2];
    // The ship shall come a little later than the station.
    let gap = |flight: &Flight| race(flight).gap(meeting) - 0.5;
    flight.point(Direction::Retrograde);
    flight.wait(60.0);
    flight.burn(1.0, |flight| gap(flight) < 10.0);
    // The last meter per second with the small thrusters.
    while gap(flight) > 0.0 {
        let back = -flight.motion(flight.ship).0.velocity.normalize();
        flight.push(0.01 * back);
    }
    report(flight, "braked");
    flight.point(Direction::Prograde);
    for passage in 1..=revolutions {
        flight.wait(1000.0);
        let orbit = flight.orbit();
        flight.wait(orbit.time_to_apoapsis(0.0).unwrap_or(0.0));
        report(flight, &format!("revolution {passage}"));
    }
}
```

Note the half second in `gap`. Never aim at a station from thousands of kilometers away. If
everything went well except the last burn, you would hit it with 58 meters per second. So the ship
shall come half a second later, and this is four kilometers behind.

```text
what              forward, m    up, m      m/s    spent
start                 -4.734M    161.8     2.29      0.0
braked                -4.734M     3.88    58.86     58.5
revolution 1          -3.787M    144.3    58.66     58.7
revolution 2          -2.841M    186.0    58.49     58.7
revolution 3          -1.895M    175.0    58.33     58.7
revolution 4          -949.5k    111.5    58.18     58.7
revolution 5          -3.585k    -3.28    58.03     58.7
burned                -3.725k     1.81     1.08    116.6
40 minutes later       -501.0     0.59     1.18    119.1
10 minutes later       -99.94     0.04     0.70    121.1
stopped                -98.89     0.29     0.00    122.1
```

Look at the lines of the revolutions. The ship gains 946 kilometers each time. After 7.5 hours and
more than 200,000 kilometers it arrives where it should, 3.6 kilometers behind the station and at
the same height. The second burn makes it as fast as the station.

Two approaches do the rest, each with a correction after half of its time:

```rust
/// Flies to a place near the station in so many seconds, with a correction on the way.
pub fn approach(flight: &mut Flight, goal: DVec3, seconds: f64) {
    for rest in [seconds, seconds / 2.0] {
        let now = relative(flight);
        let velocity = now.velocity_to(goal, rate(flight), rest);
        push(flight, velocity - now.velocity);
        flight.wait(seconds / 2.0);
    }
}

/// Changes the velocity by a vector in the axes of the station.
pub fn push(flight: &mut Flight, change: DVec3) {
    let (station, _) = flight.motion(flight.station);
    flight.push(orbit_axes(station) * change);
}

/// How fast the station goes around, in radians per second.
pub fn rate(flight: &Flight) -> f64 {
    let (station, _) = flight.motion(flight.station);
    station.angular_momentum().length() / station.position.length_squared()
}
```

```rust
for (goal, minutes) in [(-500.0, 40.0), (-100.0, 10.0)] {
    approach(&mut flight, DVec3::X * goal, 60.0 * minutes);
    report(&flight, &format!("{minutes} minutes later"));
}
let velocity = relative(&flight).velocity;
push(&mut flight, -velocity);
report(&flight, "stopped");
```

The goals were 500 and 100 meters, and the ship is at 501 and 99.94. Everything together has cost
122 m/s, and 116 of them are the two burns of the race. The last four kilometers cost less than six.

Fly it yourself now. In the scenario, the right display shows Sync Orbit. Turn retrograde, go down
to a tenth of the thrust for the end of the burn, and let the time run. You will need the Orbit MFD
on the left when you arrive: burn prograde at the highest point until both orbits are the same.

## How we know

**The race.** From the burn of `Phasing` a test computes the new orbit with the functions of Volume
1, and lets both ships fly for the time that it promises. They are at the same place, up to a meter.

**The crossings.** Two orbits with different sizes, shapes and directions have the same distance
from the center at both angles, up to twelve digits. For an orbit inside of the other, and for two
equal orbits, there is no answer.

**The display.** For each of the seven reference axes, a test lets ship and target fly for the times
in the list. Both have to be in the direction of the axis. At a crossing they really meet.

**The window.** The equations of Clohessy and Wiltshire are an approximation, and Kepler's orbits
are exact. A ship begins half a kilometer above the station and one kilometer behind it, and a test
compares both ways for a tenth, half and a whole revolution. The difference is less than two
thousandths of the way. Another test checks the velocities. They must be the changes of the places,
even if the station climbs because its orbit is not a circle. This test exists because the first
version of the function forgot it. The station climbed with one meter per second, the program
thought that the ship was sinking, and corrected something that was not wrong.

**And the flight.** The final distances are the best test of everything together.

## What it leaves out

- A planner that finds the plane, the race and the approach in one plan. Chapter 19 builds such a
  flight.
- A picture of the relative motion, like the second figure, as a display. The original has none, and
  it would explain more than the numbers. You have all the parts: a mode of your own from Chapter
  10, and `Relative`.
- Stations on orbits that are far from a circle. There are equations for them, too, but they are
  longer.
- The last hundred meters. There the station is not a point anymore. It has a port with a direction,
  and you have to arrive slowly and straight. This is docking, the next chapter.

## Summary

- A push forward makes the orbit larger and slower. To catch up, brake. To let somebody catch up,
  push forward.
- For a target ahead by $\theta$ and a meeting after $k$ revolutions, the new period is
  $T(1 - \theta/2\pi k)$.
- A ship that is lower by $\Delta a$ gains $3\pi\thinspace \Delta a$ per revolution.
- Near the station, the equations of Hill, Clohessy and Wiltshire describe the motion, and a pilot
  can turn them around to compute a push.
- A push toward the Earth or away from it makes a loop that comes back. A push along the orbit leads
  away.
- Do not aim at the station from far away. Aim behind it.

## Exercises

1. You are 40 degrees behind the station. This is the same as 320 degrees ahead. You could also push
   forward and let the station come around to you. What does this cost, with 5 and with 15
   revolutions? And what do you do if you are 20 degrees ahead? *Hint: `Phasing::new` with a
   negative angle.*
2. Derive the rule $\Delta s = 3\pi\thinspace \Delta a$ from Kepler's third law. How many degrees per
   revolution does a ship gain that is 100 kilometers below the station? *Hint: if $a$ changes by
   one percent, $T$ changes by one and a half.*
3. A push forward of one meter per second brings a ship nearer to something ahead, but only for a
   while. How far does it get at most, when is this, and how high is it then? What does this say
   about the pilot who aims? *Hint: at the farthest point the forward velocity is zero.*
4. You are 500 meters behind the station and want to stop 100 meters behind it. Compare the way with
   a push backward, in a whole revolution, and the way with a push toward the Earth, in half of one.
   What happens in each case if the engine does not start again at the end?
5. The planes of two orbits differ by a tenth of a degree. How far away from the station's orbit
   does the ship swing, and how fast is it when it goes through the plane? Why does the display
   become red at one degree?
