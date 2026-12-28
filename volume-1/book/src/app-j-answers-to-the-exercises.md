# Answers to the Exercises

> [!NOTE]
> **Sketch.** Chapters 1 to 3 are written so far, and this appendix has their answers. The others
> will come with their chapters.

## Chapter 1

**1.** At the surface $v = \sqrt{gR} = \sqrt{1.62 \cdot 1\,738\,000} \approx 1680$ m/s. The
circumference is 10,920 kilometers, so a revolution takes 6500 seconds or 108 minutes. The
Moon is much smaller than the Earth, but its gravity is weaker in about the same proportion,
and a low orbit takes nearly as long. For a homogeneous ball, the period of the lowest orbit
depends *only* on the density.

**2.** The orbit is not a perfect circle: the simulated altitude swings around 400 kilometers.

```text
{{#include ../../code/output/appj_chapter_1.txt}}
```

The swing gets ten times smaller when the step gets ten times shorter. So the method has order
1, like Euler's, although it behaves so much better in the long run.

**3.** With the old velocity moving the ball, every revolution ends about 95 kilometers higher
than it began. The energy grows without an engine. The numbers are in the output above.

**4.** From $v = 2\pi r / T$ and $v^2 = \mu/r$,

$$
T^2 = \frac{4\pi^2}{\mu}\,r^3.
$$

Johannes Kepler found this in 1618 for the planets, without knowing why. The constant is the
same for everything that goes around the same body.

**5.** For our program it does not matter, because its Earth does not turn. A real rocket that
flies east gets the 465 m/s of the ground at the equator for free, about 6 percent of the
orbital speed. That is why launch sites are close to the equator and most rockets start
toward the east.

## Chapter 2

**1.** In the horizon $x$ points east, $y$ up and $z$ north. So south is $(0, 0, -1)$ and up is
$(0, 1, 0)$. The formula gives

$$
\text{south} \times \text{up} = \bigl(0 \cdot 0 - (-1) \cdot 1,\; 0,\; 0\bigr) = (1, 0, 0),
$$

which is east. With the same formula, the first axis times the second gives the third, as in the
horizon itself. The frame of a base is left-handed like all others. It is the horizon, turned by
90 degrees about the vertical.

**2.** The parallel at 60° has half the radius of the Earth, and the way along it is a quarter of
its circumference:

```text
{{#include ../../code/output/appj_chapter_2.txt:2:4}}
```

The shortest way begins toward the northeast, passes closer to the pole, and is 400 kilometers
shorter. That is why flights from Europe to North America cross Greenland. The original takes the
difference of the longitudes for the angle, without the factor $\cos 60° = 0.5$, and so finds twice the
way along the parallel.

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

**4.** At a distance $\varepsilon$ from the pole, as an angle, the sine of the latitude is $1 -
\varepsilon^2/2$. One meter is $\varepsilon = 1.6 \cdot 10^{-7}$, and what is missing to 1 is
$1.2 \cdot 10^{-14}$, about a hundred steps of an `f64`. For a tenth of a meter it is a hundred
times less, about one step, and nothing is left of it:

```text
{{#include ../../code/output/appj_chapter_2.txt:11:16}}
```

The arc tangent divides two numbers of which one is small and keeps all its digits. For a map ten
centimeters do not matter. For a program that divides by the distance from the pole, zero does.

**5.** The new mirror leaves turns about the $x$ axis alone, since such a turn happens in the plane
of $y$ and $z$, which the mirror does not touch. Turns about $y$ and $z$ change their direction. So
$(x, y, z, w)$ becomes $(x, -y, -z, w)$. The picture would still be right as long as the
camera and everything it sees go through the same mirror. Only one thing would be inconvenient: a camera
in Bevy looks along $-z$ and a ship in Orbiter flies along $+z$. With our mirror these two directions agree,
and with the new one every camera would need another half turn.

**6.** The type parameters hold no data, so `PhantomData` tells the compiler that this is on purpose:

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

**1.** 40422 = 7 · 5774 + 4. Four days after a Wednesday it is Sunday, and 20 July 1969 was one. For your
birthday, take its MJD from `Date::mjd` or count from a day that you know.

**2.** The neighbors of a number between 32,768 and 65,536 are $2^{-37}$ away, and from 65,536 on it is
$2^{-36}$. As days:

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

**4.** The warp is $W(t) = 10^{t/\tau}$, and it reaches 1000 at $t = 3\tau$. The time of the simulation is
the area under this curve:

$$
\int_0^{3\tau} 10^{t/\tau}\,dt = \frac{\tau}{\ln 10}\,(1000 - 1) = 216.9 \text{ s}.
$$

```text
{{#include ../../code/output/appj_chapter_3.txt:17:20}}
```

`begin_step` first raises the warp and then uses it for the whole step. Every step has the warp of its
end, which is larger than the average, so the sum is too large by 4 percent. With shorter frames the
difference shrinks in proportion. It does not disturb anybody, since the clock is right by
definition. The same mistake in the position of a ship would be one, and then it has a name:
Chapter 8 is about it.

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
