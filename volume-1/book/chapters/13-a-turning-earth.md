# Chapter 13 · A Turning Earth

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 2 and 11. *Orbiter:* `Src/Orbiter/CelBody.cpp` (`UpdatePrecession`, `UpdateRotation`), `Doc/Orbiter Technical Reference/precession.tex`.
> *Programs:* `ch13_ground_track`.

Go outside tonight, find a bright star over a chimney, and come back tomorrow at the same time.
The star is a little farther west. It stands over the chimney four minutes earlier. The Earth
needs 23 hours, 56 minutes and 4 seconds for a turn, and not 24 hours. For a pilot this is not
a curiosity: it decides when to launch.

**In this chapter you will learn:**

- the difference between a sidereal and a solar day
- how Orbiter describes the axis and the rotation of a planet
- why the axis itself turns, once in 26,000 years
- how to draw the path of a satellite on the ground
- why a launch window to the ISS lasts minutes

## Two kinds of day

![After one full turn the Earth has moved on along its orbit and must turn a little further until the Sun is overhead again. The angle is exaggerated.](../images/ch13-days.svg)

$$
\frac{1}{T_\text{sidereal}} = \frac{1}{T_\text{solar}} + \frac{1}{T_\text{year}}
$$

For a planet that turns backward, like Venus, a sign changes.

## The axis

![The axis of the Earth is tilted by 23.4 degrees and moves around the pole of the ecliptic, as that of a spinning top does.](../images/ch13-precession.svg)

A configuration file has eight numbers for it: `SidRotPeriod` and `SidRotOffset` for the
rotation, `Obliquity`, `LAN` and `LAN_MJD` for the axis, and `PrecessionPeriod`,
`PrecessionObliquity` and `PrecessionLAN` for its slow motion. The rotation matrix of a planet
is a product of these turns, and the chapter builds it factor by factor.

## The ground track

![Three revolutions of a station at 420 kilometers. The Earth turns below it, so that each revolution crosses the equator farther west.](../images/ch13-ground-track.svg)

Latitude and longitude of the point below a ship follow from its position in the planet's
frame:

$$
\sin\phi = \frac{y}{r}, \qquad \lambda = \operatorname{atan2}(z, x).
$$

The largest latitude equals the inclination of the orbit. From Cape Canaveral, at 28.5 degrees,
a rocket cannot reach a lower inclination without a turn in space, and that is expensive
(Volume 2, Chapter 12).

## In Orbiter

Orbiter's precession is a steady turn of the axis, without the small nodding called nutation.
The error is up to 9 arcseconds, or 300 meters on the ground (check).

## At work

`ch13_ground_track` prints when the ISS passes over a given place.

## Open questions

- Orbiter's classic `Jupiter.cfg` turns the planet in 3.75 hours instead of 9.9, on purpose, as
  a comment says, but without a reason that we understand. The SPICE version has the true
  value. Keep it, or diverge?
