# Chapter 3 · Time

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
\mathrm{MJD} = \mathrm{JD} - 2\thinspace 400\thinspace 000.5.
$$

This is the **Modified Julian Date**. Its day 0 is 17 November 1858. Orbiter uses it everywhere, in
scenario files, in recordings and in the instruments, and so do we: a date in the simulator is an
`f64` that counts days. Here are some that you will meet again:

```text
day 0         Wed Nov 17 00:00:00 1858  MJD      0.00000
Sputnik       Fri Oct 04 19:28:34 1957  MJD  36115.81150
Moon landing  Sun Jul 20 20:17:40 1969  MJD  40422.84560
J2000         Sat Jan 01 12:00:00 2000  MJD  51544.50000
this chapter  Mon Dec 28 18:00:00 2026  MJD  61402.75000
```

Hours are fractions. Noon is .5, six in the evening .75. The difference of two dates is a
subtraction: from Sputnik to the Moon it took 4307 days.

The fourth line is the reference point of modern astronomy, **J2000**: noon on 1 January 2000.
Tables of the axes of planets and of their orbits are given for this moment, and the theories that
compute the positions of planets (Chapter 11) want to know how many centuries have passed since
then:

$$
T = \frac{\mathrm{MJD} - 51\thinspace 544.5}{36\thinspace 525}.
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
\left\lfloor \frac{153\thinspace m + 2}{5} \right\rfloor = 0,\enspace  31,\enspace  61,\enspace  92,\enspace  122,\enspace  153,\enspace  \ldots
$$

The brackets mean "round down", which is what a division of integers does. (The names of the
months remember this order, by the way. *September*, *October*, *November* and *December* are the
seventh to tenth month if you start with March, as the Romans once did.)

A year has 365 days, plus a leap day every fourth year. Julius Caesar's calendar has only this rule,
and it is a little too generous: by 1582 it had fallen ten days behind the seasons. Pope Gregory XIII
let 15 October follow 4 October, and dropped the leap days of years that can be divided by 100 but
not by 400. Put together:

```rust
/// The number of this day, counted from 17 November 1858.
const fn day_number(self) -> i32 {
    // The year begins in March, and the leap day is its last.
    let (year, month) = if self.month > 2 {
        (self.year, self.month - 3)
    } else {
        (self.year - 1, self.month + 9)
    };
    let is_julian = self.year < 1582
        || self.year == 1582
            && (self.month < 10 || self.month == 10 && self.day <= 4);
    let leap_days = if is_julian {
        year.div_euclid(4) - 2
    } else {
        year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400)
    };
    365 * year + leap_days + (153 * month + 2) / 5 + self.day - 678_882
}

/// The Modified Julian Date. C++: `date2mjd`.
pub fn mjd(self) -> f64 {
    f64::from(self.day_number())
        + f64::from(self.hour) / 24.0
        + f64::from(self.minute) / 1440.0
        + f64::from(self.second) / DAY
}
```

The last constant moves day 0 to 17 November 1858. `div_euclid` always rounds down, also for
negative years, where the operator `/` rounds toward zero and would be wrong before the year 0.

The way back divides where the way here multiplied. First, put back the leap days that Gregory
dropped. Then every fourth year is a leap year again, four years have 1461 days, and the same
trick finds the year, the month and the day:

```rust
/// The date at a Modified Julian Date, down to the second that has begun.
/// C++: `mjddate`.
// DIVERGES: the original cuts off fractions of a second, and shows a second too few
// whenever the date was rounded down. It also counts the hours before 1858 backward.
pub fn from_mjd(mjd: f64) -> Self {
    // An f64 of today's size holds a date to 0.6 µs. A second that is nearer than
    // that has begun.
    const RESOLUTION: f64 = 1e-6;
    let mut day = mjd.floor();
    let mut seconds = ((mjd - day) * DAY + RESOLUTION).floor();
    if seconds >= DAY {
        day += 1.0;
        seconds = 0.0;
    }
    let seconds = seconds as i32;
    Self::of_day(day as i32).at(seconds / 3600, seconds / 60 % 60, seconds % 60)
}

/// The inverse of [`Self::day_number`].
fn of_day(number: i32) -> Self {
    // Days since 1 March of the year 0, in a calendar where every fourth year is a
    // leap year. The Gregorian calendar has left out some: put them back.
    let days = if number < Self::FIRST_GREGORIAN_DAY {
        number + 678_883
    } else {
        let days = number + 678_881;
        let centuries = (4 * days + 3).div_euclid(146_097);
        days + centuries - centuries.div_euclid(4)
    };
    let year = (4 * days + 3).div_euclid(1461);
    let day = days - (1461 * year).div_euclid(4);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    if month < 10 {
        Self::new(year, month + 3, day)
    } else {
        Self::new(year + 1, month - 9, day)
    }
}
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
The planets' clock is ahead of the one on the wall by
  43.184 s in July 1972
  51.184 s in July 1980
  57.184 s in July 1990
  64.184 s in July 2000
  66.184 s in July 2010
  69.184 s in July 2017
  69.184 s in July 2026
```

How much does it matter? In 69 seconds the Earth moves 2000 kilometers along its orbit, but so does
everything on it and around it, and nobody near the Earth will see a difference. What counts is what
moves *against* what. In the same time the ground at the equator turns by 32 kilometers, so the shadow of an eclipse falls on
another town. A space station flies 530 kilometers. If you compare the simulator with the sky above
your house, you need the leap seconds.

The table in the code is short, and it is complete:

```rust
/// How many seconds atomic time is ahead of UTC, from the beginning of a month on.
///
/// Source: the International Earth Rotation and Reference Systems Service, Bulletin C 72
/// of July 2026. The table is complete: Resolution 5 of the General Conference on Weights
/// and Measures of 2026 ends the leap seconds on 20 May 2027.
const LEAP_SECONDS: [(i32, i32, i32); 28] = [
    (1972, 1, 10),
    (1972, 7, 11),
    (1973, 1, 12),
    (1974, 1, 13),
    (1975, 1, 14),
    (1976, 1, 15),
    (1977, 1, 16),
    (1978, 1, 17),
    (1979, 1, 18),
    (1980, 1, 19),
    (1981, 7, 20),
    (1982, 7, 21),
    (1983, 7, 22),
    (1985, 7, 23),
    (1988, 1, 24),
    (1990, 1, 25),
    (1991, 1, 26),
    (1992, 7, 27),
    (1993, 7, 28),
    (1994, 7, 29),
    (1996, 1, 30),
    (1997, 7, 31),
    (1999, 1, 32),
    (2006, 1, 33),
    (2009, 1, 34),
    (2012, 7, 35),
    (2015, 7, 36),
    (2017, 1, 37),
];
```

It is rare that a program can say this. Leap seconds have caused so many failures in computers
that the nations agreed to end them. In October 2026 the General Conference on Weights and Measures
decided, in its Resolution 5, that UTC may drift away from the turning Earth by up to an hour from 20 May
2027 on. It will take centuries to get there. The last leap second was the one at the end of 2016,
and the difference between the wall and the planets stays 69.184 seconds.

```rust
/// The seconds from atomic time to terrestrial time, fixed when atomic clocks took over.
const TT_MINUS_TAI: f64 = 32.184;

/// The seconds by which terrestrial time is ahead of UTC at the UTC date `utc`.
///
/// Before 1972, UTC had no leap seconds but steps of other sizes; the value of 1972
/// stands in for them.
// DIVERGES: the original adds 66.184 s, the difference of 2009 to 2012, to any date.
pub fn tt_minus_utc(utc: f64) -> f64 {
    let begun = LEAP_SECONDS
        .partition_point(|&(year, month, _)| Date::new(year, month, 1).mjd() <= utc);
    let (_, _, tai_minus_utc) = LEAP_SECONDS[begun.saturating_sub(1)];
    f64::from(tai_minus_utc) + TT_MINUS_TAI
}

/// From a date on the clock on the wall to one that the planets follow.
pub fn utc_to_tt(utc: f64) -> f64 {
    utc + tt_minus_utc(utc) / DAY
}

/// From the time of the planets to that on the wall.
pub fn tt_to_utc(tt: f64) -> f64 {
    // The table is in UTC, so the first guess may be on the wrong side of a leap second.
    let guess = tt - tt_minus_utc(tt) / DAY;
    tt - tt_minus_utc(guess) / DAY
}

/// The UTC date of a computer's clock, which counts seconds since the beginning of 1970
/// and leaves leap seconds out. C++: `MJD (time_t t)`.
pub fn unix_to_utc(seconds: f64) -> f64 {
    /// 1 January 1970.
    const UNIX_EPOCH: f64 = 40_587.0;
    UNIX_EPOCH + seconds / DAY
}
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
/// The time of the simulation, in seconds since its start.
///
/// While a step is computed, the world has two times: the one it shows ([`now`]) and the
/// one it is moving to ([`next`]). C++: `TimeData`, with `SimT0`, `SimT1` and `SimDT`.
///
/// [`now`]: SimClock::now
/// [`next`]: SimClock::next
#[derive(Clone, Debug)]
pub struct SimClock {
    epoch: f64,
    now: f64,
    /// The next time in two parts, so that small steps survive a large total.
    next: SplitTime,
    step: f64,
    warp: Warp,
    fixed_step: Option<f64>,
}
```

```rust
/// Starts a step, for a frame that took `frame` seconds of real time.
pub fn begin_step(&mut self, frame: f64) {
    self.warp.approach(frame);
    self.step = self.fixed_step.unwrap_or(frame) * self.warp.factor;
    self.next.advance(self.step);
}

/// Ends the step: the next time becomes the present.
pub fn end_step(&mut self) {
    self.now = self.next();
}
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
W(t) = W_0 \cdot 10^{\thinspace t/\tau},
$$

and from one frame to the next it is multiplied by $10^{\Delta t _\text{frame}/\tau}$:

```rust
fn approach(&mut self, frame: f64) {
    let growth = if self.delay == 0.0 {
        f64::INFINITY
    } else {
        10_f64.powf(frame / self.delay)
    };
    self.factor = if self.target > self.factor {
        self.target.min(self.factor * growth)
    } else {
        self.target.max(self.factor / growth)
    };
}
```

With 60 frames per second and $\tau$ = 0.5 seconds, the way from 1 to 1000 looks like this:

```text
frame      warp    step (s)    time (s)
   15      3.16      0.0527       0.488
   30     10.00      0.1667       2.030
   45     31.62      0.5270       6.908
   60    100.00      1.6667      22.333
   75    316.23      5.2705      71.111
   90   1000.00     16.6667     225.362
  105   1000.00     16.6667     475.362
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

```rust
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
// A day of frames at normal speed, after a year of simulation.
let start = 365.0 * DAY;
let frames = 24 * 60 * 60 * 60;

let mut clock = SimClock::new(MJD_J2000);
clock.jump_to(MJD_J2000 + 365.0);
let mut date = clock.date();
let mut seconds = start;
let mut seconds_f32 = start as f32;
for _ in 0..frames {
    clock.begin_step(FRAME);
    clock.end_step();
    date += FRAME / DAY;
    seconds += FRAME;
    seconds_f32 += FRAME as f32;
}
```

```text
A day in steps of 1/60 s, after a year. Lost or gained:
  seconds in an f32           -86400.000000 s
  days in an f64                  -0.468636 s
  seconds in an f64               -0.005150 s
  the clock, in two parts         +0.000001 s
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
#[derive(Clone, Copy, Debug, Default)]
struct SplitTime {
    offset: f64,
    increment: f64,
}

impl SplitTime {
    /// Seconds after which the increment moves to the offset.
    const CARRY: f64 = 1e6;

    fn advance(&mut self, step: f64) {
        self.increment += step;
        if self.increment > Self::CARRY {
            self.offset += Self::CARRY;
            self.increment -= Self::CARRY;
        }
    }

    fn total(self) -> f64 {
        self.offset + self.increment
    }
}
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
