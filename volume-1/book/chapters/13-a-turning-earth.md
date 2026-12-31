# Chapter 13 · A Turning Earth

Go outside tonight, find a bright star above a chimney, and come back tomorrow at the same time. The
star is a little farther west. It stood above the chimney four minutes earlier than yesterday, and
tomorrow it will be four minutes earlier again. The Earth needs 23 hours, 56 minutes and 4 seconds
for a turn, and not 24 hours.

For a pilot this is not a curiosity. The launch pad turns with the Earth, the orbit of the space
station does not, and there are two moments per day at which one is below the other. This chapter
lets the planets turn, and at its end we compute these moments to the second.

**In this chapter you will learn:**

- the difference between the two kinds of day
- how Orbiter describes the axis of a planet and its rotation
- why the axis itself turns, once in 26,000 years
- why we see more than half of the Moon
- how to draw the path of a station on the ground
- why a launch to the space station must not be late

## Two kinds of day

While the Earth turns once around its axis, it also moves along its orbit, by about one degree.
After a full turn, a place on the ground points to the same stars as before, but not yet to the Sun.
It takes four more minutes until it is noon again:

![After one full turn the Earth has moved on along its orbit and must turn a little further until the Sun is overhead again. The angle is exaggerated.](../images/ch13-days.svg)

The turn from star to star is the **sidereal day**, the time from noon to noon the **solar day**. In
a year the Earth makes one more turn than there are days. If we count turns per second, we can write
this as

$$
\frac{1}{T_\text{solar}} = \frac{1}{T_\text{sidereal}} - \frac{1}{T_\text{year}}.
$$

A planet that turns backward, like Venus, has a negative period in this formula, and both terms add
up. Our example computes both days for some planets:

```text
Two kinds of day, in h:min:s, and the tilt of the axis:
            star to star    noon to noon    tilt
  Mercury     1407:30:35      4222:27:58     0.0°
  Venus      -5832:26:37     -2802:01:30     2.6°
  Earth         23:56:04        24:00:00    23.4°
  Mars          24:37:23        24:39:35    25.2°
  Saturn        10:39:22        10:39:24    26.7°
  Uranus       -17:14:24       -17:14:23    82.2°
  Neptune       16:06:36        16:06:37    28.3°
```

On Mercury, the time from noon to noon is 176 of our days, exactly two of Mercury's years. On Venus
the Sun rises in the west, and noon comes back after 117 days, although a turn takes 243. Our own
24:00:00 looks trivial, but nobody has put it into the program. It is the result of the period in
the Earth's file and of the orbit from Chapter 11.

## The axis

The axis of the Earth is not perpendicular to its orbit. The angle, 23.4 degrees, is called the
**obliquity**, and it makes the seasons. The axis keeps its direction while the Earth goes around
the Sun, but not forever:

![The axis of the Earth is tilted by 23.4 degrees and moves around the pole of the ecliptic, as that of a spinning top does.](../images/ch13-precession.svg)

The Earth is thicker at the equator, and the Sun and the Moon pull at this bulge. They try to put
the axis upright. A top that you push does not fall in the direction of the push, but moves
sideways, and so does the Earth. In 25,770 years the axis goes around a cone. This is the
**precession**. The spring equinox, from which all our longitudes count, moves with it, by one
degree in 72 years. This is why this book always speaks of the equinox *of J2000*.

To say where an axis points, astronomers do not give the axis but the plane of the equator. It
crosses the ecliptic along a line, and one end of this line is the node. This is the same
description as that of an orbit in Chapter 7: a longitude of the node, and an angle between two
planes. But there is a trap. The ascending node of an orbit is where the orbit rises above the
ecliptic. Orbiter's node of an equator is the other end, where the equator goes *below* it. For the
Earth this is the direction of the spring equinox.

## In Orbiter

A configuration file has nine numbers for the rotation of a body. For the Earth they are

```text
SidRotPeriod = 86164.10132     ; [s]
SidRotOffset = 4.88948754      ; [rad]
Obliquity = 0.4090928023       ; [rad]
LAN = 0                        ; [rad]
LAN_MJD = 51544.5              ; [MJD]
PrecessionPeriod = -9413040.4  ; precession period (days) = 25771.5 years
PrecessionObliquity = 0        ; [rad]
PrecessionLAN = 0              ; [rad]
```

and the ninth is the date `Epoch`, if the file has one, for which `SidRotOffset` holds. The first
two are the rotation: a period and the angle at the beginning. The next three are the equator, with
the date for which its node is given. `PrecessionPeriod` is negative, because the node moves
backward, to the west.

The last two are there for bodies like our Moon. The axis of the Earth moves around the pole of the
ecliptic. The axis of the Moon does so, too, but that of Io moves around the pole of *Jupiter*. So
there is another plane between: `PrecessionObliquity` and `PrecessionLAN` tell where the plane is on
which the node moves.

In the original, `UpdatePrecession` and `UpdateRotation` make a matrix from all this. They first
multiply two turns, compute the direction of the axis from the product, get two angles from this
direction with an arc cosine and an arc tangent, build a new matrix from these angles, and find a
correction for the turn that got lost on the way.

## In Rust

We leave out this detour. A plane that is given by a node and an angle is one type, and it is used
for both the equator and the plane of precession:

```rust
/// The plane of an equator, or any other plane, against a plane of reference.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Equator {
    /// The longitude of the node where the equator goes below the plane of reference, in
    /// radians. (The ascending node of an orbit is the other one.)
    pub node: f64,
    /// The angle between the planes, in radians.
    pub obliquity: f64,
}

impl Equator {
    /// The turn that takes the plane of reference to this one: x goes to the node, and y
    /// to the pole. C++: `R_ecl`, `R_ref`.
    pub fn rotation(self) -> DQuat {
        turn(DVec3::Y * self.node) * turn(-DVec3::X * self.obliquity)
    }

    /// The equator that belongs to an axis.
    pub fn from_axis(axis: DVec3) -> Self {
        Self {
            node: (-axis.x).atan2(axis.z),
            obliquity: axis.x.hypot(axis.z).atan2(axis.y),
        }
    }
}
```

`turn` is the function from Chapter 2, with Orbiter's signs. The axis of the Earth leans to the side
that is a quarter turn ahead of the node, and therefore the second turn has a minus sign.

The attitude of a planet is the product of three such turns. Read it from right to left, from the
ground to the sky: turn the planet around its axis, tilt its equator, and put the plane of
precession in its place.

```rust
impl Spin {
    /// The axes of the body at a date: x points to its prime meridian and y to its north
    /// pole. C++: `CelestialBody::UpdatePrecession`, `UpdateRotation`.
    pub fn attitude_at(&self, date: f64) -> DQuat {
        let precession = Equator {
            node: self.precession_node,
            obliquity: self.precession_obliquity,
        };
        precession.rotation()
            * self.equator_on_precession(date).rotation()
            * turn(DVec3::Y * self.angle_at(date))
    }

    /// The equator, seen from the plane on which its node moves.
    fn equator_on_precession(&self, date: f64) -> Equator {
        Equator {
            node: self.node + self.precession_rate() * (date - self.node_date) * DAY,
            obliquity: self.obliquity,
        }
    }

    /// The angle on the equator from its node to the prime meridian, in radians.
    pub fn angle_at(&self, date: f64) -> f64 {
        let turns = (date - self.epoch) * DAY / self.period;
        // The period counts from star to star, and the node moves among the stars.
        let node = self.equator_on_precession(date).node - self.node;
        self.offset + turns.fract() * TAU - node * self.obliquity.cos()
    }

    /// The equator against the ecliptic of J2000.
    pub fn equator_at(&self, date: f64) -> Equator {
        Equator::from_axis(self.attitude_at(date) * DVec3::Y)
    }

    /// The velocity of a place that turns with the body, in the axes of the body.
    pub fn velocity_of_ground(&self, place: DVec3) -> DVec3 {
        self.rate() * DVec3::new(-place.z, 0.0, place.x)
    }
}
```

One detail in `angle_at` is easy to overlook. `SidRotPeriod` is the time for a turn among the
*stars*. But the angle on the equator counts from the node, and the node moves, too. For the Earth
this makes 50 arcseconds per year. The part of this motion that lies in the equator is multiplied by
the cosine of the obliquity and subtracted.

`turns.fract()` throws away the whole turns. They would not change the result, but a sine of 60,000
radians has five digits less than one of 0.6.

`Spin` was already read from the file in Chapter 10, together with the rest of `CelestialBody`. This
chapter only adds methods, in another file. Rust allows a type to have several `impl` blocks, and it
is a good way to keep reading, turning and falling apart.

## The face of the Moon

Everybody knows that the Moon always shows us the same side. Its rotation takes as long as its
revolution. But it turns evenly, while on its ellipse it moves faster near the perigee and slower
near the apogee (Chapter 6). So the two are not always in step, and we can sometimes see a little
around its edge. The Moon seems to shake its head slowly. This is called **libration**:

![The place on the Moon from which the Earth is overhead. The blue line is one month, the gray one a year. If the Moon always showed exactly the same face, the line would be a point.](../images/ch13-libration.svg)

It nods, too, because its equator is tilted against its orbit by 6.7 degrees. In total, 59 percent
of the Moon can be seen from the Earth.

This is an excellent test for our program. We ask for the place on the Moon that has the Earth above
it, and everything from the last chapters must be right at the same time: the theory of the Moon,
the frames, the file, and its rotation. A mistake in one sign, and the Moon would show us its back.

```text
The place on the Moon below the Earth, in 2026 and 2027:
  longitude  -7.9° to  7.7°
  latitude   -6.8° to  6.8°
```

Astronomers give 7.9 degrees for the longitude and 6.8 for the latitude.

## At work: is Greenwich in the right place?

For the angle between the equinox and Greenwich, astronomers have a formula. It is called Greenwich
Mean Sidereal Time, and `angle_at` computes the same thing in Orbiter's way:

```rust
let earth = &system.bodies[find("Earth")?];
for year in [1969, 1981, 2000, 2010, 2026] {
    let utc = Date::new(year, 7, 1).mjd();
    let days = utc - 51_544.5;
    let centuries = days / 36_525.0;
    let astronomers = 280.460_618_37
        + 360.985_647_366_29 * days
        + 0.000_387_933 * centuries * centuries;
    let ours = earth.spin.angle_at(utc_to_tt(utc));
    let error = wrapped(ours - astronomers.to_radians());
    println!(
        "  {year}: {:>6.1}° and {:>6.1}°, {:>5.1} km on the equator",
        ours.to_degrees().rem_euclid(360.0),
        astronomers.rem_euclid(360.0),
        error * earth.radius / 1e3
    );
}
```

```text
The angle of Greenwich, compared with the astronomers' formula:
  1969:  278.8° and  278.9°,  -2.8 km on the equator
  1981:  278.9° and  279.0°,  -3.0 km on the equator
  2000:  279.3° and  279.4°,  -5.3 km on the equator
  2010:  278.9° and  278.9°,  -8.4 km on the equator
  2026:  278.9° and  279.1°, -13.6 km on the equator
```

They agree within 14 kilometers. Why is there a difference at all, and why does it grow? The Earth
is a bad clock. It has been slowing down for billions of years, and in our century irregularly. UTC
gets leap seconds to follow it (Chapter 3). Orbiter's Earth follows TT and turns evenly. The period
in its file is 2.4 milliseconds longer than the one that astronomers give for a turn among the
stars. Around 1975 this just made up for the slowing Earth, and since then it has been too much. In
2026 Orbiter's Greenwich is 13.6 kilometers too far west, which means it is 29 seconds late.

In the simulator nobody notices, because the ship, the airport and the map all turn together. But if
you want to see the shadow of an eclipse on your own town, remember these 14 kilometers.

## The path on the ground

A space station flies in a plane that stays where it is, or almost (Chapter 15). The Earth turns
below it. To find the place on the ground, we need the position of the station in the axes of the
*Earth*. Then its latitude and longitude follow from the conversion that we wrote in Chapter 2:

$$
\sin\phi = \frac{y}{r}, \qquad \lambda = \operatorname{atan2}(z, x)
$$

```rust
let below = |date: f64| {
    let position = orbit.state_at((date - source.epoch) * DAY).position;
    // The axes of the Earth are turned; the position in them is what we need.
    Place::from(earth.spin.attitude_at(date).inverse() * position)
};
for minutes in (0..=100).step_by(10) {
    let place = below(date + f64::from(minutes) / 1440.0);
    println!(
        "  {minutes:>4}{:>10.1}°{:>10.1}°",
        place.latitude.to_degrees(),
        place.longitude.to_degrees()
    );
}
```

`inverse()` is the turn from the sky to the ground. We take the station from the scenario
`Today.scn`, with the reader of Chapter 10:

```text
The station from noon (TT) on 28 December 2026:
   min   latitude  longitude
     0      27.3°      46.1°
    10      -2.7°      70.0°
    20     -32.1°      95.2°
    30     -50.9°     140.2°
    40     -42.0°    -165.3°
    50     -15.2°    -134.6°
    60      15.3°    -112.1°
    70      42.1°     -81.3°
    80      50.8°     -26.7°
    90      32.0°      18.1°
   100       2.5°      43.3°
```

(It is not where the real station is. The scenario was written in 2001, and we follow a pure ellipse
from there.)

After a little more than 90 minutes the station is back at the same latitude, but the Earth has
turned by 23 degrees:

![Three revolutions of a station at 420 kilometers. The Earth turns below it, so that each revolution crosses the equator farther west.](../images/ch13-ground-track.svg)

On a flat map the path is a wave. It never goes farther north than 51.6 degrees, and this number is
the angle between the orbit and the equator, the **inclination** as pilots use it. In the scenario
file, the same orbit has an inclination of 74.5 degrees! There it is measured against the ecliptic,
as everything in Orbiter's files. To get the pilot's value, we need the axis of the Earth: it is the
angle between the two poles.

## When to launch

A ship that wants to meet the station should fly in the same plane. To change the plane in orbit is
very expensive. So the launch pad must be *in* this plane when the ship takes off, and the Earth
carries it there twice per day:

![How far Cape Canaveral is from the plane of the station's orbit, during a day. It passes the plane twice.](../images/ch13-window.svg)

The first time, a ship must fly to the northeast to stay in the plane, and the second time to the
southeast. From Cape Canaveral ships for the station fly to the northeast, because in the southeast
there are islands with people on them.

The program looks for the moments at which the angle between the pad and the plane changes its sign:

```rust
let pad = Place {
    longitude: -80.6_f64.to_radians(),
    latitude: 28.6_f64.to_radians(),
    radius: earth.radius,
};
let pole = orbit.state_at(0.0).angular_momentum().normalize();
// How far the pad is from the plane of the orbit, as an angle seen from the center.
let away = |date: f64| {
    let up = earth.spin.attitude_at(date) * DVec3::from(pad).normalize();
    up.dot(pole).asin()
};
```

```text
Inclination against the equator: 51.6°
The launch pad passes through the plane of the orbit (UTC):
  Mon Dec 28 20:18:46 2026  to the southeast
  Tue Dec 29 11:41:26 2026  to the northeast
  Tue Dec 29 20:14:50 2026  to the southeast
  Wed Dec 30 11:37:30 2026  to the northeast
  Wed Dec 30 20:10:54 2026  to the southeast
  Thu Dec 31 11:33:34 2026  to the northeast
```

Compare the times of two days. The window opens 3 minutes and 56 seconds earlier every day, like the
star above the chimney.

And if there is a cloud above the pad, and the launch is a few minutes late? The pad moves on, at
408 meters per second:

```text
Too late by this many minutes:
     1      17 km from the plane,    21 m/s to turn it
     2      34 km from the plane,    42 m/s to turn it
     5      86 km from the plane,   104 m/s to turn it
    10     171 km from the plane,   206 m/s to turn it
    30     501 km from the plane,   605 m/s to turn it
```

With ten minutes of delay the plane is 171 kilometers away. To turn the orbit into the right plane
then takes 206 meters per second. Visiting ships carry fuel for only a few hundred meters per second
in all. Real rockets can steer sideways a little while they climb, when it is cheaper, but not much.
This is why a countdown for the station has a window of a few minutes, or of one second.

## How we know

- **Against the original.** The oracle runs `UpdatePrecession` and `UpdateRotation` for twelve
  bodies on four dates between 1900 and 2100. Among them are Venus and Uranus, which turn backward,
  and Triton, whose node moves in the other direction. All attitudes agree to nine digits.
- **Against astronomy.** The solar day has 24 hours, the libration of the Moon has the right size,
  and Greenwich is within 14 kilometers of its place. The first of these tests costs nothing and
  would have found nearly every mistake.
- **In itself.** A unit test compares the velocity of the ground with the difference of two
  attitudes.

## What it leaves out

- **Nutation.** The axis of the real Earth nods on its way, by up to 9 arcseconds in 18.6 years,
  because the orbit of the Moon turns. In Orbiter the precession is even. The pole is wrong by up to
  300 meters.
- **A slower Earth.** Tides make our day longer by about 2 milliseconds in a century.
- **Hyperion.** The real one tumbles without any period (its file says so, in a comment).
- **Jupiter as it is.** Its file in the original says 3.75 hours, and behind it is the comment "NOT
  9.92425 hours. Note refers to lower cloud layer." The clouds of the real Jupiter need ten hours.
  We read the file as it is, since the original does the same. Exercise 5 shows what this means for
  a visitor.

## Summary

- A sidereal day is a turn among the stars, a solar day the time from noon to noon:
  $1/T _\text{solar} = 1/T _\text{sidereal} - 1/T _\text{year}$.
- The attitude of a planet is a product of three steps: the plane of precession, the equator on it,
  and the turn around the axis.
- The axis of the Earth moves around the pole of the ecliptic in 25,770 years, and the equinox with
  it.
- A position in the axes of the planet gives latitude and longitude. The path of a satellite on the
  ground moves west with every revolution, and its largest latitude is the inclination.
- A launch pad passes through the plane of an orbit twice in 23 hours and 56 minutes. Ten minutes of
  delay cost 200 meters per second.

## Exercises

1. Imagine that the Earth turns backward with the same sidereal period. How long is a solar day, and
   how many days has a year? *Hint:* only one sign changes.
2. Polaris is near the pole of the sky today. Which star was there when the pyramids were built, and
   which will be there in the year 13,700? Compute the angles between the Earth's axis and Polaris
   (right ascension 37.95°, declination 89.26°), Vega (279.23°, 38.78°) and Thuban (211.10°,
   64.38°). *Hint:* both numbers are longitude and latitude on the equator of J2000, which is
   `equator_at(MJD_J2000)`.
3. A rocket that starts to the east gets the speed of the ground for free. How much is it in Kourou
   (5.2° north), Cape Canaveral (28.6°) and Baikonur (45.9°)? *Hint:* `velocity_of_ground`.
4. When does the Sun rise and set in Greenwich on 28 December 2026? The latitude is 51.48°. *Hint:*
   put the Sun into the axes of the Earth, and then into the frame `horizon()` of Chapter 2. We see
   the first ray when the center of the Sun is still 0.83° below the horizon, because the air bends
   the light.
5. How fast does the ground at Jupiter's equator move with the period in its file, and how fast with
   the real one, 35,729.685 seconds? Which acceleration does a balloon in the clouds need to stay on
   its circle, and how large is Jupiter's gravity? *Hint:* $v^2/r$, and $GM/r^2$.
