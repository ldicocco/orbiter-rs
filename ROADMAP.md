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
| Ubuntu 26.04 (ARM, virtual machine, 2 cores) | all tests pass, and the outputs of Volume 1's examples are the same as on macOS | runs, slowly (Wayland, software rendering, about 4 frames per second) | 2026-12-28 |
| Linux (x86-64) | not tried | not tried | |
| Windows 11 (x86-64) | not tried | not tried | |

`tools/test_on.sh user@host --window` repeats the test on another machine over SSH.

Not planned: a browser version, phones, virtual reality, compatibility with add-ons that are
Windows DLLs.

## Now

Frames and time are done (Volume 1, Chapters 1 to 3). Next: how the port is compared with the original
(Chapter 4), then two bodies, orbital elements and integrators (Part II).
