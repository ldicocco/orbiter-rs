# Chapter 14 · Many Bodies

On the way to the Moon, a pilot of Orbiter presses the button `AR` of the orbit instrument, *auto
reference*, and is surprised. For a day and a half the instrument has shown a long ellipse around
the Earth. Now the ellipse is gone. The instrument says that the ship goes around the *Sun*, on
nearly the same path as the Earth, and nothing has happened: no engine has run, and out of the
window everything looks as before. A day later the same button makes the Sun disappear as well, and
the Moon takes its place.

Nothing has happened to the ship. It has been falling in the pull of all bodies at once, from the
first minute on. Only the instrument has to choose *one* of them to draw an ellipse, and it takes
the one that pulls the most. In this chapter we leave the world of two bodies for good. There will
be no formula for the path any more. There are only small steps, as in Chapters 8 and 9, and a few
quantities that help us to keep an overview.

**In this chapter you will learn:**

- which of 33 bodies matter for a ship, and why the strongest pull is not the most important one
- what a sphere of influence is, and what it is not
- the five points of Lagrange, and which of them hold a ship
- what never changes when three bodies pull at each other
- why the original forgets Jupiter, and what happens to a geostationary satellite because of that
- why the best program cannot say where some ships will be in two months

## Who matters?

The acceleration of a ship is a sum over all bodies. The body number $k$ is at the place
$\mathbf{r}_k$ and has the gravitational parameter $\mu_k$:

$$
\mathbf{a} = \sum_k \frac{\mu_k}{\lvert \mathbf{r}_k - \mathbf{r} \rvert^3}\thinspace (\mathbf{r}_k - \mathbf{r}).
$$

This is the whole physics of the chapter. The rest is bookkeeping, and the first question of a
bookkeeper is who may be left out.

If you compare the *pulls* on a satellite in the geostationary orbit, the Sun is second after the
Earth, more than a hundred times stronger than the Moon. But we know from Chapter 12 that this is
the wrong question. The Sun pulls the Earth as well. For the orbit around the Earth only the
difference counts, the **tide**:

$$
\mathbf{a}_k = \frac{\mu_k}{\lvert \mathbf{r}_k - \mathbf{r} \rvert^3}\thinspace (\mathbf{r}_k - \mathbf{r}) - \frac{\mu_k}{r_k^3}\thinspace \mathbf{r}_k.
$$

Here the center of the Earth is the origin. The first term is the pull at the ship, the second is
the pull at the Earth. A body at the distance $d$ has a pull that falls with $1/d^2$. Its tide falls
with $1/d^3$, because the difference between two places becomes smaller, too. So distance hurts the
tide more than the pull, and the order of the bodies changes:

![Pulls (gray) and tides (blue) at a satellite in the geostationary orbit, in parts of the Earth's pull. Every body is as near as it comes, and in line with the satellite. The scale is logarithmic.](../images/ch14-tides.svg)

The Moon comes first now, and the tide of the Sun is less than half of the Moon's. Venus comes
before Jupiter. Even Venus is twenty thousand times weaker than the Moon. And here are other places,
on 28 December 2026. In every line the program takes the strongest body as the origin and prints the
largest tides in parts of its pull:

```text
400 km above the Earth: Earth, 0.9993 of all pulls
  tides: Moon 1e-7, Sun 3e-8, Jupiter 5e-13, Venus 5e-13, Mars 2e-14
in the geostationary orbit: Earth, 0.9733 of all pulls
  tides: Moon 3e-5, Sun 8e-6, Jupiter 1e-10, Venus 1e-10, Mars 5e-12
halfway to the Moon: Earth, 0.6522 of all pulls
  tides: Moon 9e-3, Sun 9e-4, Jupiter 1e-8, Venus 7e-9, Mars 5e-10
100 km above the Moon: Moon, 0.9938 of all pulls
  tides: Earth 2e-5, Sun 5e-8, Jupiter 8e-13, Venus 8e-13, Mars 4e-14
halfway to Mars: Sun, 0.9999 of all pulls
  tides: Jupiter 3e-5, Earth 2e-5, Venus 2e-5, Mars 2e-6, Mercury 1e-6
```

In a low orbit the Earth is almost alone. The Moon changes its pull by a ten-millionth. Halfway to
the Moon it is one percent. Halfway to Mars the Sun is the origin, and then all planets have
something to say.

## Spheres of influence

Near the Moon it is better to describe the path as an orbit around the Moon that the Earth disturbs.
Near the Earth it is better to describe it the other way round. Where is the border? Laplace gave an
answer that is still in use. Take both descriptions, and divide the tide of the other body by the
pull of the central one. The smaller this ratio, the better the description:

![How much a ship on the line between the Earth and the Moon is disturbed, if you describe its path as an orbit around the Moon (blue) or around the Earth (purple). At the dashed line both are equally bad.](../images/ch14-descriptions.svg)

Where the two curves cross, both descriptions are equally good, or rather equally bad: here the
"small" disturbance is half as strong as the pull. If the small body with the mass $m$ is at the
distance $a$ from a large one with the mass $M$, then the border is close to a sphere around the
small body with the radius

$$
r_\text{SOI} = a\left(\frac{m}{M}\right)^{2/5}.
$$

This is the **sphere of influence**. For the Moon it has a radius of 66,000 kilometers. The program
compares this with the places at which the two ratios are really equal:

```text
Radius of the sphere of influence
  Moon  66 thousand km
  Earth 925 thousand km
  equally good toward the Earth: 52
  equally good to the side: 67
  equally good away from it: 65
```

It is not exactly a sphere. On the side of the Earth it is flattened, and the formula is only good
for a small $m/M$. For the planets it is better, because there the ratio is at most a thousandth:

![Radii of the bodies (gray) and of their spheres of influence (blue). The scale is logarithmic.](../images/ch14-influence.svg)

The name sounds as if something ended at this sphere. Nothing does. In some games the ship is pulled
by one body only, and at the border the program changes from one to the other. This makes it
possible to compute the whole flight with Kepler's formulas, and it is a good way to *plan* a
flight. We will do this in Volume 2. But it leaves out interesting places, for example all those in
the second half of this chapter. In Orbiter, all bodies pull everywhere, and the sphere of influence
is not even in its code.

So what did the pilot see on the instrument? The original uses a simpler rule. It takes the body
with the strongest pull, and this is a different border:

```text
The way to the Moon, today 368349 km long
  from Earth to Sun: 255 thousand km from the Earth, 113 from the Moon
  from Sun to Moon: 340 thousand km from the Earth, 28 from the Moon
```

At 255,000 kilometers from the Earth, the Sun pulls more, although an ellipse around the Sun says
nothing useful about a flight to the Moon. If this happens to you, select the reference body by hand
(`REF` in the Orbit MFD).

## In Orbiter: a list for every ship

`PlanetarySystem::ScanGFieldSources` in `Psys.cpp` makes a list for a ship. It adds the pulls of all
bodies, and keeps those that contribute more than a millionth of the sum. After that,
`UpdateGFieldSources` looks at the list once in a minute. It drops the weakest body if it has become
too weak, and it tests *one* of the others, in turn. The first of these minutes has a random length,
so that not all ships do it in the same frame. With this list, a ship in a low orbit asks three
bodies instead of 33 for every look of its integrator.

There are two problems with it. The first one is the random length. If you start the same scenario
twice, the lists change at different moments, and the paths are not the same to the last digit. We
have decided in Chapter 3 that our simulator gives the same result every time.

The second problem is more serious. The original computes the motion of a ship in the frame of the
whole solar system: it adds the pulls and moves the ship with them. The Earth, however, does not
move by adding pulls. It goes where VSOP87 says, and VSOP87 knows all planets. Now let Jupiter have
less than a millionth of the sum. Then it falls off the list, and it does not pull the ship any
more. But it still pulls the Earth! Seen from the Earth, the ship now has an acceleration that
nobody has ordered. It is not the tiny *tide* of Jupiter, which would be harmless to forget. It is
its full pull, in the opposite direction, and this is ten thousand times more.

Does it matter? Here are two satellites that begin at the same place in the geostationary orbit. One
feels the tides of all bodies. The other one has the list of the original:

```text
A year in the geostationary orbit: apart by
   30 days    2 km; list: Sun, Moon, Jupiter
   91 days    6 km; list: Sun, Moon, Jupiter
  182 days   37 km; list: Sun, Moon
  365 days  319 km; list: Sun, Moon
```

For the first months Jupiter is on the list, and the two stay close together. Then Jupiter moves
away from the Earth, and its share falls below the limit. After a year the satellites are more than
300 kilometers apart, which is almost half a degree in the sky. This is not a catastrophe. The real
Earth is not a perfect ball, and that moves such a satellite much more (Chapter 15). But it is an
error that costs nothing to avoid.

> [!NOTE]
> The comparison uses our bodies and our integrator, with the original's rule for the list. The
> original looks at one candidate per minute, our program at all of them once per hour. The numbers
> of the original will be a little different.

## In Rust: tides, and no list

A body that pulls is a place and a strength:

```rust
/// A round body that pulls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Source {
    /// Where it is, as seen from the body to which everything refers.
    pub position: DVec3,
    /// Its gravitational parameter, in m³/s².
    pub mu: f64,
}

impl Source {
    /// The acceleration of a ship at `position`.
    pub fn pull(&self, position: DVec3) -> DVec3 {
        pull(self.position - position, self.mu)
    }
}
```

For its tide we could write `self.pull(position) - self.pull(DVec3::ZERO)`. But this is a difference
of two numbers that are nearly equal, and Chapter 4 has a name for it: cancellation. For a ship in a
low orbit, the two pulls of the Sun agree in the first four digits. For two ships that are ten
meters apart, they agree in ten. It is possible to do the subtraction on paper, before any number is
rounded. We write $\mathbf{d}$ for the place of the body and $\rho$ for the length of
$\mathbf{d} - \mathbf{r}$, the way from the ship to it. Its square is

$$
\rho^2 = d^2 - 2\thinspace \mathbf{r}\cdot\mathbf{d} + r^2 = d^2\thinspace (1 + q), \qquad q = \frac{\mathbf{r}\cdot(\mathbf{r} - 2\mathbf{d})}{d^2}.
$$

So $1/d^3 = (1+q)^{3/2}/\rho^3$, and the tide becomes

$$
\mathbf{a} = \frac{\mu}{\rho^3}\left(\mathbf{d} - \mathbf{r} - (1+q)^{3/2}\thinspace \mathbf{d}\right) = -\frac{\mu}{\rho^3}\left(\mathbf{r} + f\thinspace \mathbf{d}\right), \qquad f = (1+q)^{3/2} - 1.
$$

One subtraction is left, in $f$, and it is the same problem again: for a small $q$ it takes 1 from a
number close to 1. The trick is to multiply and divide by $(1+q)^{3/2} + 1$:

$$
f = \frac{(1+q)^3 - 1}{(1+q)^{3/2} + 1} = \frac{q\thinspace (3 + 3q + q^2)}{1 + (1+q)^{3/2}}.
$$

No difference of large numbers is left. The formula is from the textbook of Richard Battin, who led
the work on the guidance programs of Apollo. In code, $(1+q)^{3/2}$ is just the ratio $\rho/d$ to
the third power:

```rust
/// How much more the body pulls at `position` than in the origin.
///
/// It is `pull(position) - pull(origin)`, without subtracting two numbers that are
/// nearly equal.
pub fn tide(&self, position: DVec3) -> DVec3 {
    let way = self.position - position;
    let far = self.position.length();
    // The square of `way` is that of `far`, times 1 + q.
    let q = position.dot(position - 2.0 * self.position) / (far * far);
    let ratio = way.length() / far;
    // (1 + q)^(3/2) - 1
    let f = q * (3.0 + q * (3.0 + q)) / (1.0 + ratio * ratio * ratio);
    let distance = way.length();
    (position + self.position * f) * (-self.mu / (distance * distance * distance))
}
```

And this is the acceleration of a ship among many bodies:

```rust
/// The acceleration of a ship as seen from a body in the origin, which falls in the pull of
/// the `others` too.
// DIVERGES: the original adds all pulls in the frame of the solar system and moves the
// planets on their own. There, a body that is not in the ship's list still pulls at the
// planet, but not at the ship.
pub fn acceleration(
    position: DVec3,
    mu: f64,
    others: impl IntoIterator<Item = Source>,
) -> DVec3 {
    others
        .into_iter()
        .map(|other| other.tide(position))
        .fold(pull(-position, mu), |sum, tide| sum + tide)
}
```

The ship is always described relative to one body, and this body falls in the pull of all others
exactly as the ship does. Nobody can be forgotten on one side only. If you leave out a body now, you
lose its tide and nothing else.

Do we need a list at all? A measurement helps. One call of `acceleration` with all 32 other bodies
takes about 100 nanoseconds on the Mac on which this book is written, and one with only the Sun and
the Moon takes 12. At normal speed, a ship asks twice per frame. At the highest time warp, with ten
substeps of RK8, it asks 130 times, and this is 13 microseconds. A frame has 16,000. The list was a
good idea for the computers of its time. We leave it out, and with it the random number, the limit
and the forgotten Jupiter. If there are thousands of ships one day, we can think again.

What remains from this part of the original is the question which body pulls the most, for the
instruments:

```rust
/// The index of the body that pulls the most at `position`, and its share of the sum of all
/// pulls. C++: `GetDominantGravitySource`.
pub fn dominant(position: DVec3, sources: &[Source]) -> Option<(usize, f64)> {
    let pulls = || sources.iter().map(|source| source.pull(position).length());
    let (index, most) = pulls()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))?;
    Some((index, most / pulls().sum::<f64>()))
}
```

`max_by` needs a closure that compares, because `f64` is not `Ord`: NaN has no place in an order.
`total_cmp` gives it one. And `?` ends the function with `None` if there are no bodies.

## Three bodies

Two bodies move on ellipses, and Kepler's equation tells where they are at any time. For three
bodies nobody has found such a solution, and Henri Poincaré showed in 1890 that there is no hope for
one that would be as simple and as useful. But there are special cases. In 1772 Joseph-Louis
Lagrange asked whether three bodies can move so that the *shape* of their triangle never changes,
and he found five ways.

We take the Earth and the Moon on circles, and a ship that is too light to pull at them. Look at
them from a merry-go-round that turns once per month. Now the Earth and the Moon stand still. For
the ship, there are the two pulls and the centrifugal force, which pushes away from the center of
mass. At five places these three add up to zero. A ship that rests there on the merry-go-round will
stay.

Three of the places are on the line through both bodies. They were known before Lagrange, from
Leonhard Euler. We measure along the line in units of the distance between the two bodies: the Earth
is at 0, the Moon is at 1. The Moon has the share $s = m/(M+m)$ of both masses, so the center of
mass is at $s$. The condition at the place $x$ is

$$
x - s = (1-s)\thinspace \frac{x}{\lvert x\rvert^3} + s\thinspace \frac{x-1}{\lvert x - 1\rvert^3}.
$$

On the left is the centrifugal force, on the right are the two pulls. This equation has no solution
in simple formulas. But if you go along the line from one body to the next, the difference of the
two sides only grows, from minus infinity to plus infinity, and it does the same outside. So we can
look into the middle, throw away the half that cannot contain the solution, and repeat. After 60
times the rest is as small as the last digit:

```rust
/// Where the three points on the line through both bodies are: at which multiple of the
/// way from the large body to the small one, for L1, L2 and L3.
///
/// `share` is the part of the small body in the mass of both.
pub fn on_the_line(share: f64) -> [f64; 3] {
    // What pushes outward: the turn around the center of mass, less the two pulls.
    let push = |x: f64| {
        let pull = |offset: f64, share: f64| share * offset / offset.abs().powi(3);
        x - share - pull(x, 1.0 - share) - pull(x - 1.0, share)
    };
    [(0.0, 1.0), (1.0, 2.0), (-2.0, 0.0)].map(|(low, high)| {
        // It grows all the way from one end to the other, so half of the way is enough to
        // know on which side of the point we are.
        let (low, high) = (0..60).fold((low, high), |(low, high), _| {
            let middle = f64::midpoint(low, high);
            if push(middle) < 0.0 {
                (middle, high)
            } else {
                (low, middle)
            }
        });
        f64::midpoint(low, high)
    })
}
```

The other two points are Lagrange's own, and they are surprisingly simple. The ship, the Earth and
the Moon form a triangle with three equal sides, whatever the masses are. L4 is 60 degrees ahead of
the Moon, and L5 is 60 degrees behind:

![The Earth and the Moon in a frame that turns with them, and the five points of Lagrange. The lines are walls that a ship with a given energy cannot cross.](../images/ch14-lagrange.svg)

There is a pleasant surprise for a programmer. The points do not need circles. If the Moon moves on
an ellipse, the whole figure becomes larger and smaller with it, and each point still works. For the
points on the line, the state of a ship is the state of the Moon times $x$, position and velocity.
For the triangles, it is the state of the Moon, turned by 60 degrees. We have both operations since
Chapter 12:

```rust
/// The states of ships in the points L1 to L5, relative to the large body.
///
/// `small` is the state of the small body. The orbit may be an ellipse; then the whole
/// figure breathes with it.
pub fn points(small: StateVector, share: f64) -> [StateVector; 5] {
    let axis = small.angular_momentum().normalize_or_zero();
    let [l1, l2, l3] = on_the_line(share).map(|x| small * x);
    let [l4, l5] = [FRAC_PI_3, -FRAC_PI_3].map(|angle| turn(axis * angle) * small);
    [l1, l2, l3, l4, l5]
}
```

The program prints the places for the Moon and also for the Earth on its way around the Sun:

```text
Earth and Moon, 384 thousand km apart
  L1:     326 from the Earth,      58 from the Moon
  L2:     449 from the Earth,      65 from the Moon
  L3:     382 from the Earth,     766 from the Moon
Sun and Earth, 149598 thousand km apart
  L1:  148100 from the Sun,    1498 from the Earth
  L2:  151106 from the Sun,    1508 from the Earth
  L3:  149598 from the Sun,  299195 from the Earth
```

L1 and L2 of the Sun and the Earth are 1.5 million kilometers from us, four times as far as the
Moon. Observatories live there. At L1 they look at the Sun without a break, and at L2 the James Webb
telescope has the Sun, the Earth and the Moon behind its back.

## Walls

The energy of a ship is not constant any more, because the Moon moves and can give or take some.
That is how a swing-by works. But on the merry-go-round nothing moves except the ship, and there an
energy is constant. In the words of the frame that does not turn, it is

$$
C = \frac{v^2}{2} - \sum_k \frac{\mu_k}{\rho_k} - \mathbf{n}\cdot\mathbf{h},
$$

where $\mathbf{n}$ is the angular velocity of the two bodies and $\mathbf{h}$ the angular momentum
of the ship, both seen from the center of mass. This is **Jacobi's constant**. (Many books multiply
it by −2.) It is the only thing in the problem of three bodies that never changes:

```rust
/// What never changes for a ship near two bodies on circles, in J/kg: the energy, less what
/// the turn of the two has given or taken. Everything refers to the center of mass.
///
/// `rate` is the angular velocity of the two bodies, in radians per second.
pub fn jacobi(ship: StateVector, bodies: [Source; 2], rate: DVec3) -> f64 {
    let energy = ship.velocity.length_squared() / 2.0
        - bodies
            .iter()
            .map(|body| body.mu / body.position.distance(ship.position))
            .sum::<f64>();
    energy - rate.dot(ship.angular_momentum())
}
```

It is more useful than it looks. At every place of the merry-go-round, $C$ tells how fast the ship
is there, and a speed cannot be less than zero. So there are regions that a ship with a given $C$
cannot enter. Their borders are the lines in the figure above. A ship with a smaller $C$ than that
of a ship at rest in L1 can go around the Earth or around the Moon, but there is no way from one to
the other. If it gets a bit more, a door opens in the wall, and the door is L1. With a little more,
another one opens behind the Moon, at L2, and leads out of the system. This is why these points are
important even for ships that do not stay there: they are the cheapest doors between worlds.

## At work

`ch14_lagrange` puts five ships into the five points of the Earth and the Moon. In the first
experiment there is nobody else, and the Moon goes on a circle. But every ship begins one meter too
far out:

```text
The Moon on a circle, nobody else, one meter from the place
  day on which it is   10 m    1 km  1000 km  10,000 km  away
  L1                      5      12       22         25
  L2                      6      15       29         34
  L3                     14     118      286        343
  L4                      -       -        -          -
  L5                      -       -        -          -
```

![Ships that begin one meter from the points of Lagrange. The scale is logarithmic, so a straight line means that the distance grows by the same factor every day. L5 would look like L4.](../images/ch14-one-meter.svg)

At L4 and L5 the ships stay, for a year, within ten meters. At L1, L2 and L3 they leave. But look at
the *way* in which they leave. The distance does not grow by so many meters per day. It grows by a
*factor*. At L1 it becomes ten times larger every three and a half days, so that one meter becomes a
kilometer in twelve days, and a thousand kilometers in 22.

L1 to L3 are like a pencil that stands on its tip. The points are saddles: along the line of the
bodies it goes downhill to both sides. L4 and L5 are even hills, on which a ship should roll down in
all directions. But as soon as it moves, the Coriolis force of the merry-go-round bends its path,
and it walks around the top instead of leaving. This works if the small body has less than 3.85
percent of both masses, and the Moon has only 1.2. More than ten thousand asteroids wait at L4 and
L5 of Jupiter. Astronomers named them after the heroes of the Trojan War, and call them the Trojans.

Now the second experiment. The Moon goes where ELP82 says, the Sun and all planets pull, and the
ships begin exactly in their places. This is the loop of a real simulation: the bodies come from the
almanac at the beginning and the end of every hour, and the cubic curve of Chapter 11 fills the time
between:

```rust
let seen = |index: usize, u: f64| {
    let [body, earth] = [index, earth]
        .map(|index| between([ends[0][index], ends[1][index]], STEP, u));
    body - earth
};
ships = ships.map(|ship| {
    let rate = falling(|time, position| {
        let sources = others.iter().map(|&index| Source {
            position: seen(index, time / STEP).position,
            mu: mu(index),
        });
        acceleration(position, mu(earth), sources)
    });
    Method::Rk8.step(ship, STEP, rate)
});
let places = points(seen(moon, 1.0), share);
```

```text
The real Moon and everybody else: thousand km from the place
  day     L1     L2     L3     L4     L5
    1    0.0    0.0    0.0    0.2    0.2
    3    0.0    0.1    0.1    1.4    1.5
   10    2.0    1.0    0.2   23.5   15.1
   20   46.1   73.7    0.7   31.5   62.9
   30   93.6   gone    0.8   36.5   39.5
   60   gone   gone    3.4   71.0   36.4
   90   gone   gone   11.9   86.0   32.8
  180   gone   gone   gone  146.6   61.5
  270   gone   gone   gone  132.7   87.4
  365   gone   gone   gone  127.1   gone
```

L1 and L2 lose their ships within a month, as expected. A real ship there must correct its path all
the time, with small pushes. But the "good" points are a disappointment. In the first ten days, L4
and L5 are *worse* than all the others!

The Sun is the reason, and with the figure of the tide in Chapter 12 we can understand it. A tide
grows in proportion to the distance from the Earth. A ship on the line through the Moon, at $x$
times its distance, feels $x$ times the Moon's tide. So it goes with the Moon, whatever the Sun
does. But at L4 the tide has another direction than at the Moon, and it is not the one that would be
needed. The Sun pushes both ships out of their places, and then they walk around them in wide loops:

![Two ships that began at L4 (blue) and L5 (purple) of the real Earth and Moon on 28 December 2026, during 330 days, in a frame that turns with the Moon and in which its distance is always 1. The red dots are the points, and the gray circle is the path of the Moon.](../images/ch14-year.svg)

The ship from L4 is still there after a year. The one from L5 is thrown out in the last weeks. With
another day to begin, it can be the other way round. Clouds of dust may gather there now and then,
and some observers say that they have seen them, but there is no asteroid that has stayed at these
points of the Moon.

## Two skies

Factors are dangerous. Remember the number of Chapter 3: at the distance of L1, an `f64` cannot say
where a ship is to better than 0.06 micrometers. A ship that is put there with the best possible
care has an error of this size. It becomes ten times larger every three and a half days. After six
weeks it is a thousand kilometers, and then it decides whether the ship falls to the Earth or to the
Moon.

So there are flights for which two correct programs give different results, even if they differ only
in the order in which they add. Even the same program does, on two computers whose sine differs in
the last digit. This is what the word **chaos** means here: not disorder, but an error that grows by
a factor. More digits do not help much. Ten more digits, which would make everything slow, buy one
more month.

Poincaré understood this in 1890, long before there was a computer to show it. For us it has three
consequences.

- We never test a simulation by asking where a ship is after a long flight, unless we know that its
  orbit is not chaotic. We test functions, invariants, and short flights.
- Recordings and multiplayer cannot rely on "the same start gives the same flight" between different
  computers. They must store positions.
- A real space probe has the same problem. Nobody computes its flight once and for all. The people
  on the ground measure where it is, and correct.

## How we know

- **Tides.** For the Moon and the Sun and a ship at 270,000 kilometers, the formula agrees with the
  difference of the two pulls to 12 digits. Over one meter, where the difference has lost most of
  its digits, we compare with the first two terms of a series instead, to 15 digits:

  ```rust
  #[test]
  fn a_tide_is_the_difference_of_two_pulls() {
      let ship = DVec3::new(2.5e8, -3.0e7, 1.0e8);
      for source in [MOON, SUN] {
          let difference = source.pull(ship) - source.pull(DVec3::ZERO);
          assert_near(source.tide(ship), difference.into(), 1e-12);
      }
  }

  #[test]
  fn a_tide_keeps_its_digits_over_one_meter() {
      let distance = SUN.position.length();
      let along = SUN.position / distance;
      let tide = SUN.tide(along).dot(along);
      // The first terms of the series in 1 / distance.
      let expected = SUN.mu * (2.0 + 3.0 / distance) / distance.powi(3);
      assert_close(tide, expected, 1e-15);
  }
  ```

- **Any center will do.** A ship near the Moon has an acceleration relative to the Earth and one
  relative to the Moon. Their difference must be the acceleration of the Moon itself. This test
  would find every wrong sign in `acceleration`:

  ```rust
  #[test]
  fn it_does_not_matter_from_where_we_look() {
      let ship = DVec3::new(2.9e8, 1.0e7, -2.0e8);
      let from_earth = acceleration(ship, EARTH, [MOON, SUN]);
      let of_moon = acceleration(MOON.position, EARTH + MOON.mu, [SUN]);
      let seen_from_moon = |position: DVec3, mu: f64| Source {
          position: position - MOON.position,
          mu,
      };
      let others = [
          seen_from_moon(DVec3::ZERO, EARTH),
          seen_from_moon(SUN.position, SUN.mu),
      ];
      let from_moon = acceleration(ship - MOON.position, MOON.mu, others);
      assert_near(from_earth - of_moon, from_moon.into(), 1e-14);
  }
  ```

- **The five points.** L1, L2 and L3 agree with published values to six digits. And for a Moon on an
  ellipse, at three moments, the acceleration at each point is that of the Moon, stretched or turned
  in the same way as its place.
- **Jacobi.** A ship begins 0.1 percent beside L1 and flies for 60 days, thousands of kilometers
  from where it began. $C$ stays the same to nine digits. This tests the bodies, the integrator and
  the formula at once.

## What it leaves out

- **Round bodies.** All pulls here are those of points. In a low orbit, the bulge of the Earth is
  ten thousand times more important than the Moon. It has the next chapter for itself.
- **The mass of the ship.** It pulls nobody, and ships do not pull at each other. The pull of a
  whole space station, 100 meters away, is less than a billionth of that of the Earth.
- **Asteroids and distant moons.** Only bodies with a file exist. For ships this does not matter.
- **Very large steps.** When a step is longer than a part of the orbit, the original changes to
  Encke's method, which follows Kepler's ellipse. In its present version it forgets *all* other
  bodies while it does that. Chapter 18 comes back to this.

## Summary

- All bodies pull everywhere. For an orbit around one body, only the tides of the others matter: the
  pull at the ship minus the pull at the body.
- The tide falls with the third power of the distance. In orbits around the Earth, the Moon comes
  first, then the Sun, and then nothing for a long time.
- The sphere of influence, $a\thinspace (m/M)^{2/5}$, is the border between two *descriptions*. Orbiter's
  instruments use another rule: the strongest pull.
- The original keeps a list of bodies for each ship. We ask all of them, and relative to one body,
  so that a forgotten body cannot pull at one side only.
- The five points of Lagrange turn with two bodies: three on the line, two in triangles with equal
  sides. `lagrange::points` makes them out of the state of the small body.
- Jacobi's constant $C$ never changes, and tells which regions a ship cannot enter.
- L1, L2 and L3 lose a ship by a factor of ten in some days. L4 and L5 hold it, if nobody else
  disturbs. For the Moon's points, the Sun does.

## Exercises

1. Does Phobos, the inner moon of Mars, have room for a satellite? It has a mass of
   $1.066\cdot 10^{16}$ kg, a mean radius of 11.1 km, and it is 9376 km from the center of Mars.
   Compute L1 and L2, and compare with our Moon. *Hint:* beyond L1 and L2, nothing can go around the
   small body.
2. How many digits does the simple subtraction of the two pulls lose? Compute the tide of the Sun in
   both ways for ships that are 1 m, 1 km, 7000 km and as far as the Moon from the origin, and print
   the power of ten of the relative error. *Hint:* the place of the Sun has only 16 digits, too.
3. Use the table of the first experiment to compute how many days the distance from L1 needs to
   become ten times larger. When is a ship 1000 km away if its only error is the rounding of its
   position? *Hint:* start from 1 km and 1000 km, where the growth is regular.
4. Is the James Webb telescope in the shadow of the Earth? Compute how large the Earth and the Sun
   appear from L2, in degrees, and how much of the Sun the Earth would cover. *Hint:* the solar
   panels are the reason why the telescope does not stay in the point, but goes around it in a wide
   loop.
5. Find the largest share of the small body for which L4 holds a ship. Choose units in which the
   distance and both masses together are 1, and let a ship fly for 100 revolutions, a millionth
   beside L4. *Hint:* the exact answer is $(1 - \sqrt{23/27})/2 = 0.0385$.
