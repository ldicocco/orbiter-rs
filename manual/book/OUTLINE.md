# Outline of the User Manual

The scope of every chapter. The texts are in `src/`; this page is for seeing the manual as a whole, and for deciding where something
belongs.

**The reader can afterward** install and start the program, find a way through its windows, fly each kind of ship by hand and with
autopilots, read every instrument, and fly from a runway to a station, to the Moon and home.

**The reader needs** no mathematics, no programming and no experience as a pilot. Physics is explained where a maneuver depends on it, in a
sentence or two, with a reference to the volume that derives it.

**The program can do** everything that is described here: the manual is that of version 1.0. A chapter opens with a note only if a pilot has to know something first, for example what is simpler than in the original, or where the numbers and the pictures come from. When the program changes, the chapter about it is read again next to the running program.

## Part I · Getting Started

| Chapter | The reader learns | Original |
|---|---|---|
| Before You Fly | what this is, how to read it, keys and numbers | – |
| 1 What Orbiter-rs Is | space flight without rails, true distances, what is in the program | – |
| 2 Installing | packages, and building from source on macOS, Linux and Windows; the original's files | – |
| 3 Your First Minutes | a tour of the solar system, ten keys and a first flight | Quickstart |

## Part II · The Program

| Chapter | The reader learns | Original |
|---|---|---|
| 4 The Launchpad and Scenarios | choosing, saving and continuing a situation; the settings that matter | Launchpad |
| 5 Time and Time Warp | the clock, how much warp for what, what the computer does in the meantime | `TimeData`, time dialog |
| 6 Cameras and Views | cockpit, tracking and ground cameras; field of view; presets | `Camera`, camera dialog |
| 7 The Cockpit | glass cockpit, 2D panels, virtual cockpit; looking and leaning | `Panel`, `VCockpit` |
| 8 Menus, Dialogs and Recordings | info boxes, menu bar, visual helpers, flight recorder, extensions | `MenuInfoBar`, dialogs, `FlightRecorder` |

## Part III · Flying

| Chapter | The reader learns | Original |
|---|---|---|
| 9 Engines and Thrusters | three groups of engines, the throttle, turning and moving, delta-v | `Vessel` |
| 10 The Keyboard and the Joystick | how the keys are arranged, keyboards without a keypad, own keys, setting up a stick | `Keymap`, `DInput` |
| 11 Autopilots | four directions of an orbit, kill rotation, level, hold altitude | `Vessel` |
| 12 Flying in Air | lift, stall, speed and height, control surfaces, take-off, approach lights | `Vessel`, Delta-glider |

## Part IV · Instruments

| Chapter | The reader learns | Original |
|---|---|---|
| 13 The Head-Up Display | the three modes and their symbols | `Hud` |
| 14 Multifunction Displays | operating the screens, list of modes, choosing a target | `Mfd` |
| 15 The Orbit MFD | the shape of an orbit, and every number of it | `MfdOrbit` |
| 16 The Surface, HSI and Map MFDs | flying near the ground, finding a base and its runway | `MfdSurface`, `MfdHsi`, `MfdMap` |
| 17 The Docking and VOR/VTOL MFDs | the last hundred meters to a port or a pad | `MfdDocking`, `MfdLanding` |
| 18 The Align Planes and Sync Orbit MFDs | meeting another ship: the same plane, the same time | `MfdAlign`, `MfdSync` |
| 19 The Transfer MFD | leaving for the Moon | `MfdTransfer` |
| 20 The COM/NAV MFD and Radio Navigation | beacons, receivers, frequencies | `MfdComms`, `Nav` |

## Part V · Missions

| Chapter | The reader flies | Original |
|---|---|---|
| 21 From the Runway to Orbit | take-off in Florida, climb, a stable orbit | checklist mission 1 |
| 22 Changing Your Orbit | higher, lower, rounder, tilted | – |
| 23 Rendezvous and Docking | to the space station | checklist missions 1 and 2 |
| 24 To the Moon and Back | transfer, capture, landing at Brighton Beach, return | – |
| 25 Coming Home | deorbit, reentry, approach, landing | checklist mission 3 |

## Part VI · Ships and Places

| Chapter | The reader finds | Original |
|---|---|---|
| 26 The Fleet | each ship with its data, cockpit and peculiarities | `Src/Vessel` |
| 27 Bases and Stations | places with their pads, runways and frequencies | `Config` |

## Appendices

| Appendix | Contents | State |
|---|---|---|
| A All Keys | every key with its name for `keymap.cfg`, ships' keys, notes for a Mac, two keyboards to print | complete |
| B Scenario Files | every block and line, an example explained, recipes | complete |
| C Configuration Files | settings, files of ships and bases, command line | complete |
| D Troubleshooting | problems for each system; problems in flight | grows with every report |
| E A Pilot's Glossary | words and abbreviations | complete |
| F Coming from Orbiter | what is the same, what is different, what is missing | grows with the program |
| G Sources and Credits | the people and sources behind the manual | complete |

## Where things belong

- **A key** is explained in the chapter where it is used, and listed in Appendix A. If the two differ, the code of the original decides.
- **A file format** is in Appendices B and C from the user's side. Volume 1, Appendix F has the programmer's side.
- **A maneuver** is explained once, in Part V. The chapters about instruments show what to read, not what to fly.
- **Derivations and formulas** are in the volumes. If a paragraph here needs an equation to be understood, it is in the wrong book.
- **A drawing** of a window says that it is a drawing. Only pictures from the running program are called screenshots.

Not here: writing ships and extensions (Volume 4, Chapters 10 and 11), building the books (`CONTRIBUTING.md`), the port itself
(`PORTING.md`).
