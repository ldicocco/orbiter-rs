# Outline of the User Manual

The scope of every chapter. The texts are in `src/`; this page is for seeing the manual as a whole, and for deciding where something
belongs.

**The reader can afterward** install and start the program, find a way through its windows, fly each kind of ship by hand and with
autopilots, read every instrument, and fly from a runway to a station, to the Moon and home.

**The reader needs** no mathematics, no programming and no experience as a pilot. Physics is explained where a maneuver depends on it, in a
sentence or two, with a reference to the volume that derives it.

**The program can do** the part in space today, up to milestone M3: two ships with their engines, autopilots and instruments, docking, and the way to the Moon. Every chapter opens with a **Status** note, which names the milestone (`ROADMAP.md`) and says what works. When
a milestone is reached, its chapters are read again next to the running program, drawings of windows are replaced by screenshots, and the
note is changed.

## Part I · Getting Started

| Chapter | The reader learns | Program | Original |
|---|---|---|---|
| Before You Fly | what this is, how to read it, keys and numbers | – | – |
| 1 What Orbiter-rs Is | space flight without rails, true distances, what comes when | all | – |
| 2 Installing | building from source on macOS, Linux and Windows; the original's files | today; packages in M5 | – |
| 3 Your First Minutes | a tour of the solar system today; ten keys and a first flight later | today | Quickstart |

## Part II · The Program

| Chapter | The reader learns | Program | Original |
|---|---|---|---|
| 4 The Launchpad and Scenarios | choosing, saving and continuing a situation; the settings that matter | in part today; M5 | Launchpad |
| 5 Time and Time Warp | the clock, how much warp for what, what the computer does in the meantime | today; the dialog in M5 | `TimeData`, time dialog |
| 6 Cameras and Views | cockpit, tracking and ground cameras; field of view; presets | today; the dialog and the presets in M5 | `Camera`, camera dialog |
| 7 The Cockpit | glass cockpit, 2D panels, virtual cockpit; looking and leaning | in part today; M5 | `Panel`, `VCockpit` |
| 8 Menus, Dialogs and Recordings | info boxes, menu bar, visual helpers, flight recorder, extensions | M5 | `MenuInfoBar`, dialogs, `FlightRecorder` |

## Part III · Flying

| Chapter | The reader learns | Program | Original |
|---|---|---|---|
| 9 Engines and Thrusters | three groups of engines, the throttle, turning and moving, delta-v | today | `Vessel` |
| 10 The Keyboard and the Joystick | how the keys are arranged, keyboards without a keypad, own keys, setting up a stick | today; the joystick in M5 | `Keymap`, `DInput` |
| 11 Autopilots | four directions of an orbit, kill rotation, level, hold altitude | today | `Vessel` |
| 12 Flying in Air | lift, stall, speed and height, control surfaces, take-off, approach lights | M4 | `Vessel`, Delta-glider |

## Part IV · Instruments

| Chapter | The reader learns | Program | Original |
|---|---|---|---|
| 13 The Head-Up Display | the three modes and their symbols | today; air and bases in M4 | `Hud` |
| 14 Multifunction Displays | operating the screens, list of modes, choosing a target | today | `Mfd` |
| 15 The Orbit MFD | the shape of an orbit, and every number of it | today | `MfdOrbit` |
| 16 The Surface, HSI and Map MFDs | flying near the ground, finding a base and its runway | M4 | `MfdSurface`, `MfdHsi`, `MfdMap` |
| 17 The Docking and VOR/VTOL MFDs | the last hundred meters to a port or a pad | Docking today; VOR/VTOL in M4 | `MfdDocking`, `MfdLanding` |
| 18 The Align Planes and Sync Orbit MFDs | meeting another ship: the same plane, the same time | today | `MfdAlign`, `MfdSync` |
| 19 The Transfer MFD | leaving for the Moon | today | `MfdTransfer` |
| 20 The COM/NAV MFD and Radio Navigation | beacons, receivers, frequencies | today; the beacons of bases in M4 | `MfdComms`, `Nav` |

## Part V · Missions

| Chapter | The reader flies | Program | Original |
|---|---|---|---|
| 21 From the Runway to Orbit | take-off in Florida, climb, a stable orbit | M4 | checklist mission 1 |
| 22 Changing Your Orbit | higher, lower, rounder, tilted | today | – |
| 23 Rendezvous and Docking | to the space station | today | checklist missions 1 and 2 |
| 24 To the Moon and Back | transfer, capture, landing at Brighton Beach, return | today; the landing in M4 | – |
| 25 Coming Home | deorbit, reentry, approach, landing | M4 | checklist mission 3 |

## Part VI · Ships and Places

| Chapter | The reader finds | Program | Original |
|---|---|---|---|
| 26 The Fleet | each ship with its data, cockpit and peculiarities | two ships today; the others in M5 | `Src/Vessel` |
| 27 Bases and Stations | places with their pads, runways and frequencies | stations today; bases in M4 | `Config` |

## Appendices

| Appendix | Contents | State |
|---|---|---|
| A All Keys | every key with its name for `keymap.cfg`, ships' keys, notes for a Mac, two keyboards to print | complete |
| B Scenario Files | every block and line, an example explained, recipes | complete |
| C Configuration Files | settings, files of ships and bases, command line | complete for the original; the command line of today; the other columns for orbiter-rs are a plan |
| D Troubleshooting | today's problems for each system; problems in flight | grows with every report |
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
