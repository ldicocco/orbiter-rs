# Chapter 12 · Ephemerides from SPICE

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Chapters 3, 11 and 12; Chapter 10. *Orbiter:*
> `Src/Celbody/SPICE/spice.cpp`, `Kernels/`. *Programs:* `ch12_kernels`.

Where is the Moon? In Volume 1 we asked a theory: a sum of thousands of sine waves that somebody
fitted to observations in the 1980s. Mission planners ask a file. Every few years the Jet
Propulsion Laboratory integrates the whole solar system on a computer, compares the result with
radar, laser and spacecraft measurements, and publishes it. The files are called *kernels*, and
the system around them SPICE.

Orbiter can use them since 2026, with a module by Alex Frost. In this chapter our program learns to
read them without a library, because the idea behind them is simple.

**In this chapter you will learn:**

- how to store the path of a planet for centuries in a file
- why Chebyshev polynomials are better than all others for this
- how to read a binary format from the 1980s safely
- how often one has to ask, if one may interpolate

## The best polynomial

Divide the time into pieces of some days. In each piece, each coordinate is a smooth curve, and
a smooth curve is almost a polynomial. But the polynomials you know, $1, x, x^2, \dots$, are bad
building blocks: they are all nearly the same at the ends. The *Chebyshev polynomials* are made
for the job. On the interval from $-1$ to $1$,

$$
T_n(\cos\theta) = \cos n\theta ,
\qquad
T_{n+1}(x) = 2x\thinspace T_n(x) - T_{n-1}(x).
$$

![The first Chebyshev polynomials. Each swings between −1 and 1 and never leaves this band.](../images/ch12-chebyshev.svg)

Because no $T_n$ is larger than 1, a coefficient says how much its term can matter. You can
leave out the last terms and know what it costs. The error spreads evenly over the whole piece,
while a Taylor series is perfect in the middle and poor at the ends.

![The Moon on a circular orbit, four days of it in one polynomial. With degree 8 the Chebyshev series is exact to a few millimeters, a Taylor series only to less than a meter.](../images/ch12-fit.svg)

The real Moon is pushed around by the Sun and needs a few terms more.

To compute the sum, one goes backward through the coefficients (*Clenshaw's method*). The
derivative of the same series is the velocity, so position and velocity always fit together.

## Inside a kernel

A kernel for positions (SPK) consists of segments. A segment belongs to a body and the center it
is measured from: the Moon from the barycenter of Earth and Moon, the barycenter from that of
the solar system. The segment has a table of records, all of the same length, so the record for a
time $t$ is found by a division, without searching. A record holds the middle of its interval,
half its length, and the coefficients of $x$, $y$ and $z$.

This is a few pages of code. The careful part is trust: a file can be damaged, and every number
from it is checked before it is used as an address.

## From NASA to the simulator

![The way of the data. Kernels are optional: without them, the program uses the theories of Volume 1.](../images/ch12-files.svg)

The original comes with instructions for one merged file, cut from ten kernels, for the Sun, the
planets, Pluto, 29 moons and two asteroids, and the years 1800 to 2199. The kernels themselves are large, so nobody wants
to download them by accident. Our port gets a command that builds the merged file. The
kernels are published for everyone to use (check the exact terms).

## How often must one ask?

The original does not evaluate a kernel in every frame. It takes samples and puts a cubic between
them, the Hermite polynomial of Chapter 8. Each body has an interval of its own, chosen so that
the error stays below half a meter.

![The greatest error of the cubic for four bodies. The dots mark the intervals in the original's configuration files.](../images/ch12-intervals.svg)

Three of the four dots lie on the line. Somebody has done the same calculation: 300 seconds for
Phobos, 600 for Io, and 10,000 for the Moon.

Do we need this at all? A series of 13 terms for 40 bodies is little work for a computer of today.
A measurement will decide, and we expect to drop the samples.

## Outside the file

Every kernel ends somewhere. The original stops the *whole program* with `exit(1)` when the date
leaves the range. Ours goes over to the theories of Volume 1, and says so. At that moment the
planets jump by some kilometers, and the ships around them must jump along, as they do when the
date changes (Chapter 7).

## In Orbiter

The module uses CSPICE, NASA's library in C, and calls `spkgeo_c` with the frame `ECLIPJ2000`.
The result is in kilometers and in a right-handed frame, so $y$ and $z$ change places, as always
(Volume 1, Chapter 2). The configuration files also have newer masses and rotations than the
older ones. A scenario therefore gives slightly different flights with and without kernels, even
at the same position of the Moon.

## At work

`ch12_kernels` lists the segments of a file, compares the Moon with the theory of Volume 1, and
prints the difference in kilometers.

## Open questions

- There are Rust libraries for SPICE kernels, for example `anise`. Is ours worth keeping, once
  the chapter has explained how it works?
- Kernels also exist for spacecraft, such as Voyager and Cassini. Shall one fly beside them?
