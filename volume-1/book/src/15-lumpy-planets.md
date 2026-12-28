# Lumpy Planets

On 24 April 1972, the crew of Apollo 16 left a small satellite in an orbit around the Moon, about a
hundred kilometers high. It was meant to send data for a year. There is no air at the Moon, nothing
that could slow a satellite down, and by all that we have learned so far it should still be there.
It fell on the Moon after 35 days.

Nothing was wrong with it. The Moon is not a ball of the same stuff everywhere. Under its dark
plains lie heavy masses, and each time the satellite passed over them, they pulled a little. At the
end of this chapter, the same will happen to a satellite of ours.

But we begin at home. The Earth turns, and so its waist is thicker than it should be: the equator is
21 kilometers farther from the center than the poles. This is only a third of a percent. It is
enough to turn the orbit of the space station by five degrees every day.

**In this chapter you will learn:**

- how a bulge turns the plane of an orbit, and what this has to do with a gyroscope
- why satellites that look at the Earth like an inclination of 98 degrees
- how thousands of lumps fit into one sum, and how to compute it without trouble at the poles
- where a geostationary satellite goes if nobody holds it
- what the original computes, and what it says about Uranus
- why most low orbits around the Moon end on the ground

## The bulge

Cut the Earth into a ball and a belt around its equator. The ball pulls toward the center, as
before. The belt pulls, too, and when the ship is north of the equator, the belt is a bit to the
south. So the ship is pulled out of its plane, back toward the equator. Half a revolution later, it
is south of the equator and is pulled north:

![The bulge pulls the ship toward the equator, on both sides. This does not tilt the plane of the orbit. It turns it around the axis of the Earth.](../images/ch15-bulge.svg)

You might think that these pulls fold the plane down to the equator. But an orbit is a gyroscope.
The two forces together are a torque, and a torque changes the angular momentum $\vec h$ *in its own
direction*. The torque is perpendicular to the paper, and so the tip of $\vec h$ does not move down
in the picture. It moves out of it. In the course of days, $\vec h$ walks around the axis of the
Earth in a circle, like the axis of a spinning top around the vertical. The inclination stays, and
the node wanders.

How strong is this? The potential of a flattened planet with the radius $R$ at its equator is

$$
U = -\frac{\mu}{r}\left[1 - J_2\left(\frac{R}{r}\right)^2 \frac{3\sin^2\varphi - 1}{2}\right],
$$

where $\varphi$ is the latitude. The number $J_2$ says how flat the planet is. For the Earth, it is
0.00108263. If you add up what this does during one revolution, the node moves with the mean rate

$$
\dot\Omega = -\frac{3}{2}\, J_2 \left(\frac{R}{p}\right)^2 n \cos i,
$$

where $n = \sqrt{\mu/a^3}$ is the mean motion of the ship and $p = a(1-e^2)$. For orbits to the east
($i < 90°$) the sign is negative: the plane turns to the west. The periapsis moves inside the plane,
too:

$$
\dot\omega = \frac{3}{4}\, J_2 \left(\frac{R}{p}\right)^2 n\, (5\cos^2 i - 1).
$$

In the code this is one function with two results:

```rust
{{#include ../../code/examples/ch15_nodes.rs:formulas}}
```

## Orbits that follow the Sun

![How fast the plane of a circular orbit turns, for three heights. Where a curve crosses the dashed line, the orbit keeps its angle to the Sun.](../images/ch15-nodes.svg)

At first the drift was only a nuisance. Then somebody noticed what one can do with it. The Earth
goes around the Sun by almost one degree per day. If the plane of an orbit turns at the same rate
and in the same direction, then its angle to the Sun never changes. Such a satellite passes over
every place at the same local time, for example always at half past ten in the morning. All its
photographs have the same shadows, and you can compare this week's with last year's. Or it flies
over the border of day and night, and its solar panels are never in the dark.

To turn eastward the orbit must go backward ($i > 90°$), and the formula says which inclination it
needs:

```text
{{#include ../../code/output/ch15_nodes.txt:8:12}}
```

Hundreds of satellites use such **sun-synchronous** orbits. They cost some fuel at the start,
because a rocket to the west cannot use the rotation of the Earth. After that the bulge does the
work, free of charge, for years.

There is another special inclination. At 63.4 degrees, $5\cos^2 i$ is exactly 1, and the periapsis
does not move. A satellite that must stand high over Russia for hours needs a long ellipse with its
highest point in the north, and it must remain in the north. The Soviet Molniya satellites have used
this since 1965. Here are ellipses with four inclinations. The first column of results is flown step
by step, the second one is the formula:

```text
{{#include ../../code/output/ch15_nodes.txt:14:18}}
```

## A sum of waves

The bulge is only the first and largest deviation. The southern half of the Earth is a bit wider
than the northern one, so the Earth is slightly a pear. The equator itself is not a circle. There
are mountains, and heavy and light rocks below them. All of this fits into one scheme.

You know how a sound can be written as a sum of sines: a slow wave for the coarse shape, faster ones
for the details. On a globe, the waves are called **spherical harmonics**, and each one has two
numbers. The *degree* $n$ says how many waves there are in total. The *order* $m$ says how many of
them go around the axis:

![Four waves on a globe, hundreds of times too strong and more. The dashed circle is the ball. With order 0, the globe is the same all around, and the picture shows it from the side. The first one is the bulge, and the second one makes a pear.](../images/ch15-waves.svg)

Each wave has two coefficients, $C_{nm}$ and $S_{nm}$, for its strength and for its place around the
axis. The potential is the sum of all, and the waves with the degree $n$ fall with $(R/r)^n$:

$$
U = -\frac{\mu}{r}\left[1 + \sum_{n=2}\left(\frac{R}{r}\right)^n \sum_{m=0}^{n} P_{nm}(\sin\varphi)\left(C_{nm}\cos m\lambda + S_{nm}\sin m\lambda\right)\right].
$$

The $P_{nm}$ are Legendre's functions, and $\lambda$ is the longitude. If you compare this with the
bulge, you find $C_{20} = -J_2$. The degree 1 is missing, because it would only say that the center
of mass is somewhere else than in the origin.

How does one measure thousands of such numbers? With satellites. Radio stations and lasers follow
them for years, and one looks for the coefficients that explain all their paths. The model EGM96,
made by NASA and others in 1996, goes to degree 360. This is a list of 130,000 numbers. If the
oceans were at rest and only gravity formed them, their surface would have hills and valleys, and we
can compute them from the same list:

![How high the sea would stand over a perfect ellipsoid, computed from the waves of EGM96 up to degree 10. The lines are 20 meters apart, red above and blue below, and the gray line is zero.](../images/ch15-geoid.svg)

South of India the sea stands a hundred meters too low, and near New Guinea seventy meters too high.
Ships do not notice. "Downhill" is where gravity points, and on this surface it points nowhere.

How much does all this matter for a ship? The program takes places all over the globe, 400
kilometers above the ground, and prints the strongest pull of each group of waves:

```text
{{#include ../../code/output/ch15_lumps.txt:1:6}}
```

The bulge is the only one that counts for most purposes. Everything else is a hundred times weaker,
and only slowly becomes less.

## Where satellites gather

A hundred times weaker is still not nothing, if it always pulls in the same direction. A
geostationary satellite is such a case. It hangs over one place, and whatever is wrong with the
Earth below stays there. The wave with degree 2 and order 2 gives the equator two high and two low
sides, and all satellites slide along the orbit, slowly, away from the high sides:

```text
{{#include ../../code/output/ch15_nodes.txt:20:29}}
```

![The longitude of geostationary satellites that nobody holds, during more than three years. They swing around two places, like pendulums.](../images/ch15-stationary.svg)

Every satellite swings around one of two places: 75 degrees east, south of India, or 105 degrees
west, near the Galápagos Islands. A satellite that begins there stays. All others need about two
meters per second of fuel each year to remain where they are, and when the fuel is gone, they begin
to swing. This is why the two places are something like graveyards: dead satellites from all over
the world pass there. A dead one from the longitude of London comes back after more than three
years, and has been over Japan.

## In Orbiter: three levels

The original knows three kinds of planets.

- **A ball.** This is the default. The option *Nonspherical gravity sources* is off, and all planets
  are perfectly round.
- **Rings.** The file of a planet can have a line `JCoeff` with $J_2$, $J_3$ and $J_4$. The formulas
  are written out in `SingleGacc_perturbation` in `Psys.cpp`.
- **Waves.** In the newest versions, a planet can name a complete list, with the key
  `GravModelPath`. `Earth.cfg` asks for EGM96, up to degree 10. Mercury, Venus, the Moon, Mars and
  Vesta have lists as well. `PinesGrav.cpp`, by Matthew Hume, does the sum.

We can test the files against the numbers that NASA publishes. What decides is the product
$J_2 R^2$:

```text
{{#include ../../code/output/ch15_lumps.txt:8:14}}
```

For Jupiter and Saturn, the coefficient is right, but it belongs to the radius of the *equator*, and
the program multiplies it with the *mean* radius, which is smaller. The coefficient of Uranus is
simply wrong. It is three and a half times too large, and the orbit of your ship would turn three
and a half times too fast. We read the files as they are, because they belong to the installation
and not to the program. If you want to fly at Uranus, write `JCoeff = 0.0034` into `Uranus.cfg`.

One more thing is easy to miss. When a time step becomes longer than one percent of an orbit, the
original changes to a more stable way to move ships, and this one ignores all disturbances. So if
you warp time by 10,000 in a low orbit, the Earth becomes a ball again, even if the option is on,
and the plane of your orbit stands still.

## In Rust: no trouble at the poles

The formula with $\varphi$ and $\lambda$ has a flaw. For the acceleration we need the slope of $U$,
and to the east it is

$$
\frac{1}{r\cos\varphi}\,\frac{\partial U}{\partial\lambda}.
$$

At a pole, $\cos\varphi$ is zero, and so is the slope, and the computer has to divide zero by zero.
Near a pole it loses digits. But nothing special happens there in reality. The trouble comes from
longitude, not from gravity.

Samuel Pines found a way out in 1973. Every $P_{nm}(\sin\varphi)$ contains the factor
$\cos^m\varphi$. He takes it away from there and gives it to the sines and cosines of the longitude.
With the direction to the ship, $s = \cos\varphi\cos\lambda$, $t = \cos\varphi\sin\lambda$ and
$u = \sin\varphi$, we get

$$
\cos^m\!\varphi\,\cos m\lambda + i\,\cos^m\!\varphi\,\sin m\lambda = (s + i\,t)^m.
$$

These are the powers of one complex number. No angle is left, no sine, and nothing to divide by.
`glam` has no complex numbers, but `DVec2::rotate` multiplies two of them:

```rust
let around: Vec<_> =
    successors(Some(DVec2::X), |power| Some(power.rotate(DVec2::new(s, t))))
        .take(degree + 1)
        .collect();
```

`successors` makes a sequence in which each element comes from the one before: 1, $(s+it)$,
$(s+it)^2$ ...

What remains of Legendre's functions are polynomials in $u$, and each one can be computed from two
others with a lower degree. The factors contain square roots, because all coefficients in the files
are *normalized*, so that a wave of any degree with the strength 1 is equally strong on average. The
original computes these roots anew for every ship and every look. They depend on nothing but $n$ and
$m$, so we put them next to the coefficients when we read the file:

```rust
{{#include ../../../crates/orbiter-core/src/harmonics.rs:harmonics}}
```

Here is the whole sum. For each row of waves it computes the polynomials from the last two rows, and
then collects the potential and four sums for the acceleration:

```rust
{{#include ../../../crates/orbiter-core/src/harmonics.rs:sum}}
```

The three buffers change their places with one assignment of a tuple, and nothing is copied. The
original has a table for all rows instead, and it keeps the table and all intermediate sums *in the
planet*. To compute the gravity of a constant planet, it needs a `const_cast`. As long as there is
only one thread this works. Our `sum` takes `&self`, and any number of ships can ask at the same
time.

And the rings? The original has separate formulas for them. But rings are waves with the order 0. So
we only need another constructor, and one function computes everything:

```rust
{{#include ../../../crates/orbiter-core/src/harmonics.rs:zonal}}
```

The file is a table with commas between the numbers. `parse` reads as many rows as the planet asks
for:

```rust
{{#include ../../../crates/orbiter-core/src/harmonics.rs:parse}}
```

One look with degree 10 takes 0.3 microseconds, and with all 360 degrees 130. The cost grows with
the square of the degree, and at the height of the ISS there is not much to win: the waves of the
degrees 21 to 50 together are a hundred-thousandth of the pull. Degree 10 is a good choice.

## At work: the Earth

A ship that flies over a lumpy planet needs one more thing, because the lumps turn with the ground.
We rotate the position into the axes of the planet with the attitude from Chapter 13, ask the field,
and rotate the answer back:

```rust
{{#include ../../code/examples/ch15_nodes.rs:step}}
```

With this, the ISS flies for ten days, and the program looks at its node:

```text
{{#include ../../code/output/ch15_nodes.txt:1:6}}
```

Five degrees per day, as promised in Chapter 7. For the node, all waves after the first make no
difference in the first three digits. The formula is a bit off, by less than half a percent, because
it leaves out everything that is proportional to $J_2^2$.

## At work: the Moon

For the Moon, everything is different. It turns slowly, and its bulge is five times smaller than
that of the Earth. But it has **mascons**, *mass concentrations*. When huge rocks fell on the Moon
four billion years ago, dense material rose from below into the holes. In 1968, Paul Muller and
William Sjogren found them in the radio signals of the Lunar Orbiter probes. Our file has the first
ten degrees of the field that Lunar Prospector measured thirty years later. The program puts
satellites in circular orbits, 100 kilometers high, with five inclinations:

```text
{{#include ../../code/output/ch15_lumps.txt:16:22}}
```

![The lowest height of three satellites that begin 100 kilometers above the Moon, with inclinations of 11, 45 and 86 degrees.](../images/ch15-moon.svg)

At 11 degrees the satellite falls on the Moon within three weeks. This was the inclination of the
satellite of Apollo 16. (It went around in the other direction, and on a slightly different orbit,
so it had some days more.) The energy does not change much. What changes is the eccentricity. The
orbit keeps its size and becomes longer and narrower, until its lowest point touches the ground.

At 86 degrees nothing bad happens. There are a few inclinations like this, at which the pushes of
the mascons cancel in the long run. They are called *frozen orbits*, and mission planners know them
by heart. If you leave a ship at the Moon in Orbiter with the option switched on, choose one of
them, or a much higher orbit.

## How we know

- **The original.** The golden vectors have the original's reader and its sum for the Earth and the
  Moon, at six places each. We read the same coefficients from a text in the format of the files,
  and the accelerations agree in 13 digits:

  ```rust
  {{#include ../../../crates/orbiter-core/src/harmonics.rs:test_pines}}
  ```

  The separate formulas for the rings agree with our sum in 12 digits. These two pieces of code in
  the original have never met, so this is a good test of both.
- **The slope.** The acceleration must be the slope of the potential, everywhere. We compute both,
  so the test only has to take differences. One of its places is exactly at the North Pole, and one
  is one meter from the South Pole:

  ```rust
  {{#include ../../../crates/orbiter-core/src/harmonics.rs:test_slope}}
  ```

- **The sky.** The two places at which geostationary satellites rest are known from observation:
  75.1° east and 105.3° west. And a satellite of Apollo 16 fell down.

## What it leaves out

- **The tides.** Moon and Sun deform the Earth by some centimeters, and the bulge changes with them.
  This moves satellites by meters.
- **The bulges of the others.** We add the field of the body around which a ship flies. The original
  adds those of all bodies on its list. At the distance of the Moon, the pull of the Earth's bulge
  is less than a billionth of what we feel on the ground.
- **Large steps.** A step must be short enough to see the lumps. Degree 10 has waves of 4000
  kilometers, over which a low satellite flies in nine minutes. And the geostationary satellites
  need steps of one hour: with two hours, the error of RK8 is already large enough to send one of
  them to the wrong side of the Earth. What to do with longer steps is a question for Chapter 18.
- **Ships as long objects.** The lower end of a ship is pulled more than the upper one, and this
  turns it. Volume 2 comes back to this.

## Summary

- The bulge pulls a ship toward the equator. The orbit is a gyroscope and answers with a turn of its
  plane: $\dot\Omega = -\frac32 J_2 (R/p)^2 n \cos i$. For the ISS these are five degrees per day to
  the west.
- At about 98 degrees, a low orbit follows the Sun. At 63.4 degrees, its periapsis stays where it
  is.
- A field of gravity is a sum of waves with a degree and an order. The bulge is $C_{20} = -J_2$.
- Pines's form has no angles: $(s+it)^m$ replaces the longitude, and there is no division by
  $\cos\varphi$.
- `Harmonics::sum` gives the potential and the acceleration in the axes of the body. It makes no
  difference between rings and waves.
- Geostationary satellites swing around 75° east and 105° west. Low satellites of the Moon fall
  down, except at some inclinations.
- The original has all this switched off by default. Its $J_2$ of Uranus is three and a half times
  too large.

This is the end of Part III. We can compute where every body of the solar system is, how it turns,
and how it pulls, from the files of an Orbiter installation. So far, all of this are functions that
wait for somebody to call them. In Part IV they become a world.

## Exercises

1. In Chapter 13 the launch window for the ISS came four minutes earlier every day, because the
   Earth turns under a plane that stands still. How much earlier is it really? *Hint:* now the plane
   moves by $\dot\Omega$, against the rotation of the Earth.
2. Does Mars have sun-synchronous orbits? Compute the inclination for a height of 400 kilometers.
   The data are $J_2 = 0.00196045$, $R = 3396.2$ km, and a year of 686.98 days. Probes at Mars
   really use them.
3. In Chapter 12, Ariel was 45 seconds faster than the ellipse in its file. For a moon on a circle
   over the equator, the true period is shorter than that of the ellipse of the moment by the factor
   $1 - 3J_2(R/r)^2$. How many seconds does this explain, with the measured $J_2$ of 0.00334343 and
   $R = 25{,}559$ km, and how many with the numbers in the file?
4. Which quantities stay the same during a flight around a planet with a bulge but without other
   lumps? Test the energy with and without the potential of the bulge, the direction of $\vec h$,
   and the part of $\vec h$ along the axis, during one day. *Hint:* the planet looks the same after
   a rotation around its axis.
5. How much fuel does a geostationary satellite need to stay over your longitude? Add up the pull to
   the east or west for a year, in m/s. Which longitude is the most expensive? *Hint:*
   `orbiter_golden::gravity_file(0)` is a file with the first ten degrees of EGM96.
