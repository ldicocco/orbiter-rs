# Appendix J · Answers to the Exercises

> [!NOTE]
> **Sketch.** Chapters 1 to 3 are written so far, and this appendix has their answers. The others
> will come with their chapters.

## Chapter 1

**1.** At the surface $v = \sqrt{gR} = \sqrt{1.62 \cdot 1\thinspace 738\thinspace 000} \approx 1680$ m/s. The
circumference is 10,920 kilometers, so a revolution takes 6500 seconds or 108 minutes. The
Moon is much smaller than the Earth, but its gravity is weaker in about the same proportion,
and a low orbit takes nearly as long. For a homogeneous ball, the period of the lowest orbit
depends *only* on the density.

**2.** The orbit is not a perfect circle: the simulated altitude swings around 400 kilometers.

```text
Exercise 2: altitudes during one revolution
  step   10 s: 362.071 to 438.798 km
  step    1 s: 396.168 to 403.841 km
  step  0.1 s: 399.616 to 400.384 km
Exercise 3: position first, step 1 s
  highest after  1 revolutions: 496 km
  highest after  2 revolutions: 591 km
  highest after 10 revolutions: 1333 km
Exercise 1: 1680 m/s, 108.4 min
```

The swing gets ten times smaller when the step gets ten times shorter. So the method has order
1, like Euler's, although it behaves so much better in the long run.

**3.** With the old velocity moving the ball, every revolution ends about 95 kilometers higher
than it began. The energy grows without an engine. The numbers are in the output above.

**4.** From $v = 2\pi r / T$ and $v^2 = \mu/r$,

$$
T^2 = \frac{4\pi^2}{\mu}\thinspace r^3.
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
\text{south} \times \text{up} = \bigl(0 \cdot 0 - (-1) \cdot 1,\enspace  0,\enspace  0\bigr) = (1, 0, 0),
$$

which is east. With the same formula, the first axis times the second gives the third, as in the
horizon itself. The frame of a base is left-handed like all others. It is the horizon, turned by
90 degrees about the vertical.

**2.** The parallel at 60° has half the radius of the Earth, and the way along it is a quarter of
its circumference:

```text
along the parallel: 5004 km
the shortest way:   4605 km, beginning toward 49°
in the original:    10008 km toward 90°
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
heading * pitch: nose [0.87, 0.50, 0.00], right wing [0.00, 0.00, -1.00]
pitch * heading: nose [1.00, 0.00, 0.00], right wing [0.00, -0.50, -0.87]
```

The numbers are east, up and north. In the right order the nose points east and 30 degrees up, and
the right wing south. In the wrong order the ship flies level toward the east, and its right wing
hangs down by 30 degrees. The climb has become a bank.

**4.** At a distance $\varepsilon$ from the pole, as an angle, the sine of the latitude is $1 - \varepsilon^2/2$. One meter is $\varepsilon = 1.6 \cdot 10^{-7}$, and what is missing to 1 is
$1.2 \cdot 10^{-14}$, about a hundred steps of an `f64`. For a tenth of a meter it is a hundred
times less, about one step, and nothing is left of it:

```text
 truth           asin          atan2
 100 m    100.00002 m    100.00000 m
  10 m     10.00027 m     10.00000 m
   1 m      1.00021 m      1.00000 m
 0.1 m      0.00000 m      0.10000 m
0.01 m      0.00000 m      0.01000 m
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
/// A point that remembers in which frame its coordinates are.
struct Point<F> {
    coordinates: DVec3,
    frame: PhantomData<F>,
}

impl<F> Point<F> {
    fn new(coordinates: DVec3) -> Self {
        Self {
            coordinates,
            frame: PhantomData,
        }
    }
}

/// The way between two frames: `Parent` is outside, `Child` inside.
struct Way<Parent, Child> {
    frame: Frame,
    ends: PhantomData<(Parent, Child)>,
}

impl<Parent, Child> Way<Parent, Child> {
    fn new(frame: Frame) -> Self {
        Self {
            frame,
            ends: PhantomData,
        }
    }

    fn inward(&self, point: &Point<Parent>) -> Point<Child> {
        Point::new(self.frame.point_from_parent(point.coordinates))
    }
}

impl<A, B, C> Mul<Way<B, C>> for Way<A, B> {
    type Output = Way<A, C>;

    fn mul(self, inner: Way<B, C>) -> Way<A, C> {
        Way::new(self.frame * inner.frame)
    }
}
```

The multiplication accepts only two ways that share the frame in the middle, `B`. It is used like
this:

```rust
struct Planet;
struct Horizon;
struct Ship;

let below = Place {
    longitude: 0.0,
    latitude: 0.0,
    radius: radius + 400e3,
};
let horizon = Way::<Planet, Horizon>::new(below.horizon());
let ship = Way::<Horizon, Ship>::new(Frame {
    origin: DVec3::ZERO,
    rotation: turn(DVec3::Y * -FRAC_PI_2),
});
let pole = Point::<Planet>::new(DVec3::Y * radius);
// `ship.inward(&pole)` does not compile: expected `Horizon`, found `Planet`.
let seen: Point<Ship> = (horizon * ship).inward(&pole);
```

A ship that flies east over the equator has the north pole on its left, far below, and neither ahead
nor behind:

```text
right, up, forward: [-6371, -6771, 0] km
```

## Chapter 3

**1.** 40422 = 7 · 5774 + 4. Four days after a Wednesday it is Sunday, and 20 July 1969 was one. For your
birthday, take its MJD from `Date::mjd` or count from a day that you know.

**2.** The neighbors of a number between 32,768 and 65,536 are $2^{-37}$ away, and from 65,536 on it is
$2^{-36}$. As days:

```text
Thu Aug 05 00:00:00 1948: 0.63 µs
Sat Jan 01 12:00:00 2000: 0.63 µs
Thu Apr 22 00:00:00 2038: 0.63 µs
Fri Apr 23 00:00:00 2038: 1.26 µs
the same day in seconds since 1970: 0.24 µs
```

So the grain doubles on 23 April 2038. Seconds since 1970 are finer by a factor of about three. It
is not a matter of the unit alone: a date that counts from 1970 instead of 1858 is a smaller number,
and smaller numbers have finer steps.

**3.** A revolution takes 5545 seconds, and a step takes the warp divided by 60:

```text
warp      1:  332692.0
warp     10:   33269.2
warp    100:    3326.9
warp   1000:     332.7
warp  10000:      33.3
warp 100000:       3.3
```

A warp of 1000 still gives 333 steps per revolution. At 10,000 there are 33.

**4.** The warp is $W(t) = 10^{t/\tau}$, and it reaches 1000 at $t = 3\tau$. The time of the simulation is
the area under this curve:

$$
\int_0^{3\tau} 10^{t/\tau}\thinspace dt = \frac{\tau}{\ln 10}\thinspace (1000 - 1) = 216.9 \text{ s}.
$$

```text
the integral:     216.9
  60 frames/s:    225.4
 600 frames/s:    217.8
6000 frames/s:    217.0
```

`begin_step` first raises the warp and then uses it for the whole step. Every step has the warp of its
end, which is larger than the average, so the sum is too large by 4 percent. With shorter frames the
difference shrinks in proportion. It does not disturb anybody, since the clock is right by
definition. The same mistake in the position of a ship would be one, and then it has a name:
Chapter 8 is about it.

**5.** The three ways to fail become an `enum`, and `?` turns the error of `parse` into it:

```rust
/// Why a text is not a date.
#[derive(Debug, PartialEq)]
enum DateError {
    /// Not six parts.
    Parts(usize),
    /// A part that is not a number.
    Number(ParseIntError),
    /// No such day or time.
    Range,
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parts(count) => write!(f, "expected 6 numbers, found {count}"),
            Self::Number(error) => write!(f, "{error}"),
            Self::Range => write!(f, "there is no such date"),
        }
    }
}

impl std::error::Error for DateError {}

impl From<ParseIntError> for DateError {
    fn from(error: ParseIntError) -> Self {
        Self::Number(error)
    }
}

/// `Date` belongs to another crate, and so does `FromStr`: a type of our own is needed.
struct Written(Date);

impl FromStr for Written {
    type Err = DateError;

    fn from_str(text: &str) -> Result<Self, DateError> {
        let parts = text
            .split(['-', ' ', ':'])
            .map(str::parse)
            .collect::<Result<Vec<i32>, _>>()?;
        let &[year, month, day, hour, minute, second] = parts.as_slice() else {
            return Err(DateError::Parts(parts.len()));
        };
        let date = Date::new(year, month, day).at(hour, minute, second);
        // A date that does not exist comes back from its MJD as another one.
        if (1..=12).contains(&month) && Date::from_mjd(date.mjd()) == date {
            Ok(Self(date))
        } else {
            Err(DateError::Range)
        }
    }
}
```

```text
2026-12-28 18:00:00   is Mon Dec 28 18:00:00 2026
2027-02-29 12:00:00   is not a date: there is no such date
1582-10-10 00:00:00   is not a date: there is no such date
2016-12-31 23:59:60   is not a date: there is no such date
2026-12-28            is not a date: expected 6 numbers, found 3
2026-Dec-28 18:00:00  is not a date: invalid digit found in string
```

The fourth text is unfair. 31 December 2016 did have a second 23:59:60, the last leap second. An MJD
has no place for it, because it divides every day into 86,400 parts. So the program is wrong, and
since there will be no more leap seconds, it will not become more wrong.
