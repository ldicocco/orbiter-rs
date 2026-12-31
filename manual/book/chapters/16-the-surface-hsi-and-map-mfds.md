# Chapter 16 · The Surface, HSI and Map MFDs

> [!NOTE]
> **About the pictures.** The simulator's own code has drawn the screens in this chapter, but with
> other colors and with numbered marks.

Three displays belong to the world below you. The **Surface MFD** replaces the dials of an airplane:
attitude, speed, altitude and air. The **HSI** leads you along a line to a beacon or down to a
runway. The **Map** shows where on the planet you are, and where your orbit will take you.

The screens of the first two belong together. They show the same moment as the HUD of Chapter 13: a
Delta-glider 11.7 km before runway 33 of Cape Canaveral, 982 m above the ground.

## The Surface MFD

Key on the mode page: `S`.

![The Surface MFD: the artificial horizon in the middle, tapes for speed and altitude beside it, and the data of the air and the position below.](../images/ch16-surface.svg)

**The artificial horizon** is the round window in the middle. Blue is sky, brown is ground. Imagine
that you look out through it.

| | | Meaning |
|---|---|---|
| 1 | white window above the tape | the heading, 336°. The tape below it shows 80° of the compass |
| 2 | the bars and the square in the middle | your ship, seen from behind. They never move |
| 3 | the ladder | the angle of the nose above or below the horizontal, with a line every 5° and a number every 10° |
| 4 | the triangle | always points *up*, away from the ground. The small squares around the window are 30° apart, so you can read the bank |
| 5 | PTCH, BNK | the same as numbers: nose up by 1°, 10° of bank to the right (R) |

**The tapes** move behind a white window, in which the exact value stands. Numbers in orange are
negative.

| Label | Meaning | Here |
|---|---|---|
| TAS, IAS, GS or OS | the speed that you have chosen with a button, in m/s | 152 |
| ALT-R | the height above the ground under you (radar altitude) in km; above 10 km it changes to ALT, the altitude above the mean radius | 0.98 |
| VS | vertical speed in m/s; negative means down | −10.4 |
| ACC | how fast the shown speed changes, in m/s² | −0.35 |
| AOA | *angle of attack*, the angle between the nose and the flow of the air, in degrees | 4.6 |
| VACC | how fast the vertical speed changes, in m/s² | 0.12 |

In an orbit, red marks PE and AP appear at the altitude tape when you are near your lowest or
highest point.

**The data** in the lower part:

| Label | Meaning | Here |
|---|---|---|
| OAT | *outside air temperature* in kelvin; subtract 273 for degrees Celsius | 282K, 9 °C |
| M | *Mach number*: your speed divided by the speed of sound | 0.45 |
| DNS | density of the air in kg/m³ | 1.114 |
| STP | *static pressure*, the pressure of the air around you | 90.07kPa |
| DNP | *dynamic pressure*, the push of the air against the ship | 12.86kPa |
| EQU POS | your position: longitude and latitude | 80.624° W, 28.502° N |
| RATE | how fast they change | 0.0006°/s to the west, 0.0012°/s to the north |

DNP deserves your attention during a climb and a reentry: it is what bends wings. Every ship has a
limit (Chapter 26). Above the air, OAT and M show N/A, IAS and TAS show dashes, and DNS and the
pressures are zero.

### Which speed?

| Button | Key | Speed | Use it |
|---|---|---|---|
| `TAS` | `T` | *true airspeed*, through the air | in the air |
| `IAS` | `I` | *indicated airspeed*, what a pressure gauge would show | for takeoff and landing: a wing always lifts off at the same IAS |
| `GS` | `G` | *ground speed*, over the surface | after touchdown, and on bodies without air |
| `OS` | `O` | *orbital speed*, relative to the center of the body, without its rotation | near orbit |

![Flying at the same indicated airspeed of 150 meters per second, a ship moves faster and faster through the thinning air: at 20 kilometers it is almost three times as fast.](../images/ch16-speeds.svg)

`HUD` (`H`) switches the HUD to surface mode.

## The HSI

Key on the mode page: `H`. The letters mean *horizontal situation indicator*. The instrument has one
task: it shows a line on the ground, and on which side of it you are.

![The HSI: the left dial listens to a radio beacon, the right one to the beams of a runway.](../images/ch16-hsi.svg)

There are two independent dials. Each of them listens to one of your radio receivers, which you tune
in the COM/NAV MFD (Chapter 20).

| | On the dial | Meaning |
|---|---|---|
| 1 | NAV1 112.70MHz, VOR KSCX | the receiver, its frequency, and the transmitter that it hears |
| 2 | bright frame | this dial has the *focus*: the buttons work on it |
| 3 | mark at the top | your heading |
| 4 | the disk with numbers | a compass that turns with the ship. Add a zero: 33 is 330° |
| 5 | yellow arrow | the *course*, the line on which you want to fly |
| 6 | yellow needle | the line itself, seen from above; the small orange aircraft in the middle is you |
| 7 | the scale | the angle between you and the line; every mark is 2°, and the needle stops at 10° |
| 8 | horizontal bar | the *glide slope*, only with the beams of a runway |
| 9 | TO | with this course you fly toward the transmitter; FROM means away from it |
| 10 | CRS, DEV | the course and the deviation as numbers |
| 11 | BRG, DST | the *bearing*, the direction to the transmitter, and the distance to it in meters |

| Button | Key | What it does |
|---|---|---|
| `L/R` | `F` | gives the focus to the other dial |
| `NAV` | `N` | takes the next receiver |
| `OB-`, `OB+` | `[`, `]` | turn the course by 1°, continuously while you hold them |

**Fly toward the needle.** If it is to the right of the middle, the line is to your right.

![The needle shows on which side the course lies: left of the course it stands on the right, right of the course it stands on the left.](../images/ch16-needle.svg)

> [!TIP]
> Arrow and needle turn together with the compass card, so the picture is right in every direction
> of flight. Even if the arrow points down, because you fly away from the runway, the needle stands
> on the side where the line really is.

**The runway beams** (ILS) fix the course, so that `OB-` and `OB+` do nothing. In return you get the
horizontal bar. It works like the needle: if the bar is above the middle, the glide slope is above
you, and you are too low. The slope is always 4.0°, at every runway. A glider comes down much more
steeply (Chapter 25), and then the bar stays at its lower end. The bar stops at 2° above and below
the middle.

## The Map MFD

Key on the mode page: `M`.

![The Map MFD: the ground track of the ship in green, that of the space station in yellow, and the border between day and night.](../images/ch16-map.svg)

| | On the map | Meaning |
|---|---|---|
| 1 | green cross | your position, or rather the point below you |
| 2 | yellow cross | the target |
| 3 | bright line | where your orbit will take you |
| 4 | dim line | where you have been, as long as this display has been watching |
| 5 | circle | your horizon: from inside it you are visible, and you can see everything in it |
| 6 | gray line | the *terminator*, the border between day and night; the lighter side has day |
| 7 | small square | a base |

The lines at the bottom give your position, altitude and course (Crs), and the position and the
altitude of the target. If you choose a base as the target, you get its distance (Dst) and direction
(Brg) instead, and the HUD marks this base on its compass tape.

| Button | Key | What it does |
|---|---|---|
| `REF` | `R` | choose the planet or moon |
| `TGT` | `T` | choose a base, a ship or a moon as the target. The list begins with the nearest. The same target chosen again is no target any more |
| `ZM-`, `ZM+` | `X`, `Z` | make the map smaller or larger, up to 128 times |
| `TRK` | `K` | track mode: the map stays centered on your ship |
| `DSP` | `D` | opens the page with the display options |
| `UP`, `DN`, `<`, `>` | `-`, `=`, `[`, `]` | move the map; not in track mode |

![The page with the display options of the Map MFD, with the settings of the beginning.](../images/ch16-parameters.svg)

On the page of options, `UP` (`-`) and `DN` (`=`) choose a line, `MOD` (`M`) changes it, and `OK`
(`O`) returns to the map. Turn on *Navaid markers* to see radio beacons. The names of bases and
beacons appear when you zoom in.

### Why the track moves west

The orbit stays where it is in space, while the planet turns under it. After one revolution you come
back to the same point of the orbit, but the ground has moved to the east, so your track lies
farther west.

![Two revolutions of the ship one after the other: the second track lies 23 degrees farther west, because the Earth has turned under the orbit.](../images/ch16-ground-track.svg)

For the ship of the drawings the step is 23° per revolution, about 2,560 km at the equator. This is
how you find the moment for the way home: watch the bright line, revolution by revolution, until it
runs over your base.

## Reading it: the approach to runway 33

The Surface MFD says: heading 336°, the nose 1° up, sinking at 10.4 m/s with 152 m/s of true
airspeed. The angle of attack is 4.6°, so the wings carry the ship although the nose points almost
at the horizon.

The right dial of the HSI has the focus and hears the ILS. The course is 330° and the bearing 331°.
The needle is a little to the right: you are left of the line, by 1°. The bar is below the middle:
at 982 m and 11.70 km, you are 4.8° above the runway instead of 4°. Your heading of 336° already
leads back to the line, and you should sink a little faster.

The left dial hears the beacon KSCX south of the runway, 11.32 km away in direction 133°. It is
behind you and tells you nothing that you need now. A better use for this dial would be the beacon
of another airfield, in case this landing fails.

## Using it: fly to a beacon

1. Tune NAV1 to the frequency of the beacon (Chapter 20) and open the HSI.
2. Read BRG. Turn the course arrow to this number with `OB-` and `OB+`. The needle is now in the
   middle, and it says TO.
3. Turn the ship until the arrow points up. Now your heading is the course.
4. When the needle leaves the middle, turn a few degrees toward it. When it comes back, turn back.
5. DST counts down. When TO changes to FROM, you have flown over the beacon.

## Common mistakes

- **Turning by the size of the needle.** Close to a transmitter, 1° is a few meters; far away it is
  a kilometer. The nearer you are, the smaller your corrections have to be.
- **Correcting both beams at once with force.** First the needle, then the bar, both gently.
- **Reading ALT as a height above ground.** Without the R it knows nothing of mountains.
- **Flying by TAS in thin air.** At 20 km a TAS of 300 m/s is dangerously slow for a wing. Look at
  IAS and AOA.
- **An empty dial.** *[no signal]* means that the frequency is wrong or the transmitter too far
  away: a runway reaches 30 km, the beacon of a base some 500 km.
- **Expecting a straight ground track.** An orbit is a circle around the planet, and on a flat map a
  circle is a wave.
