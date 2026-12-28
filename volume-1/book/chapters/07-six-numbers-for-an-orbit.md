# Chapter 7 · Six Numbers for an Orbit

Position and velocity are six numbers. They say everything about the flight of a ship, and they tell
a person nothing. Is this ship on a collision course with the ground? Will it pass over Berlin? One
second later all six numbers are different, and you know as much as before.

There are six other numbers that say the same and *stay*. Five of them describe an ellipse in space:
how large, how long, how it is tilted, which way it points. The sixth says where the ship was at a
certain moment. Pilots think in these numbers, the Orbit MFD shows them, and Orbiter's scenario
files are written in them. This chapter translates from one language into the other and back.

**In this chapter you will learn:**

- why orbits are ellipses, parabolas and hyperbolas, and nothing else
- how speed, distance and size are connected in a single equation
- how three angles place an orbit in space
- how to get from a state to the elements and back
- what goes wrong when an orbit is almost a circle, or almost flat

## Why an ellipse?

The last two chapters have used a third thing that never changes, without a proof. It is the vector

$$
\mathbf{e} = \frac{1}{\mu}\left[\left(v^2 - \frac{\mu}{r}\right)\mathbf{r} - (\mathbf{r}\cdot\mathbf{v})\thinspace \mathbf{v}\right].
$$

It looks as if somebody had made it up. In a way that is so: Laplace, Hamilton and others searched
for combinations of $\mathbf{r}$ and $\mathbf{v}$ that stay constant, and this one does. Exercise 4
proves it. What is it good for? Take its dot product with $\mathbf{r}$. The right side becomes
$\left(r^2v^2 - (\mathbf{r}\cdot\mathbf{v})^2\right)/\mu - r$, and the bracket is $h^2$, the squared
length of the cross product. So

$$
\mathbf{e}\cdot\mathbf{r} = \frac{h^2}{\mu} - r.
$$

The left side is also $e\thinspace r\cos\nu$, where $\nu$ is the angle between the two vectors. Solve for
$r$:

$$
r = \frac{p}{1 + e\cos\nu}, \qquad p = \frac{h^2}{\mu}.
$$

This is the shape of the orbit, all shapes of all orbits, found without solving a differential
equation. The distance is smallest at $\nu = 0$. So the constant vector $\mathbf{e}$ points at the
periapsis, $\nu$ is the true anomaly of Chapter 6, and the length $e$ is the **eccentricity**. What
the curve looks like depends on it:

![Orbits with the same periapsis. Below an eccentricity of 1 they are closed, above it they are not.](../images/ch07-conics.svg)

- For $e = 0$ the distance is always $p$: a circle.
- For $e < 1$ the denominator never reaches zero. The ship comes around, and the curve is an
  ellipse.
- For $e = 1$ the distance becomes infinite in the direction opposite to the periapsis: a parabola.
- For $e > 1$ it becomes infinite earlier. That is a hyperbola.

The Greeks knew these curves as the sections of a cone, 1800 years before anybody needed them.

![The parts of an ellipse. The planet is in one focus, not in the center.](../images/ch07-ellipse.svg)

The rest is geometry. The longest diameter of the ellipse is $2a$, from the periapsis at
$r_p = p/(1+e)$ to the apoapsis at $r_a = p/(1-e)$. Adding the two gives $2a = 2p/(1 - e^2)$, so

$$
p = a\thinspace (1 - e^2), \qquad r_p = a\thinspace (1 - e), \qquad r_a = a\thinspace (1 + e).
$$

The planet is not in the center but a distance $a e$ away from it, in a **focus**. The other focus
is empty. Nothing is there, and nothing ever happens there.

### The most useful equation

Chapter 5 found that the energy depends on the size only, $\varepsilon = -\mu/(2a)$. Write out the
energy and solve for the speed:

$$
v^2 = \mu\left(\frac{2}{r} - \frac{1}{a}\right).
$$

This is the **vis-viva equation**, Latin for "living force", an old name for energy. It answers most
questions of a pilot. How fast am I at the periapsis? How fast must I be there to reach the Moon?
Put in the $r$ where you are and the $a$ that you want, and the difference from your present speed
is the maneuver. Volume 2 consists largely of its consequences.

## The place in space

An ellipse on paper has two numbers, $a$ and $e$. To hang it up in space we need a reference plane,
a reference direction in it, and three angles. The plane is the ecliptic for planets, and often the
equator for ships. The direction is that of the vernal equinox, as in Chapter 2.

![The six elements. The orbit crosses the reference plane at the ascending node and is tilted by the inclination.](../images/ch07-elements.svg)

- The orbit crosses the reference plane in two points, the *nodes*. At the **ascending node** the
  ship goes upward. The angle from the equinox to it is the **longitude of the ascending node** $\Omega$.
- The **inclination** $i$ is the angle by which the orbit is tilted. A ship with $i = 0$ flies above
  the equator, with 90° over the poles, and above 90° against the turning of the Earth. It never
  gets farther north than its inclination.
- The **argument of periapsis** $\omega$ is the angle from the node to the lowest point, measured in
  the plane of the orbit.

With $a$, $e$, $\Omega$, $i$ and $\omega$ the curve is fixed. The sixth number is the place of the
ship on it at some moment, the **epoch**. The mean anomaly $M$ would do.

Orbiter, like most astronomers, uses two sums instead of the last two. The **longitude of the
periapsis** is $\varpi = \Omega + \omega$, and the **mean longitude** is $L = \varpi + M$. These are
strange angles, because their parts lie in different planes. What they are good for appears when an
orbit is almost a circle.

### Which way is the periapsis of a circle?

A circle has no lowest point. That sounds like a curiosity, but nearly all orbits of ships are
nearly circles, and then it becomes a practical problem. In the following table a ship is pushed
upward very softly, by one centimeter per second, on three orbits that are rounder and rounder:

```text
The same small push of 1 cm/s, on rounder and rounder orbits
         e          Δϖ         ΔM         ΔL
      1e-2    -0.0064°    0.0063°   -0.0001°
      1e-4    -0.6436°    0.6434°   -0.0001°
      1e-6   -34.3766°   34.3765°   -0.0001°
```

On the last orbit, the lowest and the highest point differ by 14 meters, and the push moves the
periapsis by 34 degrees. Nothing dramatic has happened: the point was hardly defined, and $\varpi$
jumps. $M$, which counts from there, jumps by the same amount to the other side. Their sum $L$ does
not notice. That is why it is the better number: **$L$ says where the ship is, even when nobody can
say where the periapsis is.** For the same reason $\varpi$ is better than $\omega$ when the
inclination is small and the node becomes uncertain.

At exactly zero there is no answer any more, and a program must not divide by it. Below an
eccentricity of $10^{-8}$ the original calls the orbit a circle and puts the periapsis at the node.
Below an inclination of $10^{-8}$ it puts the node at the equinox. We do the same, with the same limits,
because scenario files depend on them.

## From elements to a state

First the orbit gets two directions of its own, both of length 1: $\mathbf{P}$ points from the
planet to the periapsis, and $\mathbf{Q}$ is a quarter turn ahead of it, in the direction of flight.
In these axes the ellipse lies as on paper, and everything becomes simple:

$$
\mathbf{r} = r\thinspace (\cos\nu\enspace \mathbf{P} + \sin\nu\enspace \mathbf{Q}), \qquad
\mathbf{v} = \sqrt{\frac{\mu}{p}}\thinspace \left(-\sin\nu\enspace \mathbf{P} + (e + \cos\nu)\thinspace \mathbf{Q}\right).
$$

(The second formula is the derivative of the first one, tidied up with $h = r^2\dot\nu$.) How do we
get $\mathbf{P}$ and $\mathbf{Q}$ in space? Go to the node by the angle $\Omega$, tilt by $i$, and
go on by $\omega$. In the reference plane the direction to the node is $(\cos\Omega, 0, \sin\Omega)$
in Orbiter's axes, where $y$ is up. A quarter turn ahead of it, in the tilted plane, is
$(-\sin\Omega\cos i,\ \sin i,\ \cos\Omega\cos i)$. From these two, a turn by $\omega$ gives the
other two:

```rust
impl Orbit {
    /// The orbit with these elements around a body with the gravitational parameter `mu`.
    pub fn new(elements: Elements, mu: f64) -> Self {
        let Elements {
            semi_major_axis: a,
            eccentricity: e,
            inclination,
            node,
            periapsis,
            ..
        } = elements;
        let (sin_i, cos_i) = inclination.sin_cos();
        let (sin_node, cos_node) = node.sin_cos();
        let (sin_arg, cos_arg) = (periapsis - node).sin_cos();
        // Two directions in the plane of the orbit: to the node, and a quarter turn on.
        let to_node = DVec3::new(cos_node, 0.0, sin_node);
        let quarter = DVec3::new(-sin_node * cos_i, sin_i, cos_node * cos_i);
        Self {
            elements,
            mu,
            semi_latus_rectum: a * (1.0 - e * e),
            mean_motion: (mu / (a * a * a).abs()).sqrt(),
            toward_periapsis: to_node * cos_arg + quarter * sin_arg,
            ahead: quarter * cos_arg - to_node * sin_arg,
        }
    }
}
```

There are no matrices here, and no left or right hand. Two vectors that lie in the orbit are all
that is needed, and they are computed once per orbit, not in every frame.

```rust
impl Orbit {
    /// Where the ship is and how it moves, `time` seconds after the epoch.
    /// C++: `Elements::PosVel`.
    pub fn state_at(&self, time: f64) -> StateVector {
        self.state_at_true_anomaly(self.true_anomaly_at(time))
    }

    /// The state at an angle from the periapsis. C++: `Elements::PosVel_TA`.
    pub fn state_at_true_anomaly(&self, angle: f64) -> StateVector {
        let (sin, cos) = angle.sin_cos();
        let e = self.elements.eccentricity;
        let speed = (self.mu / self.semi_latus_rectum).sqrt();
        StateVector {
            position: (self.toward_periapsis * cos + self.ahead * sin)
                * self.radius(angle),
            velocity: (self.ahead * (e + cos) - self.toward_periapsis * sin) * speed,
        }
    }

    /// The angle from the periapsis `time` seconds after the epoch, by way of Kepler's
    /// equation. C++: `Elements::RelPos`.
    pub fn true_anomaly_at(&self, time: f64) -> f64 {
        let e = self.elements.eccentricity;
        let mean = self.mean_anomaly_at(time);
        if e < CIRCLE {
            mean
        } else {
            true_from_eccentric(eccentric_from_mean(mean, e, None), e)
        }
    }

    /// The mean anomaly `time` seconds after the epoch; between 0 and 2π if the orbit is
    /// closed.
    pub fn mean_anomaly_at(&self, time: f64) -> f64 {
        let Elements {
            periapsis,
            mean_longitude,
            ..
        } = self.elements;
        let mean = mean_longitude - periapsis + self.mean_motion * time;
        if self.is_closed() {
            mean.rem_euclid(TAU)
        } else {
            mean
        }
    }
}
```

`state_at` is the whole of Part II in one line: from the time to the mean anomaly, by Kepler's
equation to the true anomaly, and from there to a place in space.

## From a state to elements

The way back reads the numbers from the three constant quantities, one after the other:

1. The energy gives $a = -\mu/(2\varepsilon)$.
2. The length of $\mathbf{e}$ is the eccentricity.
3. The direction of $\mathbf{h}$ is at right angles to the orbit. Its angle to the pole is $i$.
4. The node lies in both planes, so it is at right angles to $\mathbf{h}$ and to the pole. It is
   $(-h_z, 0, h_x)$, made one unit long.
5. The angle from the node to $\mathbf{e}$ is $\omega$, and the angle from $\mathbf{e}$ to
   $\mathbf{r}$ is $\nu$.
6. From $\nu$ to $E$ to $M$, with the formulas of Chapter 6.

```rust
impl Orbit {
    /// The orbit on which a ship with this state is, with the present as its epoch.
    /// C++: `Elements::Calculate`.
    // DIVERGES: the original takes angles from arc cosines, which lose half of their
    // digits near 0 and 180 degrees. These are arc tangents.
    pub fn from_state(state: StateVector, mu: f64) -> Self {
        let StateVector { position, velocity } = state;
        let momentum = state.angular_momentum();
        let mut lowest = state.eccentricity(mu);
        let e = lowest.length();
        let a = -mu / (2.0 * state.energy(mu));

        // The node. An orbit in the reference plane has none: then the x axis stands in.
        let tilt = momentum.x.hypot(momentum.z);
        let inclination = tilt.atan2(momentum.y);
        let to_node = if (LEVEL..PI - LEVEL).contains(&inclination) {
            DVec3::new(-momentum.z, 0.0, momentum.x) / tilt
        } else {
            DVec3::X
        };
        // The periapsis. A circle has none: then the node stands in.
        if e <= CIRCLE {
            lowest = to_node;
        }
        // An angle in the plane of the orbit, from the direction `from` along the flight.
        let angle = |from: DVec3, to: DVec3| {
            let ahead = from.cross(momentum).normalize() * from.length();
            to.dot(ahead).atan2(to.dot(from)).rem_euclid(TAU)
        };
        let node = to_node.z.atan2(to_node.x).rem_euclid(TAU);
        let periapsis = (node + angle(to_node, lowest)).rem_euclid(TAU);
        let true_anomaly = angle(lowest, position);

        let mean = if e <= CIRCLE {
            true_anomaly
        } else if e < 1.0 {
            // The way by the true anomaly divides by a small number near the apoapsis.
            let sine = position.dot(velocity) / (mu * a).sqrt();
            sine.atan2(1.0 - position.length() / a) - sine
        } else {
            let signed = (true_anomaly + PI).rem_euclid(TAU) - PI;
            mean_from_eccentric(eccentric_from_true(signed, e), e)
        };
        let elements = Elements {
            semi_major_axis: a,
            eccentricity: e,
            inclination,
            node,
            periapsis,
            mean_longitude: periapsis + mean,
        };
        Self::new(elements, mu)
    }
}
```

The closure `angle` is the workhorse. An angle between two vectors is commonly computed with the arc
cosine of their dot product. But a cosine cannot tell left from right, so a second question is
needed, and near 0 and 180 degrees a cosine hardly changes. We build the direction that is a quarter
turn ahead, ask for *both* components, and let `atan2` do the rest. It knows all four quarters and
is exact everywhere.

## In Orbiter

The class `Elements` in `Element.cpp` does all this, and more: it stores the six elements, twenty
intermediate results, and the current position on the orbit, because the instruments ask for all of
them again and again. `Calculate` makes elements from a state, and `Update` moves on along the
orbit.

It takes its angles from arc cosines and then repairs the sign. This is what it costs:

```text
A small inclination, in degrees
       given         arc cosine        arc tangent
           1   1.00000000000026   1.00000000000000
        0.01   0.01000000001910   0.01000000000000
      0.0001   0.00009999727019   0.00010000000000
    0.000001   0.00000085377365   0.00000100000000
```

At an inclination of one ten-thousandth of a degree, four digits are right, and at a millionth, not
even the first one. You may say that nobody can fly so exactly. But ships that dock at the same
station do have orbits that differ by no more, and the instrument for aligning planes shows this
very angle. Our angles therefore differ from the original's in the last digits, everywhere, and
noticeably for small ones.

There is one more difference. For an orbit exactly in the reference plane, but *backward*, $i$ is
180 degrees. The original has only a rule for zero, divides by the length of a node which does not
exist, and all angles become "not a number". Ours treats both cases alike.

## In Rust

```rust
/// The six numbers, in the order and with the meaning of a scenario file.
///
/// All angles are in radians. The reference plane is that of the x and z axes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elements {
    /// The semi-major axis a, in meters; negative for an open orbit.
    pub semi_major_axis: f64,
    /// The eccentricity e.
    pub eccentricity: f64,
    /// The inclination i.
    pub inclination: f64,
    /// The longitude of the ascending node, Ω. C++: `theta`.
    pub node: f64,
    /// The longitude of the periapsis, ϖ = Ω + ω. C++: `omegab`.
    pub periapsis: f64,
    /// The mean longitude at the epoch, L = ϖ + M.
    pub mean_longitude: f64,
}
```

```rust
/// An orbit around a body with a known pull, ready to be asked for places and times.
///
/// Times are in seconds since the epoch of the elements. C++: `Elements` after `Setup`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    /// The six numbers.
    pub elements: Elements,
    /// The gravitational parameter, in m³/s².
    pub mu: f64,
    /// The distance at a right angle to the periapsis, in meters: p = h²/μ.
    pub semi_latus_rectum: f64,
    /// The rate of the mean anomaly n, in radians per second.
    pub mean_motion: f64,
    /// The direction from the center to the periapsis.
    toward_periapsis: DVec3,
    /// The direction of flight at the periapsis.
    ahead: DVec3,
}
```

`Elements` is what stands in a file. `Orbit` is what you can ask. It holds what every question
needs, and nothing that changes with time: the position is a *result* of `state_at(time)`, not a
field. In the original, somebody has to call `Update` before the other methods tell the truth. Here
there is no such moment.

Should there be an `enum` with an ellipse and a hyperbola? We tried it, and it was longer without
being safer, because most formulas are the same for both if $a$ is negative for the hyperbola, as in
the original. The differences sit where a question has no answer. An open orbit has no apoapsis and
no period, and the types say so:

```rust
impl Orbit {
    /// Whether the ship comes back.
    pub fn is_closed(&self) -> bool {
        self.elements.eccentricity < 1.0
    }

    /// The distance from the center at an angle from the periapsis. C++: `Rdist`.
    pub fn radius(&self, true_anomaly: f64) -> f64 {
        self.semi_latus_rectum / (1.0 + self.elements.eccentricity * true_anomaly.cos())
    }

    /// The speed at a distance from the center, by the vis-viva equation. C++: `Vmag`.
    pub fn speed(&self, radius: f64) -> f64 {
        (self.mu * (2.0 / radius - 1.0 / self.elements.semi_major_axis)).sqrt()
    }

    /// The smallest distance from the center. C++: `PeDist`.
    pub fn periapsis_distance(&self) -> f64 {
        self.elements.semi_major_axis * (1.0 - self.elements.eccentricity)
    }

    /// The largest distance from the center, if there is one. C++: `ApDist`.
    pub fn apoapsis_distance(&self) -> Option<f64> {
        let Elements {
            semi_major_axis,
            eccentricity,
            ..
        } = self.elements;
        self.is_closed()
            .then_some(semi_major_axis * (1.0 + eccentricity))
    }

    /// The time for a revolution, if there is one. C++: `OrbitT`.
    pub fn period(&self) -> Option<f64> {
        self.is_closed().then_some(TAU / self.mean_motion)
    }

    /// The seconds from `time` to the next passage of the periapsis; negative if an open
    /// orbit has passed it. C++: `PeT`.
    pub fn time_to_periapsis(&self, time: f64) -> f64 {
        self.period().unwrap_or(0.0) - self.mean_anomaly_at(time) / self.mean_motion
    }

    /// The seconds from `time` to the next passage of the apoapsis. C++: `ApT`.
    pub fn time_to_apoapsis(&self, time: f64) -> Option<f64> {
        let period = self.period()?;
        Some((self.time_to_periapsis(time) - period / 2.0).rem_euclid(period))
    }
}
```

The original returns the number that comes out of the formula, or whatever was in the field before.
`Option` forces the caller to think about it. The Orbit MFD will have to decide what to show, which
is right, because the pilot needs to know.

## At work

```sh
cargo run -p volume-1 --example ch07_elements
```

The program begins with an orbit like that of the ISS:

```rust
/// An orbit like that of the ISS, in the frame of the equator.
fn station() -> Elements {
    Elements {
        semi_major_axis: 6_795e3,
        eccentricity: 0.000_5,
        inclination: 51.64_f64.to_radians(),
        node: 120_f64.to_radians(),
        periapsis: 200_f64.to_radians(),
        mean_longitude: 230_f64.to_radians(),
    }
}
```

It computes the state, and then the elements from the state:

```text
position   [-2266551.426, 5003736.455, -3994673.880] m
velocity   [5009.267923, -2056.357446, -5421.281223] m/s
                      elements             from the state      difference
  a, km      6795.000000000000          6795.000000000000             0e0
  e             0.000500000000             0.000500000000           9e-17
  i            51.640000000000            51.640000000000             0e0
  Ω           120.000000000000           120.000000000000             0e0
  ϖ           200.000000000000           200.000000000011           1e-11
  L           230.000000000000           230.000000000008           8e-12
```

All of them come back. The periapsis is the least exact, and by now you know why: the orbit is
almost a circle.

Then it plays pilot. What does a push of one meter per second do, about the speed of a slow walk?

```text
After a push of 1 m/s     Δa, km    lowest, km   highest, km         Δi
  forward                  1.776         0.159         3.393   0.00000°
  up                       0.001        -0.519         0.521   0.00000°
  sideways                 0.000         0.000         0.000  -0.00256°
```

*Forward*, it makes the orbit larger. But the ship does not climb here. It is the *opposite side*
that rises, by three and a half kilometers. *Upward*, the size stays the same. One side sinks by
half a kilometer and the other one rises, a quarter of an orbit away. *Sideways*, the plane turns by
a few thousandths of a degree around the line from the planet to the ship.

![Two pushes, much stronger than in the table. Forward, the opposite side rises. Upward, the orbit moves sideways and hardly grows.](../images/ch07-pushes.svg)

This is most of the art of flying in orbit, in three lines. It has two lessons. Pushes act somewhere
else than where you give them. And sideways is expensive: to turn the plane by one degree takes 134
meters per second.

## How we know

- **Golden vectors.** `Elements::PosVel` of the original gives position and velocity for six orbits,
  an open one among them, at five moments each. We agree with them to 13 digits.
  `Elements::Calculate` gives the elements for eight random states. All agree to better than
  $5 \cdot 10^{-14}$.
- **There and back.** 168 orbits with all special cases, circles, flat ones, tilted, backward and
  open, go from elements to a state and to elements and to a state again, and the ship must be in
  the same place.
- **Two formulas, one speed.** The length of $\mathbf{v}$ must agree with the vis-viva equation at
  every point.

The second test found the backward orbits. It is hard to think of testing them, and easy to write a
loop over a list of inclinations that contains π.

## What it leaves out

Elements are constant for two bodies alone. For a real ship they are a snapshot, the ellipse on
which it *would* fly from now on if everything but the planet disappeared. Astronomers say
*osculating* elements, from the Latin for "kissing": the ellipse touches the real path in one point.
Around a round planet the snapshot stays valid for a long time. Around the real Earth, the node of
the ISS moves by five degrees per day (Chapter 15). You can see it live in the Orbit MFD.

## Summary

- The vector $\mathbf{e}$ is constant, points to the periapsis, and leads to $r = p/(1 + e\cos\nu)$.
  Every orbit is a conic section with the planet in a focus.
- Vis-viva: $v^2 = \mu\thinspace (2/r - 1/a)$.
- Three angles hang the orbit in space: the node $\Omega$, the inclination $i$, and the argument of
  periapsis $\omega$.
- Scenario files have $a$, $e$, $i$, $\Omega$, $\varpi = \Omega + \omega$ and $L = \varpi + M$. The
  sums stay meaningful for orbits that are almost circles.
- From a state to elements: energy, angular momentum and eccentricity vector, then `atan2` for every
  angle.
- A push changes the orbit everywhere except in the place where it is given.

## Exercises

1. Russian *Molniya* satellites serve the far north, where geostationary ones are too close to the
   horizon. Their period is half a turn of the Earth, their lowest altitude about 500 kilometers,
   and the periapsis is the southernmost point of the orbit. Compute $a$, $e$ and the highest
   altitude. For how many of the twelve hours is such a satellite north of the equator? *Hint:* it
   crosses the equator at $\nu = \pm 90°$; Chapter 6, Exercise 2.
2. Show that the speeds at the periapsis and the apoapsis are in the inverse ratio of the distances.
   How much faster is Halley's comet near the Sun than at its farthest point? *Hint:* at both points
   $\mathbf{v}$ is at a right angle to $\mathbf{r}$.
3. In Orbiter's axes a ship is at $(7000, 0, 0)$ kilometers and flies with $(0, 0, 8)$ kilometers
   per second around the Earth, $\mu = 3.986 \cdot 10^{14}$. Find all six elements with a pocket
   calculator. *Hint:* it is at the periapsis. Why?
4. Prove that $\mathbf{e}$ is constant. *Hint:* differentiate the product in the form
   $\mu\thinspace \mathbf{e} = v^2\thinspace \mathbf{r} - (\mathbf{r}\cdot\mathbf{v})\thinspace \mathbf{v} - \mu\thinspace \mathbf{r}/r$.
   Use $\mathbf{a} = -\mu\thinspace \mathbf{r}/r^3$ and $\dot r = \mathbf{r}\cdot\mathbf{v}/r$.
5. In a scenario, an orbit is written as `ELEMENTS a e i Ω ϖ L MJD`, with meters and degrees
   (Appendix F). Write a type with elements and an epoch whose `Display` gives this line. *Hint:*
   destructure `Elements`, and convert the four angles with one `map`.
