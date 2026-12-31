# Chapter 1 · Air That Thins

On 14 October 2012 Felix Baumgartner stepped out of a capsule under a balloon, 39 kilometers above
New Mexico. Less than a minute later the fall was faster than sound. Then something happened that no
falling stone in a schoolbook does: the fall became slower and slower, although gravity pulled as
before.

The reason stands above every point of the ground: a column of air, ten tonnes for each square
meter. It carries itself, and from this one fact follows how it thins with the altitude. In this
chapter the planets of our simulator get their air, and at the end we repeat the jump.

**In this chapter you will learn:**

- why pressure is the weight of the air above
- what a scale height is, and how large it is on other planets
- how density turns into a force that grows with the square of the speed
- what terminal speed is, and why it changes during a fall
- how a planet gets air in the simulator, and where that air ends

## A column that carries itself

![A slice of air is carried by the pressure below it, which must be larger than the pressure above it by the weight of the slice.](../images/ch01-column.svg)

Cut a thin slice out of the air. It does not fall, so the forces on it cancel. From below, the
pressure $p$ pushes it up; from above, a slightly smaller pressure pushes it down; and it has a
weight. Let the slice have the thickness $dh$ and an area of one square meter. Then it has the mass
$\varrho\thinspace dh$, with the density $\varrho$, and

$$
\frac{dp}{dh} = -\varrho\thinspace  g.
$$

Add up all slices from here to the end of the air, and you see what pressure is: the weight of
everything above one square meter. At sea level it is 101,325 newtons. Divide by $g$ and you get
10.3 tonnes. You do not notice them, because they press on you from all sides, also from inside.

The equation has two unknowns, the pressure and the density. The **ideal gas law** connects them:

$$
p = \varrho R T.
$$

$R$ is the gas constant of the mixture, 287 J/(kg K) for the Earth's air, and $T$ is the absolute
temperature. Warm air of the same pressure is thinner, and that is why a balloon rises.

Suppose that the temperature is the same everywhere. Then density is proportional to pressure, and
the equation says that $p$ falls at a rate that is proportional to $p$ itself. Only one kind of
function does this:

$$
p(h) = p_0\thinspace  e^{-h/H}, \qquad H = \frac{R T}{g} = \frac{p_0}{\varrho_0\thinspace  g}.
$$

$H$ is the **scale height**. Every climb by $H$ leaves 37 percent of the pressure, and every climb
by $0.69\thinspace H$ leaves half of it. For the Earth with 288 K, $H$ is 8 kilometers, and the pressure
halves every 5.5 kilometers.

There is a second way to read the formula. $\varrho_0\thinspace H$ is the mass of the whole column. So $H$ is
the height that the atmosphere would have if it were as dense everywhere as it is on the ground. A
layer of 8 kilometers on a ball with a radius of 6371: the skin of an apple is thicker.

Do we believe this? Let us add up the slices. In Rust, the law is four lines:

```rust
/// The atmosphere of a planet file without a module: `AtmPressure0`, `AtmDensity0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exponential {
    /// The pressure at the mean radius, in pascals.
    pub pressure: f64,
    /// The density there, in kilograms per cubic meter.
    pub density: f64,
    /// Gravity there, in meters per second squared.
    pub gravity: f64,
}

impl Exponential {
    /// The original gives this temperature to all planets of this kind.
    pub const TEMPERATURE: f64 = 288.16;

    /// The climb in which pressure and density fall to 37 percent, in meters.
    pub fn scale_height(&self) -> f64 {
        self.pressure / (self.density * self.gravity)
    }

    /// The air at an altitude in meters.
    pub fn at(&self, altitude: f64) -> Air {
        let left = (-altitude / self.scale_height()).exp();
        Air {
            temperature: Self::TEMPERATURE,
            pressure: self.pressure * left,
            density: self.density * left,
        }
    }
}
```

And this is the weight of the slices above an altitude:

```rust
/// The weight of all the air above one square meter, in newtons: slice by slice, from an
/// altitude up to where hardly anything is left.
fn weight_above(air: &Exponential, altitude: f64) -> f64 {
    const SLICE: f64 = 10.0;
    let middles = (0..20_000).map(|slice| altitude + (f64::from(slice) + 0.5) * SLICE);
    middles
        .map(|middle| air.at(middle).density * air.gravity * SLICE)
        .sum()
}
```

```text
the Earth, 288 K everywhere, scale height 7980 m
  altitude   weight above     pressure
      0 km    101325.0 N  101325.0 Pa
      5 km     54150.0 N   54150.0 Pa
     10 km     28938.8 N   28938.8 Pa
     50 km       192.5 N     192.5 Pa
```

The air really carries itself. At 50 kilometers, two thousandths of it are left above you. (The
scale height is not the 8.4 kilometers that belong to 288 K, because the original's file gives the
Earth the density of air at 0 °C.)

## Other worlds

![Density in simple atmospheres, from the original's planet files. A straight line on this scale is an exponential law, and a flat line is a small scale height.](../images/ch01-planets.svg)

A scale height grows with the temperature and falls with the gravity, and it is larger for light
gases. On the giant planets, the air is mostly hydrogen, and $H$ is a multiple of ours.

Titan is the surprise. It is a cold moon, only half as large again as ours. But its weak gravity
lets the air reach far up, and there is a lot of it: the pressure on the ground is higher than here,
and the density is five times as high. A person with wings on their arms could fly there. Venus has
50 times the Earth's density on the ground. If you want to land there, you need no parachute, but
you do need a refrigerator. Mars has a sixtieth of the Earth's density: too little to brake a ship,
and too much to ignore it. No planet is more difficult to land on.

## A force that grows with the square

A body with the cross section $A$ that moves with the speed $v$ meets a mass $\varrho v A$ of air in
each second. It gives this air a part of its own speed $v$. Momentum per second is a force, so the
force must have the form $\varrho v A \cdot v$, times a number that says how large the part is. By
tradition there is a one half in it:

$$
D = \frac{1}{2}\varrho v^2\thinspace  c_D\thinspace  A = q_\infty\thinspace  c_D\thinspace  A.
$$

$c_D$ is the **drag coefficient**. A flat plate across the flow has about 1.2, a ball one half, and
a good wing one hundredth. The combination $q _\infty = \frac{1}{2}\varrho v^2$ is the **dynamic
pressure**, and it is the most important number of this volume. It is the pressure that you feel on
a hand that you hold out of the window of a car. Wings, rudders, parachutes, the walls of a rocket:
all of them only feel $q _\infty$, and it does not matter to them whether it comes from thick air or
from high speed.

A fall ends in balance. The drag grows until it equals the weight, and from then on the speed stays
the same:

$$
v_t = \sqrt{\frac{2 m g}{\varrho\thinspace  c_D A}}.
$$

This is the **terminal speed**. What counts of the body is $m/(c_D A)$, the mass that stands behind
each square meter of drag. Let us call it the *heaviness*; engineers say ballistic coefficient. A
person who lies flat in the air has about 200 kilograms per square meter, a hammer 325, and a
feather about one.

## Three things fall

In August 1971 the astronaut David Scott stood on the Moon, held up a hammer and a feather, and let
them go. They reached the ground together. We can do this experiment everywhere. A falling thing has
an altitude and a speed, and in each step we ask for the density where it is:

```rust
/// Something that falls straight down.
#[derive(Clone, Copy, Debug)]
struct Falling {
    time: f64,
    altitude: f64,
    speed: f64,
}

/// A fall from rest. The gravity is `(1 + h/R)⁻²` times that on the ground, and
/// `heaviness` is the mass over the drag area, in kg/m².
fn fall(
    start: f64,
    world: World,
    heaviness: f64,
    step: f64,
) -> impl Iterator<Item = Falling> {
    let start = Falling {
        time: 0.0,
        altitude: start,
        speed: 0.0,
    };
    let faster = move |altitude: f64, speed: f64| {
        let gravity = world.gravity * (1.0 + altitude / world.radius).powi(-2);
        gravity - 0.5 * (world.density)(altitude) * speed * speed / heaviness
    };
    iter::successors(Some(start), move |now| {
        // Half a step with the present speed, then a whole one with that in the middle.
        let half = now.speed + faster(now.altitude, now.speed) * step / 2.0;
        let middle = now.altitude - now.speed * step / 2.0;
        Some(Falling {
            time: now.time + step,
            altitude: now.altitude - half * step,
            speed: now.speed + faster(middle, half) * step,
        })
    })
}
```

The step first goes half the way, and then uses what it finds there for the whole way. You know this
trick from Volume 1, Chapter 8: it makes the error of a step much smaller for the price of a second
evaluation.

```text
a fall from 1.6 m, and the terminal speed near the ground
  Earth person    0.57 s  5.60 m/s   55.1 m/s
  Earth hammer    0.57 s  5.61 m/s   70.3 m/s
  Earth feather   0.67 s  3.64 m/s    3.9 m/s
  Mars  person    0.93 s  3.45 m/s  273.0 m/s
  Mars  hammer    0.93 s  3.45 m/s  348.0 m/s
  Mars  feather   0.93 s  3.43 m/s   19.3 m/s
  Moon  person    1.40 s  2.28 m/s      –
  Moon  hammer    1.40 s  2.28 m/s      –
  Moon  feather   1.40 s  2.28 m/s      –
```

The last column is the terminal speed near the ground. On the Earth the feather has nearly reached
it after 1.6 meters, and the other two are far away from theirs. Galileo's stones fell together
because they were heavy, not because there was no air.

Look at Mars. There even the feather falls almost like the hammer. A person would fall with 273
meters per second at last, which is faster than sound in that cold air. This one line of the table
explains why every lander on Mars needs a heat shield, *and* a parachute, *and* engines: the air
gives up long before the ship is slow.

## The jump

Now 39 kilometers. The terminal speed depends on the density, and the density on the altitude. With
the exponential law it is

$$
v_t(h) = v_t(0)\thinspace  e^{h/2H},
$$

so it halves whenever the body falls by $1.39\thinspace H$, 11 kilometers. High up it is enormous, and nobody
ever reaches it:

```text
a jump from 38969 m
  time   altitude    speed   terminal   Mach
  20 s    37047 m  190 m/s    737 m/s   0.61
  40 s    31607 m  340 m/s    484 m/s   1.12
  60 s    24451 m  341 m/s    278 m/s   1.14
  80 s    18839 m  220 m/s    178 m/s   0.75
 100 s    15239 m  149 m/s    134 m/s   0.51
 120 s    12620 m  116 m/s    109 m/s   0.39
 140 s    10508 m   97 m/s     93 m/s   0.33
 160 s     8691 m   86 m/s     84 m/s   0.28
 180 s     7063 m   78 m/s     76 m/s   0.25
 200 s     5578 m   71 m/s     70 m/s   0.22
 220 s     4210 m   66 m/s     65 m/s   0.20
 240 s     2936 m   62 m/s     61 m/s   0.19
 260 s     1742 m   58 m/s     57 m/s   0.17
  faster than sound from 34 s (33506 m) to 68 s (22038 m)
```

![A jump from 39 kilometers, computed for a person of 130 kilograms with a suit. The dashed line is the speed of sound in the standard atmosphere.](../images/ch01-fall.svg)

For half a minute this is a fall in a vacuum. Then the terminal speed comes down to meet the falling
person. At the moment when both are equal, drag and weight are in balance, and the speed is at its
maximum. From there on the person falls *faster* than their terminal speed allows, the drag is
larger than the weight, and they become slower for the rest of the way. They follow the terminal
speed like somebody who walks down a stair, always one step behind.

If you want to know how good this is, compare it with the real jump. Its fastest moment was measured
with 377 meters per second, and the parachute opened after 4 minutes and 20 seconds. Our person
reaches 367 meters per second, and after 260 seconds they are 1742 meters above the sea, or a few
hundred meters above New Mexico. We have put in a mass and a drag area that we guessed, and an
atmosphere that knows nothing of the weather on that day.

The table does not use the exponential law, but the standard atmosphere of the next chapter. With
288 K everywhere, the air at 30 kilometers is too dense by more than a half, and the jump is slower:

```text
standard air  fastest after 50.1 s: 367 m/s at 27994 m
simple air    fastest after 47.8 s: 323 m/s at 29433 m
```

## In Orbiter

A planet file with `AtmPressure0` and `AtmDensity0` has exactly the exponential atmosphere, and
nothing else is needed. `Planet::GetAtmParam` computes $H$ from the two numbers and gives the whole
planet a temperature of 288.16 K. The altitude is measured from the mean radius and not from the
ground, so that there is more air in a valley than on a mountain. Three more entries can follow:
`AtmGasConstant` and `AtmGamma`, which decide the speed of sound, and `AtmAltLimit`, above which
there is a vacuum.

The Earth, Mars and Venus are better off. Their air comes from a module, a small library that the
file of the planet names, and we get to know these in Chapter 2. The other seven worlds with air
have the simple one. This is what all of them say about the ground:

```text
the air at the mean radius, from the files of the original
            pressure    density  temp.   sound     scale     end
                  Pa      kg/m³      K     m/s  height, m      km
  Venus      9.200e6    6.500e1    750     427   15957.1     600
  Earth      1.013e5    1.225e0    288     340    8425.0    2500
  Mars       6.100e2   2.000e-2    195     218    8184.1     280
  Jupiter    2.014e6    1.329e0    288     274   58451.7    3200
  Io        1.000e-4   1.000e-4    288      14       0.6      20
  Saturn     7.540e5   7.293e-1    288     259   92425.6    2900
  Titan      1.460e5    6.131e0    288     339   17528.6     600
  Uranus     4.540e5   5.293e-1    288     274   95224.0    2600
  Neptune    4.140e5   5.093e-1    288     236   72095.5    1800
  Triton     1.450e0   1.000e-4    288     346   18575.2      20
```

We should read such a table with some suspicion, and it does have a few surprises.

- *Io.* A pressure of $10^{-4}$ pascals with a density of $10^{-4}$ kilograms per cubic meter gives
  a scale height of half a meter. A ship that stands on Io has its feet in the air and its nose in a
  vacuum. The author has put question marks behind the numbers in the file. The density should be
  about ten thousand times smaller.
- *Titan.* Its temperature is 94 K, not 288 K. The scale height does not suffer, because it comes
  from the pressure and the density. But the speed of sound is wrong, 339 meters per second instead
  of 194, and with it every Mach number.
- *Triton's* air ends at 20 kilometers, and there a third of it is still left. A ship on its way
  down meets the edge like a step. Exercise 5 asks whether anybody would notice.

All this is harmless, as long as you know it. The port keeps these numbers. They belong to files
that everybody can change, and Exercise 4 is about how.

## In Rust

The state of the air at a place is three numbers:

```rust
/// The state of the air at one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air {
    /// In kelvins.
    pub temperature: f64,
    /// In pascals.
    pub pressure: f64,
    /// In kilograms per cubic meter.
    pub density: f64,
}
```

An `Atmosphere` is a way to compute them, together with the numbers from the file. In the original,
a base class has a virtual function, and each model is a library that is loaded when the program
starts. We know all models when we compile, so an `enum` is enough. The compiler reminds us of every
place that has to change if there is a new one.

```rust
/// A date, and the longitude and latitude over which the Sun stands then, in radians. The
/// upper air depends on them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Daylight {
    /// The Modified Julian Date.
    pub date: f64,
    /// Where the Sun is in the zenith.
    pub sun: [f64; 2],
}

/// A way to compute the air. In the original, each is a DLL of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Model {
    /// From two numbers in the file of the planet.
    Exponential(Exponential),
    /// From a list of layers.
    Layered(Layered),
    /// From the Sun, the hour and the season.
    JacchiaGill(JacchiaGill),
}

/// The air of a planet. C++: `ATMCONST`, `ATMOSPHERE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atmosphere {
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: f64,
    /// The ratio of specific heats, without unit.
    pub gamma: f64,
    /// The altitude above which there is no air, in meters.
    pub limit: f64,
    /// The rest.
    pub model: Model,
}

impl Atmosphere {
    /// The air over a longitude and a latitude, at an altitude above the mean radius, or
    /// `None` above the limit. C++: `Planet::GetAtmParam`.
    pub fn at(
        &self,
        altitude: f64,
        place: [f64; 2],
        daylight: &Daylight,
    ) -> Option<Air> {
        (altitude <= self.limit).then(|| match &self.model {
            Model::Exponential(model) => model.at(altitude),
            Model::Layered(model) => model.at(altitude),
            Model::JacchiaGill(model) => model.at(altitude, place, daylight),
        })
    }

    /// The air at the mean radius, where no model asks for the hour.
    pub fn on_the_ground(&self) -> Air {
        self.at(0.0, [0.0; 2], &Daylight::default())
            .unwrap_or_default()
    }

    /// The speed of sound in this air, in meters per second.
    /// C++: `Planet::AtmSoundSpeed`.
    pub fn speed_of_sound(&self, air: &Air) -> f64 {
        (self.gamma * self.gas_constant * air.temperature).sqrt()
    }
}
```

The method `at` returns an `Option`. Above the limit there is no air, and somebody who asks has to
say what they do then. The original returns `false` and sets all three numbers to zero.

In the simulated world, the air becomes a component of its planet. A ship gets a component, too. It
says what the ship finds around itself:

```rust
/// The air of a body. Without this component there is vacuum.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Envelope(pub Atmosphere);

/// The mountains of a body. Without this component it is a ball.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Terrain(pub Arc<Relief>);

/// What a ship offers to the air.
#[derive(Component, Clone, Debug, Default, PartialEq)]
#[require(Rudders, Nearby)]
pub struct Wings(pub Airframe);

/// Where a ship is and how it moves as seen from the ground, at the beginning of a step.
/// `None` far away from all bodies. C++: `VesselBase::sp`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Nearby(pub Option<Surroundings>);
```

`Surroundings` has the longitude, the latitude, the altitude, the velocity over the ground, the
pressure and the density. In every step, one system fills in this component for all ships:

```rust
/// Lets every ship look around. C++: `VesselBase::UpdateSurfParams`.
fn sense(
    date: In<f64>,
    worlds: Worlds,
    mut ships: Query<(&Course, &Orbits, &Attitude, &mut Nearby)>,
) {
    for (course, orbits, attitude, mut nearby) in &mut ships {
        let around = worlds
            .neighborhood(orbits.0)
            .map(|body| Surroundings::new(course.0, attitude.0.attitude, &body, *date));
        nearby.set_if_neq(Nearby(around));
    }
}

/// The same at any moment, for a world that has just been made or changed.
pub fn look_around(world: &mut World) {
    let date = world.resource::<Clock>().date();
    world.run_system_cached_with(sense, date).ok();
}

/// The date before and after a step.
fn now(clock: Res<Clock>) -> f64 {
    clock.date()
}

fn then(clock: Res<Clock>) -> f64 {
    clock.next_date()
}
```

It runs twice in a step. At the beginning it runs before the forces, because they need the air. At
the end it runs again with the new date, because an instrument that shows the airspeed should not be
one frame behind. The function `look_around` does the same for a world that has just been loaded,
before its first step.

The first customer is already there. In Volume 2, Chapter 4, the system `burn` asked its engines for
their thrust at the pressure zero, and we promised the right number for later. This is what has
changed in it:

```rust
let pressure = nearby.map_or(0.0, Nearby::pressure);
```

A Delta-glider on the runway of Cape Canaveral now has a fifth less thrust than in space.

## How we know

The sum of the slices has shown that the law is a solution of its equation, and the jump that the
force has the right size. What remains is the simulator. A test puts a Delta-glider at one kilometer
and another one above the air, opens the engines of both, and compares what they gain in one step:

```rust
#[test]
fn air_takes_a_part_of_the_thrust() {
    let [low, high] = [1e3, 90e3].map(|altitude| {
        let (mut app, ship) = flight(altitude, 0.0);
        let mut state = SystemState::<Helm>::new(app.world_mut());
        let mut helm = state.get_mut(app.world_mut()).expect("a valid world");
        helm.set(ship, Group::Main, 1.0);
        let before = nearby(&app, ship);
        advance(app.world_mut(), 0.01);
        // The nose points along the equator.
        let gain = nearby(&app, ship).velocity.x - before.velocity.x;
        (gain, before.pressure())
    });
    assert_eq!(high.1, 0.0);
    let glider = delta_glider(false);
    let engine = &glider.thrusters[glider.groups[0].1[0]].engine;
    let left = engine.force(1.0, low.1).length() / engine.thrust;
    assert!((low.0 / high.0 / left - 1.0).abs() < 1e-3);
    assert!((0.80..0.83).contains(&left), "{left}");
}
```

The wings do not disturb this test. The ship has not started to move through the air yet, and
without speed there is no dynamic pressure.

## What it leaves out

- A real drag coefficient is not a number. It depends on the speed, on the shape, and on how sticky
  the air is for a body of this size. Near the speed of sound it can double. Chapter 3 has more of
  this.
- There is no wind and no weather. The air turns with its planet like a solid shell. The original
  has a function for wind, but it is switched off.
- A body in air also floats a little. For a ship this does not matter; for a balloon it is
  everything, and we have none.
- In the simple atmosphere, the gravity does not get weaker with the altitude. At one scale height,
  the error is a quarter of a percent.

## Summary

- Pressure is the weight of the air above one square meter. From this follows $dp/dh = -\varrho g$.
- With the same temperature everywhere, pressure and density fall exponentially, with the scale
  height $H = RT/g$: 8 kilometers on the Earth, 16 to 18 on Venus and Titan.
- Drag is $q _\infty c_D A$, with the dynamic pressure $q _\infty = \frac{1}{2}\varrho v^2$.
- The terminal speed is where the drag equals the weight. It doubles every 11 kilometers upward.
- In the simulator, the air is a component of a planet, and each ship has a component that says what
  it finds around itself. Engines are the first to use it.

## Exercises

1. You sit in an airplane at an altitude of 10 kilometers. How much air is above you, in percent,
   and how large is the force on a window of 25 by 35 centimeters, if the cabin has the pressure of
   an altitude of 2 kilometers? *Hint:* use the scale height of the simple Earth.
2. A molecule of nitrogen on the ground flies with about 500 meters per second. How high would it
   get, if it flew straight up and hit nothing? Compare with the scale height. *Hint:* energy.
3. A parachute has a drag coefficient of 1.5. How large must it be for a landing of 100 kilograms at
   5 meters per second on the Earth? And on Mars, for the 900 kilograms of the rover Curiosity?
   *Hint:* solve the formula of the terminal speed for $A$.
4. How dense should the air of Io be, for its pressure in the file, if it is sulfur dioxide
   ($R = 130$ J/(kg K)) with 110 K? What is the scale height then? The gravity on Io is 1.8 m/s².
   *Hint:* the ideal gas law.
5. Triton's air ends at 20 kilometers. A lander comes down there with 1000 meters per second, a mass
   of 10 tonnes and a drag area of 30 square meters. With what does the edge of the air brake it?
   Would you feel it? *Hint:* the numbers are in the table of this chapter.
6. Let `fall` start at 39 kilometers above Titan, with the person in the pressure suit. How long
   does the fall take? *Hint:* `SimpleAir::of("Titan")` has the air. Bring something to read.
