# Chapter 11 · The Orbit MFD

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 10 and Volume 1, Chapter 7. *Orbiter:* `Src/Orbiter/MfdOrbit.cpp`,
> `Element.cpp`, `Psys.cpp` (`GetGravityContribution`). *Programs:* `ch11_orbit_mfd`.

If a pilot of Orbiter could keep only one instrument, it would be this one. It draws your orbit
and a list of eighteen numbers, and it answers the most important question of space flight: if
I do nothing now, where will I be? Push the engine lever a little and watch the ellipse
breathe. Many people have understood orbits in that moment.

**In this chapter you will learn:**

- how three numbers for the place and three for the speed become a drawing
- what the letters on the screen mean, and which ones a pilot really reads
- how to draw two orbits that lie in different planes on one flat screen
- why the ellipse is a statement about now, not about the future
- what the number after the G says, and why it is red near the Moon

## The screen

![The Orbit MFD for a ship on its way up to the ISS, drawn from computed elements. The ship is green, the target yellow.](../images/ch11-screen.svg)

The full disc marks the periapsis, the ring the apoapsis, the filled square the ascending node,
and the line from the center ends at the ship. `MOD` changes between the drawing, the list, and
both, as here. In the list are the elements of Volume 1, Chapter 7 and values derived from them.
Most of the time a pilot looks at four of them:

| Line | Meaning | Asked when |
|---|---|---|
| `PeA`, `PeR` | altitude or distance of the periapsis | will I hit the air? |
| `ApA`, `ApR` | the same for the apoapsis | is the burn long enough? |
| `PeT`, `ApT` | seconds to these points | when is the next burn? |
| `Ecc` | eccentricity | is the orbit circular? |

`DST` switches between distances from the center and altitudes. Forgetting this costs
beginners 6371 kilometers.

## Now, not later

The elements are *osculating*: they belong to the ellipse that the ship would follow if from now
on only the reference body pulled, as a perfect sphere. While an engine runs, the ellipse
changes. Near the Moon it changes without an engine. The instrument computes it anew from
position and velocity at each refresh, and it knows no history.

## Two planes, one screen

![The same two orbits, looked at from above the equator and from above the ship's own orbit.](../images/ch11-planes.svg)

A flat picture needs a direction of view. With `PRJ` the pilot chooses between the reference
plane, the plane of the ship's own orbit, and that of the target. Only in its own plane does an
orbit show its true shape. A circle seen from the side looks like an ellipse, and you can
recognize it because the center of the planet is in its middle and not in a focus.

The points come from the equation of the orbit, turned by the angles $\omega$, $i$ and
$\Omega$ into the frame of the display (`FRM`: ecliptic or equator). The scale is chosen so that
the largest distance fits.

## Whose orbit?

![How much of the attraction comes from whom, on a straight line from the Earth to the Moon. Directions are ignored, as in the original.](../images/ch11-shares.svg)

At the bottom stands a number between 0 and 1, the share of the reference body in the total
attraction:

$$
G = \frac{M/r^2}{\sum_i M_i/r_i^2}.
$$

It turns red when another body pulls more strongly. The curves have a surprise: from about
259,000 kilometers on it is the Sun. That does not make the Sun the right reference, because it pulls the
Earth and the ship nearly in the same way (Volume 1, Chapter 14). The number is a warning,
not an advisor. With `AR` the display chooses the reference by itself.

## In Orbiter

`Instrument_Orbit::UpdateDraw` computes the elements of the ship and of the target, projects two
polygons, draws them, and prints the list. An open orbit is drawn as a hyperbola. Those numbers that do not exist for
it, such as the period, are printed as `N/A`. The settings of the display are written into
the scenario, in lines like `PROJ Ship`.

## At work

`ch11_orbit_mfd` reads a scenario and draws the display into a PNG file. A test compares the
numbers with those of the original for a few states.

## Open questions

- The predicted path under all forces would be more honest than an ellipse. The original has it
  only in the Transfer MFD. Could it be a layer that a pilot switches on?
