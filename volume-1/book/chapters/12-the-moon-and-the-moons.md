# Chapter 12 · The Moon and the Moons

On the evening of 7 January 1610, Galileo Galilei pointed a telescope that he had built himself at
Jupiter. He saw three small stars in a straight line with the planet, two to the east and one to the
west. The next evening all three were in the west. On the 10th there were two in the east, on the
13th there were four. By then he had understood that these were not stars, and that not everything
in the sky goes around the Earth.

At the end of this chapter our program prints his notebook for the same week. The four moons of
Jupiter come out where he drew them, 416 years later, from a file of 2561 numbers.

**In this chapter you will learn:**

- why the Moon stays with the Earth although the Sun pulls more
- what the Sun does to the Moon's ellipse, and what this means for a flight to the Moon
- how three moons of Jupiter keep each other in step
- how four different theories hide behind one trait
- how a planet moves around the center of mass with its moons
- how long an orbit from six numbers is good for a moon that has no theory

## Pulled by two

The Sun pulls the Moon more than the Earth does. On average it is 2.2 times as much, and on 1
January 2000 it was even more:

```text
Accelerations on 1 January 2000, in millimeters per second squared:
  the Moon by the Earth     2.461
  the Moon by the Sun       6.151
  the Earth by the Sun      6.133
  the difference of those   0.023
```

Why does the Moon not fly away? Because the Sun pulls the Earth, too, and with nearly the same
acceleration. Both fall around the Sun together, like the astronaut and the space station in Chapter 1.
The Moon only notices the *difference*, and this is a hundred times smaller than the pull of the
Earth.

This difference has a pattern. When the Moon is between Sun and Earth, the Sun pulls it more than
the Earth, away from us. When it is on the far side, the Sun pulls the *Earth* more, and the Moon
stays behind. This is also away from us. And when the Moon is at the side, the two pulls are not
quite parallel, and a part of the difference points inward:

![What is left of the Sun's pull when the Earth's share is taken away. The Moon is pulled away from the Earth when it is in line with the Sun, and toward the Earth, half as strongly, a quarter of an orbit later.](../images/ch12-tide.svg)

The same pattern, on a globe of water instead of an orbit, is the reason for the tides.

## An ellipse that breathes

One percent does not sound like much, but it works on every orbit, and always in the same rhythm.
The long axis of the Moon's ellipse does not keep its direction. It turns once in 8.85 years. And
the ellipse itself becomes longer and rounder, depending on where its long axis points:

![The eccentricity of the Moon's ellipse of the moment, computed from the pulls of the Earth and the Sun. The yellow lines mark days on which the long axis points to the Sun. The short waves belong to the month.](../images/ch12-evection.svg)

We can see it in numbers if we look at the ellipse of the moment once in every 27.55 days. This is
the time from perigee to perigee, and with it the short waves disappear:

```text
The Moon's ellipse of the moment:
  date         Sun–perigee line   eccentricity   perigee of this ellipse
  2026-01-01            19°          0.0629            360271 km
  2026-01-28            37°          0.0419            365821 km
  2026-02-25            84°          0.0266            370135 km
  2026-03-24            42°          0.0362            366866 km
  2026-04-21            20°          0.0556            361386 km
  2026-05-18             7°          0.0701            357934 km
  2026-06-15             3°          0.0748            357186 km
  2026-07-12            14°          0.0680            359091 km
  2026-08-09            28°          0.0522            363218 km
  2026-09-05            56°          0.0338            368269 km
  2026-10-03            69°          0.0284            369443 km
  2026-10-31            29°          0.0445            364247 km
```

When the long axis points to the Sun, in May and June 2026, the eccentricity is 0.075. When it
points sideways, it is 0.027. The perigee of the ellipse moves by 13,000 kilometers in four months.
A pilot who plans a flight to the Moon with *the* orbit of the Moon from a table will arrive
somewhere else. This is the reason why the transfer instrument of Volume 2 asks for the Moon's
present state and not for its average.

Astronomers knew this long before they knew gravity. Ptolemy found in the second century that the
Moon can be more than a degree away from where a circle with one correction has it. This second
correction has been called **evection** since the 17th century. Tycho Brahe found the third one, the **variation**.
Isaac Newton explained both and got the motion of the perigee wrong by a factor of two. He is said
to have complained that no other problem had ever made his head ache.

### The sum

The theory that Orbiter uses, ELP2000-82 by Michelle Chapront-Touzé and Jean Chapront, has the same
form as the theory of the planets: a sum of oscillations. The angles, however, are different. All of
them are combinations of only four, which Charles-Eugène Delaunay chose around 1860:

- $D$, how far the Moon is ahead of the Sun. It is 0 at new moon and 180° at full moon.
- $l'$, the mean anomaly of the Sun, which means the time of the year.
- $l$, the mean anomaly of the Moon, its way since the perigee.
- $F$, how far the Moon is from its ascending node.

Every line of the file has four integers that say how often each angle counts, and a size. The
example program reads the longitude and sorts by size:

```rust
let text = orbiter.read("Config/Moon/Data/ELP82.dat")?.text;
let mut table = Table::new(&text);
let count: usize = table.number()?;
let mut terms = (0..count)
    .map(|_| Ok((table.numbers::<4>()?, table.numbers::<7>()?[0])))
    .collect::<Result<Vec<_>, Mistake>>()?;
terms.sort_by(|(_, a), (_, b)| b.abs().total_cmp(&a.abs()));
println!("      D   l'   l   F");
for (multiples, size) in &terms[..7] {
    let multiples = multiples.map(|n| format!("{n:>4}")).concat();
    println!("  {multiples}   {:>7.3}°", size / 3600.0);
}
```

```text
The seven largest oscillations of the Moon's longitude:
      D   l'   l   F
     0   0   1   0     6.289°
     2   0  -1   0     1.274°
     2   0   0   0     0.658°
     0   0   2   0     0.214°
     0   1   0   0    -0.185°
     0   0   0   2    -0.114°
     2   0  -2   0     0.059°
  244 of 829 terms are used
```

The first and the fourth are the ellipse. The second is the evection, 1.274°, more than twice the
width of the Moon in the sky. The third is the variation, with twice the angle to the Sun. The fifth
has the rhythm of the year: in January, when the Sun is nearest, the month is a little longer than
in July.

The file contains 829 terms for all three coordinates, and this example uses the 244 that are larger
than a millionth of a radian, or of the distance. (The `ErrorLimit` in the Moon's file is ten times
larger, and so the simulator needs only 116.) How far the Moon is from us follows from the same
sum, and we can look for the extremes of a decade:

```text
The Moon in the years 2020 to 2029:
  nearest   356568 km on 2023-01-21
  farthest  406691 km on 2025-11-20
```

Between the two are 50,000 kilometers, four times the diameter of the Earth.

## In step

Galileo's moons have a secret that he could not see. In the time in which Ganymede goes around
Jupiter once, Europa goes around twice and Io four times, nearly. Two moons that meet at the same
place again and again pull each other always in the same direction, and small pulls add up. This is
a **resonance**. Often it throws one of the two out of its orbit. Here it holds the three together:

![Seven days of Jupiter's large moons, seen from the side, as Galileo drew them. When Europa has gone around once, Io has gone around twice.](../images/ch12-moons.svg)

For the mean longitudes of Io, Europa and Ganymede, Pierre-Simon Laplace found that

$$
\lambda_1 - 3\lambda_2 + 2\lambda_3 = 180°.
$$

It is not approximately true, it is true on average forever, as far as anybody can measure. If the
sum becomes a little larger than 180°, the moons pull each other back. We can check it with the
positions over six centuries:

```text
Longitudes around Jupiter, and Laplace's sum:
  date              Io   Europa  Ganymede  l1 - 3 l2 + 2 l3
  1610-01-01      256°     261°      353°          180°
  1800-01-01      215°     140°      194°          183°
  2000-01-01      276°     161°      195°          182°
  2026-01-01      331°     277°      341°          183°
  2200-01-01      181°     285°      246°          177°
```

The few degrees around 180 are the ellipses. We use the true longitudes here, and Laplace meant the
mean ones.

The relation has two consequences. The three moons can never line up on the same side of Jupiter.
Try it: with all three longitudes equal, the sum is 0. And because Europa pulls Io always at the
same places, Io's orbit cannot become a circle. Jupiter's enormous pull kneads the moon on its small
ellipse, stronger and weaker, every 42 hours. In March 1979 three scientists published the
prediction that Io must be molten inside. A few days later the space probe Voyager 1 photographed a
volcano.

## In Orbiter

In the original there is a DLL for each of these moons. Behind them are three programs from the
1970s to 1990s, translated from Fortran: ELP82 for the Moon, Lieske's E15 for the moons of Jupiter,
and TASS 1.7 by Alain Vienne and Luc Duriez for eight moons of Saturn. Their authors had different
habits. Lieske counts days from 1976, TASS counts years from 1980. Lieske's coordinates lie in the
plane of Jupiter's equator, those of ELP82 in the ecliptic *of the date*, which turns slowly against
that of J2000. The files are lists of numbers without a word of explanation.

Some moons are worse off. Phobos, Deimos, Triton and the moons of Uranus have DLLs that exist
only as programs for 32-bit Windows. The project does not have their source code. The 64-bit version
of Orbiter cannot load them and falls back to the six numbers in the moon's file. We do the same,
and at the end of this chapter we shall see how good this is.

## In Rust: four theories, one trait

`elp82.rs`, `e15.rs` and `tass17.rs` implement the trait `Ephemeris` from Chapter 11, and nobody
outside these files needs to know anything about anomalies, inequalities or Delaunay. Each file has
one idea that is worth a look.

**ELP82 has angles that are polynomials.** The month becomes shorter and longer over the centuries,
so an angle is not a phase and a rate, but five coefficients. A polynomial and its derivative can be
computed together, from the last coefficient to the first:

```rust
/// One oscillation, `size · sin(angle)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wave {
    size: f64,
    angle: Angle,
}

/// The value and the rate of change of a polynomial.
fn polynomial(coefficients: &[f64], t: f64) -> DVec2 {
    coefficients.iter().rev().fold(DVec2::ZERO, |sum, &next| {
        DVec2::new(sum.x * t + next, sum.y * t + sum.x)
    })
}

impl Wave {
    fn at(&self, t: f64) -> DVec2 {
        let angle = polynomial(&self.angle, t);
        let (sin, cos) = angle.x.sin_cos();
        self.size * DVec2::new(sin, cos * angle.y)
    }
}
```

This is Horner's rule, and `fold` is made for it. `sum.x` is the value so far and `sum.y` the
derivative so far. With every step the value is multiplied by $t$, and the product rule does the
rest.

**E15 has a clock of its own.** Jupiter's moons are flat: their orbits lie almost in one plane, and
the third coordinate is small. Lieske saves many terms for it with a trick. He does not ask how high
the moon is at the time $t$, but at the time at which a moon in *uniform* motion would have the same
longitude. Moreover, Saturn pulls Jupiter ahead and back by a third of a degree in 900 years. All
waves that contain Jupiter's place on its ellipse need this correction, and so each wave remembers
how often it contains it:

```rust
/// One oscillation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wave {
    size: f64,
    angle: Angle,
    /// How often the angle contains the place of Jupiter on its ellipse, which Saturn
    /// disturbs.
    jupiter: f64,
}

/// A sum of oscillations.
#[derive(Clone, Debug, PartialEq)]
struct Series(Vec<Wave>);

impl Series {
    /// The sums of the cosines and of the sines, and their rates of change.
    fn at(&self, t: f64, disturbance: f64) -> [DVec2; 2] {
        self.0.iter().fold([DVec2::ZERO; 2], |[sum, rate], wave| {
            let angle = wave.angle.at(t) + wave.jupiter * disturbance;
            let value = wave.size * DVec2::from_angle(angle);
            [sum + value, rate + wave.angle.rate * value.perp()]
        })
    }
}
```

The original computes this correction for Saturn anew every 50 days and stores it in global
variables. We compute it every time. It costs two sines, and the result does not depend on when you
asked before.

**TASS has ellipses.** Its sums do not give the position of a moon, but the six numbers of its
ellipse. We know what to do with them:

```rust
impl Ephemeris for Tass17 {
    /// C++: `posired`, `calclon`, `calcelem`, `elemhyp`.
    fn state_at(&self, date: f64) -> StateVector {
        let t = (date - EPOCH) / YEAR;
        let slow = self.slow.each_ref().map(|series| series.at(t, &[0.0; 8]).y);
        let motion = self.mean_motion * (1.0 + self.motion.at(t, &slow).x);
        let mean_motion = motion / (YEAR * DAY);
        let [start, rate] = self.mean_longitude;
        let eccentricity = self.eccentricity.at(t, &slow);
        let inclination = self.inclination.at(t, &slow);
        let elements = Elements {
            semi_major_axis: (self.mu / mean_motion.powi(2)).cbrt(),
            eccentricity: eccentricity.length(),
            inclination: 2.0 * inclination.length().asin(),
            node: inclination.to_angle(),
            periapsis: eccentricity.to_angle(),
            mean_longitude: start + rate * t + self.longitude.at(t, &slow).y,
        };
        self.equator * Orbit::new(elements, self.mu).state_at(0.0)
    }
}
```

The original has 60 lines for the last step, with its own solution of Kepler's equation. We have
`Orbit` from Chapter 7. Two of the sums are arrows in a plane. The length of the first is the
eccentricity, and its direction is that of the periapsis. This is better than two separate numbers,
because the direction of the periapsis of a circle is undefined, and an arrow of length zero has no
problem with that.

**The fourth theory is no theory.** A moon that only has six numbers gets an ellipse that never
changes, and it is an `Ephemeris` as well:

```rust
/// The simplest theory: an ellipse that never changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanOrbit {
    orbit: Orbit,
    epoch: f64,
    /// The turn from the plane that the elements refer to, to the ecliptic.
    plane: DQuat,
}

impl MeanOrbit {
    /// The orbit with the elements from a file, for two bodies with this mass together.
    /// The elements refer to the ecliptic.
    pub fn new(source: &EpochElements, mass: f64) -> Self {
        Self {
            orbit: Orbit::new(source.elements, GRAVITATIONAL_CONSTANT * mass),
            epoch: source.epoch,
            plane: DQuat::IDENTITY,
        }
    }

    /// The same orbit with elements that refer to the equator of the parent.
    // DIVERGES: the original takes the equator of the day on which the simulation begins.
    // This is the equator of the date of the elements.
    pub fn on_equator(self, parent: &Spin) -> Self {
        Self {
            plane: parent.equator_at(self.epoch).rotation(),
            ..self
        }
    }
}

impl Ephemeris for MeanOrbit {
    fn state_at(&self, date: f64) -> StateVector {
        self.plane * self.orbit.state_at((date - self.epoch) * DAY)
    }

    fn point(&self) -> Point {
        Point::Barycenter
    }
}
```

## Everything at once

Now every body has something that knows where it is. An **almanac** puts them together:

```rust
/// A theory for each body of a system.
pub struct Almanac(Vec<Entry>);

struct Entry {
    parent: Option<usize>,
    mass: f64,
    /// Its path from a file. It counts more than the theory, but it has an end.
    path: Option<Path>,
    theory: Box<dyn Ephemeris + Send + Sync>,
    /// How to follow the theory without asking it at every step, if it is a long sum.
    curve: Option<Curve>,
}
```

`Box<dyn Ephemeris>` is a *trait object*: a pointer to a value whose type is known only at run time.
In Chapter 11 the type `Sampled<E>` was generic, and the compiler made a version for each theory. A
list cannot do that, because all its elements must have the same type. `Send + Sync` promises that
other threads may use the theories, and Bevy will ask for it in Part IV. The fields `path` and
`curve` belong to Volume 4. There a body can get its path from one of NASA's files, and then the
theory has to wait until this file ends (Chapter 12). And a long theory gets a curve, so that nobody
has to ask it sixty times in a second (Chapter 13).

One question is left. What does "where" mean? The theory of Saturn describes the barycenter of the
planet *with its moons*. The theories of the moons describe their way from the center of the planet.
If you add both without thinking, everything is in the wrong place, for Jupiter by up to 200
kilometers:

![The path of Jupiter's center around the barycenter with its four large moons, in thirty days. The moons were placed as in the figure above. On this scale Jupiter's disk would be more than thirty meters wide.](../images/ch12-barycenter.svg)

The center of mass of a planet with the mass $M$ and moons with masses $m_i$ at the places
$\mathbf{r}_i$ is, seen from the planet, at

$$
\mathbf{b} = \frac{\sum m_i \mathbf{r}_i}{M + \sum m_i}.
$$

So the planet itself is at the barycenter minus $\mathbf{b}$. A moon could have moons of its own,
and the planets are the "moons" of the Sun, so the same must happen on all levels. The original
calls a function for every body that calls itself for all moons. We have a simpler way, because in
our list a parent always comes before its children. One loop runs backward, from the moons to the
Sun, and collects masses. Another one runs forward and adds up positions:

```rust
/// The states of the centers of all bodies, in the order of [`System::bodies`],
/// relative to the barycenter of the whole system. `date` is in Terrestrial Time.
///
/// C++: `CelestialBody::RelTrueAndBaryState`, `AbsTrueState`.
pub fn states_at(&self, date: f64) -> Vec<StateVector> {
    let entries = self.0.iter();
    self.assemble(entries.map(|it| it.at(date, || it.theory.state_at(date))))
}

/// Makes absolute states of centers from those of any points relative to the parents.
fn assemble(
    &self,
    parts: impl Iterator<Item = (StateVector, Point)>,
) -> Vec<StateVector> {
    let (mut states, points): (Vec<_>, Vec<_>) = parts.unzip();
    // DIVERGES: for Jupiter and Saturn the original has formulas of their own for
    // the way to the barycenter. They differ from this sum by some 300 meters and 3
    // kilometers.
    //
    // From the moons up: for every body, the mass of its family, and that mass times
    // the way from the body to the family's barycenter.
    let mut masses: Vec<_> = self.0.iter().map(|entry| entry.mass).collect();
    let mut moments = vec![StateVector::default(); self.0.len()];
    for (index, entry) in self.0.iter().enumerate().rev() {
        let to_barycenter = moments[index] * masses[index].recip();
        if points[index] == Point::Barycenter {
            states[index] = states[index] - to_barycenter;
        }
        if let Some(parent) = entry.parent {
            let barycenter = states[index] + to_barycenter;
            moments[parent] = moments[parent] + barycenter * masses[index];
            masses[parent] += masses[index];
        }
    }
    // From the Sun down: what was relative to the parent becomes absolute.
    for (index, entry) in self.0.iter().enumerate() {
        if let Some(parent) = entry.parent {
            states[index] = states[index] + states[parent];
        }
    }
    states
}
```

`at` asks one body for its state, and for the point that this state belongs to, the center or the
barycenter. `assemble` does the rest. Look at the arithmetic: states are added, subtracted and
multiplied by numbers. We have implemented the traits `Add`, `Sub` and `Mul` for `StateVector`, and
the code reads like the formula.

In one point we do not follow the original. It has separate formulas for the barycenters of Jupiter
and Saturn, short sums from the same theories, and that of Saturn only knows Titan and Iapetus. We
use the masses of all moons for all planets. The two ways differ by 320 meters for Jupiter and 3.1
kilometers for Saturn. The errors of the planets themselves are a thousand times larger.

## At work

To get all bodies, two lines are enough:

```rust
let system = System::read(&orbiter, "Sol")?;
let almanac = Almanac::read(&orbiter, &system)?;
let find = |name: &str| system.index(name).ok_or("no such body");
let mu = |index: usize| GRAVITATIONAL_CONSTANT * system.bodies[index].mass;

let [sun, earth, moon] = [find("Sun")?, find("Earth")?, find("Moon")?];
let states = almanac.states_at(MJD_J2000);
```

And then we can look at Jupiter through Galileo's telescope. We see the moons as they were when the
light left them, so the program goes back in time by 35 minutes. It finds this number by asking
three times:

```rust
let jupiter = find("Jupiter")?;
let names = ["Io", "Europa", "Ganymede", "Callisto"];
for evening in 7..=13 {
    let date = Date::new(1610, 1, evening).at(17, 0, 0).mjd();
    let here = almanac.states_at(date)[earth].position;
    // We see everything as it was when the light left.
    let mut age = 0.0;
    let mut then = Vec::new();
    for _ in 0..3 {
        then = almanac.states_at(date - age / DAY);
        age = (then[jupiter].position - here).length() / SPEED_OF_LIGHT;
    }
    let sight = then[jupiter].position - here;
    let east = DVec3::new(-sight.z, 0.0, sight.x).normalize();
    let mut line = [' '; 57];
    line[28] = 'O';
    for name in names {
        let offset = then[find(name)?].position - then[jupiter].position;
        let radii = offset.dot(east) / system.bodies[jupiter].radius;
        let column = 28 - radii.round() as i32;
        // Closer than one radius, the moon is in front of Jupiter or behind it.
        if radii.abs() > 1.0 {
            let place = &mut line[column as usize];
            // Two moons in one place looked like one star.
            *place = match (*place, name.chars().next()) {
                (' ', Some(initial)) => initial,
                _ => '*',
            };
        }
    }
    println!("  {evening:>2} |{}|", line.iter().collect::<String>());
}
```

A column is as wide as the radius of Jupiter. `I`, `E`, `G` and `C` are the moons, and a star stands
for two that are too close together:

```text
Jupiter in January 1610, at 17:00 in Greenwich; east is on the left:
   7 |    C                 *     O              G             |
   8 | C                          O    I  E    G               |
   9 |   C                     I  O GE                         |
  10 |        C         *         OI                           |
  11 |             G C            O*                           |
  12 |                   G     *  O        E                   |
  13 |                       E    O   GI C                     |
```

Compare it with his book, the *Sidereus Nuncius*, in the translation by E. S. Carlos of 1880:

- **January 7:** "On the east side there were two stars, and a single one towards the west. The star
  which was furthest towards the east, and the western star, appeared rather larger than the third."
  The third one was in fact two, Io and Europa.
- **January 8:** "There were three little stars all west of Jupiter, and nearer together than on the
  previous night." They are there. He did not notice Callisto, far out in the east.
- **January 9:** Padua had clouds.
- **January 10:** "There were two only, and both on the east side of Jupiter, the third, as I
  thought, being hidden by the planet." Io stood close to the planet, in its glare.
- **January 11:** Two stars to the east, and "the star furthest to the east was nearly twice as
  large as the other one". This is Ganymede, the largest moon in the solar system.
- **January 12:** Two moons, one on each side, both at the same distance. And later in the evening
  "a third satellite, certainly not in view before, began to appear at the third hour; it nearly
  touched Jupiter on the east side".
- **January 13:** "For the first time four satellites were in view", three to the west and one to
  the east.

## How we know

**Against the original.** The oracle asks the original's three programs for all 13 moons. Our Moon
agrees to nine digits, the other moons to a few parts in a billion. The rest is a rounding error of
the original: it counts days from the year −4712, and with such large numbers it knows the time only
to 40 microseconds. Two of its mistakes we did not copy. The velocity of the Moon contains a small
part from the slow turn of the ecliptic, and there a factor is missing. After a century this makes
some 50 micrometers per second. The other mistake appears only when time runs backward, and with our
fixed sampling times it cannot happen.

**Against nature.** Here are the distances between our moons and those of the Jet Propulsion
Laboratory:

```text
Errors in km, on four dates between 1900 and 2090:
  Moon             27       39       19       23
  Io              303       58      272     1062
  Europa          342       76      281      475
  Ganymede        143       50      477     2193
  Callisto        599      108      458     3076
  Mimas           616     2069      278     1538
  Enceladus       314      233      671     1222
  Tethys           57      131      140      370
  Dione           159      134       76      570
  Rhea            194      142      210      728
  Titan           268      204      127      398
  Iapetus         999      806      415      904
  Phobos         2332      149     1076     4958
  Deimos          707      361      735     1506
  Proteus        6283      476     1041     4937
  Nereid       856393    55335   731077  1177604
```

The Moon is at most 40 kilometers off in two centuries. The next eleven moons have theories, too,
and are off by a few hundred kilometers, or at most 3,100. For most of them this is less than the
moon's own size.

**The moons without a theory** begin with Phobos. Its ellipse is good, because its six numbers were
chosen with care: twenty years after their date, the moon is a thousand kilometers from its place.
For the others the file gives numbers for 1 January 2010, and we compare them on this day, one year
later, and two years later:

```text
Errors of the other mean orbits, on 1 January of 2010, 2011 and 2012:
  Miranda         269    72523   139881   period 1.4140 days
  Ariel           314    35756    70890   period 2.5209 days
  Umbriel         586    27754    56672   period 4.1450 days
  Titania         676    50487    99911   period 8.7021 days
  Oberon          782     8336    19304   period 13.4620 days
  Triton           96   121247   239015   period 5.8820 days
  Hyperion      85680   779297  1023429   period 21.1996 days
```

On the first day, the moons of Uranus and Triton are right within a few hundred kilometers. A year
later Triton is 121,000 kilometers away from its place. What happened?

The *shape* and the *plane* of the orbit are still right. What is wrong is the period. The file
gives the size of Ariel's orbit as 190,950 kilometers, and Kepler's third law makes a period of
2.5209 days out of it. The real period is 2.5204 days. This is a difference of 45 seconds, but Ariel
goes around 145 times a year, and the mistakes add up. For the period, an ellipse of the moment is
the wrong thing to take: Uranus is not a ball, and its bulge makes every moon a little faster than
Kepler allows. We come to this in Chapter 15.

> [!NOTE]
> If you want to fly to Miranda or Triton: the moon is on the right track, but like a train without
> a timetable. Everything in the simulator agrees about where it is, so you can fly there. Only the
> real sky disagrees.

## What it leaves out

- **The other moons.** Jupiter has more than ninety. Most are captured rocks of a few kilometers.
- **The Moon's fine print.** ELP2000-82 has more series, for the pulls of the planets, the shape of
  the Earth and the tides. The original does not use them. The best known of these terms, a pull of
  Venus with a period of 273 years, moves the Moon by 14 arcseconds, which is 27 kilometers. This is
  most of the error in the first line of the table.
- **The rotation of the moons.** So far they are points. The next chapter turns them.

## Summary

- The Sun pulls the Moon more than the Earth does. Only the difference between its pulls on Moon and
  Earth matters: outward in line with the Sun, inward at the side.
- It makes the Moon's ellipse longer and shorter, between eccentricities of about 0.03 and 0.075, in
  half a year. The largest effect on the longitude is the evection, 1.274°.
- The mean longitudes of Io, Europa and Ganymede obey $\lambda_1 - 3\lambda_2 + 2\lambda_3 = 180°$.
- ELP82, E15, TASS 1.7 and a plain ellipse are four answers to the same question, and all implement
  `Ephemeris`.
- From Mars on, the theories of the planets describe barycenters. The planet is at the barycenter
  minus $\sum m_i\mathbf{r}_i / (M + \sum m_i)$.
- `Almanac::states_at` gives the states of all bodies: one pass from the moons to the Sun, one back.
- Six numbers are good for the plane and the shape of an orbit for a long time, but for the place on
  it only for months.

## Exercises

1. The four angles of Delaunay grow by 12.190749° ($D$), 0.985600° ($l'$), 13.064993° ($l$) and
   13.229350° ($F$) per day. Compute the periods of the ellipse, the evection, the variation and the
   yearly term. *Hint:* the first line of the table is $1 \cdot l$, the second is $2D - l$.
2. Is the Moon the only moon that the Sun pulls more than its planet does? Compute the ratio for all
   moons, and sort. *Hint:* `system.bodies` knows every parent. Leave out the planets, whose parent
   is the Sun.
3. When is the next full moon after 28 December 2026? Find the moment at which the longitudes of Sun
   and Moon, seen from the Earth, differ by 180°, and compare it with a calendar. *Hint:* first find
   the day on which the difference passes 180°, then halve the interval. Remember Chapter 3: the
   almanac speaks TT, a calendar UTC.
4. Will there be an evening on which Galileo would have seen no moon at all? Search the years 2000
   to 2035 for hours in which all four are in front of Jupiter or behind it. *Hint:* the planets are
   slow, so `Sampled` with one sample per day makes the search fast. `reject_from_normalized` of
   `glam` gives the part of a vector across the line of sight.
5. Repair Ariel. Its measured period is 2.520379 days. Which semi-major axis gives this period, and
   how large are the errors in 2011 and 2012 with it? *Hint:* Kepler's third law,
   $a \propto T^{2/3}$, and `MeanOrbit::new`.
