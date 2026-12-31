# Chapter 5 · The Space Shuttle Atlantis

All ships so far had engines from the future. A Delta-glider flies to the Moon with a few tonnes of
fuel, and the Shuttle-A lifts 120 tonnes of cargo and itself. The Space Shuttle is different. It
flew, 135 times, and its numbers are real. Its main engines throw their gas out at 4.4 kilometers
per second, and no chemical engine does this much better. So most of what stands on the pad is there
to be burned.

In Orbiter the shuttle is a ship in four pieces: an orbiter with wings, a tank, and two boosters.
Each is a vessel of its own. They start as one body. On the way the boosters leave, and later the
tank. All that time an autopilot has to balance a stack whose center of mass moves by meters.

The original has this autopilot, and its source is a pleasure to read. We port it here, and then we
do something new in this book: we compare a whole flight with one that the original has recorded.

**In this chapter you will learn:**

- why a rocket for orbit is mostly fuel, with the numbers of a real one
- why engines must push through the center of mass, and how a computer finds it without looking
- how an autopilot flies into orbit from a table with twenty rows
- how several ships become one, and come apart in flight
- how to find the angles of a robot arm by trying
- what a recorded flight can prove, and what it cannot

![The shuttle one minute after its launch, ten kilometers above the coast of Florida. It flies on its back.](../images/screens/ch05-launch.png)

## Two thousand tonnes

`ch05_shuttle` starts the scenario "Atlantis Ascent AP" of the original and weighs what stands on the
pad:

```text
                   empty  propellant
STS-101           82.6 t      13.4 t
STS-101_ET        29.9 t     728.7 t
STS-101-SRB1      87.6 t     501.7 t
STS-101-SRB2      87.6 t     501.7 t
together         287.7 t    1745.5 t
```

![The masses of the Space Shuttle at launch, as in the original's source. Of 2028 tonnes, 91 are the orbiter.](../images/ch05-masses.svg)

The orbiter of this scenario carries a satellite of five tonnes, which the figure leaves out. Of the
2033 tonnes on the pad, 1746 are propellant. That is 86 percent. When the main engines stop, eight
minutes later, only 153 tonnes are left.

At launch, the two boosters and the three main engines push with 28.4 meganewtons, and the boosters
give 82 percent of it. The thrust is 1.43 times the weight. That does not sound like much, and it
does not have to be. In every second the shuttle burns eleven tonnes, and with the same thrust it
becomes faster and faster.

The boosters are solid rockets. Nobody can throttle them. How they burn was decided when their
propellant was poured, and it is a table:

```rust
/// How long the main engines run before the boosters burn, in seconds: they need this
/// time to reach their full thrust. C++: `SRB_STABILISATION_TIME`.
pub const START: f64 = 4.0;
/// When the boosters leave, in seconds after liftoff. C++: `SRB_SEPARATION_TIME`.
pub const BOOSTERS_LEAVE: f64 = 126.0;

/// The thrust of a booster, as a part of its largest thrust, some seconds after it was lit.
/// Nobody can throttle a solid rocket: this curve is the shape of its propellant.
/// C++: `Atlantis_SRB::ThrustProfile`.
pub fn booster(time: f64) -> f64 {
    const BURN: [[f64; 2]; 9] = [
        [0.0, 0.9153],
        [8.0, 0.9772],
        [22.0, 1.0],
        [50.0, 0.7329],
        [78.0, 0.8306],
        [110.0, 0.5375],
        [117.0, 0.1954],
        [126.0, 0.05],
        [135.0, 0.0],
    ];
    if time > 0.0 { read(&BURN, time) } else { 0.0 }
}

/// The lever of the main engines, some seconds after liftoff. They run with less thrust
/// while the air presses hardest. From 400 seconds on, a [`Limiter`] takes over.
/// C++: `AscentAP::SSMEThrustProfile`.
pub fn main_engines(time: f64) -> f64 {
    const LEVER: [[f64; 2]; 5] = [
        [0.0, 1.0],
        [35.0, 1.0],
        [42.0, 0.67],
        [70.0, 0.67],
        [77.0, 1.0],
    ];
    if time < 0.0 {
        ((START + time) * 0.4).clamp(0.0, 1.0)
    } else {
        read(&LEVER, time)
    }
}

/// When the acceleration has to be limited, in seconds after liftoff.
pub const LIMITED_FROM: f64 = 400.0;
```

`read` draws straight lines between the rows. Between 22 and 50 seconds the boosters lose a quarter
of their thrust, and the main engines go down to two thirds from 42 to 70 seconds. Both do it for
the same reason. The shuttle is now so fast, and the air still so dense, that the pressure of the
wind is at its highest. The propellant was given a shape that burns more slowly just then.

![The acceleration that the crew feels during the ascent. The engines are throttled twice: once to protect the ship from the air, and at the end to protect the crew.](../images/ch05-acceleration.svg)

At the end, there is another limit. The tank is almost empty. The three engines that had to push
almost 700 tonnes after the boosters were gone now push 200. The people inside, and much of the
ship, are made for 3 g. So the autopilot measures how the speed grows and pulls the levers back:

```rust
/// Keeps the acceleration at 3 g while the tank becomes empty.
/// C++: `AscentAP::SSMEThrustProfile`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limiter {
    /// The speed over the ground at the last step, in m/s.
    speed: f64,
    /// The acceleration at the last step, in m/s².
    acceleration: f64,
}

impl Limiter {
    /// Begins with a speed over the ground.
    pub fn new(speed: f64) -> Self {
        Self {
            speed,
            acceleration: 0.0,
        }
    }

    /// The new place of the lever, from the old one and from the speed after a step.
    pub fn lever(&mut self, lever: f64, speed: f64, step: f64) -> f64 {
        /// The largest acceleration, in m/s².
        const WANTED: f64 = 29.5;
        let acceleration = (speed - self.speed) / step;
        let change = (acceleration - self.acceleration) / step;
        *self = Self {
            speed,
            acceleration,
        };
        let faster = -0.05 * (acceleration - WANTED) - 0.01 * change;
        (lever + faster * step).clamp(0.0, 1.0)
    }
}
```

The first term looks at the error: too much acceleration, less thrust. The second one looks at how
the acceleration changes, and calms the first one down. We know this pair from the autopilots of
Volume 2, and we will meet it twice more in this chapter.

It is not exactly 3 g that the crew feels. The limiter knows only the speed over the ground, and
29.5 m/s² are a round number for it. An accelerometer shows 3.15 g, because the engines carry a part
of the weight as well.

## Four ships in one

The boosters hang on the tank, and the tank hangs on the orbiter. They use docking ports, like a
station and its visitors, and from Volume 2, Chapter 15, we have all the physics: docked ships are
one rigid body with the mass and the inertia of all.

What is new is that their *roles* change. The orbiter knows how far the flight is:

```rust
/// How far the flight of a shuttle is. C++: `Atlantis::status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    /// It stands on the pad, and bolts hold it there.
    Pad,
    /// The boosters burn.
    Boosters,
    /// The boosters have left, and the tank is still there.
    Tank,
    /// The orbiter alone.
    #[default]
    Orbit,
    /// The air has it back.
    Entry,
}
```

Almost everything follows from the stage. As long as there is a tank, the lever for the main engines
moves the three large ones, and they drink from the tank of another ship. After that the same lever
moves the two small ones beside the fin, which have their own tank. The small thrusters work only in
space, the rudders only in air, and the wheels stay inside as long as the tank hangs in front of
them. A single function, `arrange`, sets all of this whenever a stage begins, and it does the same
when a scenario begins in the middle of a flight.

For an engine that drinks from another ship, we need one component. `FedBy(tank)` holds an entity,
and the system that burns propellant does not ask to whom this tank belongs.

After 126 seconds the boosters leave:

```rust
/// Lets the boosters go. A charge in each of them throws it away from the tank, and its
/// nozzle turns so that it does not come back.
/// C++: `Atlantis::SeparateBoosters`, `Atlantis_Tank::SeparateSRBs`.
pub(crate) fn leave_boosters(world: &mut World, orbiter: Entity) {
    let now = world.resource::<Clock>().now();
    for (booster, side) in boosters_of(world, orbiter).into_iter().zip([1.0, -1.0]) {
        let Some(booster) = booster else { continue };
        if let Some(&port) = parts_with::<DockingPort>(world, booster).first() {
            undock(world, port, PARTING);
        }
        if let Some(&charge) = parts_with::<Thruster>(world, booster).get(CHARGE) {
            turn(world, charge, DVec3::new(-0.4, -side * 0.9165, 0.0));
        }
        if let Some(mut booster) = world.get_mut::<Booster>(booster) {
            booster.fired = Some(now);
            booster.goal = Some(DVec3::new(0.0, side * 0.04, 0.9992));
        }
    }
    enter(world, orbiter, Stage::Tank);
}
```

To separate them means to undock them. But two boosters that are just let go stay beside the tank,
and both still burn a little. So in each of them a charge of three meganewtons goes off for half a
second, and pushes it to the side and away from the orbiter. Then its nozzle turns, too. The charge
burns the propellant of the booster with an invented exhaust speed of 10,000 kilometers per second.
It has to come from somewhere, and in this way the booster loses only 150 grams.

The order in this function matters. A charge on a booster that is still docked would push the whole
stack. And the engines may get their new angles only after the boosters are gone, because the center
of mass has jumped.

> [!NOTE]
> **Different from the original.** The key `J` throws away what the shuttle needs least. Orbiter
> remembers it on the pad and drops the boosters when they burn; here nothing happens there. The
> small engines work until the landing, also in a flight that begins in the air. On the pad, bolts
> hold the shuttle until the boosters burn; the original has none. And a charge that burns for half
> a second counts for half a second, however long the step is.

A scenario may name only the orbiter. `complete` adds the tank and the boosters that belong to its
stage, because every shuttle on a pad has them.

## Pushing through the center of mass

The main engines sit at the tail of the orbiter. The tank with all their propellant hangs below its
belly, and when it is full it is eight times as heavy as the orbiter. If the engines pushed along
the orbiter, the whole stack would turn head over heels. So they are tilted, until the line of their
thrust goes through the common center of mass.

![The orbiter with its tank after the boosters have left, seen from the side. As the tank empties, the center of mass moves toward the orbiter, and the engines follow it.](../images/ch05-balance.svg)

The condition is that all torques cancel:

$$
\sum_i \mathbf{F}_i \times (\mathbf{r}_i - \mathbf{r}_c) = \mathbf{0} .
$$

We can compute it. The parts of the shuttle are designs, and each design knows its engines, its
ports and its masses:

```rust
/// The torque that lifts the nose, in N·m, if the engines are turned so far.
pub fn torque(&self, push: Push, gimbal: &Gimbal) -> f64 {
    let parts = self.parts();
    let center = self.whole().center;
    let mut sum = DVec3::ZERO;
    let mut add = |number: usize, engine: usize, way: DVec3, level: f64| {
        let (design, Member { frame, .. }) = &parts[number];
        let mut engine = design.thrusters[engine].engine;
        engine.direction = way;
        let force = frame.direction_to_parent(engine.force(level, push.pressure));
        // The frame is left-handed, and the force comes first in the product.
        sum += force.cross(frame.point_to_parent(engine.place) - center);
    };
    let [main, solid] = push.levels;
    let ways = gimbal.main_engines(self.boosters.is_some());
    for (engine, way) in ENGINES_OF_THE_STACK.into_iter().zip(ways) {
        add(0, engine, way, main);
    }
    if self.boosters.is_some() {
        for (number, way) in (2..).zip(gimbal.boosters()) {
            add(number, MOTOR, way, solid);
        }
    }
    sum.x
}

/// The angle for the engines at which nothing turns, in radians. It is found by cutting
/// the range of the nozzles into halves.
pub fn balance(&self, push: Push) -> f64 {
    let mut range = [-21.0, 5.0_f64].map(f64::to_radians);
    for _ in 0..50 {
        let middle = (range[0] + range[1]) / 2.0;
        let is_too_far = self.torque(push, &Gimbal(DVec3::X * middle)) < 0.0;
        range[usize::from(is_too_far)] = middle;
    }
    range[0]
}
```

```text
                          center of mass   balance   without it, the nose
                    mass  ahead    below        at   falls in 1 second by
at liftoff        2028 t   6.4 m    7.6 m      2.9°            3°
tank 75% full      667 t  11.8 m    6.9 m     17.3°           13°
tank 50% full      485 t  11.1 m    6.5 m     16.9°           16°
tank 25% full      303 t   9.5 m    5.6 m     15.8°           22°
tank 10% full      194 t   7.2 m    4.2 m     13.9°           21°
tank 0% full       121 t   3.4 m    2.0 m      9.4°           23°
```

At liftoff, three degrees are enough. The boosters give most of the thrust, and they push almost
through the center anyway. Without them it is 17 degrees, and when the tank is empty, 9. The last
column shows why this cannot wait: with engines that push straight ahead, the nose would fall by 13
degrees in a single second.

Does the program look into this table? No. It does not even know where the center of mass is. It
only looks at how the shuttle turns:

```rust
impl Gimbal {
    /// Turns the engines a little. If the shuttle turns too fast, or begins to, they push
    /// against it. C++: `Atlantis::AutoGimbal`.
    // DIVERGES: the original adds the same angles for yaw and roll in every frame. On a
    // faster computer its engines are quicker. Here, 60 frames per second are the limit.
    pub fn follow(&mut self, swing: &Swing, step: f64, has_boosters: bool) {
        /// The frames per second for which the numbers below are made.
        const RATE: f64 = 60.0;
        /// The fastest turn for the pitch, in rad/s.
        const FASTEST: f64 = 0.3;
        let error = swing.spin - swing.wanted;
        let part = (step * RATE).min(1.0);
        let pitch = 2.0 * error.x + swing.change.x;
        let yaw = 0.1 * error.y + 0.03 * swing.change.y;
        let (roll, most) = if has_boosters {
            (0.1 * error.z + 0.03 * swing.change.z, 8.0_f64)
        } else {
            (0.08 * error.z + 0.05 * swing.change.z, 6.0_f64)
        };
        let most = DVec3::new(0.0, 4.0_f64.to_radians(), most.to_radians());
        let least = DVec3::new(-21.0_f64.to_radians(), -most.y, -most.z);
        let pitch = pitch.clamp(-FASTEST * step, FASTEST * step);
        let turn = DVec3::new(pitch, yaw * part, roll * part);
        self.0 = (self.0 + turn).clamp(least, most);
    }
}
```

If the nose rises and should not, the engines turn a little in one direction, and as long as it goes
on, they turn further. This is the same pair of terms again: the error, and how fast it changes.
Because the angles are *added* in each step, the engines stop turning only when there is no error
left, and then the thrust goes through the center. Let us see if they find the right place. This is
the log of our flight, and the column `tilt` is what the computer has set:

```text
time  altitude    speed     mass  engines   felt  pitch   tilt      orbit
  1 s    0.0 km     4 m/s   2018 t    100%  1.45 g  90.0°   2.9°  -6363 ×   0 km
 20 s    1.1 km   115 m/s   1792 t    100%  1.72 g  81.8°   2.8°  -6362 ×   2 km
 40 s    4.8 km   260 m/s   1567 t     77%  1.64 g  66.6°   2.6°  -6358 ×   8 km
 60 s   10.5 km   410 m/s   1383 t     67%  1.79 g  54.5°   1.4°  -6349 ×  16 km
 80 s   18.3 km   668 m/s   1189 t    100%  2.40 g  46.0°   2.1°  -6330 ×  29 km
100 s   29.0 km  1016 m/s   1006 t    100%  2.41 g  37.8°   3.1°  -6293 ×  48 km
120 s   42.1 km  1307 m/s    881 t    100%  1.22 g  30.7°  10.1°  -6248 ×  66 km
140 s   55.1 km  1406 m/s    662 t    100%  1.00 g  24.5°  17.2°  -6223 ×  76 km
160 s   67.0 km  1522 m/s    633 t    100%  1.05 g  19.4°  17.2°  -6193 ×  85 km
180 s   77.7 km  1661 m/s    604 t    100%  1.10 g  15.6°  17.1°  -6157 ×  92 km
200 s   87.1 km  1822 m/s    574 t    100%  1.16 g  12.6°  17.0°  -6112 ×  98 km
220 s   95.3 km  2005 m/s    545 t    100%  1.22 g  10.6°  16.9°  -6059 × 104 km
240 s  102.2 km  2208 m/s    516 t    100%  1.29 g   8.8°  16.9°  -5995 × 108 km
260 s  108.0 km  2433 m/s    486 t    100%  1.37 g   7.1°  16.8°  -5919 × 112 km
280 s  112.6 km  2678 m/s    457 t    100%  1.45 g   5.7°  16.7°  -5827 × 115 km
300 s  116.1 km  2946 m/s    428 t    100%  1.55 g   4.3°  16.5°  -5716 × 118 km
320 s  118.7 km  3239 m/s    398 t    100%  1.67 g   3.3°  16.4°  -5580 × 120 km
340 s  120.6 km  3557 m/s    369 t    100%  1.80 g   2.4°  16.2°  -5414 × 121 km
```

After 140 seconds, when the tank is still three quarters full, the engines are at 17.2 degrees. The
table says 17.3. Nobody has told them.

The log hides one thing. After about 290 seconds the engines begin to tremble: in one step they turn
by a third of a degree, in the next one back. Look at the line for `pitch` in the function. It turns
the engines by a part of the angular acceleration in *each step*, and never asks how long a step is.
As long as the stack is heavy, this is a gentle correction. The same angle turns a lighter stack
faster, and at some moment the correction is larger than the error, so that the next step has to
correct the correction. `FASTEST` keeps it small, and the nose does not notice. The original has the
same formula. In our log you see the mean of two steps.

Yaw and roll work in the same way. For a roll, the engine on one side points up and the one on the
other side down.

> [!NOTE]
> **Different from the original.** In the function above, the angles for yaw and roll grow by a
> fixed part of the error. The original adds this part in every frame. On a computer that draws 120
> frames per second, its engines turn twice as fast as on one with 60. Ours never turn faster than
> the original's with 60. And before the first step, Orbiter writes the sine of 2.3 degrees into a
> variable for an angle. The engines correct this in a moment, and here it is an angle.

## Flying from a table

Now to the way. A shuttle cannot fly to orbit as a Delta-glider does, with a pilot who watches and
corrects. It has fuel for one way only. This way was computed before, and the autopilot flies it
from a table: the time, and the angle of the nose above the horizon.

```rust
/// The shuttle climbs on its back, and turns around at this time, in seconds after liftoff.
/// C++: `AscentAP::t_roll_upright`.
pub const UPRIGHT: f64 = 345.0;

/// To where the nose shall point: an angle from north over east, and one above the horizon.
/// C++: `AscentAP::TGTPRM`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aim {
    /// The angle from north over east, in radians.
    pub azimuth: f64,
    /// The angle above the horizon.
    pub pitch: f64,
}

impl Aim {
    /// Straight up, as before the launch.
    pub fn up(azimuth: f64) -> Self {
        Self {
            azimuth,
            pitch: FRAC_PI_2,
        }
    }

    /// The aim some seconds after liftoff, for the azimuth of the plane and the bank.
    /// C++: `AscentAP::CalcTargetPitch`, `CalcTargetAzimuth`.
    pub fn new(time: f64, azimuth: f64, bank: f64, has_tank: bool) -> Self {
        /// Seconds and degrees above the horizon.
        const PITCH: [[f64; 2]; 20] = [
            [0.0, 90.0],
            [5.0, 90.0],
            [10.0, 85.8],
            [20.0, 76.8],
            [30.0, 69.3],
            [40.0, 62.8],
            [50.0, 56.8],
            [60.0, 51.8],
            [70.0, 47.5],
            [80.0, 42.7],
            [90.0, 38.3],
            [100.0, 34.8],
            [120.0, 28.6],
            [140.0, 22.7],
            [164.0, 17.0],
            [195.0, 12.3],
            [250.0, 7.2],
            [300.0, 3.8],
            [420.0, -1.0],
            [530.0, -5.0],
        ];
        /// The engines do not push along the nose, and the table is for a shuttle on its
        /// back. While it turns around, the nose must go to the other side of the thrust.
        const TILT: f64 = 15.1_f64.to_radians();
        let mut aim = Self {
            azimuth,
            pitch: read(&PITCH, time).to_radians(),
        };
        if time >= UPRIGHT {
            aim.pitch += (bank.cos() + 1.0) * TILT;
            if has_tank {
                aim.azimuth -= bank.sin() * TILT;
            }
        }
        aim
    }

    /// The same direction in the frame of the horizon.
    fn direction(self) -> DVec3 {
        let (up, level) = self.pitch.sin_cos();
        let (east, north) = self.azimuth.sin_cos();
        DVec3::new(level * east, up, level * north)
    }
}
```

The table looks strange if you read it together with the last section. After 340 seconds the nose
points two degrees above the horizon, and yet the shuttle still climbs. The reason is the tilt. The
shuttle flies on its back, with the tank above it. The engines push toward the tank, and so the
thrust points 16 degrees higher than the nose.

![The altitude of the shuttle during the ascent. For two minutes it hardly climbs: its speed grows, and that is what an orbit needs.](../images/ch05-ascent.svg)

After 345 seconds it turns around, and at the end it flies with its head up. The thrust now points
16 degrees *lower* than the nose, and to fly the same way as before, the nose has to go up by twice
the tilt. `TILT` in the function does this. The original's constant is 15.1 degrees. It is not
exactly right at any moment, but the table is made for it.

Which way is "ahead"? You choose the azimuth of the launch, and that decides the plane of the orbit.
From a pad at the latitude $\varphi$ with the course $\beta$ follows

$$
\cos i = \cos\varphi\thinspace \sin\beta ,
$$

where $i$ is the inclination. The factor $\sin\beta$ is never larger than one, so no launch from
Florida leads to an orbit with less than 28.6 degrees, the latitude of the pad. But the course is
not the azimuth of the launch. The pad already moves to the east with 408 meters per second, and
this counts, too:

```rust
/// The inclination of the orbit behind a launch, in radians. The pad already moves to
/// the east with the planet, at `ground` m/s, and the orbit goes on from there with
/// `orbit` m/s.
/// C++: `AscentAP::GetTargetInclination`.
pub fn inclination(latitude: f64, azimuth: f64, [orbit, ground]: [f64; 2]) -> f64 {
    let (east, north) = azimuth.sin_cos();
    let course = (orbit * east + ground).atan2(orbit * north);
    FRAC_PI_2 - (latitude.cos() * course.sin()).asin()
}
```

During the flight the course changes. A great circle that begins to the east bends to the south. The
autopilot keeps the circle, not the course:

```rust
/// The great circle over the turning planet above which the shuttle climbs. It goes through
/// the launchpad. C++: `AscentAP::SetLaunchAzimuth`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchPlane {
    /// The normal of the plane, in the frame of the planet.
    normal: DVec3,
}

impl LaunchPlane {
    /// The circle that leaves a place in a direction: an angle from north over east, in
    /// radians.
    pub fn new(launch: Place, azimuth: f64) -> Self {
        let (east, north) = azimuth.sin_cos();
        let horizon = launch.horizon();
        let ahead = horizon.direction_to_parent(DVec3::new(east, 0.0, north));
        let up = DVec3::from(launch).normalize();
        Self {
            normal: ahead.cross(up),
        }
    }

    /// The direction of the circle at another place. If the place is beside the circle,
    /// this is the direction at the point that is closest to it.
    /// C++: `AscentAP::CalcTargetAzimuth`.
    pub fn azimuth(&self, here: Place) -> f64 {
        let up = DVec3::from(here).normalize();
        let ahead = here
            .horizon()
            .direction_from_parent(up.cross(self.normal).normalize());
        ahead.x.atan2(ahead.z)
    }
}
```

Now we know where the nose shall point. One function is left: how fast shall the shuttle turn to get
there?

```rust
/// How fast the shuttle shall turn about its three axes, in rad/s, so that it comes to its
/// aim. `attitude` leads from its axes to the horizon. C++: `AscentAP::GetTargetRate`.
pub fn rates(aim: Aim, time: f64, attitude: DQuat, spin: DVec3) -> DVec3 {
    /// It must not touch the tower.
    const FREE: f64 = 5.0;
    /// Until then, only the roll brings the nose to the right side.
    const ROLL: f64 = 35.0;
    if time <= FREE {
        return DVec3::ZERO;
    }
    let ahead = attitude.inverse() * aim.direction();
    let pitch = 0.15 * ahead.y.clamp(-1.0, 1.0).asin() + 0.15 * spin.x;
    let yaw = if time < ROLL {
        0.0
    } else {
        -0.1 * ahead.x.atan2(ahead.z) + 0.1 * spin.y
    };
    let roll = if time <= ROLL {
        // Its back turns to where the flight goes. Then the nose sinks to there.
        let back = attitude * DVec3::Y;
        let angle = turned(back.x.atan2(back.z) - aim.azimuth);
        (0.6 * angle + 0.3 * spin.z).clamp(-0.25, 0.25)
    } else {
        let wanted = if time <= UPRIGHT { PI } else { 0.0 };
        let angle = turned(Leveled::from(attitude).bank - wanted);
        (0.15 * angle + 0.075 * spin.z).clamp(-0.15, 0.15)
    };
    DVec3::new(pitch, yaw, roll)
}

/// The same angle between −π and π.
fn turned(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}
```

For five seconds nothing turns, because the tower is near. Then the shuttle rolls until its back
looks to where the flight goes, and the nose sinks over the back. So from now on it flies upside
down. Until 35 seconds only the roll keeps the direction. After that the yaw does it, and the roll
keeps the back down.

So the autopilot has three floors. The table says where to point. `rates` makes a spin out of it.
And `follow` turns the engines until the shuttle has this spin. Each of them knows only the one
below. You can replace the table, and the other two need not know it.

There is one trap. The computer sees how the shuttle turns only once in a step, and it compares this
with the last step. If a step is long, its answer comes late. Whoever lets the time run ten times
faster on a computer with 60 frames per second gets steps of a sixth of a second, and the shuttle
misses its orbit. We cut such a frame into shorter steps:

```rust
/// The longest step in seconds that the world can take now. The computer of a shuttle
/// looks only once in a step how it turns, and if it looks too rarely, it steers too late.
// New: in the original, a shuttle misses its orbit if somebody lets the time run ten times
// faster on a computer with 60 pictures per second.
pub(crate) fn longest_step(world: &mut World) -> Option<f64> {
    const SHORT: f64 = 0.02;
    let mut shuttles = world.query_filtered::<&Shuttle, Without<Playing>>();
    let climbs = shuttles.iter(world).any(|shuttle| {
        // The countdown needs to be exact, too.
        let counts = shuttle.log.liftoff.is_some();
        matches!(shuttle.stage, Stage::Boosters | Stage::Tank)
            || (shuttle.stage == Stage::Pad && counts)
    });
    climbs.then_some(SHORT)
}
```

The other ships so far are content with longer steps. While a shuttle climbs, the whole world takes
the short ones with it. Exercise 6 shows what longer steps do to the orbit.

## Into orbit

This is the rest of the log:

```text
time  altitude    speed     mass  engines   felt  pitch   tilt      orbit
 360 s  121.8 km  3910 m/s    340 t    100%  1.96 g  11.9°  16.0°  -5204 × 122 km
 380 s  121.5 km  4302 m/s    311 t    100%  2.14 g  30.9°  15.7°  -4934 × 122 km
 400 s  120.9 km  4727 m/s    281 t    100%  2.36 g  31.0°  15.4°  -4589 × 121 km
 420 s  120.6 km  5198 m/s    252 t    100%  2.64 g  30.3°  15.0°  -4130 × 121 km
 440 s  121.1 km  5728 m/s    223 t    100%  2.99 g  29.8°  14.4°  -3491 × 122 km
 460 s  123.4 km  6315 m/s    194 t     92%  3.14 g  29.2°  13.6°  -2578 × 129 km
 480 s  127.9 km  6907 m/s    169 t     80%  3.15 g  28.4°  12.6°  -1359 × 164 km
 500 s  135.2 km  7320 m/s    153 t      0%  0.00 g  27.7°          -376 × 351 km
 800 s  243.1 km  7183 m/s     96 t      0%  0.00 g  25.6°          -376 × 351 km
1100 s  317.1 km  7092 m/s     96 t      0%  0.00 g  25.6°          -376 × 351 km
1400 s  349.4 km  7054 m/s     96 t    100%  0.06 g  25.6°          -370 × 351 km
1700 s  347.4 km  7222 m/s     91 t    100%  0.06 g  25.6°           158 × 351 km
1796 s  344.8 km  7280 m/s     89 t      0%  0.00 g  25.6°           328 × 369 km

the last moment of each stage
  on the pad        0.0 s    0.0 km       0 m/s  2029.2 t
  with boosters   126.0 s   46.1 km    1339 m/s   866.3 t
  with its tank   504.1 s  136.9 km    7318 m/s   153.2 t
  the main engines stop      494.1 s
  the small engines start   1396.7 s
  the small engines stop    1796.3 s
```

Look at the last column, the lowest and the highest point of the orbit. For almost eight minutes,
the lowest point is thousands of kilometers inside the Earth. This is normal. A stone that you throw
has such an orbit, too.

Watch what happens between 440 and 494 seconds. The highest point jumps from 122 to 350 kilometers,
and then the engines stop, because 350 was the goal. There are still 27 tonnes in the tank. The
lowest point is 376 kilometers below the ground, and this is on purpose. Ten seconds later the tank
leaves, and it stays on this orbit. It comes back into the air on the other side of the world and
burns up.

The orbiter would do the same. It has a quarter of an hour until it reaches the highest point, and
there its two small engines lift the lowest one. This takes 400 seconds and costs seven tonnes of
propellant, for a $\Delta v$ of 230 meters per second.

The orbit does not become quite round. The best place for this burn is the highest point, half of it
before and half of it after. But the autopilot begins only 70 seconds earlier, and most of the burn
comes too late. It stops when the orbit would begin to become longer again. We have kept this.

Of 2029 tonnes that left the pad, 89 are in orbit. Of these, five are the satellite.

> [!NOTE]
> **Different from the original.** The plane of the flight always goes through the pad. The original
> computes it when somebody opens the display of the autopilot, and if that happens in flight, it
> goes through the place where the shuttle is.

## The front seats

![The commander's seat during the ascent. The left display belongs to the autopilot. In front of the window is a glass for the head-up display.](../images/screens/ch05-cockpit.png)

The cockpit has three places: for the commander, for the pilot, and for whoever works with the
payload. It uses the format of Chapter 3, and again the format had to learn something.

A *glass* belongs to a chair now. In the Delta-glider only the pilot has one. Here both seats in
front have their own, and a head-up display must be drawn on the one through which you look. The
person at the back has none and looks the other way, so a chair has a direction as well.

There are ten displays with only five buttons each, and a sixth one that shows the next five
functions. The display of a Delta-glider has twelve. We wrote our displays with a list of functions
and a list of buttons (Volume 2, Chapter 10), and nothing in them had to change. Only the list of
all functions shows keys where it would show buttons.

One of the displays is new. `AscentAP` belongs to the shuttle, and a Delta-glider does not have it.
Every kind of display can say for which ships it is made. On the pad you choose the azimuth and the
altitude, and it shows the inclination that follows. In flight it compares what is with what should
be.

> [!NOTE]
> **Different from the original.** In Orbiter each seat has buttons only for the displays in front
> of it. Here you can reach whatever you see. The original writes "ACT" in black on a white field;
> our displays are made of light, and it is white in a frame. The time never shows 60 seconds. The
> page with the angles of the engines turns the right booster round in both directions, because it
> hangs on the tank the other way round. The brightness of the displays cannot be changed.

## A panel with eleven switches

![The view from the back of the cockpit through the window into the payload bay. The satellite Carina is in its cradle.](../images/screens/ch05-bay.png)

The doors of the payload bay have to be open in space. The radiators on their inner sides are the
only way for the ship to get rid of its heat. They are operated from the panel R13L, on the right
side behind the pilot. The original has built it from the real one, and it does not make it easy.

Two switches enable the two motors of the doors, and only if both are on, a third one opens them. In
the same way, two systems with power have to agree about the latches of the radiators and about the
radiators themselves. A single switch in the wrong position stops everything. Somebody who bumps
against the panel cannot start anything.

What can hit what is another question, and it is part of the ship:

```rust
/// What the crew can open, and what must be true before. The conditions keep the radiators
/// and the antenna from hitting the doors.
/// C++: `PayloadBayOp::SetDoorAction` and its neighbors.
fn switches() -> Vec<Switch> {
    use Device::*;
    let doors_are_open = Need::Open(CargoDoors);
    let switch = |device, animation, speed, needs: &[Need]| Switch {
        needs: needs.to_vec(),
        ..Switch::new(device, animation, speed)
    };
    vec![
        switch(Gear, GEAR, GEAR_SPEED, &[]),
        switch(Speedbrake, BRAKE, BRAKE_SPEED, &[]),
        switch(
            CargoDoors,
            DOORS,
            DOORS_SPEED,
            &[Need::Closed(Antenna), Need::Closed(Radiator)],
        ),
        switch(RadiatorLatches, LATCHES, LATCHES_SPEED, &[]),
        switch(
            Radiator,
            RADIATORS,
            RADIATORS_SPEED,
            &[doors_are_open, Need::OpenToLeave(RadiatorLatches)],
        ),
        switch(Antenna, ANTENNA, ANTENNA_SPEED, &[doors_are_open]),
    ]
}
```

The doors do not move as long as the antenna or a radiator is outside. The antenna and the radiators
need open doors. A radiator can leave its door only if the latches are open, and it can always go
back. These rules hold for the panel and for the keys, because both end in the same function.

## The arm

In the bay, on the left side, lies an arm of 16 meters. Robert Conley wrote it for the original, and
the astronaut of the next section as well. It has six joints, and each one carries the rest:

```rust
/// The robot arm. Each part hangs on the one before it. The last one is only a turn around
/// the axis of the hand, and nothing is drawn for it. `first` is the index of the first.
fn arm(first: usize) -> impl Iterator<Item = MovingPart> {
    const X: [f64; 3] = [1.0, 0.0, 0.0];
    const Y: [f64; 3] = [0.0, 1.0, 0.0];
    const Z: [f64; 3] = [0.0, 0.0, 1.0];
    const SHOULDER: [f64; 3] = [-2.26, 1.7, 9.65];
    /// The groups of the mesh, a point and a direction, and an angle in degrees.
    type Joint = (&'static [usize], [[f64; 3]; 2], f64);
    let joints: [Joint; 6] = [
        (&[35], [SHOULDER, Y], -360.0),
        (&[36], [SHOULDER, X], 147.0),
        (&[37, 40, 41], [[-2.26, 1.55, 3.1], X], -162.0),
        (&[38], [[-2.26, 1.7, -3.55], X], 240.0),
        (&[39], [[-2.26, 1.7, -4.9], Y], -240.0),
        (&[], [[-2.26, 1.7, -6.5], Z], 894.0),
    ];
    let parts = ARM.into_iter().zip(joints).enumerate();
    parts.map(
        move |(number, (animation, (groups, axis, degrees)))| MovingPart {
            parent: number.checked_sub(1).map(|before| first + before),
            ..turning(animation, WHOLE, groups, axis, degrees)
        },
    )
}
```

For us it is an animation with parents, like the wheels of a Delta-glider. The hand is a point where
something can be attached (Volume 2, Chapter 16), and this point has to go with the last part. We
have solved the same problem for the pods of the Shuttle-A.

You move one joint after the other, and slowly. To know where the hand is for six angles is easy.
The program does it for every picture. The opposite is what you need: *I want the hand there, which
angles do I need?* This is called *inverse kinematics*. For some arms there is a formula. Here is a
way that works for every arm, and that needs only the easy direction:

```rust
/// Finds the joints for a hand at this place, which it shall touch from above. Like
/// somebody at the controls: turn one joint a little. If that is better, leave it so.
///
/// If the hand looks aside by a radian, this counts like so many meters: `per_radian`.
pub fn search(goal: DVec3, per_radian: f64) -> Found {
    let error = |joints: &[f64; 6]| {
        let hand = hand(joints);
        let aside = hand.direction.distance(DVec3::NEG_Y);
        hand.place.distance(goal) + per_radian * aside
    };
    let mut joints = FOLDED;
    let mut step = 0.05;
    let mut tries = 0;
    while step > 1e-4 {
        let before = error(&joints);
        // The last joint only rolls the hand.
        for joint in 0..5 {
            for way in [step, -step] {
                let mut other = joints;
                other[joint] = (other[joint] + way).clamp(0.0, 1.0);
                tries += 1;
                if error(&other) < error(&joints) {
                    joints = other;
                }
            }
        }
        if error(&joints) == before {
            step /= 2.0;
        }
    }
    Found { joints, tries }
}
```

It does what you would do at the controls. Turn a joint a little. Better? Leave it. Worse? Try the
other direction. If no joint makes it better, use smaller steps.

The number `per_radian` needs an explanation. The hand has to be at the right place, and it has to
come from above. These are two wishes, in meters and in radians, and to compare them we need a rate
of exchange. With a small one, the search runs into a trap: the hand is in the right place and comes
from the side, and every single joint makes it worse. With four meters per radian it finds the way
(Exercise 5).

![The arm from the side, folded and with its hand at the satellite.](../images/ch05-arm.svg)

`ch05_arm` searches the angles for the satellite in the bay, and then turns the joints in the
simulator, one after the other:

```text
after 430 tries, the hand would be
  15 mm from the handle, 0.0° away from straight down
  joints 0.5369 0.3840 0.5275 0.2459 0.5000 0.5000

the arm moves, one joint after the other
  ShoulderYaw       7 s   6.35 m to the handle
  ShoulderPitch    77 s  14.15 m to the handle
  ElbowPitch      106 s   2.99 m to the handle
  WristPitch       51 s   0.01 m to the handle
  the clamp has the satellite
  now the hand has it
  after 20 s more, it is 2.5 m higher
  now nobody has it
```

Four minutes for a few meters. A joint covers half a percent of its range in a second. Nobody wants
to swing a telescope of eleven tonnes quickly.

When the hand closes, the clamp in the bay opens first, so that the satellite never hangs on two
places. When it opens and the satellite is close to its place in the bay, the clamp takes it. In
between, the satellite is a load of the shuttle, and its mass counts.

![The arm has lifted the satellite Carina out of the payload bay.](../images/screens/ch05-arm.png)

## A walk

With the key `E`, an astronaut leaves the shuttle. This is a new ship in the middle of the flight,
and we wrote what it needs when we loaded scenarios: the class `Nasa_MMU` is read, a vessel appears
at the upper docking port, and the keys belong to it from now on. If the astronaut docks at the port
again and presses `E`, the ship disappears.

The *Manned Maneuvering Unit* was an armchair with 24 jets of cold nitrogen. Six of them sit in each
corner:

```rust
/// Six jets in each of four corners: ahead, back, two to the middle, and two up or down.
// DIVERGES: in the original, two jets of the last corner are 4 cm too low, and whoever
// flies to the right begins to roll.
fn jets() -> impl Iterator<Item = [DVec3; 2]> {
    let corners = [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
    corners.into_iter().flat_map(|[x, y]| {
        let inward = DVec3::NEG_X * x;
        let level = DVec3::NEG_Y * y;
        [
            [v(0.37 * x, 0.64 * y, -0.22), DVec3::Z],
            [v(0.37 * x, 0.64 * y, 0.22), DVec3::NEG_Z],
            [v(0.40 * x, 0.64 * y, 0.17), inward],
            [v(0.40 * x, 0.64 * y, -0.17), inward],
            [v(0.37 * x, 0.68 * y, 0.17), level],
            [v(0.37 * x, 0.68 * y, -0.17), level],
        ]
    })
}
```

Each jet has 1.5 newtons. Four of them give an astronaut in a suit and with the chair, together 212
kilograms, about three centimeters per second in every second. Be patient, and think early about how
to stop.

> [!NOTE]
> **Different from the original.** In Orbiter, two jets of the last corner are four centimeters too
> low. Whoever flies to the right begins to roll.

## In Orbiter

The shuttle is in `Src/Vessel/Atlantis`, with a folder for each of the three parts. `Atlantis.cpp`
has 2,400 lines, and the autopilot with its display is in `AscentAP.cpp`. The curve of the boosters
comes from the report about the accident of Columbia, as a comment says. The astronaut is in
`Src/Vessel/MMU`.

One file, `Common.cpp`, says "All rights reserved", and not "MIT license" like the others. It
contains the numbers of the smoke behind the boosters. We did not copy them. Ours are chosen by eye.

In our program, the ship is in `orbiter-core/src/ships/atlantis.rs`, the autopilot in `ascent.rs`,
and the angles of the engines are in `gimbal.rs`. In `orbiter-sim`, `stack.rs` knows the stages,
`ascent.rs` flies, `arm.rs` moves the arm, `bay.rs` has the panel with the switches, and
`panels/atlantis.rs` is the cockpit.

## At work

Start "Demo/Atlantis Ascent AP". You sit on your back on the pad, and the left display shows the
plan of the flight. `Left Shift`+`L` is the button "Launch", and four seconds later the boosters
burn. With `F1` you see it from outside, and `T` lets the time run faster. When the boosters or the
tank leave, the clock goes back to normal, and you can watch them.

After nine minutes you are alone. Open the doors with `K`. For the arm and the satellite, start
"Space Shuttle Atlantis/Atlantis cockpit" and press `Ctrl`+`Down` for the place at the back.

"2026 Edition/Space Shuttle to ISS" is a flight that the original has recorded, with texts that
explain every step. Our program will play it in Chapter 8. Today, the shuttle of this scenario
stands on its pad and waits for you.

## How we know

**The formulas.** The oracle runs the original's autopilot: its two tables, the limiter with a tank
that becomes empty, the plane, the inclination, and the angles of all engines through 200 steps.
Ours agree to at least nine digits. The test of the limiter is a small flight of its own:

```rust
#[test]
fn nobody_feels_more_than_three_g() {
    let golden = section("shuttle", "limiter");
    let steps: Vec<[f64; 3]> = cases(&golden).iter().map(numbers).collect();
    let ([_, begin, _], steps) = steps.split_first().expect("a first step");
    let mut limiter = Limiter::new(*begin);
    let mut lever = 1.0;
    for [step, speed, wanted] in steps {
        lever = limiter.lever(lever, *speed, *step);
        assert_close(lever, *wanted, 1e-9);
    }
    assert!((limiter.acceleration - 29.5).abs() < 0.2);
    assert!(lever < 0.8);
}
```

**The parts.** A shuttle in empty space loses its boosters, and both fly away to the side and never
touch the tank. The charge gives a full booster 2.546 meters per second, in short and in long steps.
A flight that is saved while the boosters burn goes on from the file and arrives.

**The whole flight.** All this proves that the pieces are right. Do they fly together as in the
original? For most things in this book we could not ask. Here we can. "Space Shuttle to ISS"
contains files with the place and the attitude of the shuttle, second by second, as Orbiter flew it.
Our shuttle starts from the same pad with the same load, a module for the space station:

```text
             nose          heading          altitude             speed
                  rec.   ours     rec.   ours      rec.    ours        rec.   ours
 40 s     60.8°  66.6° 137.0° 137.6°     5.2     4.8 km     299    261 m/s
 80 s     41.2°  45.9° 137.2° 137.2°    20.7    18.4 km     831    671 m/s
120 s     28.1°  30.7° 137.3° 137.3°    46.4    42.3 km    1522   1313 m/s
160 s     16.8°  19.4° 137.5° 137.5°    71.8    67.3 km    1732   1530 m/s
200 s     11.2°  12.6° 137.7° 137.7°    91.3    87.5 km    2021   1833 m/s
240 s      8.3°   8.8° 138.0° 137.9°   104.7   102.7 km    2384   2222 m/s
280 s      5.2°   5.7° 138.3° 138.2°   112.4   113.0 km    2821   2696 m/s
320 s      2.7°   3.3° 138.6° 138.5°   114.9   119.1 km    3337   3262 m/s
360 s      8.0°  11.9° 128.9° 127.0°   113.0   122.0 km    3945   3940 m/s
400 s     30.1°  31.0° 139.1° 139.1°   105.9   120.7 km    4667   4765 m/s
440 s     28.8°  29.8° 139.9° 139.9°    98.0   120.5 km    5524   5780 m/s
480 s     27.4°  28.4° 140.5° 140.4°    93.5   126.6 km    6586   6962 m/s
520 s     24.4°  26.3° 141.0° 141.0°    98.6   141.5 km    7510   7444 m/s
```

The heading is a good sign. Both flights go to the southeast, follow the same circle to a tenth of a
degree after the first minute, and turn around at the same time. The nose follows the same table.
But the speed is wrong from the beginning. After 40 seconds, theirs is faster by a seventh.

It would be easy to look for a mistake now, and to "correct" the thrust until the numbers fit. First
look at what else is in the recording:

```text
our flight
    0.0 s  it flies with boosters
  126.0 s  it flies with its tank
  496.7 s  the engines stop
  506.7 s  it flies in space
 1408.7 s  the engines start
 1791.3 s  the engines stop
  the main engines go down to 67%

the recording
   -3.5 s  ENG 0:0.2 1:0.2 2:0.2
   -3.0 s  ENG 0:0.4 1:0.4 2:0.4
   -2.5 s  ENG 0:0.6 1:0.6 2:0.6
   -2.0 s  ENG 0:0.8 1:0.8 2:0.8
   -1.5 s  ENG 0:1 1:1 2:1
  126.0 s  JET SRB
  507.9 s  ENG 0:0 1:0 2:0
  517.9 s  JET ET
  537.9 s  ENG 3:1 4:1
  764.4 s  ENG 3:0 4:0
 2072.5 s  ENG 3:1 4:1
 2332.2 s  ENG 3:0 4:0
```

A line appears whenever an engine changes. The recorded shuttle goes to full thrust and has no other
line until the end. It does not spare itself in dense air, and it does not know the limit of 3 g.
The source that we port does both. The engines also run too long. The 728.7 tonnes in the tank last
497 seconds if three engines burn 1466 kilograms per second, and theirs burn for 511. So this must
have been an older shuttle, with other engines and another autopilot. The date in the files is from
the year 2010.

What does the comparison prove? The order of all events agrees, and their times: the boosters after
126 seconds, the tank ten seconds after the engines, and a first burn of the small engines twenty
seconds after that, which our source asks for, too, if the tank runs dry too early. The circle over
the ground agrees. The speeds cannot agree, and they do not. We leave the engines as they are,
because they are those of the source, and the test with the oracle is the stricter one.

## What it leaves out

- **The air around a shuttle that comes back.** The heat and its glow are missing, as in Chapter 1.
- **Two windows.** The original has one for the autopilot, one for the panel R13L and one for the
  arm. The window for the arm comes in Chapter 7. For the others there are a key and the panel
  itself.
- **An arm that hits something.** It goes through the doors, and through the satellite.
- **Failures.** The real shuttle had plans for an engine that stops on the way. Here, nothing
  breaks.
- **An autopilot for the way back.** You can fly it by hand, as a glider (Volume 3, Chapter 13).

## Summary

- Of 2029 tonnes on the pad, 89 reach the orbit. The rest is propellant and what it was in.
- The engines are throttled twice: in dense air because of the pressure, and with an empty tank
  because of the acceleration.
- Engines have to push through the center of mass. A computer that only looks at how the ship turns
  finds the angle by itself.
- The ascent is a table with angles, a rule that makes a spin out of an angle, and a rule that turns
  the engines. Each knows only the one below it.
- A shuttle does not fly to where its nose points. The thrust is 16 degrees beside it.
- Parts that leave are ships that undock. What an engine or a lever does then follows from the
  stage.
- If you can compute where a hand is, you can search the angles for a place where it should be.
- A recording proves only what was recorded. Look at its version before you correct your program.

## Exercises

1. Add up the acceleration that the crew feels, from the launch until the tank leaves. The speed
   grows by less, if you count the speed of the pad. How much is lost, and to what? *Hint:* Use
   `Launch` from the examples. `felt` contains all forces but gravity.
2. The space station flies with an inclination of 51.6°. Which azimuth do you need from the pad, at
   28.6° north, if the orbit is flown with 7697 m/s and the pad moves with 408? What do you get if
   you forget the turning Earth? *Hint:* `inclination` does one direction. Cut an interval into
   halves for the other one.
3. The boosters burn for 135 seconds, but they are dropped after 126. When do they become a burden?
   *Hint:* Compare the acceleration that a booster would have alone with that of the others without
   it.
4. How large would the acceleration be at the end without the limit? How much earlier would the
   engines stop? *Hint:* The engines give 6.51 MN and burn 1466 kg in a second. The log has the
   masses.
5. Programming: change the number `per_radian` in the search for the arm. With which values does the
   hand come from above? What happens if it is too large? *Hint:* Two wishes with a rate of
   exchange.
6. Programming: let the shuttle climb with steps of 0.05 and of 0.1 seconds. What happens to the
   orbit, and why is it worse than for any other ship? *Hint:* `Launch::new` takes the step. Look at
   what `follow` knows.
