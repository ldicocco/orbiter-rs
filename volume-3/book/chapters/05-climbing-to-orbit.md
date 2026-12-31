# Chapter 5 · Climbing to Orbit

An orbit 200 kilometers high needs 7.8 kilometers per second. A rocket that starts at Cape Canaveral
gets 0.4 of them from the turning Earth. Nevertheless, its engines have to be able to do about 9.4.
Where do the missing two go?

Most of them go to gravity. As long as a rocket stands on its flame, the engine works to keep it
from falling, and this work leaves nothing behind. The sooner the rocket leans over, the less it
loses. But down there is the air. Every launch is a compromise between these two, and in this
chapter we look at the bill.

**In this chapter you will learn:**

- where the losses come from, and how large they are
- how a gravity turn bends the path without any steering
- what "max q" is and why engines are throttled for it
- how a second stage aims at an altitude and arrives there without climbing any more
- how a ship with wings climbs, and why it pays in a different currency
- in which direction to launch for a given orbit

## The bill

Let the path of a ship rise with the angle $\gamma$ above the horizon. Its engines push with the
force $F$, and their direction differs from the path by the angle $\alpha$. Along the path, three
things change the speed: the engines, the drag $D$, and the part of the weight that points backward:

$$
\frac{dv}{dt} = \frac{F\cos\alpha}{m} - \frac{D}{m} - g\sin\gamma.
$$

Now write $F\cos\alpha$ as $F - F(1 - \cos\alpha)$ and add up the whole flight. The first term is
$\int F/m\thinspace dt$. This is the $\Delta v$ from Volume 2, Chapter 4, what the propellant is worth. It is
spent on four things:

$$
\Delta v = \underbrace{v}_{\text{speed}} +
\underbrace{\int g\sin\gamma\thinspace dt}_{\text{gravity}} +
\underbrace{\int \frac{D}{m}\thinspace dt}_{\text{air}} +
\underbrace{\int \frac{F}{m}(1-\cos\alpha)\thinspace dt}_{\text{steering}}.
$$

No law of nature calls three of these a *loss*. But only the first one is still there at the end.

Look at the second integral. It grows with the *time* that a ship spends on a steep path. A cannon
would have nearly no gravity loss, and a rocket that hovers over its pad loses everything. So a
rocket should burn fast, and it should fly flat as early as it can.

Here is a rocket of a common size. It has two stages and 300 tonnes at the start, and the Earth
below it does not turn, so that nothing comes for free:

```rust
/// A stage with everything above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// The mass at the beginning, in kilograms.
    pub mass: f64,
    /// How much of it is propellant.
    pub propellant: f64,
    /// In newtons.
    pub thrust: f64,
    /// The exhaust speed, in m/s.
    pub exhaust: f64,
}

/// A rocket and its flight plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rocket {
    /// The first and the second stage.
    pub stages: [Stage; 2],
    /// Drag coefficient times area, in m².
    pub drag_area: f64,
    /// How far it leans over after the start, in degrees.
    pub push: f64,
    /// The altitude of the orbit, in meters.
    pub target: f64,
    /// Above this ½ϱv² the first stage pushes with 70 % only, in pascals.
    pub hardest: f64,
}

impl Default for Rocket {
    fn default() -> Self {
        Self {
            stages: [
                Stage {
                    mass: 300e3,
                    propellant: 200e3,
                    thrust: 4e6,
                    exhaust: 300.0 * GRAVITY,
                },
                Stage {
                    mass: 85e3,
                    propellant: 72e3,
                    thrust: 700e3,
                    exhaust: 345.0 * GRAVITY,
                },
            ],
            // A coefficient of 0.4 and a diameter of 4 meters.
            drag_area: 0.4 * 12.6,
            push: 2.0,
            target: 200e3,
            hardest: f64::INFINITY,
        }
    }
}
```

`ch05_ascent` flies it to 200 kilometers:

```text
a rocket with two stages
  time   altitude      speed   above the horizon     mass
   0 s     0.0 km      0 m/s               90.0°  300.0 t
  60 s     8.5 km    340 m/s               68.7°  218.4 t
 120 s    40.5 km   1230 m/s               38.9°  136.8 t
 147 s    64.9 km   2002 m/s               31.3°   85.0 t
 180 s    96.7 km   2136 m/s               24.7°   78.2 t
 240 s   142.4 km   2527 m/s               14.6°   65.8 t
 300 s   173.5 km   3118 m/s                7.4°   53.4 t
 360 s   191.5 km   3948 m/s                3.0°   41.0 t
 420 s   199.1 km   5140 m/s                0.6°   28.5 t
 480 s   200.1 km   7062 m/s               -0.0°   16.1 t
 495 s   200.0 km   7779 m/s               -0.0°   13.0 t
½ϱv² is largest after 67 s: 30.1 kPa at 11.0 km and Mach 1.38
the bill, in m/s
  speed       7779
  gravity     1692
  air           43
  steering      57
  sum         9571   engines 9574
```

![A launch of a rocket with two stages, 300 tonnes at the start, computed without the turning of the Earth.](../images/ch05-ascent.svg)

This rocket pays 1.7 kilometers per second to gravity and only 43 *meters* per second to the air.
For most people this is a surprise. A rocket is long and thin and heavy, and it leaves the dense air
within two minutes. A smaller one of the same shape would pay more for the air, because its mass
shrinks faster than its cross section.

![The same launch: what the engines gave, and where it went, in kilometers per second. The losses to steering and to the air are the thin lines at the top.](../images/ch05-losses.svg)

## A turn for free

How does the rocket get from vertical to horizontal? One could turn it with the engines, but then
they would push across the path, and this has two prices: the loss to steering, and a wind from the
side on a thin tube that is not built for it.

There is a better way. Keep the thrust exactly along the path. Then the only force *across* the path
is a part of the weight, $mg\cos\gamma$, and it bends the path down. The curvature of the Earth
works against it, because the horizon sinks away from a fast ship:

$$
\frac{d\gamma}{dt} = -\left(\frac{g}{v} - \frac{v}{r}\right)\cos\gamma.
$$

This is a **gravity turn**. Read the equation from the start. A vertical rocket has
$\cos\gamma = 0$, and nothing turns it. It would go straight up forever. So a few seconds after the
start it is pushed to the side a little, and from then on gravity does the rest. At first the path
bends fast, because $v$ is small. Later it bends more and more slowly, and when $v^2 = gr$, the
bracket is zero. This is the speed of an orbit, and the rocket falls around the Earth.

```rust
/// The direction in which the engine pushes.
fn direction(&self, now: &Climb) -> DVec2 {
    if !now.second_stage {
        return match now.time {
            t if t < 12.0 => DVec2::Y,
            // Lean over a little, then let gravity bend the path.
            t if t < 24.0 => DVec2::from_angle(FRAC_PI_2 - self.push.to_radians()),
            _ => now.velocity.normalize(),
        };
    }
    let push = self.stages[1].thrust / now.mass;
    // The acceleration grows during the burn, so it takes less time than it seems.
    let left = ((now.circular_speed() - now.velocity.x) / push / 1.2).max(25.0);
    let climb = arrive(self.target - now.altitude, now.velocity.y, left);
    let radius = RADIUS + now.altitude;
    let up = climb + gravity(now.altitude) - now.velocity.x.powi(2) / radius;
    let sine = (up / push).clamp(-0.4, 0.7);
    DVec2::new((1.0 - sine * sine).sqrt(), sine)
}
```

The whole art lies in the size of the first push. Our rocket leans over by two degrees. Look what
happens with other values:

```text
how far the rocket leans over after the start
   push   at the staging   gravity   air   largest ½ϱv²   end
   1.0°   79.9 km   57°     2050     36       27.9 kPa   empty, 537 m/s too slow
   1.5°   73.1 km   43°     1856     39       28.8 kPa   empty, 175 m/s too slow
   2.0°   64.9 km   31°     1692     43       30.1 kPa   empty, 4 m/s too slow
   2.5°   56.2 km   22°     1555     50       31.9 kPa   empty, 29 m/s too slow
   3.0°   47.5 km   14°     1409     65       34.1 kPa   empty, 319 m/s too slow
   3.5°   38.9 km    7°     1232    128       37.0 kPa   empty, 951 m/s too slow
   4.0°   30.7 km    2°     1036   4048      249.1 kPa   empty, 4984 m/s too slow
   5.0°   16.0 km   -7°      572   2406      551.7 kPa   in the sea after 220 s
```

With one degree the rocket stays too steep. It pays 360 m/s more to gravity, and its tanks are empty
before it is fast enough. With three degrees it is so flat when the first stage is empty that the
weak second stage has to hold it up. This table has a deep valley between them, which is half a
degree wide. With four degrees the second stage flies back into the air and loses four kilometers
per second there, and with five it hits the sea.

So a launch is sensitive to its first minute. A real rocket cannot rely on one push, because no two
days have the same wind. It follows a table of angles during the first stage, which was computed for
this day, and starts to steer by itself above the air.

## The hardest moment

At the start the air is dense, but the rocket is slow. Later the rocket is fast, but the air is
thin. In between, the dynamic pressure $\tfrac12\varrho v^2$ has a maximum. Engineers call it **max
q**.

![The dynamic pressure during the launch. It has its maximum soon after the rocket has passed the speed of sound.](../images/ch05-max-q.svg)

Our rocket meets it after 67 seconds, at eleven kilometers, with 30 kilopascals. This is like a
weight of three tonnes on every square meter. The Space Shuttle had it after about a minute at
eleven kilometers, with 32 kilopascals. This is no accident. Exercise 2 shows that the *altitude* of
max q hardly depends on the rocket.

A structure that stands 30 kilopascals is heavier than one for 25, and it is heavy during the whole
flight. So many rockets reduce their thrust for some seconds. They let the air become thin before
they become fast. The main engines of the Shuttle went down to between 65 and 72 percent. In our
rocket, one number does it. As long as the dynamic pressure is above the limit `hardest`, the first
stage pushes with 70 percent only:

```rust
fn after(&self, now: Climb, step: f64) -> Climb {
    let stage = &self.stages[usize::from(now.second_stage)];
    let radius = RADIUS + now.altitude;
    let along = now.velocity.normalize_or(DVec2::Y);
    let is_hard = now.dynamic_pressure() > self.hardest;
    let thrust = stage.thrust * if is_hard { 0.7 } else { 1.0 };
    let push = self.direction(&now) * thrust / now.mass;
    let drag = now.dynamic_pressure() * self.drag_area / now.mass;
    let weight = gravity(now.altitude);
    let DVec2 { x, y } = now.velocity;
    // Up and forward change their directions while the rocket flies around the Earth.
    let curve = DVec2::new(-x * y / radius, x * x / radius);
    let rate = push - along * drag - DVec2::Y * weight + curve;
    Climb {
        time: now.time + step,
        altitude: now.altitude + y * step,
        distance: now.distance + x * RADIUS / radius * step,
        velocity: now.velocity + rate * step,
        mass: now.mass - thrust / stage.exhaust * step,
        gravity_loss: now.gravity_loss + weight * along.y * step,
        drag_loss: now.drag_loss + drag * step,
        steering_loss: now.steering_loss + (push.length() - push.dot(along)) * step,
        ..now
    }
}
```

```text
the same with 2°, and less thrust while the air is hard
  30 kPa   64.9 km   31°     1691     43       30.0 kPa   empty, 2 m/s too slow
  27 kPa   62.3 km   28°     1670     43       27.0 kPa   empty, 5 m/s too slow
  24 kPa   57.8 km   24°     1629     45       24.1 kPa   empty, 49 m/s too slow
  21 kPa   49.2 km   16°     1527     51       21.1 kPa   empty, 314 m/s too slow
```

The first ten percent cost next to nothing: with a limit of 27 kilopascals, the rocket arrives 5
instead of 4 m/s too slow. For thirty percent the path becomes too flat, and one would have to
choose a smaller push as well. In real life everything depends on everything, and people compute
thousands of launches to find the best one.

## Arriving

A gravity turn arrives somewhere. We want to arrive at 200 kilometers, with the speed of a circular
orbit, and without climbing any more. Above the air the rocket may push across its path, so now it
can aim.

Suppose the burn takes $t$ more seconds. In this time the ship has to climb from $h$ to $h_t$, and
its speed upward has to go from $\dot h$ to zero. These are two conditions, so we need a plan with
two free numbers. The simplest is an acceleration upward that changes evenly, $a + b\tau$. Its
integrals are

$$
\dot h + a t + \tfrac12 b t^2 = 0, \qquad h + \dot h t + \tfrac12 a t^2 + \tfrac16 b t^3 = h_t.
$$

Solve the first for $b$, put it into the second, and you get what the ship must do *now*:

$$
a = \frac{6\thinspace (h_t - h)}{t^2} - \frac{4\thinspace \dot h}{t}.
$$

```rust
/// The acceleration upward with which something arrives at an altitude after some
/// seconds, and does not climb any more when it is there.
pub fn arrive(missing: f64, climb: f64, seconds: f64) -> f64 {
    6.0 * missing / seconds.powi(2) - 4.0 * climb / seconds
}
```

We do not need $b$. A tenth of a second later the program asks again, with the new altitude and the
new speed. If the engine is weaker than expected, or if the guess for $t$ was bad, the next answer
corrects it. This is **closed-loop guidance**. The first stage flies *open loop*: it follows its
plan, whatever happens.

The engine has to do a little more than $a$. It has to carry the weight, too, of which the curvature
of the Earth takes away a part:

$$
\frac{F}{m}\sin\theta = a + g - \frac{v^2}{r}.
$$

This gives the angle $\theta$ of the engine above the horizon, and the rest of the push goes into
the speed. Look at the first table again. At 300 seconds the rocket still climbs, but the path
becomes flatter all the time, and from 420 seconds on it is level.

The time $t$ is the missing speed divided by the acceleration. During the last seconds it would go
to zero, and the formula would divide by it. So the program never lets it become shorter than 25
seconds, and the last meters remain uncorrected. The Saturn V and the Space Shuttle steered with
refined versions of this idea. They let the *angle* change evenly instead of the acceleration, and
they aimed at a whole orbit in space and not only at an altitude.

## The same with wings

The Delta-glider takes off from a runway. It has engines with an exhaust speed that no chemical
rocket has, and wings. In our example it has just left the ground. Below 40 kilometers it follows a
path that becomes flatter with the altitude, and above, it uses the same law as the second stage.
This is all that its pilot knows:

```rust
/// Where the nose shall point now, in the frame of the horizon.
fn attitude(&self, flight: &Flight) -> DQuat {
    /// Above this altitude the wings carry nothing any more, in meters.
    const THIN: f64 = 40e3;
    /// The nose stands so much above the path, in degrees.
    const ATTACK: f64 = 3.0;
    let around = flight.around();
    let velocity = flight.velocity();
    let [circle, weight] = flight.circle();
    let missing = self.missing(around.place.latitude, circle, velocity);
    let push = flight.thrust(around.pressure()).length() / flight.mass();
    let pitch = if around.altitude < THIN {
        // The path becomes flatter with the altitude.
        let path = self.steepest * (1.0 - 0.6 * around.altitude / THIN);
        (path + ATTACK).to_radians()
    } else {
        let left = (missing.length() / push).max(20.0);
        let above = self.altitude - around.altitude;
        // What gravity takes, and the curve around the planet gives back.
        let fall = weight * (1.0 - velocity.xz().length_squared() / circle.powi(2));
        let needed = fall + arrive(above, velocity.y, left);
        (needed / push).clamp(-0.5, 0.8).asin()
    };
    // In the last seconds the direction would jump.
    let ahead = if missing.length() > 100.0 {
        missing
    } else {
        velocity.xz()
    };
    DQuat::from(Leveled {
        heading: ahead.x.atan2(ahead.y),
        pitch,
        bank: 0.0,
    })
}
```

The pilot from Chapter 4 turns the ship there, first with the rudders and later with the thrusters:

```text
a Delta-glider climbs to 200 km, 28.6° of inclination
  time   altitude      speed    nose   angle of attack   ½ϱv²
   0 s     0.1 km    150 m/s   11.0°              6.0°    13.6 kPa
  60 s     8.6 km    298 m/s   37.8°              0.1°    21.6 kPa
 120 s    21.6 km    562 m/s   30.1°              1.7°    10.9 kPa
 180 s    38.9 km   1102 m/s   19.7°              5.3°     2.9 kPa
 240 s    60.8 km   1601 m/s   42.4°             26.1°     0.4 kPa
 300 s    88.8 km   2234 m/s   35.3°             23.0°     0.0 kPa
 360 s   116.7 km   2947 m/s   29.2°             20.3°     0.0 kPa
 420 s   142.7 km   3724 m/s   22.8°             16.5°     0.0 kPa
 480 s   165.3 km   4564 m/s   16.0°             11.7°     0.0 kPa
 540 s   183.4 km   5459 m/s    8.6°              5.9°     0.0 kPa
 600 s   195.5 km   6401 m/s    0.2°             -1.1°     0.0 kPa
in orbit: 196 x 208 km
```

Compare this with the rocket. After a minute the glider is at the same altitude, but it is slower,
and it stays in the air for four minutes instead of two. It can afford this, because the wing
carries it. When it leaves the air, the wing stops, and the ship has only 1.6 km/s. That is far too
little. The nose goes up to 42 degrees: now the engines have to carry most of the weight, until the
speed does it.

Its bill is written over the ground this time, because this is where the air is:

```text
its bill, in m/s over the ground
  engines     9702
  gravity    -1483
  air         -528
  nozzles     -130
  steering    -346
  left        7214
  gained      7219
the small thrusters used 6 m/s
```

There is a new line. An engine that is built for the vacuum loses a part of its thrust against the
pressure of the air (Volume 2, Chapter 4), and here it costs 130 m/s. The line `left` is what the
bill says, and `gained` is what the instruments show. They differ by 5 m/s, and this is not an error
of the program. The ground turns, and what turns throws things outward. It is the centrifugal force,
which helps a little.

Which path is best?

```text
other paths of the glider
  steepest     engines   gravity   air   nozzles   steering   fuel left
       10°       10484      1016  1859       258        135     7246 kg
       20°        9862      1178  1071       177        223     7541 kg
       30°        9709      1331   727       145        291     7616 kg
       40°        9702      1483   528       130        346     7621 kg
       50°        9718      1631   410       123        341     7613 kg
       60°        9773      1779   330       121        330     7587 kg
```

If the path is flat, the glider is in dense air for too long and pays nearly two kilometers per
second for drag. If it is steep, it pays for gravity. Between 30 and 50 degrees it does not matter.
This valley is wide and flat, unlike that of the rocket. A ship with wings forgives its pilot.

The bill of the glider is close to that of the rocket: 9.7 kilometers per second against 9.6. Yet
the rocket is empty at the end, and the glider has used 41 percent of its fuel. The reason is not
the wings. It is an exhaust speed of 40 kilometers per second. Nobody knows how to build such an
engine.

## Which way

An orbit lies in a plane through the center of the Earth. If a ship starts at the latitude $\phi$,
its orbit passes over this latitude, so the inclination cannot be smaller than $\phi$. For a given
inclination $i$ there is one direction to fly. The azimuth $A$, counted from the north to the east,
follows from a triangle on the sphere:

$$
\sin A = \frac{\cos i}{\cos\phi}.
$$

![The direction of an orbit over the launch site. No orbit has a smaller inclination than the latitude of the place from which it is reached directly.](../images/ch05-azimuth.svg)

But this is the direction in space. On the ground, the ship starts with the speed of the ground, at
Cape Canaveral with 408 m/s to the east. It has to add the *difference* between what it wants and
what it has:

```rust
/// The velocity that a ship still needs for its orbit: to the east and to the north.
pub fn missing(&self, latitude: f64, circle: f64, velocity: DVec3) -> DVec2 {
    let sine = self.inclination.to_radians().cos() / latitude.cos();
    let east = sine.min(1.0);
    // The orbit crosses this latitude twice, once toward the north.
    let north = (1.0 - east * east).sqrt().copysign(velocity.z);
    DVec2::new(east, north) * circle - velocity.xz()
}
```

The method takes the velocity of a ship and gives the velocity that it lacks. The nose points there.
At the start this is the heading for the runway, and later it corrects all errors of the climb,
because the program asks again in each step.

There is a sign to be careful about. An orbit crosses each latitude twice in every turn, once on the
way north and once on the way south, and both have the same $\sin A$. A ship that flies to the east
from Cape Canaveral starts at the northernmost point of its orbit, and a moment later it is on the
way south. The program follows the direction in which the ship already goes.

```text
where to go for an inclination, from 28.6° north
  wanted   heading   engines   inclination of the orbit
   28.6°     90.0°  9702 m/s         28.60°
     40°     59.2°  9767 m/s         39.99°
   51.6°     42.8°  9848 m/s         51.58°
     70°     20.1° 10004 m/s         69.98°
     90°     -3.0° 10192 m/s         89.98°
```

For the International Space Station, head for 42.8 degrees and not for the 45 that the formula
gives. For a polar orbit you have to fly a little to the *west*, to get rid of the speed of the
ground. It costs half a kilometer per second more than the way to the east. Appendix A has a table
for three launch sites.

## In Orbiter

The original has no launch autopilot in its core. Most pilots fly by hand, with a table of angles
beside the keyboard. Their instrument is the **Surface MFD**. Here it is in the left display, 150
seconds after the glider has left the runway:

![A screenshot of the program: the cockpit of a Delta-glider in its climb, 31 kilometers high. The Surface MFD on the left has a horizon and six tapes; the Orbit MFD on the right shows that the path would still end in the Earth.](../images/screens/ch05-climb.png)

In the middle is an artificial horizon, with the heading above it. The tapes beside it show speed,
altitude and vertical speed. Below are the angle of attack and two accelerations. The numbers
between them come from the model of the atmosphere: density, temperature, pressure, Mach number, and
`DNP`, the dynamic pressure of this chapter.

A button chooses which speed the pilot sees. There are four, because "how fast am I?" has four good
answers:

```rust
/// Which speed the pilot wants to see. C++: `Instrument_Surface::spdmode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speed {
    /// `GS`: over the ground.
    #[default]
    Ground,
    /// `TAS`: through the air.
    True,
    /// `IAS`: what the pressure in front of the nose tells.
    Indicated,
    /// `OS`: as seen from the center of the planet, which does not turn.
    Orbital,
}

impl Speed {
    fn name(self) -> &'static str {
        match self {
            Self::Ground => "GS",
            Self::True => "TAS",
            Self::Indicated => "IAS",
            Self::Orbital => "OS",
        }
    }
}

/// The least pressure with which a speed in the air can be measured, in pascals.
/// C++: `as_plimit`.
pub const THINNEST: f64 = 1e-3;

/// The speed with which the air near the ground would press on the nose as much as the
/// air up here does. C++: `Instrument_Surface::IAS`.
pub fn indicated(around: &Surroundings, atmosphere: &Atmosphere) -> Option<f64> {
    let air = around.air.filter(|air| air.pressure > THINNEST)?;
    let ground = atmosphere.on_the_ground();
    let gamma = atmosphere.gamma;
    let power = (gamma - 1.0) / gamma;
    // How much the pressure grows where the air stops in front of the nose.
    let mach = around.stream.mach;
    let stopped = (mach * mach * (gamma - 1.0) / 2.0 + 1.0).powf(power.recip());
    let excess = air.pressure * (stopped - 1.0);
    let heating = (excess / ground.pressure + 1.0).powf(power) - 1.0;
    Some(atmosphere.speed_of_sound(&ground) * (heating * 2.0 / (gamma - 1.0)).sqrt())
}
```

Without wind, `GS` and `TAS` are the same. The interesting one is `IAS`, the **indicated airspeed**.
An airplane measures its speed with a small tube that points forward. The air stops in it, and its
pressure rises by something that is close to the dynamic pressure $\tfrac12\varrho v^2$. The
instrument then shows the speed with which one would get the same pressure at sea level. So the
needle does not show the speed at all. It shows the dynamic pressure. This is not a weakness. A wing
carries the same weight at the same indicated speed at every altitude, and it breaks at the same
one, too. In a climb to orbit, the indicated speed rises, falls, and is nearly zero when the ship is
fastest.

Atlantis has an autopilot of its own, `AscentAP.cpp`. We shall port it together with the ship, in
Volume 4, but now you can read it already. It contains a table of 20 pitch angles, from 90 degrees
at the start over 51.8 after one minute to −5 after 530 seconds. Between 42 and 70 seconds, the main
engines run with 67 percent. This is max q. The engines stop when the apoapsis has the right
altitude, and two burns of the small engines make an orbit out of it, as in Volume 2, Chapter 12.

This flight is open loop from the start to the end. It works because the Shuttle of the simulator
has the same mass every time, and there is no wind.

## In Rust

A pilot is a function: it looks at the ship and says where the nose shall point. So `Flight` has a
method that accepts one:

```rust
pub fn fly_as(
    &mut self,
    seconds: f64,
    mut target: impl FnMut(&mut Self) -> Option<DQuat>,
)
```

(This block is only the signature.) `FnMut` allows the closure to change what it has captured, and
ours does. It counts the ticks and writes the bill. The `Option` lets the pilot say "I have
arrived". Then the method returns early. The caller needs neither a flag nor a loop of its own.

The rocket is an *iterator*. `iter::successors` takes a first value and a function that makes the
next one, or `None`:

```rust
/// The rocket on its way.
fn launch() -> Result<(), Failure> {
    let climb: Vec<rocket::Climb> = Rocket::default().launch(0.1).collect();
    let find =
        |wanted: &dyn Fn(&rocket::Climb) -> bool| climb.iter().find(|now| wanted(now));
    let staging = find(&|now| now.second_stage).ok_or("a second stage")?;
    let pressures = climb.iter().map(rocket::Climb::dynamic_pressure);
    let most = pressures.fold(0.0, f64::max);
    let hardest = find(&|now| now.dynamic_pressure() == most).ok_or("a moment")?;
    let end = climb.last().ok_or("an end")?;
```

What a caller wants from a flight differs from time to time: the last moment, the hardest one, every
sixtieth second, a curve for a figure. With an iterator, the flight does not have to know. The
figures of this chapter are drawn from the same `launch`.

## At work

You can take over in the middle of the climb. With a second argument, `ch05_ascent` writes the
flight after 150 seconds into a scenario, and the simulator loads it:

```sh
cargo run -p volume-3 --example ch05_ascent -- data climb.scn
cargo run --release -- --scenario climb.scn --cockpit
```

The engines run, and nobody steers. Now it is your turn:

- Raise the nose with `Numpad 2` until the horizon stands 40 degrees below it, and stop the turn
  with `Numpad 5`.
- Look at `VS` in the Surface MFD. Keep it at a few hundred meters per second. When it grows, lower
  the nose. You will need less and less pitch.
- Bring `VS` to zero when you come near to 200 kilometers.
- Stop the engines with `Numpad *` when the Orbit MFD shows a periapsis (`PeR`) above 6.52 million
  meters. In the last seconds it moves very fast.

You will not be as good as the program, but the ship has fuel for two attempts. There is also a
mission from the runway to a higher orbit (User Manual, Chapter 21), with another path. The steep
part is steeper and the flat part is lower, and the last kilometers are left to a second burn.

## How we know

- The bill is computed in two ways. The rocket adds up every loss during its flight, and the rocket
  equation knows from the masses what the engines have given. A test compares them:

```rust
#[test]
fn nothing_is_missing_in_the_bill() {
    let rocket = Rocket::default();
    let end = rocket.launch(0.01).last().unwrap();
    let [first, second] = rocket.stages;
    let gain = |stage: Stage, end: f64| stage.exhaust * (stage.mass / end).ln();
    let engines =
        gain(first, first.mass - first.propellant) + gain(second, end.mass);
    let losses = end.gravity_loss + end.drag_loss + end.steering_loss;
    let left = engines - losses - end.velocity.length();
    assert!(left.abs() < 1.0, "{left}");
}
```

- The bill of the glider includes the forces of the simulator, with rudders, thrusters and an Earth
  that turns. What the losses leave over agrees with the measured speed to 5 of 7,219 m/s.
- The law of arrival is tested alone. A body that obeys it is a tenth of a second before the end
  within one meter of its goal.
- The inclinations in the last table are measured in the simulator, after ten minutes of flight, and
  differ from the wish by not more than 0.02 degrees.
- The altitude and the pressure of max q agree with those of the Space Shuttle to a few percent. Our
  rocket is not a model of the Shuttle, so do not expect more from this comparison than the right
  size.

## What it leaves out

The rocket is a point in still air. It has one coefficient of drag for all speeds, although drag
doubles near the speed of sound (Chapter 3). Its engines do not lose thrust at sea level. It cannot
break and it cannot tip over. A real rocket is unstable, because its fins, if it has some, are small
and its engines are behind the center of mass. It balances on its flame, like a broom on your hand,
by turning its engines a little to the side several times per second.

Real guidance also cares for what we have not mentioned: where the empty stage falls down, whether
the radar can see the ship, how many g the crew can stand, and what to do if an engine fails.

## Summary

- The propellant pays for speed, gravity, air and steering. A rocket loses about 1.7 km/s to gravity
  and hardly anything to the air.
- In a gravity turn the thrust points along the path, and gravity bends it. One small push at the
  start decides about the whole flight.
- The dynamic pressure is largest at about 11 km. Less thrust for some seconds makes the maximum
  lower and costs little.
- Closed-loop guidance computes again and again what is needed to arrive. Two conditions need a plan
  with two free numbers.
- An indicated airspeed is a dynamic pressure in disguise. The Surface MFD can show it.
- Wings carry a ship in the air and brake it there. A path of 30 to 50 degrees is best for the
  Delta-glider.
- The direction of the launch follows from the inclination and the latitude, minus the speed of the
  ground.

## Exercises

**1.** After the ignition the rocket is held on the pad for ten seconds, while its first stage burns
with full thrust. How much $\Delta v$ and how much propellant does it lose?
*Hint:* What is $\sin\gamma$ for a rocket that stands?

**2.** A rocket climbs vertically with constant acceleration $a$ through air with the density
$\varrho_0 e^{-h/H}$. Show that max q is at the altitude $h = H$, whatever $a$ is. How large is it
there, for $H = 7.2$ km and $a$ = 3.5, 5 and 10 m/s²? Why does our rocket meet it higher?
*Hint:* After climbing by $h$, the speed is $v = \sqrt{2ah}$.

**3.** Do the calculation for the law of arrival yourself. Then show that the acceleration at the
end of the burn is $-6(h_t - h)/t^2 + 2\dot h/t$ according to the plan. What does it mean if this is
negative?
*Hint:* The acceleration at the end is $a + bt$.

**4.** Satellites for television stand above the equator. Compare a launch from Kourou at 5.24
degrees north with one from Cape Canaveral at 28.58 degrees. What does the ground give in each case?
What would it cost to turn the plane of a low orbit from 28.58 degrees to zero?
*Hint:* A turn by the angle $\Delta i$ costs $2v\sin(\Delta i/2)$ (Volume 2, Chapter 12).

**5.** Let the glider climb directly to 300 and to 400 kilometers. Compare this with a climb to 200
kilometers and a Hohmann transfer from there. Which loss makes the difference?
*Hint:* `ch05_ascent.rs` calls `Climb::fly`; the plan has a field for the altitude.
