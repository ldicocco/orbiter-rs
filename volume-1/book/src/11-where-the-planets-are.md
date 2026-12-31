# Where the Planets Are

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
{{#include ../../../crates/orbiter-core/src/ephemeris.rs:ephemeris}}
```

There are no flags. The answer is always the same type, in the same frame and the same units, and
every theory has to translate its own habits. Only one question remains open, and it is answered by
a type with two values. For most planets the theory describes the center of mass of the planet *and
its moons*. For Mars the difference is less than a meter; for Jupiter it is a hundred kilometers and
more. Chapter 12 deals with it.

A series is a list of groups, one for each power of $T$, and a group is a list of terms:

```rust
{{#include ../../../crates/orbiter-core/src/vsop87.rs:series}}
```

Two things deserve a look.

**The velocity comes along for free.** The derivative of $A\cos(B + CT)$ is $-AC\sin(B + CT)$, and a
processor computes sine and cosine of the same angle together (`sin_cos`). So a term returns a pair,
the value and its rate of change, and pairs can be added like vectors. For a group with $T^k$ in
front, the product rule gives $(T^k S)' = T^k S' + k\,T^{k-1} S$. This is the line with
`power_rate`.

**`Series` and `Term` are private.** They are details of this one theory. What other modules see is
`Vsop87`, and that it is an `Ephemeris`:

```rust
{{#include ../../../crates/orbiter-core/src/vsop87.rs:state}}
```

The variant E only has to exchange $y$ and $z$ to get into Orbiter's axes. `xzy()` does exactly
that. For the variant B three unit vectors do the work. They point away from the Sun, to the north
and forward along the orbit:

```rust
{{#include ../../../crates/orbiter-core/src/gravity.rs:polar}}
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
2\sqrt{N}\,A_N.
$$

The file of every planet has a value `ErrorLimit`. We read terms until this estimate falls below it:

```rust
{{#include ../../../crates/orbiter-core/src/vsop87.rs:accuracy}}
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
{{#include ../../../crates/orbiter-core/src/vsop87.rs:parse}}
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
{{#include ../../../crates/orbiter-core/src/ephemeris.rs:between}}
```

At `u = 0` only the first factor of the position is 1 and the others are 0, at `u = 1` only the
third one. You can check in the same way that the velocities are right at both ends.

The type `Sampled` wraps any theory and remembers the last two samples:

```rust
{{#include ../../../crates/orbiter-core/src/ephemeris.rs:sampled}}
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
{{#include ../../code/examples/ch11_planets.rs:compare}}
```

```text
{{#include ../../code/output/ch11_planets.txt:1:10}}
```

One arcsecond is the width of a coin at a distance of four kilometers. For the inner planets we are
off by a few hundred kilometers, at most a fifth of a planet's radius. Neptune is wrong by up to
51,000 kilometers, two of its radii. That is more than the cut-off terms explain. VSOP87 was fitted
to the measurements of 1981, before any spacecraft had been there.

Why is a pilot not lost with an error of 300 kilometers? Because everything in the simulator uses
the same planets. The ship, the instruments and the gravity all believe in the same Mars.

The next table takes the Earth and cuts its series at different places:

```rust
{{#include ../../code/examples/ch11_planets.rs:limits}}
```

```text
{{#include ../../code/output/ch11_planets.txt:12:19}}
```

The limits are parts of 150 million kilometers. A limit of $10^{-5}$ allows 1500 kilometers, and the
error is 1275. The estimate is honest. The Earth's file asks for $10^{-8}$, and with it for
everything there is.

Then the curve between two samples of Mercury, the fastest planet:

```text
{{#include ../../code/output/ch11_planets.txt:21:26}}
```

With 39 seconds and with an hour we do not see the error of the curve at all. The few centimeters
are the date, as explained above: the comparison asks the theory with a date in days. With six hours
the curve is 75 meters off, and from there on every doubling of the interval costs a factor of 16.

At last the ellipse of Mars, now against the theory:

```text
{{#include ../../code/output/ch11_planets.txt:28:33}}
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
