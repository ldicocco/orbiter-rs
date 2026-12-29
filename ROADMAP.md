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

M1 and M2 are reached.

The user manual describes the whole program from the beginning and marks what works.

## Platforms

| | M1 | M2 | M3 | M4 | M5 |
|---|---|---|---|---|---|
| macOS (Apple silicon) | developed and tested here | ✓ | ✓ | ✓ | signed app |
| Linux (x86-64 and ARM) | physics and world tested | window builds | window tested | ✓ | package |
| Windows 11 (x86-64) | physics and world tested | window builds | window builds | window tested | installer |

"Tested" means that the automatic tests run on this system. Bevy, wgpu and all other libraries
support the three systems, so the work is testing, controllers, packaging and signing, not
porting.

### What has been tried so far

| System | Physics and world | Window | Date |
|---|---|---|---|
| macOS (Apple silicon) | all tests pass | runs | 2026-12-29 |
| Ubuntu 26.04 (ARM, virtual machine, 2 cores) | all tests pass, also those with the original's files; all 57 examples print the same as on macOS, except for last digits that depend on the system's sines (11 examples say so in their first lines) | runs, slowly (Wayland, software rendering) | 2026-12-29 |
| Linux (x86-64, GitHub's machines) | all tests pass, also those with the original's files; figures and generated chapters are the same as on macOS | builds | 2026-12-28 |
| Windows (x86-64, GitHub's machines) | all tests pass that need no files of the original | tests pass, and it builds; nobody has looked at it yet | 2026-12-29 |

`tools/test_on.sh user@host --window` repeats the test on another machine over SSH.

Not planned: a browser version, phones, virtual reality, compatibility with add-ons that are
Windows DLLs.

## Now

**M2 is reached, and Volume 1 is complete.** The simulator shows the solar system of the original's
files at any date, with time warp, light and shadow, stars, orbits, and a camera that goes
everywhere. It opens Orbiter's scenarios, moves their ships along their orbits, and can save them.
The shadow of the Moon on 12 August 2026 falls within 20 to 50 kilometers of the path that NASA has
published (Volume 1, Chapter 23).

Next is M3, the first flight. It begins with Volume 2: a ship gets an attitude, engines and tanks
(Chapters 1 to 4), then keys, autopilots and instruments. The automatic tests still have to run on
Windows.
