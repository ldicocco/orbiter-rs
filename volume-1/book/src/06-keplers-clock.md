# Kepler's Clock

When will the station be over your head? The last chapter can say how high it flies and how fast it
moves at every height. It cannot say *when*. On an ellipse a ship is fast near the planet and slow
far away, and there is no formula that gives its place as a function of time.

There is none, and none can be found: the equation that connects place and time cannot be solved in
terms of ordinary functions. Johannes Kepler wrote it down in 1609, could not solve it, and asked
the mathematicians for help. For four hundred years people have done what he did. They guess and
improve the guess, and so does every simulator, thousands of times per second.

**In this chapter you will learn:**

- why equal areas are swept in equal times, and what the period of an orbit depends on
- the three anomalies, and which of them is a clock
- how Kepler's equation follows from a circle and two areas
- how Newton's method solves it, how fast it is, and when it fails
- what changes for a ship that never comes back

## Equal areas

In a short time $\Delta t$ the ship moves by $\mathbf{v}\,\Delta t$, and the line from the planet to
the ship sweeps over a thin triangle. Its area is half of a cross product:

$$
\Delta A = \tfrac12\,\lvert \mathbf{r} \times \mathbf{v} \rvert\,\Delta t = \tfrac12\,h\,\Delta t.
$$

$h$ is the angular momentum, and it never changes (Chapter 5). So the area grows evenly with the
time, wherever the ship is. This is **Kepler's second law**. He found it in the positions of Mars,
almost 80 years before Newton explained it.

![An orbit with eccentricity 0.6, divided into twelve equal times. All sectors have the same area.](../images/ch06-areas.svg)

An orbit thus contains a clock, and its dial is an area.

After one period $T$, the line has swept the whole ellipse, whose area is $\pi a b$. Here $a$ is
half of its length and $b$ half of its width. So $\pi a b = \frac12 h T$. We will see in Chapter 7
that $h = \sqrt{\mu a}\;b/a$. Put it in, and $b$ cancels:

$$
T = 2\pi\sqrt{\frac{a^3}{\mu}}.
$$

This is the **third law**. The width of the ellipse does not matter, only its length. The four balls
of the last chapter were thrown with the same speed, had the same $a$, and really do return
together.

## Three angles

How do we read this clock? We want an equation between the swept area and the place of the ship. The
trick is to look at a simpler orbit first. Draw a circle around the ellipse, with the same center
and the radius $a$. If you press this circle flat, by the factor $b/a$ in one direction, you get the
ellipse. Areas are pressed by the same factor.

![The true anomaly is where the ship is. The mean anomaly is a clock hand that turns evenly. The eccentric anomaly connects the two.](../images/ch06-anomalies.svg)

Now there are three angles, and for historical reasons they are called **anomalies**. All of them
start at the periapsis.

- The **true anomaly** $\nu$ is where the ship really is, seen from the planet.
- The **eccentric anomaly** $E$ belongs to the point on the circle straight above the ship, seen
  from the *center* of the ellipse.
- The **mean anomaly** $M$ is not a place at all. It is the time, written as an angle: a hand that
  turns evenly, once per period.

$$
M = n\,(t - t_p), \qquad n = \frac{2\pi}{T} = \sqrt{\frac{\mu}{a^3}}.
$$

$n$ is the **mean motion**, and $t_p$ the moment of the periapsis.

How much area has been swept when the ship has reached $E$? On the circle, take the sector as seen
from the center, a slice of pie with the area $\frac12 a^2 E$. The planet is not in the center, it
is a distance $a e$ to the side, where $e$ is the eccentricity. So we have to remove the triangle
between the center, the planet and the point. Its base is $a e$ and its height $a \sin E$. Pressed
flat by $b/a$, the swept area is

$$
A = \frac{b}{a}\left(\tfrac12 a^2 E - \tfrac12\,a e \cdot a\sin E\right) = \tfrac12\,a b\,(E - e\sin E).
$$

But $A$ is a clock. In a time that belongs to the angle $M$, the line sweeps the part $M/2\pi$ of
the whole area $\pi a b$, which is $\frac12 a b\,M$. Compare the two:

$$
M = E - e\sin E.
$$

This is **Kepler's equation**. Two areas, one circle and a triangle: it is remarkable how little is
needed.

From $E$ to the real place it is a short way. The point on the circle is $a\cos E$ and $a\sin E$
from the center. Move the origin to the planet and press:

$$
x = a\,(\cos E - e), \qquad y = b\sin E, \qquad r = a\,(1 - e\cos E).
$$

The last formula follows from the first two with $b^2 = a^2(1 - e^2)$. For the angle there is one
that needs no $x$ and $y$,

$$
\tan\frac{\nu}{2} = \sqrt{\frac{1+e}{1-e}}\;\tan\frac{E}{2},
$$

and it has a practical advantage. The arc tangent of a half angle never has to ask in which quarter
of the circle it is.

## A comet

Halley's comet has an eccentricity of 0.967. It shows what the equation does better than any ship
around the Earth.

![Halley's comet, with a dot for every year. It hurries past the Sun in a few months and spends decades far outside.](../images/ch06-halley.svg)

```text
{{#include ../../code/output/ch06_kepler.txt:1:13}}
```

Read the second line of the table. 0.1 years after the periapsis the clock hand $M$ has moved by
half a degree, and the comet by 78. The next 78 degrees take three years. The last 6 degrees before
the highest point take almost 18 years. In 1986 you could see it with the naked eye for a few weeks.
It has been on its way out since then, crossed the farthest point in December 2023, and will be back
in the summer of 2061.

![Kepler's equation for four eccentricities. Close to the periapsis a comet moves through a large angle in a short time.](../images/ch06-equation.svg)

## Guess and improve

We know the time, so we know $M$, and we need $E$. Solve $M = E - e \sin E$ for $E$. Try it for a
minute. You will find that $E$ is both outside and inside of the sine, and that no manipulation gets
it out.

So guess. $E = M$ is not a bad guess, because for a circle it is right. Put it in, and the equation
tells you how much is missing: $M - (E - e\sin E)$. How far must $E$ move to make up for it? The
right side of Kepler's equation grows by $1 - e\cos E$ when $E$ grows by one, that is its
derivative. So divide what is missing by how fast it changes:

$$
E_{k+1} = E_k + \frac{M - (E_k - e\sin E_k)}{1 - e\cos E_k}.
$$

This is **Newton's method**. It replaces the curve by its tangent, walks along the tangent to the
solution, and starts again from there. In Rust the guesses are an iterator that never ends:

```rust
{{#include ../../code/examples/ch06_kepler.rs:newton}}
```

How good are they?

```text
{{#include ../../code/output/ch06_kepler.txt:15:26}}
```

Look at the first column, the orbit of the Earth. The error is $10^{-2}$, then $10^{-6}$, then
$10^{-14}$. **The number of correct digits doubles with every step**, or better. The reason is that
a tangent leaves its curve quadratically: at a tenth of the distance it is a hundred times closer.
Three steps, and the answer is as exact as an `f64` can be. A search that halves the interval in
every step would need almost fifty.

![Newton's method doubles the number of correct digits with every iteration, once it is close. For a very long ellipse it first moves away.](../images/ch06-newton.svg)

The third column is the comet, and here the first step makes the guess *worse*. Near the periapsis
$1 - e\cos E$ is only 0.03. The curve is almost flat, its tangent runs far out, and a guess that was
half a radian wrong is now almost a whole one off. This time it finds its way back. For
eccentricities near 1 there are values of $M$ for which it does not. The guess jumps around and
never settles. (Exercise 4 counts them.)

A solver in a simulator must not fail once in a million questions, because it gets a million
questions per hour. There are two remedies: a better first guess, or a leash. The original has a
leash.

## In Orbiter

`Elements::EccAnomaly` in `Element.cpp` is Newton's method with three additions:

- No step is longer than 1 radian. That is the leash.
- If the first guess is worse than knowing nothing, it starts at 0.
- It remembers the last solution. If the mean anomaly has changed by less than 0.01 since the last
  question, it starts from there. In a running simulation this is almost always so, and then one or
  two steps are enough.

It stops when the equation is satisfied to $10^{-14}$, or after 16 steps.

The third idea is clever, and it has a price. The answer now depends on what was asked *before*.
Does this matter? We can ask our own function the same 10,000 questions about the comet in both
ways:

```text
{{#include ../../code/output/ch06_kepler.txt:28:28}}
```

More than half of the answers differ, in their last digits. (On Linux it is two more.) No pilot
would ever see it. But a program whose results depend on its history is hard to test and impossible
to repeat. If you save a flight, load it and fly on, you are somewhere else than without the pause:
up to 60 centimeters in the case of the comet, and that is before anything has amplified the
difference.

## In Rust

So in our version the memory becomes visible. It is an argument, and who wants to use it has to say
so:

```rust
{{#include ../../../crates/orbiter-core/src/kepler.rs:solve}}
```

The function is a method of nothing. It needs two numbers and no orbit, and so it can be tested with
two numbers. `Option<f64>` says what the original's magic difference of 0.01 meant: there may be a
guess, or not. The two closures hold what differs between closed and open orbits, and the loop is
written only once.

```rust
{{#include ../../../crates/orbiter-core/src/kepler.rs:true}}
```

### Ships that never come back

For an open orbit the eccentricity is larger than 1. There is no period, no center and no circle to
press flat. Yet the same equations hold, if sine and cosine are replaced by their *hyperbolic*
sisters $\sinh E = (e^E - e^{-E})/2$ and $\cosh E = (e^E + e^{-E})/2$ and some signs change:

$$
M = e\sinh E - E, \qquad r = a\,(e\cosh E - 1), \qquad n = \sqrt{\frac{\mu}{a^3}},
$$

here with a positive $a$. $E$ is no longer an angle, and $M$ no hand of a clock, but $M$ still grows
evenly with time, and that is all we need. Here is a visitor from another star, with an orbit like
that of the first one that was discovered, 1I/'Oumuamua in 2017:

```text
{{#include ../../code/output/ch06_kepler.txt:30:38}}
```

The angle $\nu$ approaches a limit. For $e = 1.2$ the ship can never get beyond 146.4 degrees, where
$1 + e\cos\nu$ is zero. The speed also has a limit. Of 87 kilometers per second near the Sun, 26
will be left.

Here our code differs from the original. When $M$ is large, $\sinh E$ is almost all of the equation,
and $E$ is about $\operatorname{asinh}(M/e)$. That is our first guess. The original tries
$E = M$, which is far too large and worse than knowing nothing. So it starts at 0 and walks on its
leash, one radian per step, for 16 steps. If the solution is farther away than that, it returns
whatever it has. This happens when a ship on a slightly open orbit has been gone for a very long
time, or when you jump far ahead with the date.

## At work

```sh
cargo run -p volume-1 --example ch06_kepler
```

In the program a small type holds an orbit's size and shape. It is all that one needs for a
timetable:

```rust
{{#include ../../code/examples/ch06_kepler.rs:ellipse}}
```

`speed` is the energy equation, solved for $v$. It has a name of its own, the **vis-viva equation**,
and Volume 2 uses it on every page.

## How we know

- **Golden vectors.** The original's function was asked 132 questions, with eleven eccentricities
  from 0 to 5 and twelve mean anomalies each, every one from a fresh start. Our answers agree with
  all of them. For mean anomalies so large that the original gives up, we check our answer with the
  equation itself.
- **There and back.** From $E$ to $M$ and back to $E$, and from $E$ to $\nu$ and back.
- **A real comet.** Halley's comet passed the Sun on 9 February 1986. With the period from the table
  it will be there again in 2061. It will not be exact, though: between 1531 and 1986 the time
  between two passages varied from 74 to 77 years, because Jupiter pulled.

The bound of $10^{-14}$ applies to $M$, not to $E$. Near the periapsis of the comet a small error of
$M$ becomes one of $E$ that is thirty times larger, by the same flat curve that confused Newton's
method. This is not a weakness of the solver. An `f64` cannot say it better.

## What it leaves out

At $e = 1$ exactly, the parabola, all formulas of this chapter divide by zero. Orbiter does not
treat this case, and we don't either. No ship has ever had the eccentricity 1.000000000000000. But
near it, digits are lost on both sides. There is a formulation with *universal variables* that
covers all orbits in one equation, and Volume 2 will need it to plan a flight from one planet to
another (Chapter 18 there).

And the clock is exact only for two bodies alone. In the real solar system, the mean anomaly of a
planet runs ahead and lags behind by some minutes of arc. Chapter 11 takes care of it.

## Summary

- The line from the planet to the ship sweeps equal areas in equal times. That is the angular
  momentum, seen by a surveyor.
- The period depends only on the size of the orbit: $T = 2\pi\sqrt{a^3/\mu}$.
- The mean anomaly $M$ is the time as an angle, the true anomaly $\nu$ is the place, and the
  eccentric anomaly $E$ stands between the two.
- Kepler's equation $M = E - e\sin E$ cannot be solved for $E$. Newton's method doubles the number
  of digits with every step.
- For large eccentricities the method needs a leash or a good first guess.
- For open orbits, sine and cosine become $\sinh$ and $\cosh$.

## Exercises

1. A satellite that stays above the same point of the equator needs one revolution per turn of the
   Earth. How high is it? *Hint:* the third law, solved for $a$. How long is a turn of the Earth?
   `Body::rotation` knows it, and it is not 24 hours.
2. The eccentricity of the Earth's orbit is 0.0167, and we are closest to the Sun at the beginning
   of January. Cut the orbit through the Sun, at a right angle to the direction of the periapsis.
   How many days does the Earth need for the half near the Sun, and how many for the other? Which
   half of the Earth has the shorter winter? *Hint:* start with $\nu = 90°$ and go to $M$.
3. Solve Kepler's equation for $M = 1$ and $e = 0.5$ by halving: you know that $E$ is between 0 and
   $\pi$. How many times do you have to evaluate the equation for 14 digits? *Hint:* every step
   gives one binary digit.
4. Find out how often Newton's method *without* a leash fails. Test 999 values of $M$ between 0 and
   $\pi$ for $e$ = 0.1, 0.5, 0.9 and 0.99, with three first guesses: $M$, $\pi$, and $M + e\sin M$.
   *Hint:* `newton` from this chapter and `position`.
5. For open orbits the original finds the true anomaly from
   $\cos\nu = (e - \cosh E)/(e\cosh E - 1)$. Compute $\nu$ in this way and in ours for $e = 1.5$ and
   $E = 10^{-1}, 10^{-4}, 10^{-8}$. What happens? *Hint:* Chapter 4, Exercise 2.
