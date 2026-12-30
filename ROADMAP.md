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

All five are reached. Version 1.0.0 is from 31 December 2026, with
[packages](https://github.com/ldicocco/orbiter-rs/releases) for macOS, Windows and Linux.

## Platforms

| | M1 | M2 | M3 | M4 | M5 |
|---|---|---|---|---|---|
| macOS (Apple silicon) | developed and tested here | ✓ | ✓ | ✓ | app, signed without a name |
| Linux (x86-64 and ARM) | physics and world tested | window builds | window tested | ✓ | `.deb` and archive |
| Windows 11 (x86-64) | physics and world tested | window builds | window builds | window builds | window tested by machines, installer |

"Tested" means that the automatic tests run on this system. Bevy, wgpu and all other libraries
support the three systems, so the work is testing, controllers, packaging and signing, not
porting.

### What has been tried so far

| System | Physics and world | Window | Date |
|---|---|---|---|
| macOS (Apple silicon) | all tests pass, and all 199 examples | runs | 2026-12-30 |
| Ubuntu 26.04 (ARM, virtual machine, 2 cores) | all tests pass, also those with the original's files; 178 examples print the same as on macOS, except for last digits that depend on the system's sines (25 examples say so in their first lines). The other 21 need the maps of an installed Orbiter or NASA's files, which this machine does not have | tests pass, and it runs, slowly (Wayland, software rendering) | 2026-12-30 |
| Linux (x86-64, GitHub's machines) | all tests pass, also those with the original's files; the same 178 examples print the same as on macOS, and figures and generated chapters are the same, too | tests pass, and it draws pictures (software rendering) | 2026-12-31 |
| Windows (x86-64, GitHub's machines) | all tests pass that need no files of the original, and so do the 78 examples without them | tests pass, and it draws pictures (software rendering); no person has flown it yet | 2026-12-31 |

`tools/test_on.sh user@host --window` repeats the test on another machine over SSH.

Not planned: a browser version, phones, virtual reality, compatibility with add-ons that are
Windows DLLs.

## Now

**M5 is reached, and all four volumes are complete.** The simulator has a launchpad and settings, the
cockpits of the Delta-glider, the Shuttle-A and Atlantis, dialogs, an editor for scenarios, recordings,
videos, sound and joysticks. Of the 152 scenarios of the original, 147 have only ships that are complete
here. New ships are text files, plugins or scripts in Lua, and the planets can follow NASA's own
ephemerides.

Programs without a window fly whole missions, and their results are checked at every change: the launch
of Atlantis to the station, from a runway in Florida to a pad on the Moon, and home again. A coasting
ship, compared with one that the original has recorded, is 1.3 kilometers away from it at the Moon,
after 73 hours (Volume 4, Chapter 16).

## What is missing

What we know, in no order. Each point is a project of the right size for somebody who wants to join
([CONTRIBUTING.md](CONTRIBUTING.md)):

- **People.** Nobody has flown the program on Windows, only machines have. Nobody has listened to its
  sounds with a critical ear, or used it with a real joystick. The missions of the manual have been
  flown by programs, and not yet by hand from the beginning to the end.
- **The Dragonfly** has no panels, fuel cells and air supply.
- **Heat** in the hull and in the cabin, and damage by it. Flames that light the ground.
- **Wind and weather.**
- **Scripts that draw**, and instruments that are scripts. 153 functions of the original's interface for
  Lua are missing, most of them for this reason (Volume 4, Appendix B).
- **TransX**, the original's instrument for planning flights to other planets.
- **More windows**: displays and tools on a second screen.
- **Signatures with a name** for macOS and Windows. They need accounts that cost money.
- **A comparison of speed** with the original.

After that, the original itself is the list: it is alive, and Volume 4, Chapter 15 says how to follow
it.
