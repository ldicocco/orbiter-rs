# Appendix J · Answers to the Exercises

> [!NOTE]
> **Sketch.** Chapters 1 to 15 are written so far, and this appendix has their answers. The others
> will come with their chapters.

## Chapter 1

**1.** At the surface $v = \sqrt{gR} = \sqrt{1.62 \cdot 1\thinspace 738\thinspace 000} \approx 1680$ m/s. The
circumference is 10,920 kilometers, so a revolution takes 6500 seconds or 108 minutes. The Moon is
much smaller than the Earth, but its gravity is weaker in about the same proportion, and a low orbit
takes nearly as long. For a homogeneous ball, the period of the lowest orbit depends *only* on the
density.

**2.** The orbit is not a perfect circle: the simulated altitude swings around 400 kilometers.

```text
Exercise 2: altitudes during one revolution
  step   10 s: 362.071 to 438.798 km
  step    1 s: 396.168 to 403.841 km
  step  0.1 s: 399.616 to 400.384 km
Exercise 3: position first, step 1 s
  highest after  1 revolutions: 496 km
  highest after  2 revolutions: 591 km
  highest after 10 revolutions: 1333 km
Exercise 1: 1680 m/s, 108.4 min
```

The swing gets ten times smaller when the step gets ten times shorter. So the method has order 1,
like Euler's, although it behaves so much better in the long run.

**3.** With the old velocity moving the ball, every revolution ends about 95 kilometers higher than
it began. The energy grows without an engine. The numbers are in the output above.

**4.** From $v = 2\pi r / T$ and $v^2 = \mu/r$,

$$
T^2 = \frac{4\pi^2}{\mu}\thinspace r^3.
$$

Johannes Kepler found this in 1618 for the planets, without knowing why. The constant is the same
for everything that goes around the same body.

**5.** For our program it does not matter, because its Earth does not turn. A real rocket that flies
east gets the 465 m/s of the ground at the equator for free, about 6 percent of the orbital speed.
That is why launch sites are close to the equator and most rockets start toward the east.

## Chapter 2

**1.** In the horizon $x$ points east, $y$ up and $z$ north. So south is $(0, 0, -1)$ and up is
$(0, 1, 0)$. The formula gives

$$
\text{south} \times \text{up} = \bigl(0 \cdot 0 - (-1) \cdot 1,\enspace  0,\enspace  0\bigr) = (1, 0, 0),
$$

which is east. With the same formula, the first axis times the second gives the third, as in the
horizon itself. The frame of a base is left-handed like all others. It is the horizon, turned by 90
degrees about the vertical.

**2.** The parallel at 60° has half the radius of the Earth, and the way along it is a quarter of
its circumference:

```text
along the parallel: 5004 km
the shortest way:   4605 km, beginning toward 49°
in the original:    10008 km toward 90°
```

The shortest way begins toward the northeast, passes closer to the pole, and is 400 kilometers
shorter. That is why flights from Europe to North America cross Greenland. The original takes the
difference of the longitudes for the angle, without the factor $\cos 60° = 0.5$, and so finds twice
the way along the parallel.

**3.** `turn(DVec3::Y * -90°) * turn(DVec3::X * 30°)`, with the angles in radians. The heading comes
first because it is the outer turn: it happens in the horizon, and the pitch happens in the frame
that has the heading already. Its sign is negative, since a positive turn about $y$ takes the nose
to the left. The positive pitch lifts the nose.

```text
heading * pitch: nose [0.87, 0.50, 0.00], right wing [0.00, 0.00, -1.00]
pitch * heading: nose [1.00, 0.00, 0.00], right wing [0.00, -0.50, -0.87]
```

The numbers are east, up and north. In the right order the nose points east and 30 degrees up, and
the right wing south. In the wrong order the ship flies level toward the east, and its right wing
hangs down by 30 degrees. The climb has become a bank.

**4.** At a distance $\varepsilon$ from the pole, as an angle, the sine of the latitude is
$1 - \varepsilon^2/2$. One meter is $\varepsilon = 1.6 \cdot 10^{-7}$, and what is missing to 1 is
$1.2 \cdot 10^{-14}$, about a hundred steps of an `f64`. For a tenth of a meter it is a hundred
times less, about one step, and nothing is left of it:

```text
 truth           asin          atan2
 100 m    100.00002 m    100.00000 m
  10 m     10.00027 m     10.00000 m
   1 m      1.00021 m      1.00000 m
 0.1 m      0.00000 m      0.10000 m
0.01 m      0.00000 m      0.01000 m
```

The arc tangent divides two numbers of which one is small and keeps all its digits. For a map ten
centimeters do not matter. For a program that divides by the distance from the pole, zero does.

**5.** The new mirror leaves turns about the $x$ axis alone, since such a turn happens in the plane
of $y$ and $z$, which the mirror does not touch. Turns about $y$ and $z$ change their direction. So
$(x, y, z, w)$ becomes $(x, -y, -z, w)$. The picture would still be right as long as the camera and
everything it sees go through the same mirror. Only one thing would be inconvenient: a camera in
Bevy looks along $-z$ and a ship in Orbiter flies along $+z$. With our mirror these two directions
agree, and with the new one every camera would need another half turn.

**6.** The type parameters hold no data, so `PhantomData` tells the compiler that this is on
purpose:

```rust
/// A point that remembers in which frame its coordinates are.
struct Point<F> {
    coordinates: DVec3,
    frame: PhantomData<F>,
}

impl<F> Point<F> {
    fn new(coordinates: DVec3) -> Self {
        Self {
            coordinates,
            frame: PhantomData,
        }
    }
}

/// The way between two frames: `Parent` is outside, `Child` inside.
struct Way<Parent, Child> {
    frame: Frame,
    ends: PhantomData<(Parent, Child)>,
}

impl<Parent, Child> Way<Parent, Child> {
    fn new(frame: Frame) -> Self {
        Self {
            frame,
            ends: PhantomData,
        }
    }

    fn inward(&self, point: &Point<Parent>) -> Point<Child> {
        Point::new(self.frame.point_from_parent(point.coordinates))
    }
}

impl<A, B, C> Mul<Way<B, C>> for Way<A, B> {
    type Output = Way<A, C>;

    fn mul(self, inner: Way<B, C>) -> Way<A, C> {
        Way::new(self.frame * inner.frame)
    }
}
```

The multiplication accepts only two ways that share the frame in the middle, `B`. It is used like
this:

```rust
struct Planet;
struct Horizon;
struct Ship;

let below = Place {
    longitude: 0.0,
    latitude: 0.0,
    radius: radius + 400e3,
};
let horizon = Way::<Planet, Horizon>::new(below.horizon());
let ship = Way::<Horizon, Ship>::new(Frame {
    origin: DVec3::ZERO,
    rotation: turn(DVec3::Y * -FRAC_PI_2),
});
let pole = Point::<Planet>::new(DVec3::Y * radius);
// `ship.inward(&pole)` does not compile: expected `Horizon`, found `Planet`.
let seen: Point<Ship> = (horizon * ship).inward(&pole);
```

A ship that flies east over the equator has the north pole on its left, far below, and neither ahead
nor behind:

```text
right, up, forward: [-6371, -6771, 0] km
```

## Chapter 3

**1.** 40422 = 7 · 5774 + 4. Four days after a Wednesday it is Sunday, and 20 July 1969 was one. For
your birthday, take its MJD from `Date::mjd` or count from a day that you know.

**2.** The neighbors of a number between 32,768 and 65,536 are $2^{-37}$ away, and from 65,536 on it
is $2^{-36}$. As days:

```text
Thu Aug 05 00:00:00 1948: 0.63 µs
Sat Jan 01 12:00:00 2000: 0.63 µs
Thu Apr 22 00:00:00 2038: 0.63 µs
Fri Apr 23 00:00:00 2038: 1.26 µs
the same day in seconds since 1970: 0.24 µs
```

So the grain doubles on 23 April 2038. Seconds since 1970 are finer by a factor of about three. It
is not a matter of the unit alone: a date that counts from 1970 instead of 1858 is a smaller number,
and smaller numbers have finer steps.

**3.** A revolution takes 5545 seconds, and a step takes the warp divided by 60:

```text
warp      1:  332692.0
warp     10:   33269.2
warp    100:    3326.9
warp   1000:     332.7
warp  10000:      33.3
warp 100000:       3.3
```

A warp of 1000 still gives 333 steps per revolution. At 10,000 there are 33.

**4.** The warp is $W(t) = 10^{t/\tau}$, and it reaches 1000 at $t = 3\tau$. The time of the
simulation is the area under this curve:

$$
\int_0^{3\tau} 10^{t/\tau}\thinspace dt = \frac{\tau}{\ln 10}\thinspace (1000 - 1) = 216.9 \text{ s}.
$$

```text
the integral:     216.9
  60 frames/s:    225.4
 600 frames/s:    217.8
6000 frames/s:    217.0
```

`begin_step` first raises the warp and then uses it for the whole step. Every step has the warp of
its end, which is larger than the average, so the sum is too large by 4 percent. With shorter frames
the difference shrinks in proportion. It does not disturb anybody, since the clock is right by
definition. The same mistake in the position of a ship would be one, and then it has a name: Chapter
8 is about it.

**5.** The three ways to fail become an `enum`, and `?` turns the error of `parse` into it:

```rust
/// Why a text is not a date.
#[derive(Debug, PartialEq)]
enum DateError {
    /// Not six parts.
    Parts(usize),
    /// A part that is not a number.
    Number(ParseIntError),
    /// No such day or time.
    Range,
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parts(count) => write!(f, "expected 6 numbers, found {count}"),
            Self::Number(error) => write!(f, "{error}"),
            Self::Range => write!(f, "there is no such date"),
        }
    }
}

impl std::error::Error for DateError {}

impl From<ParseIntError> for DateError {
    fn from(error: ParseIntError) -> Self {
        Self::Number(error)
    }
}

/// `Date` belongs to another crate, and so does `FromStr`: a type of our own is needed.
struct Written(Date);

impl FromStr for Written {
    type Err = DateError;

    fn from_str(text: &str) -> Result<Self, DateError> {
        let parts = text
            .split(['-', ' ', ':'])
            .map(str::parse)
            .collect::<Result<Vec<i32>, _>>()?;
        let &[year, month, day, hour, minute, second] = parts.as_slice() else {
            return Err(DateError::Parts(parts.len()));
        };
        let date = Date::new(year, month, day).at(hour, minute, second);
        // A date that does not exist comes back from its MJD as another one.
        if (1..=12).contains(&month) && Date::from_mjd(date.mjd()) == date {
            Ok(Self(date))
        } else {
            Err(DateError::Range)
        }
    }
}
```

```text
2026-12-28 18:00:00   is Mon Dec 28 18:00:00 2026
2027-02-29 12:00:00   is not a date: there is no such date
1582-10-10 00:00:00   is not a date: there is no such date
2016-12-31 23:59:60   is not a date: there is no such date
2026-12-28            is not a date: expected 6 numbers, found 3
2026-Dec-28 18:00:00  is not a date: invalid digit found in string
```

The fourth text is unfair. 31 December 2016 did have a second 23:59:60, the last leap second. An MJD
has no place for it, because it divides every day into 86,400 parts. So the program is wrong, and
since there will be no more leap seconds, it will not become more wrong.

## Chapter 4

**1.** Nine.

```text
Exercise 1: of all f32 between 1000 and 1024
  with 7 digits 24000 of 393216 survive
  with 8 digits 240000 of 393216 survive
  with 9 digits 393216 of 393216 survive
```

Just above 1000, the neighbors of an `f32` are $6 \cdot 10^{-5}$ away. With eight digits the decimal
numbers are $10^{-4}$ apart, so some of them have to stand for two `f32`.

**2.** The first column is the formula as it stands, the second one is $2\thinspace (\sin(x/2)/x)^2$:

```text
Exercise 2: (1 - cos x) / x²
  x = 1e-1: 0.4995834721974178  0.4995834721974234
  x = 1e-2: 0.4999958333473664  0.4999958333472221
  x = 1e-4: 0.4999999969612645  0.4999999995833334
  x = 1e-6: 0.5000444502911705  0.4999999999999583
  x = 1e-8: 0.0000000000000000  0.5000000000000000
```

At $x = 10^{-8}$ the cosine is $1 - 5 \cdot 10^{-17}$, and the nearest `f64` is 1. The difference is
0, and nothing that comes afterward can repair it. The second formula subtracts nothing.

**3.** At 52.5 degrees the original gives 10,008 kilometers, and the shortest way has 5670:

```text
Exercise 3: 90 degrees of longitude, in kilometers
  at    0°: shortest  10008, along the parallel  10008, original 10008
  at   30°: shortest   8398, along the parallel   8667, original 10008
  at 52.5°: shortest   5670, along the parallel   6092, original 10008
  at   89°: shortest    157, along the parallel    175, original 10008
```

The way along the parallel is longer than that, except on the equator, which is a great circle
itself. That is why flights from Europe to America pass over Greenland.

**4.** The type has two fields, and `Sum` is a fold:

```rust
/// A sum that remembers what rounding took away.
#[derive(Clone, Copy, Debug, Default)]
struct Kahan {
    sum: f64,
    lost: f64,
}

impl Sum<f64> for Kahan {
    fn sum<I: Iterator<Item = f64>>(numbers: I) -> Self {
        numbers.fold(Self::default(), |Self { sum, lost }, number| {
            let number = number - lost;
            let next = sum + number;
            Self {
                sum: next,
                lost: (next - sum) - number,
            }
        })
    }
}
```

```text
Exercise 4: a million times 0.7
  f64:   699999.9999944658
  Kahan: 700000.0000000000
```

An optimizer that believed that `(next - sum) - number` is zero would destroy it. Rust's compiler
never does this; some C++ compilers do, when they are told to make mathematics "fast".

**5.** Three of many: (a) A function that ignores the radius of the target, or divides by it once
too often, passes the test, because all radii are 1. (b) An angle that is wrong only very close to
the target, as with the arc cosine of the original, passes, because all places are far apart. (c) A
function that panics or returns NaN for two equal places passes, because no case has them. The unit
tests beside this one cover all three, and every one of them exists because somebody asked this
question.

## Chapter 5

**1.** A jump of half a meter starts with $\sqrt{2 g h} = 3.13$ m/s. For the same density $\rho$,
the mass grows like $R^3$, so $v = \sqrt{2GM/R}$ grows like $R$:

```text
Exercise 1: a jump of half a meter begins with 3.13 m/s
  escape from the Moon: 2375 m/s
  a moon of the same density for 3.13 m/s: radius 2293 m
```

A mountain of rock with a diameter of less than five kilometers. There are many asteroids of this
size, and nobody should jump there without a rope.

**2.** The energy is $(v^2 - v _\text{esc}^2)/2$, and far away it is $v _\infty^2/2$. So the *squares*
are subtracted, not the speeds:

```text
Exercise 2: from 400 km to infinity
   1 % more than 10851 m/s: 1538 m/s are left
   2 % more than 10851 m/s: 2181 m/s are left
  10 % more than 10851 m/s: 4972 m/s are left
```

One percent more, 109 m/s, becomes 1538 m/s. This is why probes to other planets start their engines
close to the Earth. In Volume 2 it is called the Oberth effect.

**3.** From $v^2/2 - \mu/R = -\mu/r$ follows $r = -\mu/\varepsilon$:

```text
Exercise 3: straight up from the ground
   1 km/s:     51 km, and with constant gravity    51 km
   5 km/s:   1591 km, and with constant gravity  1273 km
  10 km/s:  25353 km, and with constant gravity  5092 km
```

At 1 kilometer per second, nobody would notice that gravity gets weaker. At 10 the ball flies five
times as high as with constant gravity. At 11.2 it does not come back.

**4.**

```text
Exercise 4: the center of mass of the Sun and Jupiter
  742291 km from the Sun's center; its radius is 696000 km
```

The point is just outside the Sun. In twelve years, one revolution of Jupiter, the Sun moves around
it on a circle that is a little larger than itself. The star approaches and recedes with 12 m/s, and
its light changes color by very little. The first planet of another sunlike star was found in this
way in 1995.

**5.** Put the two formulas into the product:

$$
\mathbf{r}' \times \mathbf{v}' = (\mathbf{r} + \mathbf{v}'\Delta t) \times \mathbf{v}' = \mathbf{r} \times \mathbf{v}' = \mathbf{r} \times (\mathbf{v} + \mathbf{a}\thinspace \Delta t) = \mathbf{r} \times \mathbf{v}.
$$

Twice a product of parallel vectors disappears, the first time $\mathbf{v}' \times \mathbf{v}'$ and
the second time $\mathbf{r} \times \mathbf{a}$. With the lines exchanged, the position moves with
the old velocity and the velocity changes with the old acceleration, both at once. Then the product
$\mathbf{v}\thinspace \Delta t \times \mathbf{a}\thinspace \Delta t$ is left over, and it does not vanish.

## Chapter 6

**1.** From $T = 2\pi\sqrt{a^3/\mu}$ follows $a = \sqrt[3]{\mu\thinspace (T/2\pi)^2}$, with $T$ = 86,164
seconds:

```text
Exercise 1: one revolution per turn of the Earth
  42164 km from the center, 35793 km above the ground
```

After 24 hours the Earth has turned by 361 degrees, because it has moved on around the Sun (Chapter
13). A satellite with a period of 24 hours would drift to the west by one degree per day.

**2.** $\nu = 90°$ gives $E$, $E$ gives $M$, and $M/\pi$ is the share of half a year:

```text
Exercise 2: the year, cut at a right angle to the periapsis
  the near half 178.7 days, the far half 186.5 days
```

The near half is around the beginning of January. So the northern half of the Earth has the shorter
winter, by several days, and the southern half the shorter summer.

**3.** 49 times. Every look gives one binary digit, and $\log_2(\pi/10^{-14})$ is 48.2:

```text
Exercise 3: M = 1, e = 0.5
  bisection: 1.49870113351785 after 49 looks
  Newton:    1.49870113351785
```

Newton's method needs five steps for the same. But bisection cannot fail, and it needs no
derivative. Many libraries combine the two.

**4.**

```rust
/// The number of steps from a first guess to the solution, or `None` after 50.
fn steps_from(first: f64, mean: f64, e: f64) -> Option<usize> {
    let guesses = std::iter::successors(Some(first), |&guess| {
        let missing = mean - mean_from_eccentric(guess, e);
        Some(guess + missing / (1.0 - e * guess.cos()))
    });
    guesses
        .take(50)
        .position(|guess| (mean - mean_from_eccentric(guess, e)).abs() < 1e-14)
}
```

The first number is the largest count of steps, and the second one says how often there was no
solution after 50:

```text
Exercise 4: the most steps for any M, and how often there is no end
      e      from M        from π     from M + e sin M
    0.1       3 / 0         4 / 0         3 / 0  
    0.5       5 / 0         6 / 0         4 / 0  
    0.9       7 / 0         8 / 0         6 / 0  
   0.99      48 / 15       10 / 0         9 / 0  
```

$E = \pi$ never fails. There the curve of Kepler's equation is steepest, and coming from there,
Newton's method always approaches from the same side. $M + e\sin M$ is what one gets from putting
$E = M$ into the sine. It is even better, and costs one sine.

**5.**

```text
Exercise 5: the true anomaly for e = 1.5
  E = 1e-1: arc cosine 2.2249817213e-1, arc tangent 2.2249817213e-1
  E = 1e-4: arc cosine 2.2360679605e-4, arc tangent 2.2360679663e-4
  E = 1e-7: arc cosine 2.2500259981e-7, arc tangent 2.2360679775e-7
  E = 1e-8: arc cosine 0.0000000000e0, arc tangent 2.2360679775e-8
  E = 1e-9: arc cosine 0.0000000000e0, arc tangent 2.2360679775e-9
```

Near the periapsis $\cos\nu$ is almost 1, and the difference from 1, which contains the angle, has
only a few digits left. At $E = 10^{-8}$ it has none, and the ship seems to stand at the periapsis.
The arc tangent is exact at all sizes.

## Chapter 7

**1.**

```text
Exercise 1: a = 26562 km, e = 0.7413
  highest altitude 39882 km, 11.1 of 12.0 hours in the north
```

From $T$ follows $a$ by the third law, and $e = 1 - r_p/a$. The satellite rushes through the south
in less than an hour, and hangs high above the north for the rest. With a period of half a turn of
the Earth it appears over the same two places every day. Three of them are enough to have one in the
sky all the time.

**2.** At both points $\mathbf{r}$ and $\mathbf{v}$ are at a right angle, so $h = r v$. Since $h$ is
the same, $r_p v_p = r_a v_a$. For the comet:

```text
Exercise 2: Halley's comet
  distances 59.9 : 1, speeds 59.9 : 1
```

**3.** The velocity is at a right angle to the position, so this is the periapsis or the apoapsis.
For a circle at this distance $\sqrt{\mu/r}$ = 7.55 km/s would be enough. The ship is faster, so it
will climb, and this is the lowest point. The energy is
$\varepsilon = 32 \cdot 10^6 - 56.94 \cdot 10^6 = -24.94 \cdot 10^6$, thus $a = 7990$ km and
$e = 1 - 7000/7990 = 0.124$. Everything lies in the plane of $x$ and $z$, and
$\mathbf{h} = \mathbf{v} \times \mathbf{r}$ points upward, so $i = 0$. Without a node, $\Omega = 0$
by convention. The periapsis is on the $x$ axis, thus $\varpi = 0$, and the ship is there right now,
thus $L = 0$.

```text
Exercise 3: Elements {
    semi_major_axis: 7990263.459335624,
    eccentricity: 0.12393376818866039,
    inclination: 0.0,
    node: 0.0,
    periapsis: 0.0,
    mean_longitude: 0.0,
}
```

**4.** Differentiate the three terms. The first gives
$2(\mathbf{v}\cdot\mathbf{a})\thinspace \mathbf{r} + v^2\thinspace \mathbf{v}$. The second gives
$-(v^2 + \mathbf{r}\cdot\mathbf{a})\thinspace \mathbf{v} - (\mathbf{r}\cdot\mathbf{v})\thinspace \mathbf{a}$, and the
third $-\mu\thinspace \mathbf{v}/r + \mu\thinspace \dot r\thinspace \mathbf{r}/r^2$. The terms with $v^2\thinspace \mathbf{v}$ cancel.
Now put in $\mathbf{a} = -\mu\thinspace \mathbf{r}/r^3$. With $w = \mathbf{r}\cdot\mathbf{v}$, the terms
along $\mathbf{r}$ have the factors $-2\mu w/r^3$, $\mu w/r^3$ and $\mu w/r^3$, and their sum is
zero. Along $\mathbf{v}$ there are $\mu/r$ and $-\mu/r$. Nothing is left.

**5.**

```rust
/// The elements as a line of a scenario: lengths in meters, angles in degrees.
struct ScenarioLine {
    elements: Elements,
    epoch: f64,
}

impl fmt::Display for ScenarioLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Elements {
            semi_major_axis,
            eccentricity,
            inclination,
            node,
            periapsis,
            mean_longitude,
        } = self.elements;
        let [i, node, periapsis, longitude] =
            [inclination, node, periapsis, mean_longitude].map(f64::to_degrees);
        write!(
            f,
            "ELEMENTS {semi_major_axis:.1} {eccentricity:.5} {i:.5} {node:.5} \
             {periapsis:.5} {longitude:.5} {:.8}",
            self.epoch
        )
    }
}
```

```text
ELEMENTS 6795000.0 0.00050 51.64000 120.00000 200.00000 230.00000 51544.50000000
```

## Chapter 8

**1.** Three times the step gives $3^4 = 81$ times the error, 1.4 meters, and six times the step
gives $6^4 = 1296$ times, 22 meters. The table has 1.6 and 29.5. The larger the step, the more the
terms of higher order join in.

**2.** A half step with the first rate and another half with the second one is the same as a whole
step with their mean:

```rust
/// Heun's method: the mean of the rates at the beginning and at Euler's end.
fn heun<S: Motion>(state: S, step: f64, rate: impl Fn(f64, S) -> S::Rate) -> S {
    let first = rate(0.0, state);
    let second = rate(step, state.moved(first, step));
    state.moved(first, step / 2.0).moved(second, step / 2.0)
}
```

```text
Exercise 2: Heun's method with 1000, 2000 and 4000 steps
  errors 2264 m, 563 m, 140 m
  order 2.00
```

**3.** A step of about 0.2 seconds, with an error of half a micrometer:

```text
Exercise 3: RK4, one revolution
   5.5449 s:  1574.218 µm
   1.8483 s:    18.646 µm
   0.5545 s:     1.116 µm
   0.1848 s:     0.553 µm
   0.0554 s:     2.800 µm
   0.0055 s:     3.199 µm
```

With a million steps the result is worse than with thirty thousand, and it takes thirty times as
long.

**4.** A type with one number and a trait with one line:

```rust
/// The temperature of a cup of tea above that of the room.
#[derive(Clone, Copy)]
struct Tea(f64);

impl Motion for Tea {
    type Rate = f64;

    fn moved(self, rate: f64, time: f64) -> Self {
        Self(self.0 + rate * time)
    }
}
```

```text
Exercise 4: tea, 70 degrees too warm, after ten minutes
  exact  25.751561
  Heun, 1 steps: 35.000000, error 9.2e0
  Heun, 2 steps: 27.343750, error 1.6e0
  Heun, 4 steps: 26.077032, error 3.3e-1
  Heun, 8 steps: 25.825327, error 7.4e-2
```

A single step makes the tea stop at half of its warmth. With every halving of the step the error
becomes about four times smaller, and Heun's method did not have to know what tea is.

**5.** The two halves have an error of $2 \cdot E/2^5 = E/16$ together. The difference between the
two results is $E - E/16 = \frac{15}{16}E$, so $E$ is 16/15 of it.

```rust
/// One step of RK4, and an estimate of its error: the same way in two halves.
fn careful_step(
    state: StateVector,
    step: f64,
    rate: &impl Fn(f64, StateVector) -> Rate,
) -> (StateVector, f64) {
    let whole = Method::Rk4.step(state, step, rate);
    let half = Method::Rk4.step(state, step / 2.0, rate);
    let halves = Method::Rk4.step(half, step / 2.0, rate);
    // The two halves have a sixteenth of the error of the whole step.
    let error = whole.position.distance(halves.position) * 16.0 / 15.0;
    (whole, error)
}
```

```text
Exercise 5: the error of one step of RK4
   10 s: estimated 1.05e-5 m, true 1.05e-5 m
   60 s: estimated 8.26e-2 m, true 8.26e-2 m
  300 s: estimated 3.02e2 m, true 3.00e2 m
```

The estimate is right to one percent even for a step of five minutes. It costs eleven looks instead
of four. That is why methods like that of Dormand and Prince were invented: they make the estimate
from looks which they need anyway.

## Chapter 9

**1.** With $h = \Delta t$ and the state as a column $(x, v)$:

$$
\text{kick} = \begin{pmatrix} 1 & 0 \cr  -h & 1 \end{pmatrix}, \qquad
\text{drift} = \begin{pmatrix} 1 & h \cr  0 & 1 \end{pmatrix}, \qquad
\text{Euler} = \begin{pmatrix} 1 & h \cr  -h & 1 \end{pmatrix}.
$$

The first two determinants are 1. Euler's is $1 + h^2$. With 60 steps per turn, $h = 2\pi/60$, and
after a turn the area has grown by $(1 + h^2)^{60} \approx 1.92$. It has almost doubled.

**2.** Three leapfrogs in a row are: half drift, kick, drift, kick, drift, kick, half drift. Three
steps of Chapter 1 are: kick, drift, kick, drift, kick, drift. Apart from the first and the last
half drift this is the same chain. So the positions of Chapter 1 after its drifts are those that the
leapfrog has *between* its steps. Both follow the same path, and only the labels with the times are
shifted by half a step.

**3.** The symplectic ones do, up to a few millionths of a meter:

```rust
/// Flies so many steps forward and the same number backward, and returns how far from the
/// start the ship is then, in meters.
fn there_and_back(orbit: &Orbit, method: Method, steps: u32, step: f64) -> f64 {
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    let fly = |start, step| {
        (0..steps).fold(start, |state, _| method.step(state, step, &gravity))
    };
    let start = orbit.state_at(0.0);
    let back = fly(fly(start, step), -step);
    back.position.distance(start.position)
}
```

```text
Exercise 3: 1000 steps of a minute forward, and 1000 backward
  Euler       3.7e7 m
  Rk2         1.8e6 m
  Rk4         1.9e3 m
  Sy2        1.0e-6 m
  Sy4        3.4e-7 m
```

A leapfrog reads the same from left to right and from right to left, so a step with $-\Delta t$
undoes exactly what the step with $\Delta t$ did. The trial steps of RK4 look in one direction only.

**4.** Up to a warp of 1000 the error is far below a millimeter, and even at the highest warp it is
15 millimeters:

```text
Exercise 4: one revolution at 400 km, at 60 pictures per second
  warp    100: Rk4, 3327 steps of   1.67 s, error   0.012 mm
  warp   1000: Rk6,  333 steps of  16.67 s, error   0.010 mm
  warp  10000: Rk8,   33 steps of 166.67 s, error   6.064 mm
  warp 100000: Rk8,   30 steps of 185.19 s, error  14.657 mm
```

**5.** $w_1 = 1.35121$ and $w_0 = -1.70241$. The sum of the third powers must vanish, and that is
impossible if all numbers are positive. At least one step of the chain has to go backward. This is
true for all symplectic chains of an order higher than 2.

## Chapter 10

**1.** Five numbers and two mistakes:

```text
6371 km    6371
6.371.000  6.371
1.4D3      1.4
-.5e-1x    -0.05
,5         line 1: `Size = ,5`: expected a number
+-2        line 1: `Size = +-2`: expected a number
```

The first four show why "it is accepted" is not "it is right". None of them is what the author
meant.

**2.** The list of known keys is the only thing that can tell a mistake from a key for another
program:

```rust
/// The items whose keys are not in the list.
fn unknown<'a>(config: &Config<'a>, known: &[&str]) -> Vec<Item<'a>> {
    config
        .items()
        .filter(|item| !known.iter().any(|key| item.is(key)))
        .collect()
}
```

```text
line 3: what is `Obliqity`?
```

It is a warning and not an error, because authors of add-ons have always written their own keys into
the files of planets.

**3.** Saturn would float:

```text
Saturn       687 kg/m³
Nereid       700 kg/m³
Proteus      700 kg/m³
Venus       5244 kg/m³
Mercury     5430 kg/m³
Earth       5515 kg/m³
```

Nereid and Proteus are only a guess: exactly the same round density for two very different moons
says that somebody knew the size and invented the mass.

**4.** From $T = 2\pi\sqrt{a^3/\mu}$ follows $a = \sqrt[3]{\mu\thinspace (T/2\pi)^2}$:

```rust
/// The radius of the circular orbit whose period is `period`.
fn radius_for(period: f64, mu: f64) -> f64 {
    (mu * (period / TAU).powi(2)).cbrt()
}
```

```text
a day of  3.75 h:   13717 km above the clouds
a day of  9.92 h:   90097 km above the clouds
```

The wrong number in the file moves the synchronous orbit by 76,000 kilometers.

**5.** The period is missing for an open orbit, a parabola or hyperbola, and the type `Option`
reminds us of it:

```text
ISS         364 km above Earth   91.7 minutes
Mir         300 km above Earth   90.4 minutes
Luna-OB1    500 km above Moon   158.3 minutes
```

**6.** No. The bodies may repeat, but the *keys* get longer with every call: after `Earth:Moon1` the
function looks for `Earth:Moon1:Moon1`, then for `Earth:Moon1:Moon1:Moon1`. A file has only so many
lines, and the first key that is not there ends the search. The result would be an Earth with an
Earth as its moon, which is what the file says.

## Chapter 11

**1.** A rate $C$ per thousand years belongs to the period $2\pi/C$:

```text
 6283.0758:  365.26 days
12566.1517:  182.63 days
 5753.3849:  398.88 days
 7860.4194:  291.96 days
77713.7715:   29.53 days
```

The first is the year and the second half a year: together they are the ellipse. The third is the
time between two overtakings of Jupiter. The fourth is *half* the time between two of Venus. The
last is the month from new moon to new moon: the Moon swings the Earth around.

**2.** The slope between two positions is a difference of order 2. A ten times shorter time makes
the error a hundred times smaller:

```rust
for hours in [240.0, 24.0, 2.4] {
    let days = hours / 24.0;
    let [before, after] =
        [-days, days].map(|shift| earth.state_at(MJD_J2000 + shift).position);
    let slope = (after - before) / (2.0 * days * DAY);
    let error = slope.distance(earth.state_at(MJD_J2000).velocity);
    println!("  {hours:>5} hours before and after: {error:>9.5} m/s");
}
```

```text
240 hours before and after: 161.17871 m/s
 24 hours before and after:   1.62690 m/s
2.4 hours before and after:   0.01627 m/s
```

If the derivative in the code had a mistake, the error would stop to fall at the size of this
mistake.

**3.** From $\frac{h^4}{384}\thinspace \omega^4 r = 1$ m follows $h = 9.9$ hours. The test finds more:

```text
one meter after 9.9 hours
in the middle: 1.67 m
```

The Earth circles the barycenter of the Earth and the Moon, only 4700 kilometers away, but thirteen
times faster than it circles the Sun. The fourth derivative contains the *fourth* power of this
rate, and the small circle counts as much as the large one.

**4.** A few repetitions are enough, because Mars is ten thousand times slower than light:

```rust
let now = Date::new(2026, 12, 28).at(12, 0, 0).mjd();
let here = earth.state_at(now).position;
let mut delay = 0.0;
for _ in 0..4 {
    let there = mars.state_at(now - delay / DAY).position;
    delay = there.distance(here) / SPEED_OF_LIGHT;
    println!("  the light is {delay:.4} seconds old");
}
```

```text
the light is 470.0496 seconds old
the light is 470.0296 seconds old
the light is 470.0296 seconds old
the light is 470.0296 seconds old
since then, Mars has moved 10476 km
```

Mars has moved by three times its radius. The simulator shows it where it *is*, as the original
does.

**5.** On 20 February 2027:

```rust
let distance = |date| {
    mars.state_at(date)
        .position
        .distance(earth.state_at(date).position)
};
let hours = (0..780 * 24).map(|hour| now + f64::from(hour) / 24.0);
let closest = hours
    .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
    .ok_or("no hours")?;
```

```text
Sat Feb 20 00:00:00 2027: 101.4 million km
```

This is one of the more distant meetings. In August 2003 Mars came as close as 55.8 million
kilometers. Its orbit is an ellipse after all.

## Chapter 12

**1.** The multiples in the table are the weights of a sum, and the sum is a rate in degrees per
day:

```rust
// D, l', l and F, in degrees per day.
let rates = [12.190_749, 0.985_600, 13.064_993, 13.229_350];
for multiples in [[0, 0, 1, 0], [2, 0, -1, 0], [2, 0, 0, 0], [0, 1, 0, 0]] {
    let rate: f64 = multiples
        .iter()
        .zip(rates)
        .map(|(&n, rate)| f64::from(n) * rate)
        .sum();
    println!("  {multiples:?}: {:.2} days", 360.0 / rate);
}
```

```text
[0, 0, 1, 0]: 27.55 days
[2, 0, -1, 0]: 31.81 days
[2, 0, 0, 0]: 14.77 days
[0, 1, 0, 0]: 365.26 days
```

27.55 days are the month from perigee to perigee. The variation takes half the time from new moon to
new moon, because the Sun's pull has the same effect on both sides of the Earth. The evection is
slower than a month, because its angle contains $l$ with a minus sign.

**2.** Yes, our Moon is the only one:

```rust
let states = almanac.states_at(today);
let pull_by = |moon: usize, by: usize| {
    let mu = GRAVITATIONAL_CONSTANT * system.bodies[by].mass;
    pull(states[by].position - states[moon].position, mu).length()
};
let mut moons: Vec<_> = system
    .bodies
    .iter()
    .enumerate()
    .filter_map(|(moon, body)| Some((moon, body.parent.filter(|&p| p != 0)?)))
    .map(|(moon, planet)| (pull_by(moon, 0) / pull_by(moon, planet), moon))
    .collect();
moons.sort_by(|(a, _), (b, _)| b.total_cmp(a));
for (ratio, moon) in &moons[..4] {
    println!("  {:<9}{ratio:.5}", system.bodies[*moon].name);
}
```

```text
Moon     2.08116
Deimos   0.02815
Iapetus  0.02176
Callisto 0.00581
```

It is far away from a light planet that is close to the Sun. Seen from the Sun, its path is almost
the Earth's, and it bends toward the Sun everywhere, even at new moon.

**3.** On 22 January 2027:

```rust
let [sun, earth, moon] = [find("Sun")?, find("Earth")?, find("Moon")?];
// How far the Moon is ahead of the point opposite the Sun, between -180° and 180°.
let ahead = |date: f64| {
    let states = almanac.states_at(date);
    let longitude = |body: usize| {
        Place::from(states[body].position - states[earth].position).longitude
    };
    (longitude(moon) - longitude(sun)).rem_euclid(2.0 * PI) - PI
};
// The first day on which the Moon passes this point, then halving.
let (mut before, mut after) = (0..30)
    .map(|day| (today + f64::from(day), today + f64::from(day) + 1.0))
    .find(|&(a, b)| ahead(a) < 0.0 && (0.0..1.0).contains(&ahead(b)))
    .ok_or("no full moon")?;
while after - before > 1e-6 {
    let middle = before.midpoint(after);
    if ahead(middle) < 0.0 {
        before = middle;
    } else {
        after = middle;
    }
}
println!("  {} UTC", Date::from_mjd(tt_to_utc(before)));
```

```text
Fri Jan 22 12:17:48 2027 UTC
```

Calendars give 12:17 UTC. An error of 40 kilometers in the Moon's place, which it flies in 40
seconds, cannot be seen there.

**4.** One such evening is in these 35 years:

```rust
let start = Date::new(2000, 1, 1).mjd();
// The planets are slow. One sample per day is enough, and saves nearly all of the time.
let planet = |name| {
    let theory = Vsop87::read(&orbiter, name, None)?.ok_or("no theory")?;
    Ok::<_, Failure>(Sampled::new(theory, start, DAY))
};
let [mut earth, mut jupiter] = [planet("Earth")?, planet("Jupiter")?];
let moons = ["Io", "Europa", "Ganymede", "Callisto"]
    .into_iter()
    .filter_map(|name| E15::read(&orbiter, name).transpose())
    .collect::<Result<Vec<_>, _>>()?;
let radius = system.bodies[find("Jupiter")?].radius;
let mut last = 0.0;
for hour in 0..35 * 365 * 24 {
    let hours = f64::from(hour);
    let seconds = hours * 3600.0;
    let sight = jupiter.state_at(seconds) - earth.state_at(seconds);
    let sight = sight.position.normalize();
    let date = start + hours / 24.0;
    let alone = moons.iter().all(|moon| {
        let place = moon.state_at(date).position;
        place.reject_from_normalized(sight).length() < radius
    });
    if alone && date > last + 1.0 {
        println!("  {}", Date::from_mjd(date));
    }
    if alone {
        last = date;
    }
}
```

```text
Thu Jul 28 04:00:00 2033
```

There are a few more occasions on which a moon stands beside Jupiter, but in its shadow. To find
them, do the same with the line from the Sun to Jupiter, on the far side of the planet.

**5.** Kepler's third law makes the orbit 26 kilometers smaller:

```rust
let [ariel, uranus] = [find("Ariel")?, find("Uranus")?];
let mass = system.bodies[ariel].mass + system.bodies[uranus].mass;
let source = system.bodies[ariel].orbit.elements.ok_or("no elements")?;
let errors = |semi_major_axis: f64| {
    let mut source = source;
    source.elements.semi_major_axis = semi_major_axis;
    let orbit = MeanOrbit::new(&source, mass);
    horizons("from_2010", "Ariel")
        .into_iter()
        .map(|(date, truth)| {
            let error = orbit.state_at(date) - StateVector::from(truth);
            error.position.length() / 1e3
        })
        .collect::<Vec<_>>()
};
let old = source.elements.semi_major_axis;
let period =
    |a: f64| 2.0 * PI * (a.powi(3) / (GRAVITATIONAL_CONSTANT * mass)).sqrt();
// The measured period, and Kepler's third law.
let new = old * (2.520_379 * DAY / period(old)).powf(2.0 / 3.0);
for a in [old, new] {
    let errors = errors(a)
        .iter()
        .map(|km| format!("{km:>8.0}"))
        .collect::<String>();
    println!("  a = {:.1} km: {errors} km", a / 1e3);
}
```

```text
a = 190950.0 km:      314   35756   70890 km
a = 190923.8 km:      316      77     341 km
```

After two years the error is 341 kilometers instead of 70,890. Whoever writes a file for a moon
should therefore choose the semi-major axis such that the *period* is right, even if a measurement
of the distance gives something else.

## Chapter 13

**1.** The rotation and the way around the Sun would work together, and the day would be almost
eight minutes shorter:

```text
day of 86400.0 s, 365.26 days in a year
day of 85929.5 s, 367.26 days in a year
```

The Earth turns 366.26 times in a year among the stars. If it turns forward, the way around the Sun
takes one of these days away. If it turns backward, it adds one.

**2.** The angles in degrees:

```rust
// Right ascension and declination are longitude and latitude on the equator of J2000.
let equator = earth.spin.equator_at(MJD_J2000).rotation();
let star = |right_ascension: f64, declination: f64| {
    equator
        * DVec3::from(Place {
            longitude: right_ascension.to_radians(),
            latitude: declination.to_radians(),
            radius: 1.0,
        })
};
let stars = [star(37.95, 89.26), star(279.23, 38.78), star(211.10, 64.38)];
println!("   year   Polaris   Vega   Thuban");
for year in [-2800, 2026, 2100, 13_700] {
    let pole = earth.spin.attitude_at(Date::new(year, 1, 1).mjd()) * DVec3::Y;
    let [polaris, vega, thuban] =
        stars.map(|star| star.angle_between(pole).to_degrees());
    println!("  {year:>5}{polaris:>10.1}{vega:>7.1}{thuban:>9.1}");
}
```

```text
 year   Polaris   Vega   Thuban
-2800      26.1   46.3      0.3
 2026       0.6   51.2     25.7
 2100       0.5   51.1     26.1
13700      46.7    4.9     42.3
```

When the pyramids were built, the pole was at Thuban, a weak star in the constellation Draco.
Polaris comes nearest around 2100. Then it moves away, and in the year 13,700 bright Vega is five
degrees from the pole. (The stars move a little, too, and for Thuban and Vega we left this out.)

**3.** The nearer to the equator, the better:

```text
Kourou          463 m/s
Cape Canaveral  408 m/s
Baikonur        323 m/s
```

This is why Europe launches its rockets in South America.

**4.** Two frames in a row, and a search for the change of sign:

```rust
let almanac = Almanac::read(&orbiter, &system)?;
let [sun, center] = ["Sun", "Earth"].map(|name| system.index(name).unwrap_or(0));
let greenwich = Place {
    longitude: 0.0,
    latitude: 51.48_f64.to_radians(),
    radius: earth.radius,
};
let altitude = |date: f64| {
    let states = almanac.states_at(date);
    let to_sun = states[sun].position - states[center].position;
    let local = earth.spin.attitude_at(date).inverse() * to_sun;
    let seen = greenwich.horizon().point_from_parent(local);
    Place::from(seen).latitude.to_degrees()
};
// The air lifts the Sun by half a degree, and its upper edge comes first.
const RISE: f64 = -0.83;
let midnight = Date::new(2026, 12, 28).mjd();
for minute in 0..1440 {
    let date = midnight + f64::from(minute) / 1440.0;
    let (before, after) = (altitude(date), altitude(date + 1.0 / 1440.0));
    if (before < RISE) != (after < RISE) {
        let what = if after > before { "rises" } else { "sets " };
        println!("  {what} {} UTC", Date::from_mjd(tt_to_utc(date)));
    }
}
```

```text
rises Mon Dec 28 08:05:50 2026 UTC
sets  Mon Dec 28 15:57:50 2026 UTC
```

An almanac for London gives 8:06 and 15:58. If you try it for your own town, do not forget the time
zone.

**5.** With the period of the file, a balloon needs an acceleration of 15 m/s² toward the axis, more
than half of Jupiter's gravity:

```text
file:  3.75 h,  32.5 km/s,  15.1 m/s² outward
real:  9.92 h,  12.3 km/s,   2.2 m/s² outward
```

Gravity at the equator is $GM/r^2 = 25.9$ m/s². A visitor to the simulator's Jupiter would feel only
11 of it, and to enter an orbit from the clouds would need 10 kilometers per second instead of 30.
The real clouds move at 12.3 kilometers per second.

## Chapter 14

**1.** For Phobos, there is little room:

```rust
let phobos = GRAVITATIONAL_CONSTANT * 1.066e16;
let moon = find("Moon").expect("in the catalogue");
for (name, center, small, distance, radius) in [
    ("Phobos", mu("Mars"), phobos, 9376.0, 11.1),
    ("Moon", mu("Earth"), moon.mu(), 384_400.0, 1738.0),
] {
    let [l1, l2, _] = on_the_line(small / (center + small));
    println!(
        "  {name}: L1 {:.1} km and L2 {:.1} km from the center, radius {radius} km",
        (1.0 - l1) * distance,
        (l2 - 1.0) * distance
    );
}
```

```text
Phobos: L1 16.6 km and L2 16.6 km from the center, radius 11.1 km
Moon: L1 58019.1 km and L2 64514.9 km from the center, radius 1738 km
```

L1 and L2 are 5.5 kilometers above the ground of Phobos, and Phobos is not round: its longest radius
is 13 kilometers. Orbits near L1 and L2 are not stable either. A probe that wants to stay with
Phobos goes around Mars, on nearly the same orbit, and from Phobos this looks like a wide ellipse.
(The simple formula for the distance of L1 and L2 is $a\sqrt[3]{m/3M}$, and its result is known as
the *Hill radius*.)

**2.** The Sun is at $1.5\cdot 10^{11}$ meters, and there a `f64` has steps of some hundredths of a
millimeter. For a ship that is one meter from the origin this leaves five digits:

```text
1 m      10 to the power -5
1 km     10 to the power -8
7000 km  10 to the power -11
the Moon 10 to the power -13
```

For a ship in orbit eleven digits are left, and they would be enough. The better formula is needed
for small distances, such as those between two ships.

**3.** From day 12 to day 22 the distance grows from 1 to 1000 kilometers, by three powers of ten in
ten days. So it needs 3.3 days for a factor of ten. The rounding error is $6\cdot 10^{-8}$ meters.
From there to $10^6$ meters there are 13.2 powers of ten, and these are 44 days.

**4.** The Earth looks smaller than the Sun:

```text
Earth 0.484°, Sun 0.528°
covered: 84 %
```

It would never be dark, but the Sun would be a thin ring, and the panels would lose most of their
power. The full shadow of the Earth ends 1.38 million kilometers behind it, before L2.

**5.** One circle, one loop:

```rust
for share in [0.012, 0.030, 0.038, 0.039, 0.042, 0.050] {
    // Both masses together are 1, and so is the distance. A revolution takes 2π.
    let circle = Elements {
        semi_major_axis: 1.0,
        ..Elements::default()
    };
    let orbit = Orbit::new(circle, 1.0);
    let period = orbit.period().expect("a circle");
    let step = period / 200.0;
    let [.., mut ship, _] = points(orbit.state_at(0.0), share);
    ship.position.x += 1e-6;
    let mut widest: f64 = 0.0;
    for number in 0..100 * 200 {
        let time = f64::from(number) * step;
        let rate = falling(|part, position| {
            let small = Source {
                position: orbit.state_at(time + part).position,
                mu: share,
            };
            acceleration(position, 1.0 - share, [small])
        });
        ship = Method::Rk8.step(ship, step, rate);
        let [.., place, _] = points(orbit.state_at(time + step), share);
        widest = widest.max(ship.position.distance(place.position));
    }
    match widest {
        ..0.5 => println!("  share {share:.3}: up to {widest:.0e}"),
        _ => println!("  share {share:.3}: gone"),
    }
}
```

```text
share 0.012: up to 8e-6
share 0.030: up to 1e-5
share 0.038: up to 4e-5
share 0.039: up to 2e-1
share 0.042: gone
share 0.050: gone
```

At 0.038 the ship stays within a few hundred-thousandths, at 0.039 it is on its way out. No pair of
planet and moon in the solar system comes near this limit, except for Pluto and Charon: Charon has
11 percent of their mass, and nothing stays in its L4.

## Chapter 15

**1.** The plane moves against the rotation of the Earth, so the two rates add up:

```rust
// How far a plane turns against the ground in one second.
let ground = TAU / earth.rotation;
let radius: f64 = earth.radius + 400e3;
let motion = (mu / radius.powi(3)).sqrt();
let node =
    -1.5 * J2 * (EQUATOR / radius).powi(2) * motion * 51.64_f64.to_radians().cos();
for (name, node) in [("a ball", 0.0), ("with the bulge", node)] {
    let minutes = (DAY - TAU / (ground - node)) / 60.0;
    println!("  {name:<15}{minutes:.1} minutes earlier every day");
}
```

```text
a ball         3.9 minutes earlier every day
with the bulge 23.6 minutes earlier every day
```

The launch comes 24 minutes earlier every day. Those who follow the flights to the ISS know this
number.

**2.** Mars is almost twice as flat as the Earth, and its year is longer, so the inclination is
nearer to 90 degrees:

```text
Earth: 97.0°
Mars: 92.9°
```

The Mars Reconnaissance Orbiter flies at 93 degrees and passes over every place at three in the
afternoon.

**3.** With the measured numbers the bulge explains 39 of the 45 seconds:

```text
measured bulge      39 s shorter
bulge of the file  138 s shorter
```

The rest comes from the other moons. The bulge in the file would make Ariel 138 seconds faster,
three times too much. So it does not help to switch on nonspherical gravity for the moons of Uranus.
In the original it would not help anyway: the moons go where their ellipses say, and only ships feel
the bulge.

**4.** One day, in steps of 30 seconds:

```rust
let field = Harmonics::zonal(EQUATOR, mu, &[J2]);
let rate = falling(|_, position| pull(-position, mu) + field.sum(position).1);
let start = StateVector {
    position: DVec3::X * 6.8e6,
    velocity: DVec3::new(0.0, 6000.0, 4700.0),
};
let whole = |ship: StateVector| ship.energy(mu) + field.sum(ship.position).0;
let axis = |ship: StateVector| ship.angular_momentum().y;
let mut worst = [0.0_f64; 4];
let mut ship = start;
for _ in 0..(DAY / 30.0) as u32 {
    ship = Method::Rk8.step(ship, 30.0, &rate);
    let changes = [
        ship.energy(mu) / start.energy(mu) - 1.0,
        whole(ship) / whole(start) - 1.0,
        ship.angular_momentum()
            .angle_between(start.angular_momentum()),
        axis(ship) / axis(start) - 1.0,
    ];
    for (worst, change) in worst.iter_mut().zip(changes) {
        *worst = worst.max(change.abs());
    }
}
let [ball, whole, direction, axis] = worst;
println!("  energy of the ball      {ball:.0e}");
println!("  with the bulge          {}", tiny(whole));
println!("  direction of h          {direction:.0e}");
println!("  its part along the axis {}", tiny(axis));
```

```text
energy of the ball      2e-3
with the bulge          less than 1e-11
direction of h          7e-2
its part along the axis less than 1e-11
```

The energy stays the same if you count the potential of the bulge. The vector $\vec h$ changes its
direction by four degrees, but its part along the axis is constant. Emmy Noether showed in 1918 that
each symmetry has such a constant. A planet that looks the same at all times keeps the energy, and
one that looks the same from all sides of its axis keeps this part of $\vec h$. With all lumps,
neither is true: a planet that turns can change the energy of a satellite.

**5.** A pull to the east makes the orbit larger and the satellite *slower*, so it falls behind to
the west. The size of the pull tells the cost:

```rust
let field = Harmonics::parse(&gravity_file(0), 10).expect("a field");
let cost = |longitude: i32| {
    let (sin, cos) = f64::from(longitude).to_radians().sin_cos();
    let (_, lumps) = field.sum(DVec3::new(cos, 0.0, sin) * 4.216_47e7);
    let east = lumps.dot(DVec3::new(-sin, 0.0, cos));
    east.abs() * 365.25 * DAY
};
for longitude in [-150, -105, -60, -15, 20, 75, 118, 165] {
    println!("  {longitude:>5}°: {:.1} m/s per year", cost(longitude));
}
let most = (-180..180).max_by(|&a, &b| cost(a).total_cmp(&cost(b)));
println!("  the most at {}°", most.unwrap_or_default());
```

```text
 -150°: 1.7 m/s per year
 -105°: 0.0 m/s per year
  -60°: 1.5 m/s per year
  -15°: 0.2 m/s per year
   20°: 1.6 m/s per year
   75°: 0.0 m/s per year
  118°: 2.1 m/s per year
  165°: 0.2 m/s per year
the most at 117°
```

This is not much. Moon and Sun tilt the orbit by almost one degree per year, and to correct that
costs about 50 m/s. Most satellites use nearly all of their fuel for it.
