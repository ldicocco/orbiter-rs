# Appendix B · Scenario Files

> [!NOTE]
> **The format is that of Orbiter,** and stays that way: a scenario that works there is meant to
> work here. The program keeps lines that it does not understand and writes them back when you save.

A scenario is a text file that describes one moment: the date, the ships and where they are, the
camera, and what the screens show. The launchpad reads it to begin a flight, and saving a flight
writes one (Chapter 4). You can open it with any text editor and change it.

This appendix explains every block, and every line that you are likely to need. Volume 1, Appendix F
has the same format from the programmer's side.

## Your first change

Before the details, try it once:

1. Open the folder `Scenarios`, and in it *Delta-glider*. Copy `Brighton Beach.scn` and name the
   copy `My Moon.scn`.
2. Open the copy with a text editor: *TextEdit* on a Mac (choose *Format*, *Make Plain Text*), *Notepad*
   on Windows.
3. Find the ship `GL-NT` and change `HEADING 70.00` to `HEADING 250.00`.
4. Save, and start the program. The new scenario is in the list, and the ship looks the other way.

## The rules

- One item per line: a word, then its values, separated by spaces. There is no `=`.
- Upper and lower case do not matter, except that names of ships and bases should be written as they
  are.
- Everything between a semicolon and the end of the line is a comment.
- Blocks begin with `BEGIN_` and a name, and end with `END_` and the same name. For the original,
  these two words must stand at the very beginning of the line. The lines between may be indented.
- The order of the blocks does not matter, and most of them may be missing.
- Lines are at most 255 characters long.
- Numbers have a decimal point, never a comma.

## The blocks

![The blocks of a scenario, and what each of them is for.](../images/appb-anatomy.svg)

| Block | Contents | If it is missing |
|---|---|---|
| `DESC`, `HYPERDESC`, `URLDESC` | the text on the launchpad: plain, HTML, or the name of a help page (only in the original) | no text |
| `ENVIRONMENT` | the planetary system and the date | our system, now |
| `FOCUS` | the ship that you control | the first ship in the list |
| `CAMERA` | where you look from | from outside (in the original: from the cockpit) |
| `HUD` | the head-up display | switched off |
| `MFD` | one block for each screen | screens are off |
| `PANEL`, `VC` | which kind of cockpit | the glass cockpit |
| `SHIPS` | all ships, stations and satellites | an empty sky |

Extensions can add blocks of their own. The program keeps what it does not know.

## An example, line by line

This is `Delta-glider/Brighton Beach.scn` from Orbiter, slightly shortened: a Delta-glider on the
Moon, ready to fly.

```text
BEGIN_DESC
Launch from the Moon: A Delta-glider ready for takeoff
from a pad at Brighton Beach Lunar Spaceport.
END_DESC
```

What you read on the launchpad. The text may be as long as you like.

```text
BEGIN_ENVIRONMENT
  System Sol
  Date MJD 52006.7485132526
END_ENVIRONMENT
```

`System` is the planetary system, here ours. `Date` is Saturday, 7 April 2001, 17:57:51 in universal
time. The part before the point counts days, and the part behind it is the fraction of the day that
is over.

```text
BEGIN_FOCUS
  Ship GL-NT
END_FOCUS
```

You sit in the ship with the name `GL-NT`.

```text
BEGIN_CAMERA
  TARGET GL-NT
  MODE Extern
  POS 69.13 -88.08 -46.90
  TRACKMODE Ground Moon
  GROUNDLOCATION -33.43750 41.12527 117.50
  FOV 50.00
END_CAMERA
```

The flight begins with a view from outside. The camera stands on the surface of the Moon, 33.4
degrees west and 41.1 degrees north, at a height of 117.5 meters, and looks at the ship. There is no
direction given, so it is locked on its target. The field of view is 50 degrees. `POS` is kept for
the moment in which you change to a camera that follows the ship.

```text
BEGIN_HUD
  TYPE Surface
END_HUD

BEGIN_MFD Left
  TYPE Launch
END_MFD

BEGIN_MFD Right
  TYPE Map
  REF Moon
  TARGET Brighton Beach
END_MFD
```

The head-up display is in the mode for flying near the ground. The left screen shows the VOR/VTOL
display, whose old name in files is `Launch`. The right one shows a map of the Moon with the base
marked.

There is no block `PANEL` or `VC`, so you will find yourself in the glass cockpit when you press
`F1`.

```text
BEGIN_SHIPS
ISS:ProjectAlpha_ISS
  STATUS Orbiting Earth
  ELEMENTS 6734914.2 0.00090 74.51300 169.03397 328.28777 438.61137 51985.24000440
  AROT 30.00 0.00 50.00
END
```

The list of ships begins. The first is called `ISS`, and it is of the class `ProjectAlpha_ISS`. It
orbits the Earth. Its orbit is given by six numbers and a date: 6,734.9 kilometers from the center
of the Earth on average, nearly circular (0.0009), and so on. `AROT` says how the station is turned.
It is far away from you, but it is there.

```text
PB-01:ShuttlePB
  STATUS Landed Moon
  BASE Brighton Beach:2
  HEADING 220.00
  FUEL 1.000
  NAVFREQ 484 124
END
```

A neighbor of yours on pad 2, looking to the southwest, with full tanks. Its two radios are set to
channel 484, which is 132.20 megahertz, and to channel 124, which is 114.20.

```text
GL-NT:DeltaGlider
  STATUS Landed Moon
  BASE Brighton Beach:4
  HEADING 70.00
  FUEL 1.000
  GEAR 1 1.0
  NOSECONE 0 0.0000
END
END_SHIPS
```

And this is your ship: on pad 4, looking to the east-northeast. The last two lines belong to the
Delta-glider alone. The landing gear is down, and the nose cone is closed.

## The environment

| Line | Meaning |
|---|---|
| `System Sol` | the file with the planetary system, `Config/Sol.cfg` |
| `Date MJD 52006.75` | the date as a Modified Julian Date (Chapter 5) |
| `Date JD 2452007.25` | the same as a Julian Date |
| `Date JE 2001.266` | the same as a year with a fraction |
| `Help file,page` | a help page that belongs to the scenario; has no effect here |
| `Script name` | a Lua script that starts with the scenario: a file in the folder `Script`, without its ending |
| `Playback name` | the recording to play, for scenarios that show a recorded flight |
| `Context name` | a word that some extensions of the original use; has no effect here |
| `SplashScreen color file` | another picture while loading; has no effect here |

Leave out the date, and the scenario starts at this very moment, by the clock of your computer. That
is a good way to see what is above your head tonight.

## The camera

| Line | Meaning |
|---|---|
| `TARGET name` | what the camera follows: a ship, a planet, a base |
| `MODE Extern` or `MODE Cockpit` | from outside or inside |
| `POS r φ θ` | distance, in sizes of the target, and two angles in degrees |
| `TRACKMODE TargetRelative` | the camera turns with the target |
| `TRACKMODE AbsoluteDirection` | it keeps its direction |
| `TRACKMODE GlobalFrame` | it keeps its direction and its upright |
| `TRACKMODE TargetTo name` | the second object is behind the target |
| `TRACKMODE TargetFrom name` | the camera is between the second object and the target |
| `TRACKMODE Ground planet` | it stands on the ground |
| `GROUNDLOCATION lng lat h` | where: longitude and latitude in degrees, height in meters |
| `GROUNDDIRECTION φ θ` | where it looks: φ from the east over the north, so 0 is east, 90 north and 180 west, and θ above the horizon; without this line, at the target |
| `FOV 50` | field of view, in degrees |

A block `BEGIN_PRESET` ... `END_PRESET` inside the camera block holds the views that you have stored
(Chapter 6).

## The head-up display and the screens

`BEGIN_HUD` contains `TYPE Orbit`, `TYPE Surface` or `TYPE Docking`. The first may have a line `REF`
with the reference body, or `REF AUTO`. The last one has `NAV` with the number of a radio, `VIS`, or
`REF` with a ship and the number of its port.

`BEGIN_MFD` is followed by `Left`, `Right`, or a number from 3 to 12 for ships with more screens.
The first line inside is the type:

| Type | Further lines |
|---|---|
| `Orbit` | `REF body`; `TARGET object`; `PROJ Ship`, `Target` or `Frame`; `FRAME Ecliptic` or `Equator`; `ALT` for heights instead of radii |
| `Surface` | `SPDMODE` 1 ground speed, 2 airspeed, 3 indicated airspeed, 4 orbital speed |
| `Map` | `REF body`, `TARGET object`, `ZOOM`, `POS`, `DISP` (a sum of switches; leave it to the program) |
| `HSI` | `NAV a b`, the radios of the two dials; `OBS a b`, their courses |
| `Launch` | `NAV n`; this is the VOR/VTOL display |
| `Docking` | `NAV n`, `VIS`, or `TARGET ship port` |
| `OAlign` | `REF body`, and `TARGET object` or `TGTELS inclination node` |
| `OSync` | `TARGET object`; `MODE` such as `Intersect 1` or `Sh periapsis`; `LISTLEN` lines in the list |
| `Transfer` | `REF body`, `SOURCE object`, `TARGET object`; `SIMORBIT longitude dv SHOW`, the planned burn: its place in radians and its strength in m/s, with `SHOW` if it is on the screen; new here is `NUMERIC n`, the numerical path, whose steps are `n` times doubled |
| `COM/NAV` | none |
| `User` | `MODE name`, for a display from an extension |

Chapters 14 to 20 explain what these settings do.

`BEGIN_PANEL`, `END_PANEL` without anything between them mean the 2D panel, and `BEGIN_VC`, `END_VC`
the virtual cockpit.

## The ships

Each ship starts with its name, a colon and its class, and ends with `END`. The name is yours to
choose. It must be unique, and it should have no spaces, because they cause trouble when the ship is
docked. The class must be the name of a file in `Config/Vessels`. If the name is also the class, as
with `Mir`, the second part may be missing.

The first line says where the ship is in principle: `STATUS Landed` or `STATUS Orbiting`, and the
body. All others depend on it.

### On the ground

| Line | Meaning |
|---|---|
| `STATUS Landed Moon` | stands on this body |
| `BASE Brighton Beach:4` | base and number of the pad, counted from 1 |
| `POS -33.4375 41.1184` | or any place: longitude, latitude; west and south are negative |
| `HEADING 70` | where the nose points: 0 north, 90 east, 180 south, 270 west |

With `BASE` you need no `POS`. If you give both, the ship stands at the position, and the base is
only noted.

### In space

There are two ways to say where a ship is. **Position and speed:**

| Line | Meaning |
|---|---|
| `STATUS Orbiting Earth` | flies, and is measured from this body |
| `RPOS x y z` | position, in meters from the center of the body |
| `RVEL x y z` | speed in three directions, in meters per second |

![The axes in which position and speed are written.](../images/appb-frame.svg)

The axes belong to the orbit of the Earth, the ecliptic, and not to the equator. This makes the
numbers hard to invent. Let the program write them: fly there and save. "Flying" in this sense
includes low flight in air. A ship that has not landed is always *Orbiting*, even if it is an
aircraft over Florida.

**An orbit** is easier to write by hand:

```text
ELEMENTS a e i Ω ϖ L t
```

| Value | Meaning |
|---|---|
| a | half the length of the orbit, in meters; for a circle, its radius from the center of the body |
| e | how long and narrow it is; 0 is a circle |
| i | tilt against the ecliptic, in degrees |
| Ω | direction of the ascending node, in degrees |
| ϖ | direction of the lowest point, in degrees, counted from the same zero |
| L | where the ship is along the orbit, in degrees |
| t | the date for which all this holds, as MJD |

Volume 1, Chapter 7 explains the six numbers with pictures. To put a satellite 500 kilometers above
the Earth, add its mean radius: a is 6,871,010 and e is 0.

### Attitude and rotation

| Line | Meaning |
|---|---|
| `AROT x y z` | how the ship is turned, three angles in degrees; for a ship on the ground the program writes it to keep how it stands |
| `VROT x y z` | how fast it is turning, in degrees per second |
| `ALT h` | for landed ships: height of their center above the ground, in meters |

Do not use `ALT` and `VROT` for the same ship. The second one read replaces the first.

### Fuel, engines and controls

| Line | Meaning |
|---|---|
| `FUEL 1.0` | all tanks, from 0 (empty) to 1 (full) |
| `PRPLEVEL 0:0.553 1:0.898` | each tank by its number; in the Delta-glider 0 is the main tank and 1 is the thrusters' |
| `THLEVEL 0:1.0 1:1.0` | how far each engine is open |
| `RCSMODE 0` | thrusters: 0 off, 1 turning, 2 moving; missing means turning |
| `AFCMODE 7` | control surfaces: 0 off, 7 all, or the sum of 1 elevator, 2 rudder, 4 ailerons |
| `TRIM 0.27` | trim, from -1 to 1 |
| `NAVMODE 3` | new: the autopilots that are on: 1 stops turning, 2 level, 3 prograde, 4 retrograde, 5 normal, 6 antinormal, 7 holds the altitude |
| `HOLDALT 1500` | new: the altitude for number 7, in meters |

### Docking and radio

| Line | Meaning |
|---|---|
| `DOCKINFO 1:0,GL-02` | my port 1 is connected to port 0 of GL-02 |
| `ATTACHED 0:0,STS-101` | I hang on this ship, as a payload |
| `NAVFREQ 586 466` | channels of the radio receivers |
| `XPDR 466` | channel of the ship's own beacon |
| `IDS 0:588 10 1:586 10` | for stations: port, channel, and range of the docking beacon in kilometers |

A channel is a number of steps of 0.05 megahertz above 108.00. Channel 466 is 108.00 + 23.30 =
131.30 megahertz.

Two docked ships need a `DOCKINFO` line **each**, and only one of them needs a place. In *Docked at
ISS* it looks like this, shortened:

```text
ISS:ProjectAlpha_ISS
  STATUS Orbiting Earth
  ELEMENTS 6734919 0.0009 74.513 169.034 328.305 122.0 51544.5
  DOCKINFO 1:0,GL-02
END
GL-02:DeltaGlider
  STATUS Orbiting Earth
  DOCKINFO 0:1,ISS
  FUEL 1.000
  GEAR 0 0.0
  NOSECONE 1 1.0
END
```

The ports are numbered from 0. Note the nose cone of the Delta-glider: it is open, because the
docking port is behind it.

### Lines of one class

Everything else belongs to a class of ships. The most common ones:

| Line | Ship | Meaning |
|---|---|---|
| `GEAR 1 1.0` | Delta-glider, Shuttle-A | landing gear: 0 up, 1 down |
| `NOSECONE 1 1.0` | Delta-glider | nose cone: 0 closed, 1 open |
| `AIRLOCK 0 0.0` | Delta-glider, Shuttle-A | outer door |
| `PSNGR 2 3 4` | Delta-glider | which passengers sit in the cabin, by the number of their seat |
| `SKIN BLUE` | Delta-glider | another paint; has no effect here |
| `INSTRLIGHT 1 0 0.50` | Delta-glider | the labels in the virtual cockpit: 1 for lit, their color (0 green, 1 yellow, 2 blue), and how bright they are |
| `AAP 1:5000 0:250 0:1.57` | Delta-glider | the autopilot for the air: altitude in meters, speed in meters per second and heading in radians, each behind a 1 if it is on and a 0 if it is off |
| `FLOODLIGHT 2 0.70` | Delta-glider | the lamp above the pilot: 0 off, 1 white, 2 red, and how bright it is |
| `PODANGLE 1.5708 1.5708` | Shuttle-A | the angles of the two engine pods in radians: 0 brakes, 1.5708 lifts, 3.1416 pushes |
| `DOCKSTATE 1 1.0` | Shuttle-A | cover of the docking port |
| `PAYLOAD MASS 120000.0 1` | Shuttle-A | the mass of the cargo, which the program computes itself, and 1 if the clamps are armed |
| `LIGHTS 1 0 1 0` | Delta-glider | the position lights, the red flashes, the strobes and the lamps of the docking port: 1 on, 0 off |
| `LANDDOCKLIGHT 2` | Delta-glider | the search light: 1 for docking, 2 for landing |
| `PARACHUTE 0` | a container | 0 both in the bag, 1 the small one, 2 the large one, 3 on the ground |
| `CONFIGURATION 0` | Atlantis | how far the flight is: 0 on the pad, 1 with boosters, 2 with its tank, 3 in space, 4 back in the air. The tank and the boosters need no lines of their own |
| `MET 60.0 -1 -1 -1` | Atlantis | seconds since liftoff, and when the main engines stopped and the last burn began and ended; -1 for what has not happened |
| `ASCENTAP 1 1 1 350000 1.5708 -1.40618 0.49915` | Atlantis | the ascent autopilot: whether it flies, whether the clock runs, whether it makes the orbit round, the altitude in meters, the azimuth, and the longitude and the latitude of the pad, all in radians |
| `CARGODOOR`, `RADIATOR`, `RADLATCH`, `KUBAND`, `SPEEDBRAKE` | Atlantis | doors of the bay, radiators and their latches, antenna, air brake |
| `ARM_STATUS 0.5 0 0 0.5 0.5 0.5` | Atlantis | the six joints of the arm, from the shoulder to the hand, each from 0 to 1; these are the numbers of the folded arm |
| `SAT_OFS_Z -5` | Atlantis | where the clamp in the bay is, in meters; also with `X` and `Y` |
| `CARGO_STATIC_MESH Carina_cradle` | Atlantis | a shape that stays in the bay |

The parts that move have two numbers. The first says where the part is, from 0 to 1, and the second
in newer files how it moves; older files have it the other way round, with the state as a whole
number and then the position. If you keep both at 0 or both at 1, you are right in both cases.

## Recipes

**A ship on another pad.** Change the number behind the colon. Look first whether the pad is taken
by another ship, or you start with a collision.

**A ship at another base.** Change the body in `STATUS` and the name in `BASE`. The names of the
bases are in Chapter 27.

**The same place, another day.** Change the date. Ships with `RPOS` and `RVEL` stay where they are
relative to their body. Ships with `ELEMENTS` are calculated for the new date, so they are at
another place on their orbit. Save and look, before you build on it.

**Empty tanks for an exercise.** `FUEL 0.1`.

**One more ship.** Copy a whole ship from its name to `END`, and change the name and the pad.

## When it does not work

- *The scenario is not in the list.* The file name must end in `.scn`. Some editors add `.txt`
  behind it without telling you.
- *The flight does not begin, and the message says "nobody says where the ship `GL-01` is".* The
  name of the base is misspelled, or `STATUS` comes after `BASE`, or the body is the wrong one.
- *A block is ignored.* Its name is misspelled. The original also ignores a block whose `BEGIN_`
  does not stand at the beginning of the line.
- *The ship hangs in the air or sits in the ground.* Remove its `ALT` line.
- *A docked ship flies next to the station.* One of the two `DOCKINFO` lines is missing, or the
  ports are exchanged.
