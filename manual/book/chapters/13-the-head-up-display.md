# Chapter 13 · The Head-Up Display

> [!NOTE]
> **About the pictures.** Those with numbers in circles are drawings, and the others are
> screenshots.

The head-up display, or **HUD**, writes flight data on the glass in front of you, so that you can
read it while you look out. Its most valuable part is not a number. It is a set of marks that sit on *directions*:
here is where you are flying, there is your target, this line is the horizon. Once you can read
them, you can point the ship at anything by turning until its nose covers a mark.

The HUD has three modes, one for each kind of flight:

| Mode | For | Its marks show |
|---|---|---|
| Orbit | burns in space | the plane of your orbit, prograde and retrograde |
| Surface | flight near the ground | the horizon, the compass, the flight path |
| Docking | the last kilometers to a station | the target, your motion relative to it, the approach path |

## Switching it

| Key | What it does |
|---|---|
| `H` | next mode: Orbit, Surface, Docking, and Orbit again |
| `Ctrl`+`H` | switches the HUD off and on |
| `Ctrl`+`R` | docking mode: takes the next NAV receiver; orbit mode: asks for the name of another reference body |
| `Ctrl`+`Alt`+`R` | docking mode: asks for the name of a target, with the number of a port if you like: `ISS 1` |
| `Alt`+`H` | changes the color: green, red, yellow, blue |

The button `HUD` of the Orbit MFD and of the Docking MFD brings the HUD into the matching mode, with
the same body, or the same receiver, as the display (Chapters 15 and 17).

If the HUD asks for a name, a small window appears in the middle. Type the name and press `Enter`.
It does not matter whether you write `Moon` or `moon`. The letter `a` instead of a name means *auto*:
the body around which you fly. If nothing has this name, the window stays and says so. `Esc` closes
it, and nothing changes.

The HUD belongs to the cockpit. In an external view you do not see it. If you turn your head, the
marks, the ladder and the ribbon stay on their directions in space, and the number boxes stay in the
window. In the original everything but the marks disappears until you look ahead again.

## The symbols

![The symbols of the HUD: a circle with a cross for the flight direction, a circle with a dot for the opposite direction, a square for the target, and triangles that point to a mark outside of the window.](../images/ch13-symbols.svg)

Five symbols are common to all modes.

- The **nose mark**, two short bars with a small roof between them, never moves. It shows where the
  ship points. When you turn, everything else moves behind it.
- The **circle with a cross** marks the direction of your velocity. In an orbit this direction is
  called *prograde*.
- The **circle with a dot** marks the opposite direction, *retrograde*. You see one or the other,
  never both, because they are half a turn apart. A ship that does not move has neither.
- The **square** marks the target in the docking mode.
- A **triangle** beside the nose mark appears when the mark that you need is outside of the window.
  Turn the way it points. The letters behind it name what is there: PG is prograde, and in the
  docking mode you read the name of the target.

> [!IMPORTANT]
> The nose mark and the velocity mark are different things. A spacecraft can fly sideways or
> backward for hours. The engines push toward the *nose mark*; the ship moves toward the *velocity
> mark*.

## Orbit mode

![A drawing of the HUD in orbit mode, not a screenshot: the ship points six degrees to the left of prograde and five degrees above its orbital plane.](../images/ch13-orbit.svg)

| | What you see | What it means |
|---|---|---|
| 1 | ORBIT EARTH | the mode and the reference body, to which all marks and numbers of this mode refer |
| 2 | OS 7.762k | *orbital speed*: the speed relative to the center of the reference body, in m/s; here 7,762 m/s |
| 3 | 6.680M RAD | *radius*: the distance from the center of the body, in m; here 6,680 km |
| 4 | circle with a cross | prograde |
| 5 | nose mark | where the ship points |
| 6 | ribbon with ticks | the direction of the nose in the orbital plane, with a tick every 2° and a number every 10°; here 354° |
| 7 | long line | the plane of your orbit |
| 8 | bars with numbers | angles above and below that plane, a bar every 10°; bars below it have gaps |
| 9 | the planet | it is part of the view, not of the HUD |

The letters behind numbers are the same on all instruments: k for a thousand, M for a million, G for
a thousand million. Without a letter the unit is meters, or meters per second.

> [!WARNING]
> RAD is measured from the *center* of the planet. Subtract the radius of the Earth, 6,371 km, and
> you get the altitude: here 309 km.

**The ladder.** The long line without a number is the plane in which you fly around the planet. The
bars above it, +10, +20 and so on, lie on the side of the orbit's *normal*: that is the side from
which you see the ship go around the planet counterclockwise. The short hooks at the ends of a bar
always point toward the long line, so that you know which way to turn even if you see only one bar.
At 90° the bars end in a cross. A ship whose nose is on the cross at +90 is ready for a burn that
turns the plane of its orbit (Chapter 18).

**The ribbon.** It lies parallel to the ladder and goes through the nose mark. Its number at the
nose says how far you are turned away from prograde within the orbital plane.

![The numbers of the ribbon seen from above the orbit: 0 is prograde, 90 points away from the planet, 180 is retrograde and 270 points toward the planet.](../images/ch13-azimuth.svg)

Together, the ladder and the ribbon are a compass for space: two angles that name every direction.
Prograde is 0 on both.

**What an autopilot does to the picture.** When the prograde autopilot (`[`, Chapter 11) has
finished, the nose is on the circle with the cross, and the ship is rolled so that the orbit's
normal is up. The ladder is level, and the planet is *not below you but on your left*. Retrograde
(`]`) is the same picture with the planet on the right. Many beginners think that something went
wrong. Nothing did: up and down have no meaning here.

![The views ahead under the two autopilots, computed for a height of 309 kilometers: with the nose prograde the planet is on the left, with the nose retrograde it is on the right.](../images/ch13-attitudes.svg)

## Surface mode

![A drawing of the HUD in surface mode, not a screenshot: a glider 11.7 kilometers before runway 33 of Cape Canaveral, in a turn to the right.](../images/ch13-surface.svg)

| | What you see | What it means |
|---|---|---|
| 1 | SRFCE EARTH | the mode and the body whose surface is meant |
| 2 | TAS 152.0 | *true airspeed*: the speed through the air, in m/s |
| 3 | 982.0 ALT R | the height above the ground under you, in m |
| 4 | tape at the top | the compass: 000 is north, 090 east, 180 south, 270 west; a tick for each degree. The needle in the middle is your heading, here 336° |
| 5 | long line | the horizontal plane |
| 6 | bars with numbers | the angle above the horizontal, a bar every 10°; bars below it have gaps |
| 7 | circle with a cross | the direction in which you move over the ground and down or up |
| 8 | the runway | part of the view |
| 9 | nose mark | where the ship points |

The long line and the visible edge of the planet are not quite the same. From a height, you look *down*
to the edge: by 1° from 982 m, and by 17° from 300 km. The line is right. The edge is where the
planet ends.

![A screenshot of the surface mode in a low orbit: the nose is five degrees above the horizontal, the ship flies almost level toward the east-southeast, and the edge of the Earth is far below the long line.](../images/screens/ch13-surface.png)

The tape covers 30° to each side.

Two of the words change with the place. In air the left box shows TAS, which counts for the wings;
without air it shows GS, the *ground speed*. The right box says ALT R while you are less than 10 km
above the ground, hills included. Higher up it says ALT, and the number is the *altitude* above the
mean radius of the body.

If you have chosen a base in the Map MFD (Chapter 16), a small triangle under the tape shows its
direction. In the drawing it is a little to the left of the needle. When the base is more than 30°
to the side, the triangle stands at the end of the tape and points left or right.

The velocity mark appears as soon as you move faster than 1 m/s. It is the best landing aid you
have: **the ship will touch the ground where this mark is**, if nothing changes. In the drawing the
nose is 0.7° above the horizontal, but the mark is 3.9° below it. The difference, 4.6°, is the angle
of attack, without which the wings would not carry the ship (Chapter 12).

## Docking mode

![A drawing of the HUD in docking mode, not a screenshot: a ship 255 meters from the center of the station, to the right of the approach path and below it, moves back toward the path.](../images/ch13-docking.svg)

| | What you see | What it means |
|---|---|---|
| 1 | DOCK IDS D-02 ISS | the mode, the kind of signal, and what sends it: port 2 of the station ISS |
| 2 | NAV1 108.10MHz | the receiver that the HUD listens to, and its frequency |
| 3 | square with the name ISS | the center of the target |
| 4 | 254.8 | the distance to the center of the target, in m |
| 5 | circle with a cross, V[ISS] | the direction of your velocity *relative to the target* |
| 6 | 1.19 | the speed relative to the target, in m/s |
| 7 | frames | the approach path of the port, seen as a row of gates |
| 8 | nose mark | where the ship points |

The mode needs a radio signal from the target. A transponder (XPDR), which reaches 1,000 km, gives
you the square, the velocity mark and the two numbers. The docking transmitter of a port (IDS), with
a range of 20 km unless the scenario says otherwise, adds the gates. Chapter 20 explains how to tune
a receiver.

**The gates** are ten frames in front of the port, 50 m apart, each 14 m wide and 10 m high. Fly
through all of them, from the largest to the smallest, and you arrive at the port. The extra line
near one side marks the *top* of the gate: roll the ship until this line is at the top, and the
ports will fit together.

![A screenshot of the docking mode: the gates lead to a port of the station.](../images/screens/ch13-docking.png)

If you see the circle with the *dot* in this mode, you are moving away from where you look. The name
above it then begins with a minus: -V[ISS].

## Reading it: the first example

Look at the drawing of the orbit mode again. The nose is between the long line and the bar +10, at
about +5: the ship points 5° above the orbital plane. The ribbon says 354 at the nose, which is 6°
less than 360: the nose is turned 6° toward the planet, which is on the left. The picture is tilted
by 8°, so the ship is rolled by as much. The numbers say 7,762 m/s at 309 km. A burn now would work
almost as well as a prograde one, but a seventh of the push would go sideways and turn the orbit a
little.

## Using it: a clean prograde burn

1. Press `H` until ORBIT and the right body stand at the top.
2. Turn until the circle with the cross is in the window. If you see a triangle, turn where it
   points.
3. Put the nose mark into the circle, or let the autopilot do it with `[`.
4. Wait until the picture stands still. A ship that still turns during the burn sprays its push over
   many directions.
5. Burn, and watch the numbers of the Orbit MFD (Chapter 15).

## Common mistakes

- **Reading the wrong mode.** The circle with the cross means three things: the flight around the
  planet in orbit mode, the flight over the ground in surface mode, the drift relative to the target
  in docking mode. At 300 km the first two differ by up to 3° on an orbit like that of the ISS,
  because the ground turns.
- **Taking RAD for an altitude.** It is 6,371 km larger on the Earth and 1,738 km larger at the
  Moon.
- **A wrong reference body.** If you have chosen the Earth with the button `HUD` of the Orbit MFD,
  the title still says ORBIT EARTH when the Moon has long taken over. Choose the Moon with `REF`,
  and press `HUD` again.
- **Following the triangle too far.** It says which way to turn, not how much. Turn slowly.
- **Expecting gates from a transponder.** If the title says XPDR, tune the frequency of a port.
- **Aiming the square with the engine.** Near a station the way to the target is a matter of small
  pushes sideways, not of pointing at it. Chapter 17 shows how.
