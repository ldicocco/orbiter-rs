# Time

What time is it? The pilot wants the time on the wall, with hours and minutes and a date that a
colleague on the ground would also say. The planets follow a time without hours, in which no
second is ever longer than another or inserted by a committee. And the simulation has a clock of
its own, which can stand still, jump to next year, or run a hundred thousand times too fast.

These are three different things, and a program that takes one for the other is wrong by a
minute. That sounds harmless. In a minute the Earth moves 1800 kilometers along its orbit, and a
space station 460 along its own.

This chapter sorts the times out, writes the clock of the simulator, and meets a number that is
too large for its small changes. The last chapter lost hundredths of a millimeter to rounding.
This one loses a whole day.

**In this chapter you will learn:**

- how astronomers count days, and why Orbiter's dates look like 51544.5
- how a calendar becomes arithmetic
- why the clock on the wall is 69 seconds behind the planets, and why that will stay so
- how a frame of the picture becomes a step of the simulation, and what time warp does to it
- how to add small numbers to a large one without losing them

## Counting days

How many days are there from the flight of Sputnik to the landing on the Moon? With months of 28 to
31 days and leap years in between, this is a nuisance. Astronomers have avoided it for centuries:
they give every day a number. The **Julian Date** counts days since noon on 1 January 4713 BC, a
year in which three old cycles of the calendar began together, and early enough to give every date
of written astronomy a positive number. The day changes at noon, so that a night at the telescope has
one number.

Today that number has seven digits before the point, and most of them never change. When the
Smithsonian Astrophysical Observatory had to follow Sputnik in 1957, with a computer that counted
every digit, it cut the number down and let the day begin at midnight:

$$
\mathrm{MJD} = \mathrm{JD} - 2\,400\,000.5.
$$

This is the **Modified Julian Date**. Its day 0 is 17 November 1858. Orbiter uses it everywhere, in
scenario files, in recordings and in the instruments, and so do we: a date in the simulator is an
`f64` that counts days. Here are some that you will meet again:

```text
{{#include ../../code/output/ch03_clock.txt:1:5}}
```

Hours are fractions. Noon is .5, six in the evening .75. The difference of two dates is a
subtraction: from Sputnik to the Moon it took 4307 days.

The fourth line is the reference point of modern astronomy, **J2000**: noon on 1 January 2000.
Tables of the axes of planets and of their orbits are given for this moment, and the theories that
compute the positions of planets (Chapter 11) want to know how many centuries have passed since
then:

$$
T = \frac{\mathrm{MJD} - 51\,544.5}{36\,525}.
$$

A century here has 36,525 days, a hundred years of 365.25. No calendar is involved any more, and
that is the point.

## A calendar is arithmetic

People still write dates with months, so somebody has to translate. Most programs leave this to a
library, and there are good ones for Rust. We write it ourselves, because the original does, because
the rule of 1582 matters to a simulator that shows eclipses of the past, and because there is a
pretty idea in it.

The trouble is February. It is short, its length changes, and it sits near the beginning of the
year, where it moves all other months. So let the year **begin in March**. Now the leap day is the
last day of the year and disturbs nobody. Even better, the lengths of the months show a pattern:

![The months in the order of the calculation. With March first, five months always have 153 days, and February comes last.](../images/ch03-months.svg)

Five months have 153 days, or 30.6 on average. If $m$ counts the months from March, which is 0, the
number of days before the first of a month is a single expression:

$$
\left\lfloor \frac{153\,m + 2}{5} \right\rfloor = 0,\; 31,\; 61,\; 92,\; 122,\; 153,\; \ldots
$$

The brackets mean "round down", which is what a division of integers does. (The names of the
months remember this order, by the way. *September*, *October*, *November* and *December* are the
seventh to tenth month if you start with March, as the Romans once did.)

A year has 365 days, plus a leap day every fourth year. Julius Caesar's calendar has only this rule,
and it is a little too generous: by 1582 it had fallen ten days behind the seasons. Pope Gregory XIII
let 15 October follow 4 October, and dropped the leap days of years that can be divided by 100 but
not by 400. Put together:

```rust
{{#include ../../../crates/orbiter-core/src/dates.rs:count}}
```

The last constant moves day 0 to 17 November 1858. `div_euclid` always rounds down, also for
negative years, where the operator `/` rounds toward zero and would be wrong before the year 0.

The way back divides where the way here multiplied. First, put back the leap days that Gregory
dropped. Then every fourth year is a leap year again, four years have 1461 days, and the same
trick finds the year, the month and the day:

```rust
{{#include ../../../crates/orbiter-core/src/dates.rs:read}}
```

The comment `DIVERGES` belongs to the section "How we know".

## Whose second?

Now the harder question. What *is* a day? For most of history it was a turn of the Earth, and a
second was the 86,400th part of it. But the Earth is not a good clock. The tides of the Moon slow it
down, so that the day becomes about two thousandths of a second longer in a century, and winds, ice
and the liquid core make it hurry and hesitate in ways that nobody can predict. When atomic clocks arrived in the
1950s, they showed it plainly.

So there are several times:

- **TAI**, International Atomic Time, counts the seconds of atomic clocks. It never stops or jumps.
- **TT**, Terrestrial Time, is TAI plus 32.184 seconds. The odd number is there for the sake of the
  past: it continues the time that astronomers had used for the planets before atomic clocks.
- **UTC** is the time on the wall. It ticks with atomic seconds, but it has to stay close to the
  turning Earth, and so a **leap second** is inserted when the Earth has fallen behind. Since 1972
  this has happened 27 times.

![Atomic time and terrestrial time run ahead of UTC, and the gap has grown with every leap second. From 20 May 2027 on there will be no more.](../images/ch03-leap-seconds.svg)

The planets do not care about leap seconds. In the equations of this book, time flows evenly, and
the table of positions for a planet wants TT. (Strictly, it wants TDB, the time of a clock at the
center of the solar system without the gravity of the planets. By Einstein's theory it runs a
little unevenly compared with ours. The two never differ by more than two thousandths of a second,
and nobody in this book will notice.)

The gap between the two worlds is

```text
{{#include ../../code/output/ch03_clock.txt:7:14}}
```

How much does it matter? In 69 seconds the Earth moves 2000 kilometers along its orbit, but so does
everything on it and around it, and nobody near the Earth will see a difference. What counts is what
moves *against* what. In the same time the ground at the equator turns by 32 kilometers, so the shadow of an eclipse falls on
another town. A space station flies 530 kilometers. If you compare the simulator with the sky above
your house, you need the leap seconds.

The table in the code is short, and it is complete:

```rust
{{#include ../../../crates/orbiter-core/src/dates.rs:leap}}
```

It is rare that a program can say this. Leap seconds have caused so many failures in computers
that the nations agreed to end them. In October 2026 the General Conference on Weights and Measures
decided, in its Resolution 5, that UTC may drift away from the turning Earth by up to an hour from 20 May
2027 on. It will take centuries to get there. The last leap second was the one at the end of 2016,
and the difference between the wall and the planets stays 69.184 seconds.

```rust
{{#include ../../../crates/orbiter-core/src/dates.rs:scales}}
```

There is a small trap in the way back. The table says at which UTC a leap second came, but when we
start from TT we do not know the UTC yet. So `tt_to_utc` makes a first guess, which may be wrong by
one second right after a leap second, and asks the table again with the better date.

## In Orbiter

A scenario file can give its date in three ways, and all of them are in TT:

```text
Date MJD 51982.05
Date JD 2451982.55
Date JE 2001.1979466
```

(`JE` is a year with a fraction. The functions for it are in `dates.rs` as well.) When there is no
such line, `State::Read` takes the clock of your computer and adds a constant called `UTC_CT_diff`,
66.184 seconds, for "Coordinate Time". A comment beside it says that it may change when leap seconds
are added. They were, three times. The constant was right from 2009 to 2012, and since then every
flight without a date begins one, two or three seconds too early. In three seconds a space station
flies 23 kilometers. Our function takes the right number from the table.

`Astro.cpp` has the calendar, in the variant with 30.6001 instead of a fraction, a constant that you
will find in every astronomer's collection of formulas. The clock itself is the class `TimeData`. There is one,
a global variable called `td`, and more than a third of the source files of the original use it.

## The clock of the simulation

![Frames of real time become steps of the simulation. Their lengths differ, and one frame here took twice as long. While the world moves, there are two times.](../images/ch03-step.svg)

A film has 24 pictures per second. A game has as many as the computer can draw, and their distance
is never quite the same. A simulator that wants to look smooth has to follow: whenever a picture is
ready, it asks how much real time has passed since the last one, and moves its world by as much.
That is a **frame**, and the time by which the world moves is a **step**. With **time warp** the
step is a multiple of the frame:

$$
\Delta t = W \cdot \Delta t_\text{frame}.
$$

The clock keeps the books:

```rust
{{#include ../../../crates/orbiter-core/src/time.rs:clock}}
```

```rust
{{#include ../../../crates/orbiter-core/src/time.rs:step}}
```

Why two functions and not one? Because moving the world takes a while, and while it moves, the
world has two times. The planets must be computed for the *end* of the step, but the ships still
have the positions of its *beginning*. Between `begin_step` and `end_step`, `now()` and `next()` give
both, and nobody has to guess which one is meant. Chapter 17 builds the update of the world on that.

The original protects itself with a simple rule: a frame counts as a tenth of a second at most,
however long it took. If the computer sleeps for an hour, the ship should not wake up on the other
side of the Earth. That rule belongs to the program that calls the clock, not to the clock.

Two things about the design are worth a remark. The clock does not know what time it is outside: it
gets the length of a frame as an argument. Therefore a test can feed it any frames it likes, and
`set_fixed_step` makes all of them equal. This matters more than it seems. As long as the steps
depend on the speed of the computer, two flights with the same commands differ in their last digits,
and after a while in more than that. With fixed steps a flight can be repeated bit by bit.

And why do we not use Bevy's `Time`, which also has a speed? It has no dates, cannot go backward, and
would tie the physics to the engine. Our clock is 150 lines of plain Rust that a test can run
without a window.

### Time warp

Orbiter's keys `T` and `R` make time ten times faster and slower, from 0.1 to 100,000. In a
recorded flight the change can be smooth, by a factor of ten in a given time $\tau$. Then the warp
grows like

$$
W(t) = W_0 \cdot 10^{\,t/\tau},
$$

and from one frame to the next it is multiplied by $10^{\Delta t_\text{frame}/\tau}$:

```rust
{{#include ../../../crates/orbiter-core/src/time.rs:approach}}
```

With 60 frames per second and $\tau$ = 0.5 seconds, the way from 1 to 1000 looks like this:

```text
{{#include ../../code/output/ch03_clock.txt:16:23}}
```

After a second and a half of real time, more than three and a half minutes have passed. Look at the
column with the steps. At a warp of 1000 one step covers 17 seconds. At the highest warp it is 1667
seconds, almost half an hour.

![The same orbit at three time warps, with a dot for every frame at 60 frames per second. At 100,000 a frame covers more than a quarter of a revolution.](../images/ch03-warp.svg)

A low orbit then consists of three steps and a bit. If you compute gravity three times per
revolution and fly straight ahead in between, you are not in orbit. You could cut every step into a
thousand smaller ones, and at some warp the computer would no longer keep up. Chapters 8 and 9 show
how far better methods get, and Chapter 18 has Orbiter's way out.

## Small steps, large totals

Here is a clock that everybody would write:

```rust,ignore
time += step;
```

What can go wrong? Think of the decimal numbers with seven digits. The one after 1,000,000 is
1,000,001, so 1,000,000 + 0.4 is, after rounding, 1,000,000. You can add 0.4 to it for the rest of
your life. An `f32` is such a number, with 24 binary digits. After a year, the simulation time is
$3.2 \cdot 10^7$ seconds, and the next `f32` is two seconds away.

An `f64` has 53 binary digits, about 16 decimal ones, and after a year its neighbor is only
$3.7 \cdot 10^{-9}$ seconds away. That sounds like enough. But a sixtieth of a second is not a
multiple of this distance, every sum is rounded, and with steps of equal length *it is rounded in the same
direction every time*. The errors do not cancel. They march. The example lets four clocks run for a
day of simulation, one year after the start:

```rust
{{#include ../../code/examples/ch03_clock.rs:small}}
```

```text
{{#include ../../code/output/ch03_clock.txt:25:29}}
```

The `f32` has not moved at all: a day is missing after a day. The second line is the instructive one.
It is an `f64`, but it adds to the *date*. A date is a number around 50,000, and its unit is not a
second but 86,400 of them, so its grain is 0.6 millionths of a second. That is a good resolution for a
date and a bad one for a sum. It loses half a second per day. A sum of seconds loses five
thousandths, and the clock of the simulator one millionth.

![The error that collects during a day of steps, one year after the start. All of them are steps of a sixtieth of a second.](../images/ch03-rounding.svg)

The clock does what the original does. It keeps the time in two parts. The *increment* takes the small
steps and never grows beyond a million, where the grain of an `f64` is $10^{-10}$ seconds. When it
reaches the million, that million moves to the *offset*, which only ever receives whole millions and
stays exact:

```rust
{{#include ../../../crates/orbiter-core/src/time.rs:split}}
```

The two are added when somebody asks for the time. This sum is rounded too, but only once, because the
rounded result is never used for the next step. The date is computed in the same spirit, from the
beginning of the simulation and the seconds since then, freshly every time.

The rule behind this is worth remembering, for it returns with the positions of ships in Volume 2:
**keep the small changes together, away from the large total.**

## At work

All outputs of this chapter come from one program:

```sh
cargo run -p volume-1 --example ch03_clock
```

It runs the last experiment, more than five million steps for four clocks, in a fraction of a
second.

## How we know

**The clock** replays a table of the original: ten frames of different lengths while the warp rises
to 100, then fixed steps, then a jump to another date. Step, warp, time and date agree to 14 digits.

**The calendar** was compared with the original's for every day from 1303 to 2997. That is 619,000
days, too many for a file, so both programs compute a checksum of all their days, months and years,
and the two checksums are equal. Our formulas are not those of the original, and their results are.
There is also a judge that neither side has influenced: the Earth rotation service publishes its
table of leap seconds with calendar dates *and* Modified Julian Dates, and our calendar finds the
same day for all 28 entries.

**Two differences** came to light in this way. The first was found by a test that sounds too simple
to be useful: write each second of a day as an MJD, read it back, and compare. In the original
42,192 of the 86,400 seconds come back one second early. An MJD is rounded, up or down, by less than a
millionth of a second. If it was rounded down, as it is today at four in the afternoon, 16:00:00 has
become 15:59:59.9999998, and the original cuts the fraction off. Our function first adds a
microsecond. The second concerns dates before 17 November
1858, whose MJD is negative. There, the original cuts toward zero and then counts the hours backward,
so that noon on 2 March 1448 becomes 3 March, "-12:00:00". Rounding down instead of toward zero
repairs it. Neither is a tragedy. Both are typical: *the errors live where a number is negative, or
almost an integer.*

## What it leaves out

The simulated Earth turns evenly. The real one does not, and that is why leap seconds existed. So the
simulator turns the Earth to where it would be on average, and is wrong by a part of a second here
and there, which is up to a few hundred meters on the ground.

All clocks of our universe agree. In the real one, a clock in a fast ship runs slow and a clock far from
the Earth runs fast. In a GPS satellite the two effects add up to 38 millionths of a second per day,
and without a correction your phone would be lost by kilometers after one day. No ship in this book
carries a clock that is good enough to notice.

And UTC before 1972 was a different thing, with steps of other sizes. For those years our function
gives the value of 1972. It has no influence on scenarios, whose dates are in TT already.

## Summary

- A date in the simulator is a Modified Julian Date: an `f64` that counts days from 17 November 1858.
  J2000 is 51544.5.
- With the year beginning in March, five months have 153 days, and a calendar is a few divisions.
- The planets follow TT. It is ahead of UTC, the time on the wall, by 69.184 seconds. There will
  be no more leap seconds.
- A step is a frame multiplied by the time warp. While the world moves, it has two times,
  `now()` and `next()`.
- Equal steps make equal rounding errors, and these add up. Keep the small part of a sum apart
  from the large one.

## Exercises

1. Day 0 of the MJD was a Wednesday. On which day of the week did the first people land on the Moon,
   MJD 40422? On which were you born? *Hint:* only the remainder of a division by 7 matters.
2. An `f64` holds today's date to 0.63 microseconds. On which day will this become 1.26? Would seconds since
   1970 be a finer way to store a date? *Hint:* the step between neighbors doubles at powers of
   two; `f64::next_up` shows it.
3. At 60 frames per second, how many steps does an orbit at 400 kilometers have at each time warp?
   Which is the highest warp with at least a hundred? *Hint:* `Body::circular_period`.
4. While the warp grows from 1 to 1000 with $\tau$ = 0.5 seconds, 225.4 seconds of simulation pass
   in the example. Compute the time with an integral. Why is the result different, and what would
   bring them closer? *Hint:* which warp does a step use, the one at its beginning or the one at
   its end?
5. Write a type that can be parsed from a text such as `2026-12-28 18:00:00` and refuses days that
   never existed, such as 29 February 2027 and 10 October 1582. *Hint:* implement `FromStr`; a date
   that does not exist does not survive the way to an MJD and back.
