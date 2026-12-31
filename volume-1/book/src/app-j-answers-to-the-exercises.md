# Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-1/code/examples`, with the name
`appj_chapter_N`, and what it prints is in `volume-1/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1

**1.** At the surface $v = \sqrt{gR} = \sqrt{1.62 \cdot 1\,738\,000} \approx 1680$ m/s. The
circumference is 10,920 kilometers, so a revolution takes 6500 seconds or 108 minutes. The Moon is
much smaller than the Earth, but its gravity is weaker in about the same proportion, and a low orbit
takes nearly as long. For a homogeneous ball, the period of the lowest orbit depends *only* on the
density.

**2.** The orbit is not a perfect circle: the simulated altitude swings around 400 kilometers.

```text
{{#include ../../code/output/appj_chapter_1.txt}}
```

The swing gets ten times smaller when the step gets ten times shorter. So the method has order 1,
like Euler's, although it behaves so much better in the long run.

**3.** With the old velocity moving the ball, every revolution ends about 95 kilometers higher than
it began. The energy grows without an engine. The numbers are in the output above.

**4.** From $v = 2\pi r / T$ and $v^2 = \mu/r$,

$$
T^2 = \frac{4\pi^2}{\mu}\,r^3.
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
\text{south} \times \text{up} = \bigl(0 \cdot 0 - (-1) \cdot 1,\; 0,\; 0\bigr) = (1, 0, 0),
$$

which is east. With the same formula, the first axis times the second gives the third, as in the
horizon itself. The frame of a base is left-handed like all others. It is the horizon, turned by 90
degrees about the vertical.

**2.** The parallel at 60° has half the radius of the Earth, and the way along it is a quarter of
its circumference:

```text
{{#include ../../code/output/appj_chapter_2.txt:2:4}}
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
{{#include ../../code/output/appj_chapter_2.txt:7:8}}
```

The numbers are east, up and north. In the right order the nose points east and 30 degrees up, and
the right wing south. In the wrong order the ship flies level toward the east, and its right wing
hangs down by 30 degrees. The climb has become a bank.

**4.** At a distance $\varepsilon$ from the pole, as an angle, the sine of the latitude is
$1 - \varepsilon^2/2$. One meter is $\varepsilon = 1.6 \cdot 10^{-7}$, and what is missing to 1 is
$1.2 \cdot 10^{-14}$, about a hundred steps of an `f64`. For a tenth of a meter it is a hundred
times less, about one step, and nothing is left of it:

```text
{{#include ../../code/output/appj_chapter_2.txt:11:16}}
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
{{#include ../../code/examples/appj_chapter_2.rs:typed}}
```

The multiplication accepts only two ways that share the frame in the middle, `B`. It is used like
this:

```rust
{{#include ../../code/examples/appj_chapter_2.rs:use}}
```

A ship that flies east over the equator has the north pole on its left, far below, and neither ahead
nor behind:

```text
{{#include ../../code/output/appj_chapter_2.txt:19:19}}
```

## Chapter 3

**1.** 40422 = 7 · 5774 + 4. Four days after a Wednesday it is Sunday, and 20 July 1969 was one. For
your birthday, take its MJD from `Date::mjd` or count from a day that you know.

**2.** The neighbors of a number between 32,768 and 65,536 are $2^{-37}$ away, and from 65,536 on it
is $2^{-36}$. As days:

```text
{{#include ../../code/output/appj_chapter_3.txt:2:6}}
```

So the grain doubles on 23 April 2038. Seconds since 1970 are finer by a factor of about three. It
is not a matter of the unit alone: a date that counts from 1970 instead of 1858 is a smaller number,
and smaller numbers have finer steps.

**3.** A revolution takes 5545 seconds, and a step takes the warp divided by 60:

```text
{{#include ../../code/output/appj_chapter_3.txt:9:14}}
```

A warp of 1000 still gives 333 steps per revolution. At 10,000 there are 33.

**4.** The warp is $W(t) = 10^{t/\tau}$, and it reaches 1000 at $t = 3\tau$. The time of the
simulation is the area under this curve:

$$
\int_0^{3\tau} 10^{t/\tau}\,dt = \frac{\tau}{\ln 10}\,(1000 - 1) = 216.9 \text{ s}.
$$

```text
{{#include ../../code/output/appj_chapter_3.txt:17:20}}
```

`begin_step` first raises the warp and then uses it for the whole step. Every step has the warp of
its end, which is larger than the average, so the sum is too large by 4 percent. With shorter frames
the difference shrinks in proportion. It does not disturb anybody, since the clock is right by
definition. The same mistake in the position of a ship would be one, and then it has a name: Chapter
8 is about it.

**5.** The three ways to fail become an `enum`, and `?` turns the error of `parse` into it:

```rust
{{#include ../../code/examples/appj_chapter_3.rs:parse}}
```

```text
{{#include ../../code/output/appj_chapter_3.txt:23:28}}
```

The fourth text is unfair. 31 December 2016 did have a second 23:59:60, the last leap second. An MJD
has no place for it, because it divides every day into 86,400 parts. So the program is wrong, and
since there will be no more leap seconds, it will not become more wrong.

## Chapter 4

**1.** Nine.

```text
{{#include ../../code/output/appj_chapter_4.txt:1:4}}
```

Just above 1000, the neighbors of an `f32` are $6 \cdot 10^{-5}$ away. With eight digits the decimal
numbers are $10^{-4}$ apart, so some of them have to stand for two `f32`.

**2.** The first column is the formula as it stands, the second one is $2\,(\sin(x/2)/x)^2$:

```text
{{#include ../../code/output/appj_chapter_4.txt:6:11}}
```

At $x = 10^{-8}$ the cosine is $1 - 5 \cdot 10^{-17}$, and the nearest `f64` is 1. The difference is
0, and nothing that comes afterward can repair it. The second formula subtracts nothing.

**3.** At 52.5 degrees the original gives 10,008 kilometers, and the shortest way has 5670:

```text
{{#include ../../code/output/appj_chapter_4.txt:13:17}}
```

The way along the parallel is longer than that, except on the equator, which is a great circle
itself. That is why flights from Europe to America pass over Greenland.

**4.** The type has two fields, and `Sum` is a fold:

```rust
{{#include ../../code/examples/appj_chapter_4.rs:kahan}}
```

```text
{{#include ../../code/output/appj_chapter_4.txt:19:21}}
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

**1.** A jump of half a meter starts with $\sqrt{2 g h} = 3.13$ m/s. For the same density $\varrho$,
the mass grows like $R^3$, so $v = \sqrt{2GM/R}$ grows like $R$:

```text
{{#include ../../code/output/appj_chapter_5.txt:1:3}}
```

A mountain of rock with a diameter of less than five kilometers. There are many asteroids of this
size, and nobody should jump there without a rope.

**2.** The energy is $(v^2 - v_\text{esc}^2)/2$, and far away it is $v_\infty^2/2$. So the *squares*
are subtracted, not the speeds:

```text
{{#include ../../code/output/appj_chapter_5.txt:5:8}}
```

One percent more, 109 m/s, becomes 1538 m/s. This is why probes to other planets start their engines
close to the Earth. In Volume 2 it is called the Oberth effect.

**3.** From $v^2/2 - \mu/R = -\mu/r$ follows $r = -\mu/\varepsilon$:

```text
{{#include ../../code/output/appj_chapter_5.txt:10:13}}
```

At 1 kilometer per second, nobody would notice that gravity gets weaker. At 10 the ball flies five
times as high as with constant gravity. At 11.2 it does not come back.

**4.**

```text
{{#include ../../code/output/appj_chapter_5.txt:15:16}}
```

The point is just outside the Sun. In twelve years, one revolution of Jupiter, the Sun moves around
it on a circle that is a little larger than itself. The star approaches and recedes with 12 m/s, and
its light changes color by very little. The first planet of another sunlike star was found in this
way in 1995.

**5.** Put the two formulas into the product:

$$
\mathbf{r}' \times \mathbf{v}' = (\mathbf{r} + \mathbf{v}'\Delta t) \times \mathbf{v}' = \mathbf{r} \times \mathbf{v}' = \mathbf{r} \times (\mathbf{v} + \mathbf{a}\,\Delta t) = \mathbf{r} \times \mathbf{v}.
$$

Twice a product of parallel vectors disappears, the first time $\mathbf{v}' \times \mathbf{v}'$ and
the second time $\mathbf{r} \times \mathbf{a}$. With the lines exchanged, the position moves with
the old velocity and the velocity changes with the old acceleration, both at once. Then the product
$\mathbf{v}\,\Delta t \times \mathbf{a}\,\Delta t$ is left over, and it does not vanish.

## Chapter 6

**1.** From $T = 2\pi\sqrt{a^3/\mu}$ follows $a = \sqrt[3]{\mu\,(T/2\pi)^2}$, with $T$ = 86,164
seconds:

```text
{{#include ../../code/output/appj_chapter_6.txt:1:2}}
```

After 24 hours the Earth has turned by 361 degrees, because it has moved on around the Sun (Chapter
13). A satellite with a period of 24 hours would drift to the west by one degree per day.

**2.** $\nu = 90°$ gives $E$, $E$ gives $M$, and $M/\pi$ is the share of half a year:

```text
{{#include ../../code/output/appj_chapter_6.txt:4:5}}
```

The near half is around the beginning of January. So the northern half of the Earth has the shorter
winter, by several days, and the southern half the shorter summer.

**3.** 49 times. Every look gives one binary digit, and $\log_2(\pi/10^{-14})$ is 48.2:

```text
{{#include ../../code/output/appj_chapter_6.txt:7:9}}
```

Newton's method needs five steps for the same. But bisection cannot fail, and it needs no
derivative. Many libraries combine the two.

**4.**

```rust
{{#include ../../code/examples/appj_chapter_6.rs:starts}}
```

The first number is the largest count of steps, and the second one says how often there was no
solution after 50:

```text
{{#include ../../code/output/appj_chapter_6.txt:11:16}}
```

$E = \pi$ never fails. There the curve of Kepler's equation is steepest, and coming from there,
Newton's method always approaches from the same side. $M + e\sin M$ is what one gets from putting
$E = M$ into the sine. It is even better, and costs one sine.

**5.**

```text
{{#include ../../code/output/appj_chapter_6.txt:18:23}}
```

Near the periapsis $\cos\nu$ is almost 1, and the difference from 1, which contains the angle, has
only a few digits left. At $E = 10^{-8}$ it has none, and the ship seems to stand at the periapsis.
The arc tangent is exact at all sizes.

## Chapter 7

**1.**

```text
{{#include ../../code/output/appj_chapter_7.txt:1:2}}
```

From $T$ follows $a$ by the third law, and $e = 1 - r_p/a$. The satellite rushes through the south
in less than an hour, and hangs high above the north for the rest. With a period of half a turn of
the Earth it appears over the same two places every day. Three of them are enough to have one in the
sky all the time.

**2.** At both points $\mathbf{r}$ and $\mathbf{v}$ are at a right angle, so $h = r v$. Since $h$ is
the same, $r_p v_p = r_a v_a$. For the comet:

```text
{{#include ../../code/output/appj_chapter_7.txt:4:5}}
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
{{#include ../../code/output/appj_chapter_7.txt:7:14}}
```

**4.** Differentiate the three terms. The first gives
$2(\mathbf{v}\cdot\mathbf{a})\,\mathbf{r} + v^2\,\mathbf{v}$. The second gives
$-(v^2 + \mathbf{r}\cdot\mathbf{a})\,\mathbf{v} - (\mathbf{r}\cdot\mathbf{v})\,\mathbf{a}$, and the
third $-\mu\,\mathbf{v}/r + \mu\,\dot r\,\mathbf{r}/r^2$. The terms with $v^2\,\mathbf{v}$ cancel.
Now put in $\mathbf{a} = -\mu\,\mathbf{r}/r^3$. With $w = \mathbf{r}\cdot\mathbf{v}$, the terms
along $\mathbf{r}$ have the factors $-2\mu w/r^3$, $\mu w/r^3$ and $\mu w/r^3$, and their sum is
zero. Along $\mathbf{v}$ there are $\mu/r$ and $-\mu/r$. Nothing is left.

**5.**

```rust
{{#include ../../code/examples/appj_chapter_7.rs:line}}
```

```text
{{#include ../../code/output/appj_chapter_7.txt:17:17}}
```

## Chapter 8

**1.** Three times the step gives $3^4 = 81$ times the error, 1.4 meters, and six times the step
gives $6^4 = 1296$ times, 22 meters. The table has 1.6 and 29.5. The larger the step, the more the
terms of higher order join in.

**2.** A half step with the first rate and another half with the second one is the same as a whole
step with their mean:

```rust
{{#include ../../code/examples/appj_chapter_8.rs:heun}}
```

```text
{{#include ../../code/output/appj_chapter_8.txt:3:5}}
```

**3.** A step of about 0.2 seconds, with an error of half a micrometer:

```text
{{#include ../../code/output/appj_chapter_8.txt:7:13}}
```

With a million steps the result is worse than with thirty thousand, and it takes thirty times as
long.

**4.** A type with one number and a trait with one line:

```rust
{{#include ../../code/examples/appj_chapter_8.rs:cooling}}
```

```text
{{#include ../../code/output/appj_chapter_8.txt:15:20}}
```

A single step makes the tea stop at half of its warmth. With every halving of the step the error
becomes about four times smaller, and Heun's method did not have to know what tea is.

**5.** The two halves have an error of $2 \cdot E/2^5 = E/16$ together. The difference between the
two results is $E - E/16 = \frac{15}{16}E$, so $E$ is 16/15 of it.

```rust
{{#include ../../code/examples/appj_chapter_8.rs:doubling}}
```

```text
{{#include ../../code/output/appj_chapter_8.txt:22:25}}
```

The estimate is right to one percent even for a step of five minutes. It costs eleven looks instead
of four. That is why methods like that of Dormand and Prince were invented: they make the estimate
from looks which they need anyway.

## Chapter 9

**1.** With $h = \Delta t$ and the state as a column $(x, v)$:

$$
\text{kick} = \begin{pmatrix} 1 & 0 \\ -h & 1 \end{pmatrix}, \qquad
\text{drift} = \begin{pmatrix} 1 & h \\ 0 & 1 \end{pmatrix}, \qquad
\text{Euler} = \begin{pmatrix} 1 & h \\ -h & 1 \end{pmatrix}.
$$

The first two determinants are 1. Euler's is $1 + h^2$. With 60 steps per turn, $h = 2\pi/60$, and
after a turn the area has grown by $(1 + h^2)^{60} \approx 1.92$. It has almost doubled.

**2.** Three leapfrogs in a row are: half drift, kick, drift, kick, drift, kick, half drift. Three
steps of Chapter 1 are: kick, drift, kick, drift, kick, drift. Apart from the first and the last
half drift this is the same chain. So the positions of Chapter 1 after its drifts are those that the
leapfrog has *in the middle* of its steps. Both follow the same path, and only the labels with the
times are shifted by half a step.

**3.** The symplectic ones do, up to a few millionths of a meter:

```rust
{{#include ../../code/examples/appj_chapter_9.rs:back}}
```

```text
{{#include ../../code/output/appj_chapter_9.txt:1:6}}
```

A leapfrog reads the same from left to right and from right to left, so a step with $-\Delta t$
undoes exactly what the step with $\Delta t$ did. The trial steps of RK4 look in one direction only.

**4.** Up to a warp of 1000 the error is far below a millimeter, and even at the highest warp it is
15 millimeters:

```text
{{#include ../../code/output/appj_chapter_9.txt:8:12}}
```

**5.** $w_1 = 1.35121$ and $w_0 = -1.70241$. The sum of the third powers must vanish, and that is
impossible if all numbers are positive. At least one step of the chain has to go backward. This is
true for all symplectic chains of an order higher than 2.

## Chapter 10

**1.** Four numbers and two mistakes:

```text
{{#include ../../code/output/appj_chapter_10.txt:2:7}}
```

The first four show why "it is accepted" is not "it is right". None of them is what the author
meant.

**2.** The list of known keys is the only thing that can tell a mistake from a key for another
program:

```rust
{{#include ../../code/examples/appj_chapter_10.rs:unknown}}
```

```text
{{#include ../../code/output/appj_chapter_10.txt:9:9}}
```

It is a warning and not an error, because authors of add-ons have always written their own keys into
the files of planets.

**3.** Saturn would float:

```text
{{#include ../../code/output/appj_chapter_10.txt:11:16}}
```

Nereid and Proteus are only a guess: exactly the same round density for two very different moons
says that somebody knew the size and invented the mass.

**4.** From $T = 2\pi\sqrt{a^3/\mu}$ follows $a = \sqrt[3]{\mu\,(T/2\pi)^2}$:

```rust
{{#include ../../code/examples/appj_chapter_10.rs:synchronous}}
```

```text
{{#include ../../code/output/appj_chapter_10.txt:18:19}}
```

The wrong number in the file moves the synchronous orbit by 76,000 kilometers.

**5.** The period is missing for an open orbit, a parabola or hyperbola, and the type `Option`
reminds us of it:

```text
{{#include ../../code/output/appj_chapter_10.txt:21:23}}
```

**6.** No. The bodies may repeat, but the *keys* get longer with every call: after `Earth:Moon1` the
function looks for `Earth:Moon1:Moon1`, then for `Earth:Moon1:Moon1:Moon1`. A file has only so many
lines, and the first key that is not there ends the search. The result would be an Earth with an
Earth as its moon, which is what the file says.

## Chapter 11

**1.** A rate $C$ per thousand years belongs to the period $2\pi/C$:

```text
{{#include ../../code/output/appj_chapter_11.txt:2:6}}
```

The first is the year and the second half a year: together they are the ellipse. The third is the
time between two overtakings of Jupiter. The fourth is *half* the time between two of Venus. The
last is the month from new moon to new moon: the Moon swings the Earth around.

**2.** The slope between two positions is a difference of order 2. A ten times shorter time makes
the error a hundred times smaller:

```rust
{{#include ../../code/examples/appj_chapter_11.rs:slope}}
```

```text
{{#include ../../code/output/appj_chapter_11.txt:8:10}}
```

If the derivative in the code had a mistake, the error would stop falling at the size of this
mistake.

**3.** From $\frac{h^4}{384}\,\omega^4 r = 1$ m follows $h = 9.9$ hours. The test finds more:

```text
{{#include ../../code/output/appj_chapter_11.txt:12:13}}
```

The Earth circles the barycenter of the Earth and the Moon, only 4700 kilometers away, but thirteen
times faster than it circles the Sun. The fourth derivative contains the *fourth* power of this
rate, and the small circle counts as much as the large one.

**4.** A few repetitions are enough, because Mars is ten thousand times slower than light:

```rust
{{#include ../../code/examples/appj_chapter_11.rs:light}}
```

```text
{{#include ../../code/output/appj_chapter_11.txt:15:19}}
```

Mars has moved by three times its radius. The simulator shows it where it *is*, as the original
does.

**5.** On 20 February 2027:

```rust
{{#include ../../code/examples/appj_chapter_11.rs:closest}}
```

```text
{{#include ../../code/output/appj_chapter_11.txt:21:21}}
```

This is one of the more distant meetings. In August 2003 Mars came as close as 55.8 million
kilometers. Its orbit is an ellipse after all.

## Chapter 12

**1.** The multiples in the table are the weights of a sum, and the sum is a rate in degrees per
day:

```rust
{{#include ../../code/examples/appj_chapter_12.rs:periods}}
```

```text
{{#include ../../code/output/appj_chapter_12.txt:2:5}}
```

27.55 days are the month from perigee to perigee. The variation takes half the time from new moon to
new moon, because the Sun's pull has the same effect on both sides of the Earth. The evection is
slower than a month, because its angle contains $l$ with a minus sign.

**2.** Yes, our Moon is the only one:

```rust
{{#include ../../code/examples/appj_chapter_12.rs:sun}}
```

```text
{{#include ../../code/output/appj_chapter_12.txt:8:11}}
```

It is far away from a light planet that is close to the Sun. Seen from the Sun, its path is almost
the Earth's, and it bends toward the Sun everywhere, even at new moon.

**3.** On 22 January 2027:

```rust
{{#include ../../code/examples/appj_chapter_12.rs:full}}
```

```text
{{#include ../../code/output/appj_chapter_12.txt:14:14}}
```

Calendars give 12:17 UTC. An error of 40 kilometers in the Moon's place, which it flies in 40
seconds, cannot be seen there.

**4.** One such evening is in these 35 years:

```rust
{{#include ../../code/examples/appj_chapter_12.rs:alone}}
```

```text
{{#include ../../code/output/appj_chapter_12.txt:17:17}}
```

There are a few more occasions on which a moon stands beside Jupiter, but in its shadow. To find
them, do the same with the line from the Sun to Jupiter, on the far side of the planet.

**5.** Kepler's third law makes the orbit 26 kilometers smaller:

```rust
{{#include ../../code/examples/appj_chapter_12.rs:ariel}}
```

```text
{{#include ../../code/output/appj_chapter_12.txt:20:21}}
```

After two years the error is 341 kilometers instead of 70,890. Whoever writes a file for a moon
should therefore choose the semi-major axis such that the *period* is right, even if a measurement
of the distance gives something else.

## Chapter 13

**1.** The rotation and the way around the Sun would work together, and the day would be almost
eight minutes shorter:

```text
{{#include ../../code/output/appj_chapter_13.txt:2:3}}
```

The Earth turns 366.26 times in a year among the stars. If it turns forward, the way around the Sun
takes one of these days away. If it turns backward, it adds one.

**2.** The angles in degrees:

```rust
{{#include ../../code/examples/appj_chapter_13.rs:stars}}
```

```text
{{#include ../../code/output/appj_chapter_13.txt:6:10}}
```

When the pyramids were built, the pole was at Thuban, a weak star in the constellation Draco.
Polaris comes nearest around 2100. Then it moves away, and in the year 13,700 bright Vega is five
degrees from the pole. (The stars move a little, too, and we left this out.)

**3.** The nearer to the equator, the better:

```text
{{#include ../../code/output/appj_chapter_13.txt:13:15}}
```

This is why Europe launches its rockets in South America.

**4.** Two frames in a row, and a search for the change of sign:

```rust
{{#include ../../code/examples/appj_chapter_13.rs:sunrise}}
```

```text
{{#include ../../code/output/appj_chapter_13.txt:18:19}}
```

An almanac for London gives 8:06 and 15:58. If you try it for your own town, do not forget the time
zone.

**5.** With the period of the file, a balloon needs an acceleration of 15 m/s² toward the axis, more
than half of Jupiter's gravity:

```text
{{#include ../../code/output/appj_chapter_13.txt:22:23}}
```

Gravity at the equator is $GM/r^2 = 25.9$ m/s². A visitor to the simulator's Jupiter would feel only
11 of it, and to enter an orbit from the clouds would need 10 kilometers per second instead of 30.
The real clouds move at 12.3 kilometers per second.

## Chapter 14

**1.** For Phobos, there is little room:

```rust
{{#include ../../code/examples/appj_chapter_14.rs:room}}
```

```text
{{#include ../../code/output/appj_chapter_14.txt:2:3}}
```

L1 and L2 are 5.5 kilometers above the ground of Phobos, and Phobos is not round: its longest radius
is 13 kilometers. Orbits near L1 and L2 are not stable either. A probe that wants to stay with
Phobos goes around Mars, on nearly the same orbit, and from Phobos this looks like a wide ellipse.
(The simple formula for the distance of L1 and L2 is $a\sqrt[3]{m/3M}$, and its result is known as
the *Hill radius*.)

**2.** The Sun is at $1.5\cdot 10^{11}$ meters, and there an `f64` has steps of three hundredths of
a millimeter. For a ship that is one meter from the origin this leaves five digits:

```text
{{#include ../../code/output/appj_chapter_14.txt:6:9}}
```

For a ship in orbit eleven digits are left, and they would be enough. The better formula is needed
for small distances, such as those between two ships.

**3.** From day 12 to day 22 the distance grows from 1 to 1000 kilometers, by three powers of ten in
ten days. So it needs 3.3 days for a factor of ten. The rounding error is $6\cdot 10^{-8}$ meters.
From there to $10^6$ meters there are 13.2 powers of ten, and these are 44 days.

**4.** The Earth looks smaller than the Sun:

```text
{{#include ../../code/output/appj_chapter_14.txt:12:13}}
```

It would never be dark, but the Sun would be a thin ring, and the panels would lose most of their
power. The full shadow of the Earth ends 1.38 million kilometers behind it, before L2.

**5.** One circle, one loop:

```rust
{{#include ../../code/examples/appj_chapter_14.rs:heavy}}
```

```text
{{#include ../../code/output/appj_chapter_14.txt:16:21}}
```

At 0.038 the ship stays within a few hundred-thousandths, at 0.039 it is on its way out. No pair of
planet and moon in the solar system comes near this limit, except for Pluto and Charon: Charon has
11 percent of their mass, and nothing stays in its L4.

## Chapter 15

**1.** The plane moves against the rotation of the Earth, so the two rates add up:

```rust
{{#include ../../code/examples/appj_chapter_15.rs:window}}
```

```text
{{#include ../../code/output/appj_chapter_15.txt:2:3}}
```

The launch comes 24 minutes earlier every day. Those who follow the flights to the ISS know this
number.

**2.** Mars is almost twice as flat as the Earth, and its year is longer, so the inclination is
nearer to 90 degrees:

```text
{{#include ../../code/output/appj_chapter_15.txt:6:7}}
```

The Mars Reconnaissance Orbiter flies at 93 degrees and passes over every place at three in the
afternoon.

**3.** With the measured numbers the bulge explains 39 of the 45 seconds:

```text
{{#include ../../code/output/appj_chapter_15.txt:10:11}}
```

The rest comes from the other moons. The bulge in the file would make Ariel 138 seconds faster,
three times too much. So it does not help to switch on nonspherical gravity for the moons of Uranus.
In the original it would not help anyway: the moons go where their ellipses say, and only ships feel
the bulge.

**4.** One day, in steps of 30 seconds:

```rust
{{#include ../../code/examples/appj_chapter_15.rs:energy}}
```

```text
{{#include ../../code/output/appj_chapter_15.txt:14:17}}
```

The energy stays the same if you count the potential of the bulge. The vector $\mathbf{h}$ changes
its direction by four degrees, but its part along the axis is constant. Emmy Noether showed in 1918
that each symmetry has such a constant. A planet that looks the same at all times keeps the energy,
and one that looks the same from all sides of its axis keeps this part of $\mathbf{h}$. With all
lumps, neither is true: a planet that turns can change the energy of a satellite.

**5.** A pull to the east makes the orbit larger and the satellite *slower*, so it falls behind to
the west. The size of the pull tells the cost:

```rust
{{#include ../../code/examples/appj_chapter_15.rs:stay}}
```

```text
{{#include ../../code/output/appj_chapter_15.txt:20:28}}
```

This is not much. Moon and Sun tilt the orbit by almost one degree per year, and to correct that
costs about 50 m/s. Most satellites use nearly all of their fuel for it.

## Chapter 16

**1.** Follow `Orbits` until there is none:

```rust
{{#include ../../code/examples/appj_chapter_16.rs:chain}}
```

The function of Bevy is `iter_ancestors`. It works for every relationship, and it would never end if
two bodies went around each other.

**2.** Every planet with moons is a row:

```rust
{{#include ../../code/examples/appj_chapter_16.rs:families}}
```

```text
{{#include ../../code/output/appj_chapter_16.txt:5:11}}
```

Our Moon has more than one percent of the mass of its planet. For the giants it is one or two parts
in ten thousand, and surprisingly similar for all of them. Nobody planned this. It seems to follow
from the way in which moons grow in the disk around a young planet.

**3.** The Moon leaves the table of the bodies without satellites:

```text
{{#include ../../code/output/appj_chapter_16.txt:14:15}}
```

The Moon now stands in the table of the planets with moons, behind Neptune and far behind these
first twelve. (The program copies the bodies into an empty world first, where no library has a
history of its own.) Nereid was the last row of its old table, and has filled the gap. So a
satellite of the Moon changes the place of a moon of Neptune. This is the reason why a query
promises nothing.

**4.** A component, a system, and a place in the schedule:

```rust
{{#include ../../code/examples/appj_chapter_16.rs:comet}}
```

```rust
{{#include ../../code/examples/appj_chapter_16.rs:halley}}
```

The comet moves after the bodies of the catalogue, because it needs the Sun at the end of the step.
It is 35.0 astronomical units from the center, behind Neptune, and moves at one kilometer per
second. It was at its aphelion in December 2023. The library did not have to know that there are
comets.

**5.** `linked_spawn` belongs to the list:

```rust
{{#include ../../code/examples/appj_chapter_16.rs:tank}}
```

A tank is a part of the ship and has no life without it. A docked ship was there before, and it will
fly on if the other one is removed.

## Chapter 17

**1.** The neighbor of a date is 0.63 microseconds away:

```rust
{{#include ../../code/examples/appj_chapter_17.rs:date}}
```

```text
{{#include ../../code/output/appj_chapter_17.txt:2:4}}
```

So the Earth does not glide, it goes in tiny jumps of up to two centimeters around its true place. A
ship in its orbit is described relative to the Earth, and jumps with it. What it can notice is that
the Sun and the Moon stand two centimeters beside their places, and no tide is that sensitive. In
the original, ships are integrated in the global frame, and there the Earth really trembles under
them, by about a billionth of the radius of a low orbit.

**2.** Rotate the list of ships by one in every frame:

```rust
{{#include ../../code/examples/appj_chapter_17.rs:turns}}
```

```text
{{#include ../../code/output/appj_chapter_17.txt:7:11}}
```

It is better and still wrong. The pair now gets faster instead of slower, by 1.4 meters per second,
and on top of this the band pulls the ships together. A mistake that is distributed fairly is still
a mistake.

**3.** Outside of the phases a system can run before the step or after it:

```text
{{#include ../../code/output/appj_chapter_17.txt:14:17}}
```

```rust
{{#include ../../code/examples/appj_chapter_17.rs:recorder}}
```

Before `Publish`, `State` belongs to `now()`. After it, `State` belongs to `next()`, because the
clock ends its step last. The wrong pairs are wrong by one step, and at a second per step that means
up to 96 meters in height.

**4.** The careless comet writes `NextState` in no particular order with the ships, and Bevy cannot
know that no comet is a ship. We let it move after the forces. Two autopilots of Volume 4 work in
that phase, need the whole world for themselves, and would race with any system beside them:

```rust
{{#include ../../code/examples/appj_chapter_17.rs:comets}}
```

```rust
{{#include ../../code/examples/appj_chapter_17.rs:races}}
```

```text
{{#include ../../code/output/appj_chapter_17.txt:20:22}}
```

Both repairs work. The filter is better. It says what we know, and the two systems may even run at
the same time.

**5.** The bulge changes the period and turns the plane of the orbit:

```text
{{#include ../../code/output/appj_chapter_17.txt:25}}
```

This is why the option for nonspherical gravity matters to somebody who wants to meet a space
station.

## Chapter 18

**1.** One percent of the period, times 60 frames:

```rust
{{#include ../../code/examples/appj_chapter_18.rs:warps}}
```

```text
{{#include ../../code/output/appj_chapter_18.txt:2:5}}
```

The original raises the warp by factors of ten. So a ship in a low orbit is stabilized from 10,000
on, a geostationary satellite only at the highest warp, and a ship between the planets never.

**2.** With a constant acceleration of 1, the speed at a stage should be the time of this stage, and
is less by the number that was left out. The place at the end is the sum of the speeds with their
weights:

```rust
{{#include ../../code/examples/appj_chapter_18.rs:push}}
```

```text
{{#include ../../code/output/appj_chapter_18.txt:8}}
```

This is the same number that came out of the original's own code. Two independent ways to the same
six digits are a proof that we understood the mistake.

**3.** Only 59,000 kilometers, less than a sixth of the way to the Moon:

```text
{{#include ../../code/output/appj_chapter_18.txt:11:13}}
```

It is the Sun that sets the limit, in all directions, because its full pull is always there. A ship
at 100,000 kilometers is therefore integrated at any warp. This does no harm. Its revolution takes
more than three days, and a step of 28 minutes is short for it.

**4.** Turning the plane is one line, if you get the sign right. The frame is left-handed:

```rust
{{#include ../../code/examples/appj_chapter_18.rs:jump}}
```

```text
{{#include ../../code/output/appj_chapter_18.txt:16:19}}
```

Now the plane is right to 0.15 degrees, and the ship is still a third of a revolution away from its
place. The bulge also changes the time of a revolution, by 11.7 seconds. After 155 revolutions this
adds up to half an hour. A good jump needs a *mean* ellipse, from which all quick changes during a
revolution have been removed. Programs that predict the places of satellites do just that.

**5.** Twice as many parts should make the error of RK8 about $2^8 = 256$ times smaller:

```rust
{{#include ../../code/examples/appj_chapter_18.rs:parts}}
```

```text
{{#include ../../code/output/appj_chapter_18.txt:22:28}}
```

From 10 to 20 the factor is 525, even better than expected. From 30 on there is no progress. What is
left are fractions of a millimeter from the rounding of the numbers, and they get no better with
more work. So 30 is where the method ends and `f64` begins.

## Chapter 19

**1.** Rounding is a function on lines:

```rust
{{#include ../../code/examples/appj_chapter_19.rs:round}}
```

```text
{{#include ../../code/output/appj_chapter_19.txt:2:3}}
```

A position that is wrong by half a millimeter stays wrong by about that much. A speed that is wrong
by 0.05 millimeters per second changes the size of the orbit and therefore the period, and this adds
up. For a nearly circular orbit there is a rule: the ship gets ahead or behind by three times the
way that the difference in speed would make alone. In a day, that is up to 13 meters.

**2.** They are not the same, and they are:

```rust
{{#include ../../code/examples/appj_chapter_19.rs:halves}}
```

```text
{{#include ../../code/output/appj_chapter_19.txt:6:7}}
```

A date has a grain of 0.6 microseconds, in which the Earth moves by almost two centimeters. The two
flights round their dates differently. The ISS, however, remembers its place relative to the Earth,
and there nothing has happened.

**3.** About a third:

```rust
{{#include ../../code/examples/appj_chapter_19.rs:count}}
```

```text
{{#include ../../code/output/appj_chapter_19.txt:10:11}}
```

And 82 of the 92 words mean nothing to us. That is why the port edits files and does not write new
ones.

**4.** The answer is `DeltaGlider`:

```rust
{{#include ../../code/examples/appj_chapter_19.rs:focus}}
```

**5.** The stone keeps the speed of the top of the tower, and lands in the east:

```rust
{{#include ../../code/examples/appj_chapter_19.rs:tower}}
```

```text
{{#include ../../code/output/appj_chapter_19.txt:17:19}}
```

For 100 meters the formula gives 2.2 centimeters, too. This was one of the first ways to show the
rotation of the Earth without looking at the sky. Around 1800, people dropped lead balls in church
towers and in mines. The wind is a problem, and it is hard to let go of a ball without pushing it.

## Chapter 20

**1.** The step changes only at powers of two, so it is enough to look at these:

```rust
{{#include ../../code/examples/appj_chapter_20.rs:map}}
```

```text
{{#include ../../code/output/appj_chapter_20.txt:2:4}}
```

16 kilometers with a precision of a millimeter: this is why many games have maps of about this size.

**2.** With the origin in the Sun, the ship does not move at all. With the origin in the center of
the Earth, it stands still for six frames and then jumps by half a meter:

```rust
{{#include ../../code/examples/appj_chapter_20.rs:drift}}
```

```text
{{#include ../../code/output/appj_chapter_20.txt:7:8}}
```

**3.** On the way to Mars a ship moves by about 30 kilometers per second around the Sun. A frame at
a warp of 1000 lasts 17 seconds, so the ship hangs 500 kilometers beside its place. You would not
see it any more. At normal speed it is half a kilometer, which you would notice, too. What makes
this mistake dangerous is a test with a paused simulation. There, everything is in its right place.

**4.** The usual depth gets better in proportion to the near plane, and the reversed one does not
care:

```text
{{#include ../../code/output/appj_chapter_20.txt:11:13}}
```

With $z = n/d$ a different $n$ changes all depths by the same factor, and an `f32` has the same
number of digits everywhere. With $z = 1 - n/d$ one had to choose between a near plane at a meter,
which cuts into the cockpit, and far mountains that flicker.

**5.** From a few hundred meters for the Earth, and from 37 kilometers for the Sun:

```rust
{{#include ../../code/examples/appj_chapter_20.rs:globe}}
```

```text
{{#include ../../code/output/appj_chapter_20.txt:16:19}}
```

## Chapter 21

**1.** All stars of the catalogue together are as bright as 156 stars of magnitude 0:

```rust
{{#include ../../code/examples/appj_chapter_21.rs:starlight}}
```

```text
{{#include ../../code/output/appj_chapter_21.txt:1:4}}
```

More than half of this light comes from stars that we can see one by one. The stars that are too
faint for the catalogue, the whole Milky Way, are missing. With them the sky of a dark night is
several times brighter, and still hundreds of times darker than under a full Moon.

**2.** An observatory gives the moment at which we *see* the Moon beside the Sun. We see the Sun
where it was 499 seconds ago. In this time the Earth has moved by 20 seconds of arc along its orbit,
and the Sun in our sky by as much. So the Sun that we see is 20 seconds of arc behind the one in our
program, and the Moon reaches it earlier. It gains half a second of arc on the Sun per second of
time, which makes 40 seconds:

```rust
{{#include ../../code/examples/appj_chapter_21.rs:travel}}
```

```text
{{#include ../../code/output/appj_chapter_21.txt:6:8}}
```

`ch21_phases` knows nothing about this. It uses the places of the bodies at one instant, as the
simulator does. The 10 seconds that are left are 5 seconds of arc, or 10 kilometers on the Moon's
orbit. On the four dates of Chapter 12 our Moon was wrong by 19 to 39 kilometers, so this is no
surprise.

**3.** The disk of the Sun covers a small piece of the sky, $\pi (R/r)^2$, and all of the light
comes from it:

```rust
{{#include ../../code/examples/appj_chapter_21.rs:luminance}}
```

```text
{{#include ../../code/output/appj_chapter_21.txt:10:13}}
```

The light and the size of the disk both have $r^2$ in the denominator, and in the quotient it
disappears. This is why a wall does not look darker when you step back from it.

**4.** The shadow is a cone. With the radii $R$ of the Sun and $r$ of the Moon, and with the
distance $d$ between them, its length is $d\, r/(R - r)$:

```text
{{#include ../../code/output/appj_chapter_21.txt:15:19}}
```

So it is about as long as the way to the Earth, sometimes longer and sometimes shorter. If it is too
short, somebody in the middle sees a ring of the Sun around the Moon. Such *annular* eclipses are a
little more frequent than total ones.

**5.** The new `lit` needs the direction to the camera:

```rust
let to_camera = normalize(view.world_position - in.world_position.xyz);
let from_sun = max(dot(vertical, to_sun), 0.0);
let to_eye = max(dot(vertical, to_camera), 0.0);
var lit = vec3(2.0 * from_sun / max(from_sun + to_eye, 0.001));
```

For a full Moon the Sun is behind the observer. Both cosines are equal, `lit` is 1 everywhere, and
the Moon becomes a flat disk, as in the sky. The factor of 2 makes sure that ground that faces both
of us stays as bright as before. A half moon keeps its shape, but the darkness begins more suddenly.
Try it with Saturn, too: there it looks wrong, because clouds are not dust.

## Chapter 22

**1.** The camera needs a speed that grows with the distance, because it goes around once a day
everywhere. A satellite gets slower with the distance. At one place the two speeds are equal:

```rust
{{#include ../../code/examples/appj_chapter_22.rs:satellite}}
```

```text
{{#include ../../code/output/appj_chapter_22.txt:2:6}}
```

This is the geostationary orbit, 35,800 kilometers above the ground. The satellites of television
are there, and a dish on a roof does not have to turn, for the same reason for which our Earth
stands still in the picture.

**2.** The observer follows the Moon, so we ask how high the camera looks, and search for the moment
at which the answer passes a given height:

```rust
{{#include ../../code/examples/appj_chapter_22.rs:moonset}}
```

```text
{{#include ../../code/output/appj_chapter_22.txt:9:10}}
```

The U.S. Naval Observatory says 10:03. The air and the edge of the Moon make a difference of six
minutes, and the simulator has no air yet.

**3.** The Moon is smaller than the Earth by the factor 0.273, and it is farther away by some
380,000 kilometers. If you are far enough from both, these kilometers do not matter any more:

```text
{{#include ../../code/output/appj_chapter_22.txt:13:18}}
```

So the 300 pixels of the Earth can have a Moon of 82 pixels at most. With a tenth of a degree we
come close to it, but then the camera is 22 million kilometers away. In the simulator, use 10
degrees and be content with a third.

**4.** Both look in the same direction, almost straight up:

```text
{{#include ../../code/output/appj_chapter_22.txt:21:22}}
```

In the first case, the camera stays upright and has to turn around itself. In the second it leans
back by another 20 degrees and hangs on its head. This is the choice that the camera makes in the
mode for absolute directions.

**5.** With the original's rule, the camera turns half as far on a slow computer as on a common one:

```rust
{{#include ../../code/examples/appj_chapter_22.rs:frames}}
```

```text
{{#include ../../code/output/appj_chapter_22.txt:25:28}}
```

At 60 frames per second both rules agree, which is no accident: we chose the 0.8 seconds for it. The
small differences in the last column come from adding up steps instead of an area, as in Chapter 8.

## Chapter 23

**1.** Only the date changes:

```text
{{#include ../../code/output/appj_chapter_23.txt:2:6}}
```

It is as good as in 2026, a little too far north and west. The Sun stands high over Egypt, so the
shadow falls steeply, and no error is stretched. Put `--date 2027-08-02T10:00` on the command line
and look.

**2.** We stand on the ground of the turning Earth and ask ten times per second whether the Sun is
covered:

```rust
{{#include ../../code/examples/appj_chapter_23.rs:dark}}
```

```text
{{#include ../../code/output/appj_chapter_23.txt:9:12}}
```

With the Moon as a perfect ball, the darkness lasts two or three seconds too long. The edge of the
real Moon has mountains and valleys, and the last sunlight shines through the valleys. NASA takes a
radius for total eclipses that is 1.4 kilometers smaller. With it we agree to less than a second.
The two seconds were not a mistake in our program. They were the landscape of the Moon.

**3.** In one year the distance to Jupiter changes by the width of the Earth's orbit:

```text
{{#include ../../code/output/appj_chapter_23.txt:15:17}}
```

So the eclipses of Io seem to come up to 17 minutes later when Jupiter is far away. They do not.
Their *light* comes later. Rømer concluded that light has a speed, and that it needs some twenty
minutes for the diameter of the Earth's orbit. In his time, most scholars believed that light was
everywhere at once.

**4.** Venus goes past the Sun every 584 days, but almost always above or below it:

```rust
{{#include ../../code/examples/appj_chapter_23.rs:transits}}
```

```text
{{#include ../../code/output/appj_chapter_23.txt:20:23}}
```

The number is the smallest distance from the middle of the Sun, in radii of the Sun. NASA's
catalogue has the same four transits and no other, on the same days, with the middles at 8:20, 1:29,
2:48 and 16:01. Our times are two to seven minutes early, for the reason that you know. In 2117 and
2125 the clocks differ, too, because the catalogue has to guess how the rotation of the Earth will
slow down until then.

**5.** One line in the table in `panel.rs` is enough:

```rust
("week", Span::Hours(-168), Span::Hours(168)),
```

The bar is a loop over this table. The wish is still `Later`, and a week is always 168 hours. For a
month we need another `Span`, because months have different lengths.
