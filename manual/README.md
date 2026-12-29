# User Manual

For everybody who wants to fly: installing, the launchpad and scenarios, time, cameras, the cockpit, engines and autopilots, every
instrument, five missions from the runway to the Moon and back, and the ships and places. You need neither mathematics nor
programming.

The manual is ahead of the program. Each chapter begins with a **Status** note that says what works
today. At the moment, you can fly two ships: from a runway into orbit, to a station, to the Moon, and back
through the air to a landing; [Chapter 3](book/chapters/03-your-first-minutes.md) shows how to begin.

## Contents

<!-- toc:start -->
[Before You Fly](book/chapters/00-preface.md)


**Part I — Getting Started**

| | Chapter |
|---|---|
| 1 | [What Orbiter-rs Is](book/chapters/01-what-orbiter-rs-is.md) |
| 2 | [Installing](book/chapters/02-installing.md) |
| 3 | [Your First Minutes](book/chapters/03-your-first-minutes.md) |

**Part II — The Program**

| | Chapter |
|---|---|
| 4 | [The Launchpad and Scenarios](book/chapters/04-the-launchpad-and-scenarios.md) |
| 5 | [Time and Time Warp](book/chapters/05-time-and-time-warp.md) |
| 6 | [Cameras and Views](book/chapters/06-cameras-and-views.md) |
| 7 | [The Cockpit](book/chapters/07-the-cockpit.md) |
| 8 | [Menus, Dialogs and Recordings](book/chapters/08-menus-dialogs-and-recordings.md) |

**Part III — Flying**

| | Chapter |
|---|---|
| 9 | [Engines and Thrusters](book/chapters/09-engines-and-thrusters.md) |
| 10 | [The Keyboard and the Joystick](book/chapters/10-the-keyboard-and-the-joystick.md) |
| 11 | [Autopilots](book/chapters/11-autopilots.md) |
| 12 | [Flying in Air](book/chapters/12-flying-in-air.md) |

**Part IV — Instruments**

| | Chapter |
|---|---|
| 13 | [The Head-Up Display](book/chapters/13-the-head-up-display.md) |
| 14 | [Multifunction Displays](book/chapters/14-multifunction-displays.md) |
| 15 | [The Orbit MFD](book/chapters/15-the-orbit-mfd.md) |
| 16 | [The Surface, HSI and Map MFDs](book/chapters/16-the-surface-hsi-and-map-mfds.md) |
| 17 | [The Docking and VOR/VTOL MFDs](book/chapters/17-the-docking-and-vor-vtol-mfds.md) |
| 18 | [The Align Planes and Sync Orbit MFDs](book/chapters/18-the-align-planes-and-sync-orbit-mfds.md) |
| 19 | [The Transfer MFD](book/chapters/19-the-transfer-mfd.md) |
| 20 | [The COM/NAV MFD and Radio Navigation](book/chapters/20-the-com-nav-mfd-and-radio-navigation.md) |

**Part V — Missions**

| | Chapter |
|---|---|
| 21 | [From the Runway to Orbit](book/chapters/21-from-the-runway-to-orbit.md) |
| 22 | [Changing Your Orbit](book/chapters/22-changing-your-orbit.md) |
| 23 | [Rendezvous and Docking](book/chapters/23-rendezvous-and-docking.md) |
| 24 | [To the Moon and Back](book/chapters/24-to-the-moon-and-back.md) |
| 25 | [Coming Home](book/chapters/25-coming-home.md) |

**Part VI — Ships and Places**

| | Chapter |
|---|---|
| 26 | [The Fleet](book/chapters/26-the-fleet.md) |
| 27 | [Bases and Stations](book/chapters/27-bases-and-stations.md) |

**Appendices**

| | Chapter |
|---|---|
| A | [All Keys](book/chapters/app-a-all-keys.md) |
| B | [Scenario Files](book/chapters/app-b-scenario-files.md) |
| C | [Configuration Files](book/chapters/app-c-configuration-files.md) |
| D | [Troubleshooting](book/chapters/app-d-troubleshooting.md) |
| E | [A Pilot's Glossary](book/chapters/app-e-a-pilots-glossary.md) |
| F | [Coming from Orbiter](book/chapters/app-f-coming-from-orbiter.md) |
| G | [Sources and Credits](book/chapters/app-g-sources-and-credits.md) |
<!-- toc:end -->

## Where to begin

- **You want to see something now:** [Installing](book/chapters/02-installing.md), then
  [Your First Minutes](book/chapters/03-your-first-minutes.md).
- **You know Orbiter already:** [Coming from Orbiter](book/chapters/app-f-coming-from-orbiter.md) lists what is
  different.
- **You need a key:** [All Keys](book/chapters/app-a-all-keys.md) has two keyboards to print.
- **Something does not work:** [Troubleshooting](book/chapters/app-d-troubleshooting.md).

The PDF is in [`book/`](book/). The reasons behind all this, with formulas and code, are in the four volumes of *Falling
Around the World*, from [Volume 1](../volume-1/README.md) on.

## Building it

```sh
cargo run -p figures                            # draws the pictures
python3 tools/build_book.py all --volume manual
```
