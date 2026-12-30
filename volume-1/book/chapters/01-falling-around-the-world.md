# Chapter 1 · Falling Around the World

Put a cannon on a very high mountain and fire it horizontally. The ball flies some distance,
falls, and hits the ground. With more powder it flies farther. Since the Earth is round, the
ground curves away below the ball while it falls, and a fast ball gains some distance that
way. Now fire it so fast that the ground curves away exactly as quickly as the ball falls. It
keeps falling, but it never gets closer to the ground. An hour and a half later it comes back
from behind and, if you have not stepped aside, hits the cannon.

![A ball fired from a high mountain. Too slow, it falls to the ground. At the right speed it falls around the Earth. Faster balls fly on ellipses, and above a certain speed the ball never comes back.](../images/ch01-cannonball.svg)

Isaac Newton described this experiment in the 1680s. It holds the most important fact of this
book: **a satellite is not beyond gravity. It is falling all the time, and it misses.** The
astronauts on the International Space Station float because they, their station and their
coffee fall together. At their altitude gravity is still almost nine tenths as strong as in
your room.

In this chapter we fire Newton's cannon with a program of one page. Then we look at what is
missing between that page and a space flight simulator.

**In this chapter you will learn:**

- why an orbit is a fall, and how fast it has to be
- how a program computes a path from nothing but the law of gravity
- what Orbiter is, and what this port keeps and changes
- how the simulator is divided into crates, and why physics does not know about pictures
- how to run the programs of this book

## How fast is fast enough?

In the first second of its fall, any body near the ground drops by

$$
\frac{1}{2} g t^2 = \frac{1}{2} \cdot 9.82 \cdot 1^2 \approx 4.9 \text{ meters.}
$$

How far must the ball fly in that second, so that the ground is 4.9 meters farther below the
straight line? With the center of the Earth, far below the figure, the start and the end of the straight
line form a right triangle: one side is the Earth's radius $R$, one is the distance $x$, and
the longest side is $R$ plus the drop $d$.

![In one second the ball falls 4.9 meters below the straight line. After 7.9 kilometers the ground is just as far below it. The curvature is exaggerated.](../images/ch01-drop.svg)

Pythagoras says

$$
R^2 + x^2 = (R + d)^2 = R^2 + 2 R d + d^2.
$$

The last term is tiny, because $d$ is a few meters and $R$ is 6371 kilometers. Without it,

$$
x \approx \sqrt{2 R d} = \sqrt{2 \cdot 6\thinspace 371\thinspace 000 \cdot 4.9} \approx 7900 \text{ meters.}
$$

So the ball needs 7.9 kilometers per second, about 23 times the speed of sound. No cannon can
do that, and no mountain is high enough to leave the air, which would burn the ball at once.
Rockets do both jobs: they climb out of the air, and then they accelerate *sideways*. Most of
the fuel of a launch goes into the sideways part.

If you replace the drop with $\frac12 g t^2$ and the distance with $v t$, the time cancels, and
the general rule appears:

$$
v = \sqrt{g R}.
$$

Higher up, gravity is weaker. Newton found that it decreases with the square of the distance
from the center of the Earth:

$$
g(r) = \frac{G M}{r^2} = \frac{\mu}{r^2}.
$$

$G$ is the gravitational constant and $M$ the mass of the Earth. The two always appear
together, so their product has its own letter, $\mu$, the *gravitational parameter*. For a
circular orbit at the distance $r$ from the center, the speed becomes

$$
v = \sqrt{g(r) \thinspace  r} = \sqrt{\frac{\mu}{r}}.
$$

At 400 kilometers this gives 7.67 kilometers per second: *higher orbits are slower*. Keep that
sentence in mind. In Volume 2 it decides how two ships meet.

## A page of code

The formula answers one question about one kind of orbit. A program can answer more, and it
needs less thought: it only has to know how gravity changes the velocity, and how velocity
changes the position. Here is the heart of `volume-1/code/examples/ch01_orbit.rs`:

```rust
/// Follows a ball fired in the direction of x from a point on the y axis.
fn fly(earth: &Body, speed: f64) -> Outcome {
    let mut position = DVec2::new(0.0, earth.radius + ALTITUDE);
    let mut velocity = DVec2::new(speed, 0.0);
    let mut highest = position.length();

    for step in 1..=864_000 {
        let gravity = -earth.mu() * position / position.length().powi(3);
        velocity += gravity * STEP;
        let before = position;
        position += velocity * STEP;

        highest = highest.max(position.length());
        let minutes = f64::from(step) * STEP / 60.0;
        if position.length() < earth.radius {
            let angle = position
                .angle_to(DVec2::Y)
                .rem_euclid(std::f64::consts::TAU);
            let kilometers = angle * earth.radius / 1e3;
            return Outcome::Impact {
                minutes,
                kilometers,
            };
        }
        // From left to right through the y axis, above the Earth: once around.
        if before.x < 0.0 && position.x >= 0.0 && position.y > 0.0 {
            let highest = (highest - earth.radius) / 1e3;
            return Outcome::Orbit { minutes, highest };
        }
    }
    Outcome::Away {
        kilometers: position.length() / 1e3,
    }
}
```

The `for` loop is a complete simulator. Its state is two vectors. In every step it asks what
gravity does at the current place, lets it act on the velocity for one second, and then lets
the velocity move the ball for one second. Two lines deserve a second look.

The first is the formula for gravity. Its strength is $\mu / r^2$, and its direction is toward
the center, the unit vector $-\mathbf{r}/r$. The product of the two is

$$
\mathbf{a} = -\frac{\mu}{r^3}\thinspace \mathbf{r},
$$

with a cube, although gravity follows the *square* of the distance. The third $r$ belongs to the
direction.

The second is the order: `velocity` changes first, and the new velocity moves the ball. It
looks like a detail. If you swap the two, the ball slowly spirals away from the Earth
(Exercise 3), because the method then gains energy in every step. Chapter 9 explains why
this version does not, and Chapter 8 shows better ones.

The function returns how the flight ended. In Rust that is a type of its own, and each ending
carries the numbers that belong to it:

```rust
/// How a flight ends.
enum Outcome {
    /// The ball reaches the ground, this far around the Earth.
    Impact { minutes: f64, kilometers: f64 },
    /// The ball comes back to where it started.
    Orbit { minutes: f64, highest: f64 },
    /// The ball is still on its way out after ten days.
    Away { kilometers: f64 },
}
```

## At work: firing the cannon

Run the program from the root of the repository (Appendix A explains the setup):

```sh
cargo run -p volume-1 --example ch01_orbit
```

```text
Fired horizontally from 400 km:
  2.00 km/s: hits the ground after 5 min and 610 km
  4.00 km/s: hits the ground after 6 min and 1380 km
  6.00 km/s: hits the ground after 8 min and 2852 km
  7.50 km/s: hits the ground after 28 min and 12198 km
  7.67 km/s: comes back after 92 min, at most 401 km up
  9.00 km/s: comes back after 187 min, at most 8558 km up
 10.50 km/s: comes back after 2037 min, at most 93331 km up
 11.00 km/s: never comes back (1861119 km away after 10 days)

Circular orbit: 7673 m/s. Escape from there: 10851 m/s.
```

Read the table from the top. At 2 kilometers per second, faster than a rifle bullet, the ball
comes down after 610 kilometers. That is a ballistic missile. At 7.5 it almost makes it, and
falls on the other side of the world. At 7.67 it is in orbit, and it needs 92 minutes for one
revolution, like the ISS.

Above that, something new happens. The ball does not fly a larger circle, it climbs: on the
opposite side of the Earth it is 8558 kilometers up, and then it falls back to exactly the
place where it was fired. The path is an ellipse. A little more than 10.85 kilometers per
second, and there is no way back. This *escape speed* is always $\sqrt 2$ times the circular
one, and Chapter 5 says why.

Look at the first two orbits again. A push at one point of the orbit does not raise that
point, it raises the *opposite* one. Every maneuver in Volume 2 uses this.

## From a page to a simulator

What does Orbiter have that this page has not? The questions below are the plan of the four
volumes.

- **Where is everything?** Our Earth is a point at the origin. In Orbiter, planets and moons
  move along their real paths, computed from the same theories that astronomers use, and the
  Earth turns, wobbles and bulges. (Part III)
- **How exact is it?** Our step is one second, and the method is the simplest one that works.
  Orbiter lets you accelerate time a hundred thousand times, and a frame then covers half an
  hour of flight. (Chapters 8, 9 and 18)
- **What is a ship?** Our ball has a position and a velocity. A ship also has an attitude, a
  mass that shrinks while it burns fuel, engines that push off center, wings, wheels, docks.
  (Volumes 2 and 3)
- **What does the pilot see?** Our output is a table. Orbiter has planets with mountains,
  cockpits, instruments, and menus. (Part V, and Volumes 3 and 4)

### Orbiter, and what we keep of it

The first version of Orbiter appeared in 2000, for Windows. In 2021 Martin Schweiger published
the source code under the MIT license, and the versions since then, such as Orbiter 2024, come
from a community around the repository `orbitersim/orbiter`. This port follows one exact state of that repository, and
`upstream.toml` names it.

We keep the **physics** as it is, including its compromises. The same scenario must lead to
the same orbit. We keep the **file formats**, so that scenarios, planets, ships and buildings
made for Orbiter can be loaded. And we keep the **instruments and the keys**, because
thousands of pages have been written about them.

We do not keep the structure. The original is a set of classes that contain each other, where
a planet knows how to compute its position and also how to draw itself. We separate the
two. The first picture below shows how.

![The crates of the simulator. Each one uses only those to its left, so the physics can be tested without a window.](../images/ch01-crates.svg)

- **`orbiter-core`** has the formulas: functions that take numbers and return numbers. It
  knows neither Bevy nor any window, and it can be tested with a pocket calculator.
- **`orbiter-sim`** is the world: bodies as entities, forces and motion as systems. It uses
  Bevy, but only its entity component system, so it also runs in a terminal.
- **`orbiter-view`** draws the world and never changes it.
- **`orbiter-app`** is the program you start.

An arrow that points in only one direction is worth a lot. If a picture could change the
physics, a slow graphics card would change an orbit.

### First light

The program can already do a little more than a table. Start it with

```sh
cargo run --release
```

It opens a page that asks for the files of the original Orbiter. You do not have them yet,
and until Chapter 10 you do not need them. Click *Show the Earth and the Moon*:

![The simulator's first picture, a screenshot: the Earth from 14,000 kilometers above its surface, lit by the Sun, with the Moon as a small dot on the left.](../images/screens/ch01-first-light.png)

It is not much of a planet yet, but the scene is honest. The Earth has its true size and
stands 150 million kilometers from the origin, where the Sun is. The Moon is a small dot
because it *is* small from here. The blue is not a texture: it is sunlight, scattered in 100
kilometers of air. All positions come from the simulated world and pass the same gate on their
way to the graphics card, which Chapter 20 opens.

## How we know

How do you test a cannon that nobody can build? This chapter has two answers, and the book
will use both all the time.

The first is an exact solution. For the circular orbit we know the speed and the period from a
formula, and the program found the same period, 92 minutes, without knowing the formula.
The unit tests of `orbiter-core` check such numbers.

The second is the original. Its C++ code can be called from a small program, which writes
down inputs and results with all their digits. Our tests read this file and compare. Chapter 4
shows how, and why it found differences in the fifteenth digit when the original was
reorganized in 2026.

## What it leaves out

Our Earth is a perfect ball without air, alone in the universe, and it does not turn. At 400
kilometers, the real one still has enough air to bring the ISS down in a year or so
without its engines. Its bulge at the equator turns the plane of the orbit by five degrees per
day. The Moon and the Sun pull, too. All these effects are small in one revolution, and all of
them matter in a month.

## Summary

- An orbit is a fall that misses the ground. In a low orbit gravity is almost as strong as at
  home.
- The circular speed is $\sqrt{\mu / r}$: 7.9 km/s at the ground, 7.67 km/s at 400 km, less
  higher up. The escape speed is $\sqrt 2$ times that.
- More speed at one point raises the opposite side of the orbit.
- A simulation repeats three steps: compute the forces, change the velocity, change the
  position.
- The port keeps Orbiter's physics, files and instruments, and gives it a new structure:
  formulas, world and picture are separate crates.

## Exercises

1. The Moon's gravity at its surface is 1.62 m/s², and its radius is 1738 km. How fast must a
   cannon on the Moon be, and how long does the ball need for one revolution? Then check with
   `bodies::find("Moon")`. *Hint:* there is no air, so the ball can fly at the height of the
   cannon.
2. Fire the cannon at exactly 7673 m/s and print the altitude after every ten minutes. Is the
   orbit a circle? Change `STEP` to 10 and to 0.1 and compare. *Hint:* a method with an error
   that is proportional to the step should get ten times better.
3. Swap the two lines that change `velocity` and `position`, and fire at 7673 m/s. What is the
   highest altitude after one, two and ten revolutions? *Hint:* let the loop go on instead of
   returning at the first crossing.
4. Derive the period of a circular orbit from its speed, and show that $T^2$ is proportional
   to $r^3$. Who found this first, and for which bodies? *Hint:* Chapter 6 has the name in its
   title.
5. A ball fired *against* the rotation of the Earth or with it: does it matter for our
   program? Does it matter for a real rocket? *Hint:* at the equator the ground moves with 465
   m/s.
