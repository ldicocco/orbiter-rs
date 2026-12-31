# Chapter 5 · Gravity and the Two-Body Problem

The Moon does not go around the Earth. Both go around a point between their centers, and when the
Moon is overhead, that point is 1700 kilometers below the ground under your feet. The Earth is
pulled around it once a month, together with you and everything else. And yet the program of Chapter
1 kept the Earth nailed to the origin, and its orbits were right. Why?

Here is a second question. Chapter 1 had to fly for a day and a half of simulated time to find out
that a ball at 10.5 kilometers per second comes back, and at 11 it doesn't. Must we fly to know
that?

The answer to both is the same kind of thinking, and it is the most powerful one in mechanics: look
for what does *not* change.

**In this chapter you will learn:**

- how two moving bodies become one body around a fixed center
- why a planet may be treated as a point
- why angular momentum keeps an orbit in a plane
- why the energy decides whether a ship comes back, and how far it goes before it does
- where the factor $\sqrt 2$ between circular speed and escape speed comes from
- how these quantities become judges over a program

## From two bodies to one

Two bodies with the masses $m_1$ and $m_2$ attract each other with a force of the same size and
opposite direction. Divide the force by the mass on which it acts, and you have two accelerations:

$$
\ddot{\mathbf{r}}_1 = \frac{G m_2}{r^3}\thinspace \mathbf{r}, \qquad
\ddot{\mathbf{r}}_2 = -\frac{G m_1}{r^3}\thinspace \mathbf{r},
\qquad \mathbf{r} = \mathbf{r}_2 - \mathbf{r}_1.
$$

(Two dots over a letter are the second derivative with respect to time: the change of the change.)
Each body's motion depends on where the other one is. That looks like a hard problem with twelve
unknowns. But we don't care where in the universe the pair is. We want to know where the second body
is *as seen from the first*, and that is $\mathbf{r}$. Subtract the first equation from the second:

$$
\ddot{\mathbf{r}} = -\frac{\mu}{r^3}\thinspace \mathbf{r}, \qquad \mu = G\thinspace (m_1 + m_2).
$$

This is the equation of Chapter 1, for a body that falls around a fixed center. The first body has
disappeared from it, except that its mass has been joined by that of the second. The nailed-down
Earth was no approximation. It was a change of viewpoint, paid for with a sum.

For a ship the sum does not matter. The ISS adds $10^{-19}$ to the mass of the Earth. For the Moon
it is 1.2 percent, and the month shows it:

```text
The Earth's center is 4671 km from the center of mass.
  a month with the Earth alone  27.452 days
  a month with both masses      27.285 days
```

The real month, measured against the stars, has 27.322 days. If you forget the Moon's own mass, you
are wrong by three hours. If you include it, by less than one, and that rest is the pull of the Sun,
to which Chapter 12 comes back.

![The Earth and the Moon turn around their common center of mass, which lies inside the Earth.](../images/ch05-barycenter.svg)

And the point between them? Add the two forces instead, and the sum is zero. So the **center of
mass**, or **barycenter**, does not accelerate at all. It is nearer to the heavier body in
proportion to the masses. For the Earth and the Moon it is 4671 kilometers from the center of the
Earth, inside.

## Why a planet may be a point

There is another thing that we did without asking. The Earth is not a point. Every stone in it pulls
in its own direction, the near ones strongly, the far ones weakly. Why should the sum of all this be
as if everything sat in the center?

It was Newton's problem too, and he published his theory of gravity only after he had solved it.
Think of the Earth as an onion of thin shells, and take one shell with radius $R$ and mass $m$. Cut
it into rings around the line to the ship:

![A shell cut into rings. All parts of one ring are equally far from the ship.](../images/ch05-shell.svg)

All of a ring is at the same distance $s$ from the ship. A ring at the angle $\theta$, with the
small width $d\theta$, has the share $\frac12 \sin\theta\thinspace d\theta$ of the shell's area and mass. Its
contribution to the **potential**, the energy that a kilogram has there, is $-G/s$ times its mass.
Now the law of cosines connects $s$ and $\theta$:

$$
s^2 = R^2 + r^2 - 2 R r \cos\theta.
$$

How does $s$ change when $\theta$ changes a little? Take the derivative of both sides:
$2 s\thinspace ds = 2 R r \sin\theta\thinspace d\theta$. So $\sin\theta\thinspace d\theta = s\thinspace ds/(R r)$, and in the sum over
all rings the $s$ cancels:

$$
\Phi = -\int \frac{G m}{s} \cdot \frac{s\thinspace ds}{2 R r} = -\frac{G m}{2 R r} \int ds.
$$

What is left is an integral over nothing: it is just the difference between the largest and the
smallest distance. For a ship outside, these are $r + R$ and $r - R$, and their difference is $2R$.
Therefore $\Phi = -Gm/r$, and $R$ is gone. **A shell pulls like a point in its center**, and so does
an onion of shells.

For a ship *inside* the shell the distances go from $R - r$ to $R + r$. The difference is $2r$, the
potential is the same everywhere, and nothing pulls at all. The program checks both by adding
100,000 rings:

```rust
/// The pull of a thin spherical shell with radius 1 and μ = 1, at a distance from its
/// center: the sum of the pulls of many rings.
fn shell(distance: f64) -> f64 {
    const RINGS: u32 = 100_000;
    let width = PI / f64::from(RINGS);
    (0..RINGS)
        .map(|ring| {
            let (sin, cos) = ((f64::from(ring) + 0.5) * width).sin_cos();
            let share = sin * width / 2.0;
            let ahead = distance - cos;
            share * ahead / (ahead * ahead + sin * sin).powf(1.5)
        })
        .sum()
}
```

```text
The pull of a shell with radius 1, and of a point in its center
  at  0.3:  0.000000  11.111111
  at  0.9:  0.000000   1.234568
  at  1.1:  0.826446   0.826446
  at    2:  0.250000   0.250000
  at   10:  0.010000   0.010000
```

This is true for a ball whose density depends only on the depth. The real Earth is a little thicker
at the equator, and Chapter 15 deals with the consequences. They are small, and large enough to turn
an orbit by several degrees per day.

## What stays: angular momentum

Close a door by pushing at its edge, in the direction of the hinge. Nothing happens, however strong
you are. A force that points at the axis has no lever.

Gravity is such a force. It always points to the center. The quantity that only a lever can change
is the **angular momentum**. For one kilogram of ship it is the vector

$$
\mathbf{h} = \mathbf{r} \times \mathbf{v}.
$$

Let us check that it stays. The derivative of a product has two parts, and both are zero:

$$
\dot{\mathbf{h}} = \mathbf{v} \times \mathbf{v} + \mathbf{r} \times \mathbf{a} = 0,
$$

the first because a vector has no cross product with itself, the second because $\mathbf{a}$ points
along $\mathbf{r}$.

One conserved vector contains two discoveries. Its *direction* is at a right angle to $\mathbf{r}$
and to $\mathbf{v}$. If the direction never changes, the ship can never leave the plane at right
angles to it. **Every orbit is flat**, and its plane contains the center of the planet. You cannot
circle above Berlin.

Its *length* governs the speed. Split the velocity into a part along the radius and a part across
it:

![The velocity has a part along the radius, which changes the distance, and a part across it, which carries the angular momentum. Gravity points along the radius.](../images/ch05-split.svg)

Only the part across has a lever, and its lever is $r$. So the length of $\mathbf{h}$ is $r$ times
this part, and the part is $h/r$. Whatever the ship does, at half the distance it moves across twice
as fast. You know this from a skater who pulls in the arms.

## What stays: energy

A ship that climbs gets slower, and one that falls gets faster. The sum of its energy of motion and
its energy of height is constant. Per kilogram,

$$
\varepsilon = \frac{v^2}{2} - \frac{\mu}{r}.
$$

The second term is the potential from above. It is negative, because we call it zero infinitely far
away, and everything nearer is deeper. To see that $\varepsilon$ is constant, take the derivative
again. The first term gives $\mathbf{v} \cdot \mathbf{a}$, which is the work of gravity in a second.
The second gives $\mu\thinspace \dot r/r^2$, the energy of the height gained in a second. With
$\mathbf{a} = -\mu\thinspace \mathbf{r}/r^3$ they cancel.

Now put the two together. $v^2$ is the sum of the squares of both parts, $v_r^2 + (h/r)^2$, so

$$
\varepsilon = \frac{v_r^2}{2} + \left(\frac{h^2}{2r^2} - \frac{\mu}{r}\right).
$$

Look at what has happened. The direction is gone. There is only one unknown left, the distance $r$,
and the equation is that of a ball rolling in a valley whose shape is the bracket. The valley has a
steep wall on the inside, because a ship that comes near the center must move across faster and
faster and has no energy for this. On the outside it rises slowly toward zero.

![The valley. The energy, a horizontal line, decides whether the distance stays between two limits or not.](../images/ch05-wells.svg)

The energy is a horizontal line in this picture, and the ship can only be where the line is above
the valley:

- At the bottom there is room for a single distance. The orbit is a **circle**.
- Below zero the line meets the valley twice. The distance swings between two limits, forever. This
  is an **ellipse**, as Chapter 7 will show.
- Above zero there is only the inner limit. The ship comes from far away, turns around, and leaves.
  That is a **hyperbola**.
- At exactly zero it just gets away, with no speed left. That is the border case, a **parabola**.

So whether a ship comes back is decided by one sign. At the border, $v^2/2 = \mu/r$, and that is the
escape speed:

$$
v_\text{esc} = \sqrt{\frac{2\mu}{r}} = \sqrt 2 \enspace  v_\text{circular}.
$$

The direction does not matter at all, as long as the ship does not hit the ground.

### How high, how low?

At the two limits the distance turns around, so $v_r = 0$. Multiply the equation by $r^2$, and it
becomes a quadratic one:

$$
\varepsilon\thinspace r^2 + \mu\thinspace r - \frac{h^2}{2} = 0.
$$

Its two solutions are the lowest and the highest point. School also taught us, without solving, that
the sum of the two solutions is

$$
r_p + r_a = -\frac{\mu}{\varepsilon}.
$$

There is no $h$ in this. Half of the sum is called $a$, the semi-major axis, and so the energy alone
determines the size of an orbit:

$$
\varepsilon = -\frac{\mu}{2a}.
$$

Throw four balls from the same point with the same speed in four directions. Their orbits look very
different, yet all of them are equally long. In the next chapter we will see that the time for a
revolution depends only on $a$. So the four balls, after four different journeys, come back to you
at the same moment.

![Four throws with the same speed and different directions. The orbits differ in shape, and they have the same length and the same period.](../images/ch05-directions.svg)

## In Orbiter

The pull of a body is `SingleGacc` in `Psys.cpp`. Its first term is our formula, and the second is
for planets that are not round:

```cpp
double d  = rpos.length();
return rpos * (Ggrav * body->Mass() / (d*d*d)) + SingleGacc_perturbation (rpos, body);
```

`Elements::Setup` adds the two masses, as we did, `Ggrav * (priv_M + priv_m)`. For the orbit of a
ship the second one is zero.

Orbiter computes neither energy nor angular momentum while flying. The instruments use them behind
the scenes: the periapsis and apoapsis on the Orbit MFD are the two solutions of our quadratic
equation.

## In Rust

```rust
/// The acceleration toward a round body with the gravitational parameter `mu`, for a ship
/// that sees the body at `offset`. C++: `SingleGacc`.
pub fn pull(offset: DVec3, mu: f64) -> DVec3 {
    let distance = offset.length();
    offset * (mu / (distance * distance * distance))
}
```

`offset` is the direction *to* the planet, and therefore there is no minus sign. The original does
it this way too. It is a good habit, because the ship can ask the same question about every body:
where are you, seen from me?

```rust
/// Where a ship is and how fast it moves, relative to the body that it falls around.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateVector {
    /// The position, in meters.
    pub position: DVec3,
    /// The velocity, in meters per second.
    pub velocity: DVec3,
}

impl StateVector {
    /// The energy per kilogram, in J/kg. Negative if the ship cannot escape.
    pub fn energy(&self, mu: f64) -> f64 {
        self.velocity.length_squared() / 2.0 - mu / self.position.length()
    }

    /// The angular momentum per kilogram, in m²/s. Orbiter's axes are left-handed, so the
    /// factors have changed places (Volume 1, Chapter 2). C++: `Elements::HVec`.
    pub fn angular_momentum(&self) -> DVec3 {
        self.velocity.cross(self.position)
    }

    /// The vector that points to the lowest point of the orbit and is as long as the
    /// eccentricity.
    pub fn eccentricity(&self, mu: f64) -> DVec3 {
        let Self { position, velocity } = *self;
        let radial = velocity.length_squared() / mu - position.length().recip();
        position * radial - velocity * (position.dot(velocity) / mu)
    }
}
```

Remember that Orbiter's axes are left-handed. In textbooks $\mathbf{h}$ of a satellite that flies
eastward points to the north. To get the same here, the factors have to change places (Chapter 2).
The third method will be explained in Chapter 7. It is a third thing that never changes, a vector
which always points to the lowest point of the orbit.

And the quadratic equation:

```rust
/// The lowest and the highest distance from the center, from the invariants alone. The
/// second one is missing if the ship does not come back.
fn turning_points(state: &StateVector, mu: f64) -> (f64, Option<f64>) {
    let energy = state.energy(mu);
    let momentum = state.angular_momentum().length();
    let root = (mu * mu + 2.0 * energy * momentum * momentum).sqrt();
    let lowest = momentum * momentum / (mu + root);
    let highest = (energy < 0.0).then_some((mu + root) / (-2.0 * energy));
    (lowest, highest)
}
```

The lowest distance is not computed as school would do it, with
$(-\mu + \sqrt{\ldots})/(2\varepsilon)$. For a nearly parabolic orbit, $\varepsilon$ is almost zero,
both $\mu$ and the root have almost the same size, and their difference would lose its digits, as
Chapter 4 warned. If you multiply numerator and denominator by $\mu + \sqrt{\ldots}$, the difference
disappears, and so does the division by zero for the parabola.

## At work

```sh
cargo run -p volume-1 --example ch05_energy
```

For six throws from an altitude of 400 kilometers, the program first says what will happen, from the
first instant alone. Then it flies for two days with the loop of Chapter 1, in steps of a tenth of a
second, and reports what did happen:

```text
                    energy   momentum    foretold, km         flown, km
 km/s  direction     MJ/kg  10^9 m²/s   lowest  highest   lowest  highest
7.673        0°    -29.43      51.95      400      401      400      402
    9        0°    -18.37      60.94      400     8558      400     8558
    9       20°    -18.37      57.26     -856     9814     -856     9812
 10.5        0°     -3.74      71.10      400    93331      400    93331
   11        0°      1.63      74.48      400        -      400   leaves
   11       20°      1.63      69.99     -374        -      400   leaves
```

The forecast is right to a kilometer or two. The second and third line are like the four balls of
the picture: the same speed, the same energy, and the sum of the altitudes is the same, 8958
kilometers. Some of these ships fly through the solid Earth, which is a point here, and we let them.

The last line deserves a thought. The forecast says "-374 kilometers" and the flight never went
below 400. Both are right. The ship was thrown upward, so its lowest point lies in the past. It
would have been there if it had not been in our hands.

## How we know

**Against the original.** For eight random states, the energy, the angular momentum and the
eccentricity agree with the elements that the original computes, to 13 digits or better.

**Against ourselves.** Here is what makes invariants so useful. They are known without any
reference: they must not change. Every program that moves a ship can be asked at any moment how much
they have. Here is the orbit with 9 kilometers per second, once with the loop of Chapter 1, and once
with its two lines exchanged:

```text
            as in Chapter 1            lines exchanged
orbits     energy     momentum       energy     momentum
  0.25     -1.4e-4      4.0e-15     -5.0e-3       1.8e-3
   0.5     -9.4e-7      2.4e-15     -5.5e-3       2.2e-3
  0.75      1.4e-4     -1.7e-15     -6.0e-3       2.6e-3
     1      2.7e-6      8.9e-16     -1.0e-2       4.3e-3
  1.25     -1.4e-4     -2.2e-16     -1.6e-2       6.1e-3
   1.5     -1.1e-6     -1.7e-15     -1.6e-2       6.6e-3
  1.75      1.4e-4      1.8e-15     -1.7e-2       6.9e-3
     2      5.4e-6      6.4e-15     -2.0e-2       8.3e-3
```

The numbers are relative changes since the start. The exchanged version is exposed at once. Its
energy moves by one percent per orbit, always in the same direction, and it will never stop. (An
energy that was negative and has become smaller in size has *grown*: the ship spirals outward.)

The loop of Chapter 1 behaves strangely well. Its energy is wrong by a ten-thousandth in between,
but after every half orbit the error is almost gone. And its angular momentum is right to the last
digit, although the steps are crude. Is that luck? Exercise 5 has the short answer for the angular
momentum, and Chapter 9 the long one for the energy.

An invariant is a judge, but a mild one. A ship that is on the right orbit and an hour late has the
right energy and the right angular momentum. For *where on the orbit* we need the next chapter.

## What it leaves out

- There are more than two bodies. The Sun pulls at the Moon, and the Moon at every satellite. For
  three bodies no solution of this kind exists. Chapter 14 adds the pulls one by one, and only step
  by step methods can follow.
- Planets are not exactly round (Chapter 15).
- Newton's law itself is an approximation. Near the Sun, Einstein's theory gives a slightly
  different one. Mercury's orbit turns by 43 arc seconds per century because of this, a hundredth of
  a degree. The original ignores it for ships, and so do we.

## Summary

- Seen from one of them, two bodies move like one body around a fixed center, with
  $\mu = G\thinspace (m_1 + m_2)$.
- A round planet pulls like a point in its center. Inside a hollow shell nothing pulls.
- $\mathbf{h} = \mathbf{r} \times \mathbf{v}$ never changes. Its direction keeps the orbit in a
  plane, and its length makes the ship fast when it is near.
- $\varepsilon = v^2/2 - \mu/r$ never changes. Negative means "comes back". The energy alone gives
  the size of the orbit, $a = -\mu/(2\varepsilon)$.
- Escape speed is $\sqrt 2$ times circular speed, in any direction.
- A program that changes an invariant is wrong. One that keeps it may still be late.

## Exercises

1. A person can jump half a meter high on the Earth. How large may a moon with the density of our
   Moon be, so that this person can jump away from it forever? *Hint:* for the same density, the
   escape speed is proportional to the radius.
2. A probe leaves from 400 kilometers with one percent more than escape speed. How fast is it when
   it is very far away? Guess first. *Hint:* the energy is the same, and far away it consists of
   motion only.
3. A ball is thrown straight up from the ground at 1, 5 and 10 kilometers per second, without air.
   How high does it fly? Compare with $v^2/2g$, the formula for constant gravity. *Hint:* at the
   top, $v = 0$.
4. Where is the center of mass of the Sun and Jupiter? What does an astronomer see who looks at the
   Sun from another star for twelve years? *Hint:* `find("Jupiter")` and its `orbit`.
5. Show with pen and paper that one step of Chapter 1's loop,
   $\mathbf{v}' = \mathbf{v} + \mathbf{a}\thinspace \Delta t$ and then
   $\mathbf{r}' = \mathbf{r} + \mathbf{v}'\Delta t$, does not change $\mathbf{r} \times \mathbf{v}$
   at all, however long the step is. Why does it fail with the lines exchanged? *Hint:*
   $\mathbf{r} \times \mathbf{r} = 0$, and $\mathbf{a}$ is parallel to $\mathbf{r}$.
