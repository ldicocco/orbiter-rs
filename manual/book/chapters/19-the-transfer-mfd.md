# Chapter 19 · The Transfer MFD

> [!NOTE]
> **About the pictures.** The simulator's own code has drawn the screen in this chapter, but with
> other colors and with numbered marks. The flight on it is computed for a real position of the
> Moon.

The Moon is a moving target. It covers one kilometer per second, and a ship needs three to four days
to get to its distance. So you do not fly to the place where the Moon is. You fly to the place where
it *will be*. The Transfer MFD helps you to find this place, and with it the moment and the strength
of the burn.

Key on the mode page: `X`.

## The idea

One burn in the direction of flight turns your low, round orbit into a long ellipse. This is the **transfer
orbit**. Its lowest point is where you burn. Its highest point is on the other side of the Earth,
almost half a turn away, and with the right strength it is as high as the Moon's orbit.

![The transfer to the Moon in space: the burn near the Earth, the long half of the transfer orbit, and the way of the Moon from its place now to the place of the meeting.](../images/ch19-space.svg)

So you have to find two numbers:

- the **strength of the burn**, which decides how high the ellipse reaches and how long the flight
  takes;
- the **place of the burn**, which decides where the ellipse points to.

The instrument lets you try both on the screen, before you use any propellant. The original calls
this the *hypothetical transfer orbit*, HTO.

## The screen

![The Transfer MFD: a ship 300 kilometers above the Earth, with a finished plan for a flight to the Moon.](../images/ch19-transfer.svg)

All directions are given as **true longitudes**: angles around the center of the reference body, all
counted from the same fixed direction. So you can compare those of the ship with those of the target
directly.

| | On the screen | Meaning |
|---|---|---|
| 1 | [Ref: Earth] | the body in the middle |
| 2 | Src [self], TrL | the *source*, which flies the transfer: here your own ship; and its true longitude now |
| 3 | HTO, SMa | the planned transfer orbit, and its semi-major axis: 224,500 km |
| 4 | TLe, DTe | the *longitude of the ejection*, the place of the burn; and the time until you are there: 72.33 s |
| 5 | Dv | the strength of the burn: 3,120 m/s |
| 6 | TLi, DTi | the *longitude of the intersection*, where the transfer orbit reaches the Moon's orbit; and the time until then: 333,000 s, or 3.9 days |
| 7 | Tgt Moon, TrL, TLi | the target, its longitude now, and *its* longitude at the time DTi |
| 8 | RInc | the angle between your orbital plane and the target's: green below 1°, red above |
| 9 | green line | the direction to your ship |
| 10 | dashed green line | the direction to the place of the burn |
| 11 | yellow line | the direction to the Moon now |
| 12 | gray line and dashed yellow line | where *you* cross the Moon's orbit, and where the *Moon* will be at this time |

The circle in yellow is the orbit of the Moon. The dashed green ellipse is the transfer orbit. Your
own orbit is there too, but at this scale it is a dot in the middle.

**The whole art is in number 12.** If the gray and the dashed yellow line coincide, or, which is the
same, if TLi on the left equals TLi on the right, you and the Moon will meet. On the screen both are
278.53°, so that only one line can be seen.

If the ellipse does not reach the target's orbit, *No intersection* appears in the middle, and TLi
is N/A.

## The buttons

| Button | Key | What it does |
|---|---|---|
| `REF` | `R` | the body in the middle: the Earth for the Moon, the Sun for the planets |
| `SRC` | `S` | the source: your ship, which is the first in the list, or a planet to start from |
| `TGT` | `T` | the target |
| `NT` | `N` | no target |
| `HTO` | `X` | switches the planned transfer orbit on and off |
| `EJ-`, `EJ+` | `,`, `.` | move the place of the burn by 1° |
| `DV-`, `DV+` | `-`, `=` | change the strength by 1 m/s; faster, by 10 m/s, when you hold them |
| `NUM` | `M` | switches the numerical trajectory on and off |
| `UPD` | `U` | computes it again |
| `STP` | `Z` | makes its steps twice as long, so that it reaches twice as far; the fifth time, they are as short as at the beginning |

Without HTO, the lines and TLi belong to the orbit that you are on *now*. This is useful after the
burn: the two lines then show whether you are on the right way.

## Tuning the plan

![Three plans that differ only in the place of the burn: too early, right, and too late. Only in the middle one the line of the ship and the line of the Moon coincide.](../images/ch19-tuning.svg)

1. Go into a round, low orbit, and get your plane close to the target's. RInc should be below 1°. If
   it is not, use the Align Planes MFD first (Chapter 18).
2. Choose the target with `TGT` and switch on `HTO`.
3. Hold `DV+`. The dashed ellipse grows out of the middle. Go on until it reaches a little beyond
   the yellow orbit. From a low orbit around the Earth to the Moon this is at 3,110 to 3,130 m/s.
4. The gray line appears. Turn it with `EJ+` and `EJ-` until it lies on the dashed yellow line.
5. Go back and forth between the two: a different strength means a different flight time, and then
   the Moon is somewhere else.

> [!TIP]
> More strength than necessary makes the flight shorter, but you arrive faster and need more
> propellant to brake. The cheapest way takes about five days, a plan like the one on the screen
> about four.

## The numerical trajectory

The ellipse of the plan knows only one gravity, that of the reference body. Near the Moon this is
wrong: the Moon bends your path strongly. `NUM` computes the path step by step with the gravity of *all*
bodies, and draws it as a bright yellow line.

![The planned ellipse and the numerical trajectory of the same burn, computed with the gravity of the Moon: the ship passes in front of the Moon and is thrown back toward the Earth.](../images/ch19-numerical.svg)

Four more lines appear at the right: *Num orbit*, *Stp* with the number of steps computed so far, *T*
with the time that they cover, and *Min* with the smallest distance from the center of the target.
For the Moon, whose radius is 1,738 km, a Min of 1.838M is a pass 100 km above the ground, and a Min
below 1.738M is a crash. If T is shorter than DTi, the path ends before the Moon: press `STP`.

The computer needs a moment for the whole path, and you can watch it grow. After each change of the
plan it begins again by itself. When time has passed, press `UPD` to begin again from where you are
now.

> [!NOTE]
> **Different from the original.** There, the path waits for `UPD` after each change, the line Min
> does not exist, and two more buttons on a second page change the length of the steps.

The drawing also shows a famous trick. A ship that passes *in front of* the Moon is turned around by
it and comes back toward the Earth without another burn. The first Apollo flights to the Moon
started on such a *free return* path, and Apollo 13 went back to one after its accident.

## Flying it

1. Watch **DTe**. When two minutes are left, turn to prograde with `[`.
2. A burn of 3,120 m/s is long. Begin it before DTe is zero, by half of its duration. If your main
   engine gives 20 m/s², it lasts 156 seconds, and you begin at DTe = 78.
3. Burn at full power. Watch **ApA** in the Orbit MFD on the other screen; it explodes in the last
   seconds. Stop when `Dv` has come down to 0.
4. Switch `HTO` off. The two lines now show the real orbit. Correct small errors early, with a few
   m/s; the same correction costs much more two days later.
5. Halfway, choose the Moon as the reference in the Orbit MFD, and see how close you will pass.

Chapter 24 flies this mission from the beginning to the end.

## To another planet

For Mars the source is not your ship but the Earth, with you around it: `REF` Sun, `SRC` Earth,
`TGT` Mars. The instrument then plans the transfer orbit of the *planet Earth*, as if it could fly.

- **Dv** is now the speed that you must have left when you are far away from the Earth. The burn in
  a low orbit is a different one. For a transfer to Mars, Dv is about 2.9 km/s, and the burn is
  about 3.6 km/s.
- **DTe** is a long time now, and still in seconds: 8.640M are 100 days. The Earth moves only 1°
  per day, so the right moment comes once in 26 months.
- A small line at the source points toward your ship. It helps to choose the side of the Earth from
  which you leave.

The Transfer MFD makes a good first plan for such flights, not a precise one. The original's add-on
TransX was made for the rest. Volume 2, Chapter 18 explains the physics.

## Reading it: the screen

You are at 98.11°, and the burn is planned at 102.91°, less than 5° ahead. This is 72 seconds from
now, and it is time to hurry. The burn of 3,120 m/s leads to an orbit that crosses the Moon's at
278.53°, almost half a turn from the place of the burn. The Moon is now at 230.29°. In 3.9 days it
will have moved on by 48°, and will be at 278.53°. The planes differ by 0.35°. The plan is good.

If you miss the moment, nothing is lost. The place of the burn comes again after one revolution, 90
minutes later. By then the Moon has moved on by 0.8°, so press `EJ+` once.

## Common mistakes

- **A large RInc.** The instrument draws everything in one plane. With 5° between the planes, the
  lines coincide, and you still pass 30,000 km above the Moon.
- **Tuning in time warp.** While you turn the lines, the ship flies past the place of the burn. Tune
  in real time.
- **Aiming at the center of the Moon.** Lines that coincide perfectly mean a crash. Use `NUM`, and
  pass the Moon at a distance.
- **Forgetting UPD.** After a burn, the bright yellow line still shows the path from before. It
  begins again only when you change the plan or press `UPD`.
- **Comparing TLi with TrL.** The Moon's TrL is where it is now. Compare TLi with TLi.
- **Burning Dv for a planet in a low orbit.** See above: the burn is another number.
