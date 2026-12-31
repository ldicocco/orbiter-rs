# Appendix C · HUD and MFD Modes

An overview for the programmer: which modes there are, what each one computes, and where the
original does it. How to read and use the instruments is in the User Manual, Chapters 13 to 20. All
files are in `Src/Orbiter` of the original.

## Head-up display

The modes have the numbers 0 to 3. `H` goes from one to the next, `Ctrl`+`H` switches the display
off and on.

| Mode | Number | Reference | Marks | Class |
|---|---|---|---|---|
| none | 0 | | | |
| orbit | 1 | a body (`REF`), chosen automatically or by the pilot | ladder of the angle to the orbital plane, ribbon with the angle from prograde, prograde and retrograde marks, an arrow to prograde when it is out of sight; boxes `OS` (orbital speed) and `RAD` | `HUD_Orbit` |
| surface | 2 | the planet below | horizon ladder, heading tape, mark of the velocity over the ground; boxes `ALT` (with `R` when measured from the terrain) and `TAS`, or `GS` when the air pressure is below 1 mPa; an arrow to a base that the pilot has chosen | `HUD_Surface` |
| docking | 3 | a navigation receiver tuned to an XPDR or IDS transmitter, or a ship chosen by name | orbit ladder, square around the target with the distance, mark of the velocity relative to it, up to ten gates in front of the port | `HUD_Docking` |

Every class has two drawing functions, `Display` for lines and `UpdateMesh` for textured triangles.
The state of the HUD in a scenario is the block `BEGIN_HUD` with the lines `TYPE` and, by mode,
`REF`, `NAV` and others.

## Multifunction displays

There may be up to twelve displays at the same time, two of them on the standard screen. A display
has one mode. Each mode has a key that selects it after `SEL`, always together with the left or the
right Shift key for the left or right display.

| Mode | Number | Key | Computes | File |
|---|---|---|---|---|
| Orbit | 1 | `O` | elements of the ship and of a target, projection into one of three planes, share of the reference in the total gravity | `MfdOrbit.cpp` |
| Surface | 2 | `S` | attitude to the horizon, altitude, speeds, accelerations, angle of attack, data of the air, position and its rate | `MfdSurface.cpp` |
| Map | 3 | `M` | ground tracks of ship and target, bases, day and night, horizon of the ship | `MfdMap.cpp`, `VectorMap.cpp` |
| HSI | 4 | `H` | two course indicators for VOR and ILS transmitters | `MfdHsi.cpp` |
| VOR/VTOL | 5 | `L` | direction and distance of a transmitter below, sideways speed, cone for a vertical landing | `MfdLanding.cpp` |
| Docking | 6 | `D` | the six errors between two ports, distance, closing speed | `MfdDocking.cpp` |
| Align Planes | 7 | `A` | relative inclination and its rate, time to the node, duration of the burn | `MfdAlign.cpp` |
| Sync Orbit | 8 | `Y` | times at a common point for the next five revolutions | `MfdSync.cpp` |
| Transfer | 9 | `X` | an orbit for a planned burn, meeting with the target, integrated path | `MfdTransfer.cpp` |
| COM/NAV | 10 | `C` | frequencies of the receivers and of the transponder | `MfdComms.cpp` |
| of a module | from 64 | its own | whatever the module draws | `MfdUser.cpp`, `MFDAPI.cpp` |

## Buttons

A display has twelve buttons in two columns, with labels of up to three letters. These are the
labels and, in the same order, the keys.

| Mode | Buttons | Keys with Shift |
|---|---|---|
| Orbit | `REF AR TGT NT MOD FRM PRJ DST HUD` | `R A T N M F P D H` |
| Surface | `IAS TAS GS OS HUD` | `I T G O H` |
| Map | `REF TGT ZM- ZM+ TRK DSP UP DN < >` | `R T X Z K D - = [ ]` |
| HSI | `L/R NAV OB- OB+` | `F N [ ]` |
| VOR/VTOL | `NAV` | `N` |
| Docking | `DCK NAV VIS TGT SCL HUD` | `D N V T S H` |
| Align Planes | `REF AR TGT ELS MOD` | `R A T E M` |
| Sync Orbit | `TGT MOD LEN R- R+` | `T M N , .` |
| Transfer | `REF SRC TGT NT HTO NUM UPD STP EJ- EJ+ DV- DV+` | `R S T N X M U Z , . - =` |
| COM/NAV | `SL- SL+ < << > >> SC< SC>` | `, . [ - ] = Z X` |

Three more buttons belong to every display: `PWR` (`Esc`), `SEL` (`F1`) and `MNU` (the key left of
the 1). In the port the labels, keys and help texts of a mode are one table, and the menu page is
drawn from it. This table shows our Transfer mode. The original has two more buttons on a second
page, `ST-` and `ST+` with the keys `F` and `G`, which change the length of the steps. `ELS` of the
Align Planes mode and `LEN` of the Sync Orbit mode ask for numbers that the pilot types
(Chapter 10).

## When they are drawn

- `InstrumentUpdateInterval` in the configuration is 0.5 seconds of *simulated* time. The Surface
  and HSI modes take at most 0.25 seconds.
- No display is drawn more than ten times per second of *real* time, whatever the time warp.
- A key or button that changes something draws the display at once.
- In a pause no simulated time goes by, so only keys and buttons draw anything new. Chapter 10 has
  the picture for all of this.

## Drawing

A mode gets a `Sketchpad`, the drawing interface that the graphics client provides. These are the
operations that the modes in the table use:

| Operation | Used for |
|---|---|
| text, left, right or centered, in four fonts: one of fixed width, three proportional, of which one is vertical | everything |
| line, polyline, polygon | orbits, tapes, arrows |
| ellipse, rectangle, filled or not | circles of the planets, bars |
| pens solid and dashed, two brightnesses | target and helpers |
| copy of a rectangle from a picture | tapes of the Surface mode |

Our `Sketch` (Chapter 10) has only three kinds of marks: lines, filled areas and words. Circles and
dashed lines are made of lines, and a brightness is just another color.

The five colors come from `Config/MFD/Default.cfg`, in a bright and in a dim version. The numbers
there are written as blue, green, red. So `00FFFF` is yellow.

| Color | Bright | Used for |
|---|---|---|
| 0 | green | the ship, normal text |
| 1 | yellow | the target |
| 2 | near white | titles, the third orbit |
| 3 | red | warnings |
| 4 | blue | rarely |

## Numbers on the screen

`DistStr` and `FloatStr` in `Astro.cpp` write a number with four digits and a letter: `6.771M` is
6771 kilometers in meters. The letters are `k`, `M` and `G`, and for distances also `AU` and `pc`.
The type `Distance` in `orbiter-core` does the same, to the last digit, because pilots compare.

## Modes from outside

A module registers a mode with a name, a key and a function for its messages
(`oapiRegisterMFDMode`), and can switch a standard mode off (`oapiDisableMFDMode`). In our port a
mode is a type with the trait `Instrument` (Chapter 10), and the standard modes use it as well. How
a plugin adds one is a subject of Volume 4, Chapter 10:

| Task | Original | Port |
|---|---|---|
| state | subclass of `Instrument` or `MFD2` | a struct that implements `Instrument` |
| draw | `UpdateDraw`, `Update` | `draw`, which returns a `Sketch` |
| labels and help | `BtnLabel`, `BtnMenu` | `buttons`, a table of `Button` |
| keys and buttons | `KeyBuffered`, `ProcessButton` | `press`, and `choose` for a list |
| read from a scenario | `ReadParams` | `read` |
| save | `WriteParams` | `write` |
