# Chapter 11 · Where the Planets Are

Mars does not follow an ellipse. Jupiter pulls it forward and back, the Earth and Venus help, and
after a single year it is a hundred thousand kilometers away from where Kepler would have it. A ship
that aims for the ellipse misses the planet by fourteen diameters.

In 1988 Pierre Bretagnon and Gérard Francou in Paris published a solution for all of these
disturbances. For every planet and every coordinate it is a sum of hundreds of cosines. VSOP87 is
good to about an arcsecond over thousands of years. There is no gravity left in it, no force and no
mass. It is a list of numbers, more than 40,000 lines long, and it is right.

**In this chapter you will learn:**

- why the real orbits of planets are sums of oscillations
- how to evaluate such a sum, with its velocity, and how to know where to stop
- how one trait can stand for every theory of every body
- why a planet is computed only every few minutes, and what happens in between
- how good all this is, compared with the best knowledge of today

## The ellipse of the moment

In Chapter 7 we could compute an orbit from a state: position and velocity at one moment. For Mars
on 1 January 2000 this gives an ellipse, and Mars leaves it at once. The figure shows how far,
computed with the integrators of Chapter 8. Once only Jupiter pulls, once four planets do:

![The distance between Mars and the ellipse on which it was on 1 January 2000. Jupiter does most of it.](../images/ch11-pull.svg)

The distance goes up and down. A planet that overtakes another pulls it forward first and then back,
and most of the effect cancels. What remains is an oscillation, and its frequency is a mixture of
the two planets' own.

An ellipse that fits the state of one moment is called **osculating**, from the Latin word for
kissing. It touches the real path in position and velocity, for a moment.

## A sum of clocks

This is why the solution is a sum of oscillations. Every coordinate is written as

$$
L(T) = \sum_{k=0}^{5} T^k \sum_j A_{kj} \cos\left(B_{kj} + C_{kj} T\right),
$$

with $T$ in thousands of Julian years since J2000. Every line of the file has three numbers: the
size $A$, the phase $B$ and the rate $C$. The powers of $T$ describe slow changes, such as an orbit
that becomes rounder over the centuries.

Think of a wall full of clocks, each with one hand. All run at different speeds, large ones and
small ones, and the shadow of all hands together is the planet. Each rate belongs to something in
the solar system. In the longitude of the Earth there is one clock that turns once a year, which is
the ellipse itself. One turns in 398.9 days, the time after which the Earth overtakes Jupiter. And
one turns in 29.5 days, from full moon to full moon.

![The 63 largest terms of the Earth's longitude. The first two are the ellipse, the others are pulls of the Moon and the planets. After J. Meeus.](../images/ch11-series.svg)

Why this works at all is a deep question. Laplace and Lagrange hoped that it would work forever, and
Poincaré found around 1890 that it does not: such sums do not converge in the end. For a few
thousand years they are excellent, and for millions of years they mean nothing.

## In Orbiter

In the original every planet is a DLL. Its function `clbkEphemeris` gets a date and returns up to
twelve numbers and a set of flags. The flags say what the numbers are: polar or rectangular, the
planet or the barycenter of the planet and its moons, relative to the parent or to the parent's
barycenter. The caller has to sort it out, and `Celbody.cpp` needs a hundred lines for it.

The planets use version B of the theory: longitude, latitude and distance, seen from the Sun. The
Sun itself uses version E, in rectangular coordinates seen from the **barycenter** of the solar
system. The Sun moves, too, by more than its own radius, because Jupiter pulls it as hard as it
pulls Jupiter.

## In Rust: a trait

All theories answer the same question. That is what a trait is for:

```rust
/// A theory that knows where a body is. C++: `CELBODY::clbkEphemeris`.
pub trait Ephemeris {
    /// The state relative to the parent, in the axes of the ecliptic of J2000, at a date
    /// in Terrestrial Time.
    fn state_at(&self, date: f64) -> StateVector;

    /// Which point of the body moves like this.
    fn point(&self) -> Point {
        Point::Center
    }
}

/// A point that a theory can describe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// The center of the body.
    Center,
    /// The center of mass of the body and its moons.
    Barycenter,
}
```

There are no flags. The answer is always the same type, in the same frame and the same units, and
every theory has to translate its own habits. Only one question remains open, and it is answered by
a type with two values. For most planets the theory describes the center of mass of the planet *and
its moons*. For Mars the difference is less than a meter; for Jupiter it is a hundred kilometers and
more. Chapter 12 deals with it.

A series is a list of groups, one for each power of $T$, and a group is a list of terms:

```rust
/// A sum of oscillations for one coordinate. The oscillations in the group `k` are
/// multiplied by the time to the power `k`.
#[derive(Clone, Debug, PartialEq)]
struct Series(Vec<Vec<Term>>);

/// One oscillation, `size · cos(phase + rate · T)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Term {
    size: f64,
    phase: f64,
    rate: f64,
}

impl Series {
    /// The sum and its rate of change, `t` thousands of years after J2000.
    fn at(&self, t: f64) -> DVec2 {
        let mut total = DVec2::ZERO;
        let (mut power, mut power_rate) = (1.0, 0.0);
        for (group, k) in self.0.iter().zip(1_u32..) {
            let sum: DVec2 = group.iter().map(|term| term.at(t)).sum();
            total += DVec2::new(sum.x * power, sum.y * power + sum.x * power_rate);
            power_rate = f64::from(k) * power;
            power *= t;
        }
        total
    }
}

impl Term {
    fn at(&self, t: f64) -> DVec2 {
        let (sin, cos) = (self.phase + self.rate * t).sin_cos();
        DVec2::new(self.size * cos, -self.size * self.rate * sin)
    }
}
```

Two things deserve a look.

**The velocity comes along for free.** The derivative of $A\cos(B + CT)$ is $-AC\sin(B + CT)$, and a
processor computes sine and cosine of the same angle together (`sin_cos`). So a term returns a pair,
the value and its rate of change, and pairs can be added like vectors. For a group with $T^k$ in
front, the product rule gives $(T^k S)' = T^k S' + k\thinspace T^{k-1} S$. This is the line with
`power_rate`.

**`Series` and `Term` are private.** They are details of this one theory. What other modules see is
`Vsop87`, and that it is an `Ephemeris`:

```rust
impl Ephemeris for Vsop87 {
    /// C++: `VsopEphem`.
    fn state_at(&self, date: f64) -> StateVector {
        let t = (date - MJD_J2000) / MILLENNIUM;
        let [a, b, c] = self.series.each_ref().map(|series| series.at(t));
        let values = DVec3::new(a.x, b.x, c.x);
        let rates = DVec3::new(a.y, b.y, c.y) / (MILLENNIUM * DAY);
        let state = match self.variant {
            Variant::B => StateVector::from_polar(values, rates),
            Variant::E => StateVector {
                position: values.xzy(),
                velocity: rates.xzy(),
            },
        };
        StateVector {
            position: state.position * ASTRONOMICAL_UNIT,
            velocity: state.velocity * ASTRONOMICAL_UNIT,
        }
    }

    fn point(&self) -> Point {
        self.point
    }
}
```

The variant E only has to exchange $y$ and $z$ to get into Orbiter's axes. `xzy()` does exactly
that. For the variant B three unit vectors do the work. They point away from the Sun, to the north
and forward along the orbit:

```rust
impl StateVector {
    /// The state from longitude, latitude and distance, and from their rates.
    /// C++: `Pol2Crt`.
    pub fn from_polar(polar: DVec3, rates: DVec3) -> Self {
        let (sin_l, cos_l) = polar.x.sin_cos();
        let (sin_b, cos_b) = polar.y.sin_cos();
        // Three directions: away from the Sun, north, and forward in longitude.
        let outward = DVec3::new(cos_b * cos_l, sin_b, cos_b * sin_l);
        let north = DVec3::new(-sin_b * cos_l, cos_b, -sin_b * sin_l);
        let forward = DVec3::new(-sin_l, 0.0, cos_l);
        let distance = polar.z;
        Self {
            position: outward * distance,
            velocity: outward * rates.z
                + north * (distance * rates.y)
                + forward * (distance * cos_b * rates.x),
        }
    }
}
```

The position is a distance along the first one. The velocity has a part along each: the change of
the distance, and the two changes of angle multiplied by the distance they act on.

## Where to stop

The complete series for the Earth has 2564 terms. A pilot does not need all of them, and the last
ones are worth a few meters. The terms in the file are sorted by size, so we can stop somewhere. But
where?

The question is how large the sum of everything that we leave out can be. If all these cosines had
their peak at the same time, it would be large. They never do. They behave like the random errors in
Chapter 4, and a sum of $N$ random things of size $A$ grows only like $\sqrt{N} A$. The authors of
the theory recommend, for a sum cut after $N$ terms whose last one is $A_N$, an error of about

$$
2\sqrt{N}\thinspace A_N.
$$

The file of every planet has a value `ErrorLimit`. We read terms until this estimate falls below it:

```rust
/// How exact a series has to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accuracy {
    /// The largest error, in radians for the angles, and as a part of the mean distance.
    pub limit: f64,
    /// The mean distance from the Sun, in astronomical units.
    pub mean_distance: f64,
}

impl Accuracy {
    /// How many terms of a group are needed. They are sorted by size.
    fn count(&self, group: &[Term], unit: f64, power: i32) -> usize {
        // Terms with a power of the time grow. The factor lets the limit hold for as long
        // as five thousand years; the original says "don't ask".
        let weight = 2.0 * 5_f64.powi(power) / unit;
        group
            .iter()
            .zip(1_u32..)
            .position(|(term, count)| {
                f64::from(count).sqrt() * term.size * weight < self.limit
            })
            .unwrap_or(group.len())
    }
}
```

The factor 5 for every power of $T$ has a funny history. In the original there is a line
`tfac *= 5.0;` with the comment `// don't ask`. We asked anyway. A term with $T^k$ is small today
and grows with the time. With the factor $5^k$, a term is judged by its size at $T = 5$, five
thousand years from now. This is as far as anybody would want to use the theory.

### The file

The files contain nothing but numbers: the highest power, and then for every coordinate and every
power a count and as many terms. A small reader goes from number to number (`table.rs`), and its
method `number` returns whatever type is expected, an integer for a count and an `f64` for a size:

```rust
/// Reads a series from its file and leaves out what is not needed. C++: `ReadData`.
pub fn parse(
    text: &str,
    variant: Variant,
    accuracy: Accuracy,
) -> Result<Self, Mistake> {
    let mut table = Table::new(text);
    let highest: i32 = table.number()?;
    let mut coordinate = |unit| {
        let groups = (0..=highest).map(|power| {
            let count: usize = table.number()?;
            let mut group = (0..count)
                .map(|_| {
                    let [size, phase, rate] = table.numbers()?;
                    Ok(Term { size, phase, rate })
                })
                .collect::<Result<Vec<_>, Mistake>>()?;
            group.truncate(accuracy.count(&group, unit, power));
            Ok(group)
        });
        groups.collect::<Result<_, Mistake>>().map(Series)
    };
    Ok(Self {
        series: [
            coordinate(1.0)?,
            coordinate(1.0)?,
            coordinate(accuracy.mean_distance)?,
        ],
        variant,
        point: Point::Center,
    })
}
```

`collect` appears twice with a `Result`. The inner one collects the terms of a group, the outer one
the groups, and either ends with the first mistake.

When this function met the real files for the first time, it refused two of them:

```text
data/Config/Mars/Data/Vsop87B.dat: line 6419: `9866.41688066520}`: expected a number
```

It is the last number of the file, and behind it is a curly bracket. The tables were once the source
code of a C program, and somebody copied one character too much. The file of Neptune has the same
mistake. The original reads its files with C++ streams, which take the number and do not mention the
rest, and so nobody noticed. We let such brackets pass now, and know about them.

## Once every few minutes

Even a short series has about a hundred cosines for every planet, and the simulator asks 60 times
per second. So the original asks the theory only every `SamplingInterval` seconds, and puts a curve
through the answers. For Mercury these are 39 seconds, for Neptune an hour and a half.

![Two samples with their velocities, and three ways from one to the other.](../images/ch11-curve.svg)

A straight line would be a poor curve. Its ends are right, but the velocity would jump at every
sample, and an instrument that shows the speed would show the jumps. We know more than two
positions, though: the theory gives the velocities, too. That makes four conditions, two positions
and two velocities, and a polynomial of degree three has exactly four coefficients. It is called a
**cubic Hermite curve**:

```rust
/// The cubic curve that begins and ends with the right positions *and* velocities, after
/// the part `u` of its `duration`. C++: `Interpolate`.
pub fn between([start, end]: [StateVector; 2], duration: f64, u: f64) -> StateVector {
    let (p0, v0) = (start.position, start.velocity * duration);
    let (p1, v1) = (end.position, end.velocity * duration);
    let (u2, u3) = (u * u, u * u * u);
    StateVector {
        position: p0 * (2.0 * u3 - 3.0 * u2 + 1.0)
            + v0 * (u3 - 2.0 * u2 + u)
            + p1 * (3.0 * u2 - 2.0 * u3)
            + v1 * (u3 - u2),
        velocity: ((p1 - p0) * (6.0 * u - 6.0 * u2)
            + v0 * (3.0 * u2 - 4.0 * u + 1.0)
            + v1 * (3.0 * u2 - 2.0 * u))
            / duration,
    }
}
```

At `u = 0` only the first factor of the position is 1 and the others are 0, at `u = 1` only the
third one. You can check in the same way that the velocities are right at both ends.

The type `Sampled` wraps any theory and remembers the last two samples:

```rust
/// A theory that is asked only every few minutes. A curve connects the answers.
#[derive(Clone, Debug)]
pub struct Sampled<E> {
    theory: E,
    epoch: f64,
    interval: f64,
    /// The number of the last interval, and the states at its two ends.
    last: Option<(f64, [StateVector; 2])>,
}

impl<E: Ephemeris> Sampled<E> {
    /// Asks `theory` at the date `epoch` and at every `interval` seconds before and after.
    pub fn new(theory: E, epoch: f64, interval: f64) -> Self {
        Self {
            theory,
            epoch,
            interval,
            last: None,
        }
    }

    /// The state at a time in seconds since the epoch.
    // DIVERGES: the original takes its samples where the simulation happens to be. Here
    // they are always at the same times, and the result does not depend on the way there.
    pub fn state_at(&mut self, seconds: f64) -> StateVector {
        let count = seconds / self.interval;
        let number = count.floor();
        let ends = match self.last {
            Some((last, ends)) if last == number => ends,
            Some((last, [_, end])) if last + 1.0 == number => {
                [end, self.sample(number + 1.0)]
            }
            Some((last, [start, _])) if last - 1.0 == number => {
                [self.sample(number), start]
            }
            _ => [self.sample(number), self.sample(number + 1.0)],
        };
        self.last = Some((number, ends));
        between(ends, self.interval, count - number)
    }

    fn sample(&self, number: f64) -> StateVector {
        self.theory
            .state_at(self.epoch + number * self.interval / DAY)
    }
}
```

It has no `if` for forward and backward, only a `match` on what is known: the same interval, the
next one, the one before, or none of these. `Sampled<E>` is generic, so it works for a planet as
well as for a moon.

In two points it differs from the original:

- **The samples are at fixed times.** The original takes a sample where the simulation happens to be
  after a jump. Then the position of a planet depends a little on the way by which you got to a
  date. In our version the same date always gives the same position, to the last digit. For a
  program whose runs can be repeated, this is worth more than the few calls it costs.
- **It measures time from its own epoch.** A date in days has only so many digits. For a date in our
  century, two neighboring numbers of type `f64` are 0.6 millionths of a second apart, and Mercury
  flies three centimeters in this time. A planet that is computed from the date alone *trembles* by
  centimeters. Nobody sees it from orbit, but a ship that stands on the ground would. The curve uses
  seconds since the start of the simulation, which are exact enough, and the trembling disappears.

> [!NOTE]
> The intervals in the files are from a time when the original interpolated in a simpler way. Its
> newest version uses the same cubic curve as we do, and with it the intervals could be a hundred
> times longer. Exercise 3 computes how long.

## At work

`ch11_planets` first asks every planet for its position on four dates between 1900 and 2090, and
compares with the ephemeris of the Jet Propulsion Laboratory, the one that real spacecraft use:

```rust
for name in [
    "Sun", "Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus",
    "Neptune",
] {
    let theory = theory(&orbiter, &system, name)?;
    print!("{name:<8}{:>6}", theory.len());
    let mut angle: f64 = 0.0;
    for (date, truth) in horizons("centuries", name) {
        let truth = StateVector::from(truth);
        let error = theory.state_at(date).position - truth.position;
        print!("{:>7.0}", error.length() / 1e3);
        angle = angle
            .max((error.length() / truth.position.length()).to_degrees() * 3600.0);
    }
    // The Sun moves around a point close to it, and an angle would mean nothing.
    match name {
        "Sun" => println!("{:>16}", "–"),
        _ => println!("{angle:>16.2}"),
    }
}
```

```text
         terms   error in km, 1900 to 2090           in arcseconds
Sun        554   1034   1303   1097   1082               –
Mercury    167    229     84     71    260            1.07
Venus       79    243    139    579    338            1.11
Earth     2564     83     60     59     47            0.12
Mars       405    560    673    441    340            0.67
Jupiter   1624    435    993   1172   1581            0.41
Saturn    2904    786    934   1816   1389            0.27
Uranus    1827   2083   6012  16313  13486            1.16
Neptune    391   3872  16012  34055  51401            2.35
```

One arcsecond is the width of a coin at a distance of four kilometers. For the inner planets we are
off by a few hundred kilometers, at most a fifth of a planet's radius. Neptune is wrong by up to
51,000 kilometers, two of its radii. That is more than the cut-off terms explain. VSOP87 was fitted
to the measurements of 1981, before any spacecraft had been there.

Why is a pilot not lost with an error of 300 kilometers? Because everything in the simulator uses
the same planets. The ship, the instruments and the gravity all believe in the same Mars.

The next table takes the Earth and cuts its series at different places:

```rust
let text = orbiter.read("Config/Earth/Data/Vsop87B.dat")?.text;
let earth = |limit| {
    let accuracy = Accuracy {
        limit,
        mean_distance: 1.0,
    };
    Vsop87::parse(&text, Variant::B, accuracy)
};
let complete = earth(0.0)?;
for limit in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8] {
    let short = earth(limit)?;
    // The largest error on a thousand days, spread over the twentieth and the
    // twenty-first century.
    let worst = (-500..500)
        .map(|step| MJD_J2000 + 73.0 * f64::from(step))
        .map(|date| {
            let error =
                short.state_at(date).position - complete.state_at(date).position;
            error.length()
        })
        .fold(0.0, f64::max);
    println!(
        "  limit {limit:.0e}: {:>4} terms, {:>9.1} km",
        short.len(),
        worst / 1e3
    );
}
println!("  all {} terms", complete.len());
```

```text
The Earth, with fewer terms:
  limit 1e-3:   12 terms,   31916.9 km
  limit 1e-4:   31 terms,   10098.2 km
  limit 1e-5:  106 terms,    1275.0 km
  limit 1e-6:  449 terms,     163.0 km
  limit 1e-7: 1539 terms,       9.9 km
  limit 1e-8: 2564 terms,       0.0 km
  all 2564 terms
```

The limits are parts of 150 million kilometers. A limit of $10^{-5}$ allows 1500 kilometers, and the
error is 1275. The estimate is honest. The Earth's file asks for $10^{-8}$, and with it for
everything there is.

Then the curve between two samples of Mercury, the fastest planet:

```text
The curve between two samples of Mercury:
  39 s              0.03 m
  1 hour            0.06 m
  6 hours          75.34 m
  1 day         19901.14 m
  4 days      5053999.02 m
```

With 39 seconds and with an hour we do not see the error of the curve at all. The few centimeters
are the date, as explained above: the comparison asks the theory with a date in days. With six hours
the curve is 75 meters off, and from there on every doubling of the interval costs a factor of 16.

At last the ellipse of Mars, now against the theory:

```text
Mars, compared with the ellipse of 1 January 2000:
  after  1 years:    98726 km
  after  2 years:    58799 km
  after  5 years:   154397 km
  after 10 years:    93182 km
  after 25 years:   170201 km
```

These are the numbers behind the first figure, by a completely different way: there we added up the
forces of four planets, here somebody did it on paper and wrote down the result as cosines.

![The inner planets at J2000, computed from mean elements. Dots on the orbits mark the perihelia.](../images/ch11-planets.svg)

## How we know

- **Against the original.** The oracle runs the original's `Vsop87.cpp` for the Sun and all eight
  planets on five dates between the years 980 and 2100. We use the same number of terms, and the
  positions and velocities agree to twelve digits. The interpolated states agree to ten.
- **Without the files.** The complete test needs the original's data. For everyone who does not have
  it, the oracle also invents a small series with random-looking numbers, in the same format, and
  reads it with three different limits.
- **Against nature.** The program `tools/horizons.py` has fetched the positions of 32 bodies from
  JPL's service *Horizons*. The first table shows the result. The oracle proves that we do the same
  as Orbiter, and only this comparison proves that Orbiter is right.

## What it leaves out

- **Pluto.** VSOP87 does not have it, and neither has the original's solar system.
- **The planets do not feel the ships,** and in this simulator they do not even feel each other. All
  their mutual pulls are already in the cosines. A solar system in which Jupiter is missing cannot
  be computed with this method.
- **SPICE.** The newest version of the original can read JPL's own files, which are far more exact.
  This follows in Volume 4, Chapter 12.

## Summary

- Planets disturb each other. The ellipse that fits today is wrong by a hundred thousand kilometers
  after a year.
- The disturbances are oscillations, and VSOP87 adds them up: $A\cos(B + CT)$, some hundreds or
  thousands for each planet. The derivative gives the velocity.
- A sum cut after $N$ terms has an error of about $2\sqrt{N}A_N$. The planet's file says how much is
  allowed.
- `Ephemeris` is a trait with one question, *where are you at this date?*, and all theories answer
  in the same frame and units.
- Between samples, a cubic curve through positions and velocities is as good as the theory itself,
  and does not tremble.

## Exercises

1. Five of the six largest oscillations in the Earth's longitude have the rates 6283.0758,
   12566.1517, 5753.3849, 7860.4194 and 77713.7715 per thousand years. Compute their periods in
   days. Which bodies are behind them? *Hint:* the Earth overtakes Jupiter every 398.9 days, and
   Venus overtakes the Earth every 583.9.
2. Test the velocities of the theory without the original: compare them with the slope between two
   positions, before and after. How does the error depend on the distance in time? *Hint:* Chapter 8
   knows this kind of difference.
3. The largest error of a cubic Hermite curve is $\frac{h^4}{384}$ times the fourth derivative. On a
   circle that is $\omega^4 r$. How far apart may the samples of the Earth be, if one meter is
   allowed? Check it with `Sampled`. The answer will be a little too good. Who disturbs it? *Hint:*
   the Earth also moves around the barycenter that it has with the Moon.
4. We never see Mars where it is, but where it was when the light left. How old is the light on 28
   December 2026 at noon, and how far has Mars moved since? *Hint:* begin with an age of zero,
   compute the distance, correct the age, and repeat.
5. When is Mars closest to the Earth after this day, and how far away is it? *Hint:* `min_by` with
   `total_cmp`, over all hours of 780 days.
