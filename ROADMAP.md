# Roadmap

Five milestones. Each one ends with a program that does something useful, and with the chapters
that explain it.

| | Milestone | You can | Book |
|---|---|---|---|
| M1 | Ephemerides | compute the positions of planets, moons and ships from Orbiter's files, in a terminal or in your own Rust program | Volume 1, Parts I to III |
| M2 | Orrery | fly a camera through the solar system at any date and any time warp | Volume 1 |
| M3 | First flight | fly a ShuttlePB and a Delta-glider in space with HUD and MFDs, meet the ISS and dock, go to the Moon | Volume 2 |
| M4 | Air and ground | launch from a runway, reach orbit, come back and land, over real terrain | Volume 3 |
| M5 | Version 1.0 | use cockpits, the launchpad, recordings, sound, plugins and Lua scripts | Volume 4 |

M1 to M4 are reached.

The user manual describes the whole program from the beginning and marks what works.

## Platforms

| | M1 | M2 | M3 | M4 | M5 |
|---|---|---|---|---|---|
| macOS (Apple silicon) | developed and tested here | ✓ | ✓ | ✓ | signed app |
| Linux (x86-64 and ARM) | physics and world tested | window builds | window tested | ✓ | package |
| Windows 11 (x86-64) | physics and world tested | window builds | window builds | window builds | window tested, installer |

"Tested" means that the automatic tests run on this system. Bevy, wgpu and all other libraries
support the three systems, so the work is testing, controllers, packaging and signing, not
porting.

### What has been tried so far

| System | Physics and world | Window | Date |
|---|---|---|---|
| macOS (Apple silicon) | all tests pass | runs | 2026-12-29 |
| Ubuntu 26.04 (ARM, virtual machine, 2 cores) | all tests pass, also those with the original's files; 118 examples print the same as on macOS, except for last digits that depend on the system's sines (15 examples say so in their first lines). The other 16 need the maps of an installed Orbiter, which this machine does not have | runs, slowly (Wayland, software rendering) | 2026-12-29 |
| Linux (x86-64, GitHub's machines) | all tests pass, also those with the original's files; figures and generated chapters are the same as on macOS | builds | 2026-12-28 |
| Windows (x86-64, GitHub's machines) | all tests pass that need no files of the original | tests pass, and it builds; nobody has looked at it yet | 2026-12-29 |

`tools/test_on.sh user@host --window` repeats the test on another machine over SSH.

Not planned: a browser version, phones, virtual reality, compatibility with add-ons that are
Windows DLLs.

## Now

**M4 is reached, and Volumes 1 to 3 are complete.** The ShuttlePB and the Delta-glider fly in space
and in air. They take off from runways, stand on their wheels, collide, and land again. The ground
has mountains, coasts and the lights of cities if the maps of an installed Orbiter are there, and
the bases have their buildings, lamps and radio beacons. The sky, the clouds, the shadows, the exhaust
and the glow of a reentry are computed. All standard modes of the multifunction displays work:
Surface, HSI, Map and VOR/VTOL are new.

Programs without a window fly whole missions, and their results are checked at every change: from a
runway in Florida to a pad on the Moon (Volume 3, Chapter 17), and the missions of the User Manual
from the runway into orbit, down to the Moon and home, and from a station to the runway (Chapters 21,
24 and 25 there).

What we know that is still missing from M4:

- Nobody has looked at the window on Windows yet. It builds, and its tests pass.
- Joysticks, and saving from the program, move to M5.
- There is no wind, no damage and no heating of the ship, and flames do not light the ground.
- There is no recorded flight of the original with which a whole landing could be compared; the
  comparisons are those of single formulas and forces (`golden/`).

Next is M5, version 1.0, with Volume 4: cockpits with switches, the launchpad, saving, recordings, sound,
plugins and scripts, and the other ships.
