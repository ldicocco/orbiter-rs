# Chapter 15 · The Orbit MFD

> [!NOTE]
> **Status.** This instrument works. The simulator's own code has drawn its screens in this chapter,
> for a flight that they all share. Only the colors, the letters and the numbered marks are
> different in the program.

The Orbit MFD answers the question "Where will I be if I switch off the engines now?" It draws the
path that your ship would follow and lists the numbers that describe it. It is the most
important instrument in the simulator. You will watch it during every burn, because a burn is
finished when this display says so, not when a certain time has passed.

To open it, press `Shift`+`F1` and then `Shift`+`O` (Chapter 14).

## The screen

The flight on this screen is a real situation from the original's tutorial for docking with the ISS.
Your ship is the Delta-glider GL-02, 309 km above the Earth. The target is the space station, in the
same orbital plane and about 8° behind.

![The Orbit MFD: the orbit of the ship in green and of the space station in yellow, with the lists of their numbers.](../images/ch15-orbit.svg)

| | On the screen | Meaning |
|---|---|---|
| 1 | Orbit: Earth | the *reference body*; all numbers refer to it |
| 2 | Frm ECL, Prj SHP | the *frame*, to which the angles refer, and the *projection*, the plane on which the orbits are drawn |
| 3 | SMa, SMi | *semi-major axis* and *semi-minor axis*: half the length and half the width of the ellipse |
| 4 | PeA, ApA, Alt | the altitude of the lowest point (*periapsis*), of the highest point (*apoapsis*), and of the ship now |
| 5 | Ecc | *eccentricity*, the shape: 0 is a circle, 1 the border to an open path |
| 6 | T, PeT, ApT | the *period*, the time for one revolution; the time until the ship is at the lowest and at the highest point |
| 7 | Vel | the speed relative to the center of the reference body |
| 8 | Inc, LAN | *inclination*, the angle between the orbit and the reference plane, and *longitude of the ascending node*, the direction in which the two planes cut each other |
| 9 | LPe, AgP | *longitude of the periapsis* and *argument of the periapsis*: where the lowest point lies |
| 10 | TrA, TrL | *true anomaly* and *true longitude*: where the ship is now |
| 11 | MnA, MnL | *mean anomaly* and *mean longitude*: the same, but measured in time instead of angle |
| 12 | yellow list | the same numbers of the target |
| 13 | G 1.00 | the share of the reference body in all the gravity that pulls at the ship |

You need five of these numbers on every flight: **PeA, ApA, PeT, ApT and Ecc**. Learn them
first, and come back for the others.

## The list explained

**Size and shape.** The next picture shows what the lengths are. The planet is not in the
middle of the ellipse but nearer to one end, in its *focus*. An orbit at 300 km is much
rounder than this one.

![The lengths of an orbit: the semi-major and semi-minor axes, the altitudes of the lowest and the highest point measured from the surface, and their distances measured from the center.](../images/ch15-ellipse.svg)

With the button `DST` you choose how heights are written. **PeA, ApA** and **Alt** are
altitudes above the surface. **PeR, ApR** and **Rad** are distances from the center of the body.
Look at the last letter: A is for altitude, R for radius.

> [!WARNING]
> A negative PeA means that the lowest point is under the ground. The orbit then ends in a
> crash. On the Earth you also need to stay clear of the air: a ship whose PeA is
> below about 120 km comes down within a few revolutions.

**Times.** PeT and ApT count down to the next passage. They are the clock for almost every
burn, because burns belong to the lowest or the highest point. On a round orbit these points
wander quickly when you use the engine; that is normal.

**Angles.** Six numbers fix an orbit and the place of the ship on it: SMa, Ecc, Inc, LAN, AgP
and one of the anomalies. The angles are easier to see than to define:

![The angles of an orbit in space: from the direction of the spring equinox to the ascending node, from the node to the periapsis, and from the periapsis to the ship.](../images/ch15-angles.svg)

- **Inc** says how steeply the orbit is tilted. At 0° it lies in the reference plane, at 90° it
  goes over the poles. Above 90° the ship goes around against the turning of the planet.
- **LAN** is measured in the reference plane, from a fixed direction in space (the spring
  equinox) to the *ascending node*, where the ship comes up through the plane.
- **AgP** goes on from there within the orbit, up to the lowest point.
- **TrA** goes on from the lowest point to the ship. At TrA 0° you are at the periapsis, at 180°
  at the apoapsis.
- **LPe** and **TrL** are sums: LPe is LAN plus AgP, and TrL is LPe plus TrA. The sums are useful
  because all of them start at the same fixed direction, so that you can compare those of two
  ships.

You can check it with the first screen: 169.03° + 105.97° = 275.00°, and 275.00° + 15.98° = 290.98°.

**MnA** and **MnL** are the clock's version of TrA and TrL. The mean anomaly grows evenly, by 360°
in each period, while the ship itself is faster near the periapsis. Volume 1, Chapter 6
explains why.

**G** tells you how far you can trust all of this. The path is computed as if only the reference
body pulled. With G close to 1.00 this is right. If the number is red, another body pulls more
strongly than the one you have chosen. Between the Earth and the Moon this happens at 259,000 km:
from there on, the *Sun* pulls more than the Earth, and yet you are still on an orbit around the
Earth, because the Sun pulls at the Earth just as much. So a red G is a reason to think, not a
reason to panic. With the auto reference, the display itself changes to the Sun there. Choose the
Earth with `REF` before, and it stays.

## The drawing explained

![The graph of the Orbit MFD alone, with an orbit that is less round than most: the marks for the lowest and highest points and for the nodes.](../images/ch15-graph.svg)

| | Mark | Meaning |
|---|---|---|
| 1 | white circle | the surface of the planet |
| 2 | closed curve | the orbit: green for your ship, yellow for the target |
| 3 | line from the center | points to the ship |
| 4 | end of this line | the ship |
| 5 | filled dot | periapsis, the lowest point |
| 6 | open dot | apoapsis, the highest point |
| 7 | filled square | ascending node |
| 8 | open square | descending node |
| 9 | dashed line | the line of nodes, in which the orbit cuts the reference plane |

In the projection on your own plane (SHP) the ship always runs **counterclockwise**. If the green
curve cuts the white circle, the ship will hit the ground, or it has just left it.

**The projection.** Orbits lie in different planes in space, and a flat screen can only show one
plane. With `PRJ` you choose which. In your own plane (SHP) your orbit has its true shape, and
the target's may look narrower than it is. In the target's plane (TGT) it is the other way
round. The third choice is the reference plane, and is shown as ECL or EQU.

![The same two orbits in three projections: each orbit has its true shape only in its own plane.](../images/ch15-projections.svg)

**The frame.** With `FRM` you choose the plane from which Inc and LAN are measured. **EQU**, the
equator of the planet, is right for flights around a planet: the ISS then has its well-known
inclination of 51.6°. **ECL**, the plane of the Earth's orbit, is right for flights between planets.
On the first screen the frame is ECL, and so the same station shows 74.51°. This is not another
orbit, only another way to measure it.

## The buttons

| Button | Key | What it does |
|---|---|---|
| `REF` | `R` | choose the reference body, which then stays |
| `AR` | `A` | auto reference: follow the body that pulls most strongly, as at the beginning |
| `TGT` | `T` | choose a target; it must go around the same reference body |
| `NT` | `N` | no target |
| `MOD` | `M` | show list and drawing, only the list, or only the drawing |
| `FRM` | `F` | the frame: ECL or EQU |
| `PRJ` | `P` | the projection: reference plane, SHP or TGT |
| `DST` | `D` | altitudes (PeA) or distances from the center (PeR) |
| `HUD` | `H` | switch the HUD to orbit mode with the same reference body (Chapter 13) |

## When the orbit is open

Faster than the escape speed, the path is no longer an ellipse but a *hyperbola*, which never
comes back.

![The Orbit MFD after an escape burn: a hyperbola, a negative semi-major axis and N/A where a number has no meaning.](../images/ch15-escape.svg)

Ecc is now greater than 1, and SMa is negative; both are signs of an open path. There is no
highest point and no period, so ApA, T and ApT are N/A. PeT is negative, because the lowest point
lies behind you: this ship passed it 3,087 seconds ago. None of this is an error.

## Reading it: the screen at the beginning

The ship flies between 306.8 km and 441.7 km; the station between 357.8 km and 370.0 km. Ecc
0.0100 and 0.0009 say the same: the station's orbit is almost a circle, yours a little less
so. The ship has just passed its lowest point, since Alt is almost PeA and TrA is only 16°. It will
be at the highest point in 2,517 seconds, that is in 42 minutes.

The two planes agree: Inc and LAN are equal. TrL is 290.98° for you and 282.86° for the station,
so you are 8.12° ahead. Your period is 5,513 seconds, that of the station 5,501. It is
12 seconds faster per revolution, so it slowly catches up with you. Chapter 18 shows how
to turn this into a meeting.

## Using it: make an orbit round

![Two burns in the direction of flight: at the lowest point a burn lifts the highest point, and at the highest point it lifts the lowest one.](../images/ch15-burns.svg)

The rule behind all changes of an orbit: **a burn at one point changes the height of the opposite
point.** Forward (prograde) lifts it, backward (retrograde) lowers it. To lift the lowest point of
the orbit on the first screen from 306.8 km to 441.7 km:

1. Watch ApT. Use time warp until it is about 60 (Chapter 5).
2. Turn to prograde with `[`, and wait until the ship is steady.
3. When ApT is a few seconds, fire the main engine gently. The number that moves is PeA; ApA
   hardly changes.
4. The rounder the orbit gets, the more slowly you should burn. For this one 38 m/s are
   enough, about 3.5 km for each meter per second.
5. Stop when PeA and ApA are nearly the same, and Ecc is 0.000-something.

If ApA begins to rise too, you have waited too long or burned past the point. Stop, and
correct the rest half an orbit later.

## Common mistakes

- **Reading PeR as PeA.** An altitude of 6,678 km would be nice to have, but it is probably a
  distance from the center. Check the last letter.
- **Comparing with a target in another frame.** Both lists use the same frame on your screen, but
  a number from a book or from a friend may be EQU while yours is ECL.
- **Waiting for ApT = 0 with a round orbit.** When Ecc is 0.0005, the highest point is
  anywhere. You are done.
- **Flying by the drawing.** On the scale of the screen, 100 km are a hair's breadth. Fly by
  the numbers.
- **Trusting the path near another body.** On the way to the Moon the ellipse around the Earth
  is only a sketch. Choose the Moon with `REF` when you get near.
- **Trusting it in air.** The path does not know about drag. During the climb and the reentry
  it shows what would happen without air.
