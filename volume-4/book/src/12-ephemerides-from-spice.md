# Ephemerides from SPICE

Where is the Moon? In Volume 1 we asked a theory: a sum of many waves that two astronomers in Paris
have worked out around 1980. Mission planners ask a file. Every few years the Jet Propulsion
Laboratory integrates the whole solar system, compares the result with radar, lasers and the signals
of spacecraft, and publishes it. The files are called *kernels*, and the system around them SPICE.

The original can use them since 2026, with a module by Alex Frost. It calls NASA's own library for
this, which is written in C. The idea behind the files is simple enough for a few pages of Rust, so
this chapter reads them without a library. At its end Pluto has its moons, Uranus has them at the
right places, and a flight does not stop when a file does.

![Pluto on 30 December 2026 with Charon, Nix and Hydra. The classic files of the original do not have any of them.](../images/screens/ch12-pluto.png)

**In this chapter you will learn:**

- how to store the path of a planet for centuries in a file
- why Chebyshev polynomials are the right pieces for this
- how to read an old binary format, and how not to trust it
- how to take 270 megabytes out of 7.5 gigabytes that are on somebody else's computer
- why one has to ask about Mars twice as often as one would think, because of a rock that moves it
  by 16 centimeters
- what happens to a ship when its planet leaps by 79 kilometers

## The best polynomial

Divide the time into pieces of some days. In each piece, each coordinate is a smooth curve, and a
smooth curve is almost a polynomial. But the polynomials you know, $1, x, x^2, \dots$, are bad
building blocks: near the ends they are all nearly the same. The *Chebyshev polynomials* are made
for the job. On the interval from $-1$ to $1$,

$$
T_n(\cos\theta) = \cos n\theta ,
\qquad
T_{n+1}(x) = 2x\,T_n(x) - T_{n-1}(x).
$$

![The first Chebyshev polynomials. Each swings between −1 and 1 and never leaves this band.](../images/ch12-chebyshev.svg)

The left formula says what they are, waves that somebody has bent into polynomials. The right one
follows from the sum of two cosines, and computes them without any cosine. A path is then a sum

$$
x(t) = c_0 T_0(s) + c_1 T_1(s) + \dots + c_N T_N(s),
$$

where $s$ goes from $-1$ at the beginning of the piece to $1$ at its end. Because no $T_n$ is larger
than 1, a coefficient says how much its term can matter. You can leave out the last terms and know
what it costs.

To compute the sum one goes backward, from the last coefficient to the first. This is *Clenshaw's
method*. It needs one multiplication for each term, and the same line, differentiated, gives the
slope. The slope is the velocity, so position and velocity always fit together.

```rust
{{#include ../../../crates/orbiter-core/src/chebyshev.rs:sum}}
```

Where do the coefficients come from? Measure the curve at $N + 1$ points, and there is exactly one
polynomial of degree $N$ through them. If the points lie closer together near the ends, like the
shadows of points on a half circle, the error spreads evenly over the whole piece:

```rust
{{#include ../../../crates/orbiter-core/src/chebyshev.rs:fit}}
```

`Quantity` is a small trait for things that one can add and multiply by a number. A coordinate is
one, and a vector is one, too. The next chapter fits all three coordinates at once.

A Taylor series is different. It is perfect in the middle and poor at the ends.

![The Moon on a circular orbit, four days of it in one polynomial. With degree 8 the Chebyshev series is exact to a few millimeters, a Taylor series only to less than a meter.](../images/ch12-fit.svg)

### How long may a piece be?

The answer needs only a circle. A body turns through the angle $\varphi$ while half a piece passes.
The term of degree $n$ in its Taylor series is about $a\,\varphi^n x^n / n!$, where $a$ is the
radius of the orbit. The largest part of $x^n$ is $T_n / 2^{n-1}$. So the coefficient is about

$$
\lvert c_n\rvert \approx 2a\,\frac{(\varphi/2)^n}{n!}.
$$

The factorial wins in the end, always. How soon depends on $\varphi$. In four days the Moon turns
through 53 degrees, so half a piece has $\varphi = 0.46$. Io is much faster. Its pieces are only 27
hours long, and it still turns through 114 degrees in half of one, $\varphi = 2.0$.

![The coefficients in JPL's files for one piece of the Moon and of Io, as points, and the estimate for circles, as lines. Both fall steeply, and they reach the ground at different degrees.](../images/ch12-terms.svg)

The points are from the real files. They follow the lines for a long time, and then they fall more
slowly, because the real orbits are no circles. JPL has chosen 13 coefficients for the Moon and 16
for Io. These are the numbers for one coordinate:

```text
{{#include ../../code/output/ch12_kernels.txt:19:36}}
```

The Moon's last number is a hundredth of a millimeter. Nobody knows where the Moon is to a hundredth
of a millimeter. But it makes the curve smooth, so that a program that differentiates it finds no
corners. Io's last ones are decimeters: whoever wrote this file has decided that this is enough.

## Inside a kernel

A kernel for positions (an *SPK*) consists of *segments*. A segment is the path of one body, as seen
from another one, for some time:

```rust
{{#include ../../../crates/orbiter-core/src/spk.rs:segment}}
```

All pieces of a segment have the same length, in seconds and in bytes. So the piece for a time is
found by a division, without searching. A piece has the middle of its time, half its duration, and
then the coefficients for $x$, $y$ and $z$. Some segments have coefficients for the velocity as
well.

```rust
{{#include ../../../crates/orbiter-core/src/spk.rs:evaluate}}
```

Everything else is bookkeeping. The format comes from the world of Fortran, where a file is a row of
records of the same length, here 1024 bytes. The first record says what the file is. It also says in
which order the bytes of a number are, because this is not the same on all computers. It points to
the first record of the table of contents, and this one to the next.

```rust
{{#include ../../../crates/orbiter-core/src/spk.rs:open}}
```

One part of this looks strange, the mark with the line ends. If you send a binary file through a
program that thinks it is a text, the program may change `\n` into `\r\n`, and all later bytes are
at the wrong place. To find this out, each file has every kind of line end in its head, between two
words about FTP, the program that was known for it. When the mark is damaged, so is the rest, and
you know what somebody has done.

### Trust

A kernel comes from the internet and lies on a disk for years. It can be cut off or damaged. A
library in C that believes such a file reads memory that does not belong to it. In Rust the program
panics instead, which is better, but not good: a flight should not end because of a byte. So every
number is checked before it is used as an address or as a size:

```rust
{{#include ../../../crates/orbiter-core/src/spk.rs:check}}
```

It is easy to write such checks and to forget one. The test writes a small kernel and then puts four
different values into every byte of its head and its table, one after the other. That makes 8192
damaged files. Each must be refused, or it must do no harm:

```rust
{{#include ../../../crates/orbiter-core/src/spk.rs:test_damage}}
```

What such a test cannot see is a wrong coefficient. The format has no checksum.

## A tree of centers

This is the table of contents of the small kernel that our tests use. It has 30 kilobytes, for
December 2026 and January 2027:

```text
{{#include ../../code/output/ch12_kernels.txt:1:17}}
```

The numbers are those of JPL. The planets with all their moons are 1 to 9, and what is meant is
their common center of mass, the barycenter. The Sun is 10. Then 399 is the Earth itself, the 99th
thing in the system 3, and 301 is its first moon. The barycenter of the whole solar system is 0.

Nothing here is measured from the Sun, and the Moon is not measured from the Earth. Each body has
the center that suits it best. So a question such as "where is the Moon, as seen from the Earth?"
goes up on both sides until the ways meet:

```rust
{{#include ../../../crates/orbiter-core/src/spice.rs:state}}
```

`successors` builds a list in which each element follows from the one before, here a body and its
center. For the Moon and the Earth the two ways meet in 3, and the Sun never enters the calculation.
This is good for the last digits: whoever subtracts two distances from the Sun has thrown away two
or three of them.

`take` is there because of the same distrust as before. A damaged file could say that A is measured
from B and B from A.

The axes come last. JPL measures along the equator of the Earth, in kilometers and with right-handed
axes. We need the ecliptic, meters, and left-handed ones. The first is a turn by the tilt of the
Earth's axis, and the last one exchanges $y$ and $z$, as always (Volume 1, Chapter 2):

```rust
{{#include ../../../crates/orbiter-core/src/spice.rs:ecliptic}}
```

## From NASA to the simulator

The original names ten kernels for its planets and moons. Together they have 7.5 gigabytes, and most
of it is for centuries in which you never fly, or for moons that the program does not have. The
largest file, with 1.8 gigabytes, is needed for one small moon of Neptune.

But all of this is in good order, and a web server can send a part of a file. A request says
`Range: bytes=1000-1999`, and that is what comes. So our tool does over the network what the program
does on the disk: it reads the first record, then the table of contents, then the last words of each
segment. Now it knows where the pieces for your years are, and fetches only them.

![The way of the data. Without kernels, and outside of their time, the program uses the theories of Volume 1.](../images/ch12-files.svg)

```sh
python3 tools/kernels.py                        # every body, the years 2000 to 2050
python3 tools/kernels.py --sizes                # only tell how large that will be
python3 tools/kernels.py --from 1977 --to 1990 --without Proteus Phobos Deimos
```

For fifty years this makes 273 megabytes. Proteus alone needs 73 of them, because it goes around
Neptune in 27 hours and JPL gives it ten pieces each day. The Moon needs 1.5.

The result is a folder with a kernel and with the original's own configuration files for SPICE. They
have the same names as the classic ones, `Earth.cfg` and so on, and a list of the solar system that
is longer: Ceres, Amalthea, Himalia, Phoebe, Pluto and its three moons are new. In other words, the
folder is an add-on (Chapter 10):

```sh
cargo run --release -- --add-on data/Add-ons/SPICE
```

If you put it on your own shelf of add-ons, the launchpad shows a switch for it, and you can fly
with and without NASA.

May one do this? NAIF, the group at JPL that looks after SPICE, lets everybody use the kernels.
Whoever changes one has to give it a new name and to write into it who did it. Our tool does both.

### One more source

In Volume 1 each body had a theory. Now it can have a path as well, and the path counts more:

```rust
{{#include ../../../crates/orbiter-core/src/almanac.rs:almanac}}

{{#include ../../../crates/orbiter-core/src/almanac.rs:at}}
```

A theory for Jupiter describes the barycenter of Jupiter and its moons, a path the planet itself. So
the answer has to say each time which point it means. Everything that follows in `states_at` has
stayed as it was. `at` gets the theory as a function, which it calls only if there is no path.

## How good were the theories?

Until now we could compare the theories of Volume 1 with JPL on a few days only. With the kernels we
can do it for every fifth day of fifty years. The last column is the error divided by the velocity.
It says how much too early or too late the body is:

```text
{{#include ../../code/output/ch12_theories.txt:3:37}}
```

There are three groups. The planets as far as Saturn, our Moon, and the large moons of Jupiter and
Saturn are early or late by seconds or minutes. You will not notice it, unless you aim at one of
them from another planet. (The number for the Sun means little. It moves around the barycenter with
13 meters per second.) Uranus and Neptune are worse, Neptune by more than two hours. When VSOP87 was
made, no spacecraft had yet been there, and since its discovery the planet had not gone around the
Sun once.

Most of the third group is wrong. An ellipse that never changes does not stay good for long. The
moons of Uranus are somewhere on their orbits, sometimes on the other side of the planet. The
original has theories for them, too, but only as programs for 32-bit Windows, and we could not read
these. If you want to visit Titania, take the kernels.

And how good is the kernel? Horizons, JPL's service on the web, computes with newer or older files,
as it likes. On the two days that we have from it, the moons of the other planets agree to the last
decimeter:

```text
{{#include ../../code/output/ch12_theories.txt:39:47}}
```

The planets and our Moon differ by some meters. This is how much JPL has changed its mind between
two versions.

## How often must one ask?

The original does not evaluate a kernel in every frame. It takes samples and puts a cubic curve
between them, the one from Volume 1, Chapter 11. The greatest error of such a curve is in the
middle. For a body on a circle with the radius $a$ and the rate $\omega$, and with the time $h$
between two samples, it is

$$
\varepsilon = \frac{a\,(\omega h)^4}{384}.
$$

Each body has its own interval in its configuration file, and behind each one stands the comment
`Error < 0.5m`.

![The greatest error of the cubic for four bodies on circles. The dots mark the intervals in the original's configuration files.](../images/ch12-intervals.svg)

Three of the four dots lie on the line of half a meter: 300 seconds for Phobos, 600 for Io, and
10,000 for the Moon. Somebody has done the same calculation. But Mars has 30,000 seconds, and on a
circle it could have 56,000. For the other planets it is stranger still. We can measure the real
error with the kernels:

```text
{{#include ../../code/output/ch12_intervals.txt:1:14}}
```

Jupiter needs twelve years for its orbit. A sample every three days should be enough, and the file
wants one every two hours. The reason is in the last lines of the same output:

```text
{{#include ../../code/output/ch12_intervals.txt:46:53}}
```

The barycenter of Jupiter and its moons goes around the Sun in peace. The planet does not. Its moons
pull it around by 220,000 kilometers, three times its own radius, in days and not in years. The
error grows with the fourth power of the rate, so it is the fast small motion that counts, not the
slow large one.

It even works for Mars. Phobos is a rock with a diameter of 22 kilometers. It moves Mars by 16
centimeters and the smaller Deimos by another 5, but Phobos does it three times a day. Without this
the error would be ten times smaller.

And Uranus? Its five meters are more than the comment allows. The greatest errors are all at the
places where two pieces of the path meet. There the kernel has the right position and the right
velocity, but it is a polynomial, and the higher derivatives of a polynomial are at their worst at
the ends. The cubic is not wrong about Uranus. It is wrong about the kernel's last wiggle (Exercise
5).

### Do we need this?

Samples are a way to do less work. How much work is it? For all 41 bodies the program has to add up
50 paths with 1764 coefficients. On the computer on which this was written, this takes 14
microseconds. A frame has 16,667. The theories of Volume 1 for 33 bodies need 55 microseconds,
because they compute some thousand cosines.

So we drop the samples. The program asks the file for every step, and the curve is the one that JPL
has made. The only thing that it remembers is the last piece of each path, because reading it from
the disk again would cost three times as much:

```rust
{{#include ../../../crates/orbiter-core/src/spk.rs:piece}}
```

> [!NOTE]
> **Different from the original.** It asks its kernels every few minutes and interpolates. This port
> asks in each step. The bodies differ by up to some meters, and the port has one state less that
> depends on when a flight began.

## Outside the file

Every kernel ends somewhere. The original stops the *whole program* when the date of a flight leaves
it. In its source stands code for something better, an ellipse, but it is switched off. A comment
gives the reason: there is no good way to tell the user what is happening.

Ours goes on, and it tells it. If there is a theory in Volume 1 for the body, this theory takes
over. If not, the body stays on the ellipse on which the kernel has left it:

```rust
{{#include ../../../crates/orbiter-core/src/spice.rs:edges}}
```

In the box with the time stands `No kernel` from then on. For this example a glider flies around the
Moon, 100 kilometers above the ground, while the small kernel ends:

```text
{{#include ../../code/output/ch12_end.txt}}
```

Within one second the Earth is somewhere else, 79 kilometers away, and the Moon has moved by 14
kilometers besides. The ship's orbit has changed by a decimeter.

It is worth understanding why. Our ships do not know where they are in space. They know where they
are *relative to their body*, and the forces are computed there as well (Volume 1, Chapter 17). The
place in space is a sum, and one of the two parts has changed. In a program that stores the absolute
position, the glider would now be up to 93 kilometers away from its place above the Moon, and
perhaps below the ground.

> [!NOTE]
> **Different from the original.** Its program ends with the kernel, when a flight begins outside of
> it and also when one passes its end. In orbiter-rs a theory or an ellipse takes over.

## In Orbiter

The module is `Src/Celbody/SPICE/spice.cpp`. It reads a body, an origin and an interval from the
configuration file, and calls `spkgeo_c` of CSPICE, NASA's library, with the frame `ECLIPJ2000`. The
kernels are named once, in the file of the Sun, because the library has one pool for all.

There are some things in the module that we do not need. Two of the three kernels in the list are
texts, one with leap seconds and one with how bodies turn. The library wants them for its calendar
and for the axes of bodies. We have a calendar (Volume 1, Chapter 3), and the original takes the
rotation from its configuration files anyway. The module can also estimate the mass of a system from
two states, for the ellipse that is switched off. We know the masses.

The configuration files are newer than the classic ones, and their masses and rotations are a little
different. So the same scenario gives slightly different flights with and without kernels, even
while the Moon is at the same place.

There is also a difference of clocks that both programs ignore. The time of the kernels is that of a
clock at the barycenter of the solar system. By the rules of relativity it runs a little unevenly
compared with a clock on Earth, by less than two milliseconds. Exercise 6 asks how far a planet
comes in this time.

## At work

```sh
python3 tools/kernels.py
cargo run --release -- --add-on data/Add-ons/SPICE --look-at Pluto
```

- This shows Pluto with its moons. Speed up the time, and see how Pluto itself goes around a point
  outside of it: Charon has an eighth of its mass.
- `--look-at Jupiter --date 2051-01-01T12:00` begins after the end of the file. The box with the
  time says so.
- `cargo run -p volume-4 --example ch12_kernels` prints what is in the small kernel. It needs no
  files from the internet.

## How we know

- The states are compared with those of CSPICE itself, for 81 pairs of bodies and moments and in
  both frames. They agree to four parts in $10^{15}$, which is the last digit of the numbers.
- All 54 names in the original's files and between them have the numbers that CSPICE gives them.
- CSPICE reads the files that our tool writes, and finds the same time in them.
- A damaged kernel is refused or harmless, whichever byte it is.
- The Moon is where Horizons has it, to three meters.
- A ship flies over the end of a kernel, and its orbit stays the same.

The first test is the strongest. Both programs read the same file, so there is nothing to argue
about:

```rust
{{#include ../../../crates/orbiter-core/src/spice.rs:test_cspice}}
```

## What it leaves out

- **Other kinds of paths.** JPL's planets and moons are Chebyshev series. The paths of spacecraft
  are often stored in other ways, as many small steps of the integration, for example. Such segments
  are left out.
- **Spacecraft.** There are kernels for Voyager, Cassini and many others. It would be a pleasure to
  fly beside them. They are not bodies with a mass and a surface, though, and the program has no
  place for them yet.
- **Rotation.** SPICE also knows how planets turn. We take this from the configuration files.
- **A library.** *ANISE* is a library in Rust that reads all of this and much more, and it is tested
  by people who fly spacecraft. If you need more than positions, take it. Our reader has some 380
  lines, needs nothing else, and you know now what is in it.

## Summary

- An ephemeris in a file is a row of polynomials, a new one for every few days.
- Chebyshev polynomials never leave the band from −1 to 1. So their coefficients say how exact the
  sum is, and the last ones can be left out.
- The velocity is the slope of the same series.
- On a circle the coefficients fall like $(\varphi/2)^n/n!$, where $\varphi$ is the angle in half a
  piece.
- A kernel has segments, a segment has pieces of equal length, and a division finds the right one.
- A number from a file is checked before it is used as an address.
- Moons shake their planets. This fast small motion decides how often one must ask.
- Asking for 41 bodies costs 14 microseconds, so nothing has to be interpolated.
- A ship that knows its place relative to its planet does not notice when the planet leaps.

## Exercises

1. **By hand.** Write $T_2$ and $T_3$ as ordinary polynomials. Then compute $3 + 2T_1(x) + T_2(x)$
   at $x = 0.5$ with Clenshaw's method, and check it with the cosines.
   *Hint:* $\cos\theta = 0.5$ belongs to $\theta = 60°$.
2. **Pieces for Titan.** Titan is 1,221,900 kilometers from Saturn and needs 15.95 days for its
   orbit. How long can a piece be if 13 coefficients shall be enough for a centimeter? JPL uses
   pieces of 3 days.
   *Hint:* use the estimate for the first term that is missing, and try some values for $\varphi$.
3. **A smaller file.** You can live with an error of one meter. How many coefficients of the Moon
   can you leave out? How much smaller would the segments of `winter.bsp` become?
   *Hint:* as many as possible from the end, as long as the sum of their sizes stays below a meter
   in every piece. The two times in each piece stay.
4. **Weigh the Moon.** The kernel has the Earth and the Moon as seen from their barycenter, and no
   masses. Find the ratio of the masses.
   *Hint:* what does "center of mass" mean?
5. **Uranus at the seams.** Halve the interval of Uranus three times. How should the greatest error
   change, and how does it? Do the same for Titan.
   *Hint:* `ch12_intervals` has a function `error`.
6. **Two clocks.** The time in the kernels differs from ours by $1.7\ \text{ms}\cdot\sin M$, where
   $M$ grows by 360 degrees in a year. How far is the Earth from its place at most, because we
   ignore this? How far is a ship in a low orbit?
   *Hint:* as seen from where?
