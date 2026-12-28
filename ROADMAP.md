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

**M1 is the point at which the repository is meant to become public**: the ephemerides are
tested against the original and usable as a library, and the first three parts of the book can
be read.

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
| macOS (Apple silicon) | all tests pass | runs | 2026-12-28 |
| Ubuntu 26.04 (ARM, virtual machine, 2 cores) | all tests pass; outputs, figures and generated chapters are the same as on macOS, except for the last digits of sines in three examples | runs, slowly (Wayland, software rendering, about 4 frames per second) | 2026-12-28 |
| Linux (x86-64, GitHub's machines) | all tests pass, also those with the original's files; figures and generated chapters are the same as on macOS | builds | 2026-12-28 |
| Windows 11 (x86-64) | not tried | not tried | |

`tools/test_on.sh user@host --window` repeats the test on another machine over SSH.

Not planned: a browser version, phones, virtual reality, compatibility with add-ons that are
Windows DLLs.

## Now

**M1 is written.** Volume 1, Chapters 1 to 15 explain how orbits, integrators, the original's files,
the planets, their moons, their rotation and their gravity are computed, and `orbiter-core` does it.
Its example `positions` prints the state of the solar system and of a scenario's ships. Before the
repository becomes public, the automatic tests have to pass on Windows too, and the community around
the original should hear about it first.

Next is M2, the orrery: the bodies become entities (Chapter 16), and at the end a camera flies among
them (Chapter 23).
