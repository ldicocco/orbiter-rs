# Outline of Volume 4 · The Program

The scope of every chapter. The texts are in `src/`; this page is for seeing the volume as a whole,
and for deciding where something belongs.

**The reader can afterward** build a complex ship out of small systems, describe an instrument
panel as data, write a plugin or a script for the simulator, read a SPICE kernel, measure where the
time of a frame goes, and publish a program for macOS, Linux and Windows.

**The program can afterward** do what a user of Orbiter expects from it: choose a flight on the
Launchpad, sit in the cockpits of the Delta-glider, the Shuttle-A and Atlantis, record and replay
flights, be heard, and be extended by people who have not read its source. This is milestone M5,
version 1.0 (`ROADMAP.md`), and it is reached.

| Chapter | Physics | Program | Original |
|---|---|---|---|
| 1 The Delta-glider | ramjets, dynamic pressure, failure rates | a ship as components and systems | `DeltaGlider` |
| 2 Panels | – | texture coordinates, panels as data | `Panel2D`, `DeltaGlider` |
| 3 The Virtual Cockpit | a display at infinity | picking with rays, two scales in one picture | `VCockpit`, `Camera` |
| 4 The Shuttle-A | thrust to weight, moving center of mass, parachutes, an attitude ball | engines on moving parts, cargo as entities, a second panel | `ShuttleA` |
| 5 The Space Shuttle Atlantis | mass budget, thrust through the center of mass, ascent, inverse kinematics by search | stages, ascent autopilot, a third cockpit, a robot arm, a recorded flight as a test | `Atlantis`, `MMU` |
| 6 The Launchpad | dead zone of a stick | states, settings, finding the data, saving, joysticks | `Launchpad`, `Config`, `cmdline` |
| 7 Dialogs and Tools | what a new date means for an orbit, orbits without a semi-major axis | commands as messages, `egui`, an editor | `DlgMgr`, `ScnEditor` |
| 8 Recording a Flight | Hermite interpolation, slerp | sampling by change, reading old flights, pictures and videos | `FlightRecorder` |
| 9 Sound | loudness, air, sound that is late, Mach cone | a plugin that only listens, sounds without files | `XRSound` |
| 10 Vessels as Plugins | turning stations, Coriolis, sunlight that pushes | the ways to extend a Rust program, ships as files | `ModuleAPI`, `VesselAPI` |
| 11 Scripting with Lua | damped control | coroutines, a safe interface | `LuaScript`, `ScriptVessel` |
| 12 Ephemerides from SPICE | integrated ephemerides, how exact the theories are | Chebyshev series, binary files | `SPICE` |
| 13 Performance | cost of a force | frame times, profiles and traces, one thread or many | `Rigidbody`, `PinesGrav` |
| 14 macOS, Linux and Windows | why a sine is not the same everywhere | paths, packages, signatures, tests on real systems | – |
| 15 Keeping Up with Orbiter | the speed of a point on a curve | the pin, the oracle, reports upstream | all |
| 16 The Verdict | how an error grows on the way to the Moon | coasts of recorded flights as a test, what worked, in numbers | all |

The appendices are complete: A maps the C++ interface to components and systems, B lists the Lua
interface, C has the command line, the settings and the folders, and D answers the exercises.

**Order.** Chapter 12 needs only Volume 1, and Chapter 14 can be read any time. Chapters 1 to 3 belong
together, and so do 6 and 7. Chapter 10 comes after three ships, because an interface that was made
for one ship fits one ship.

## Not here

How ships move, dock and carry loads (Volume 2), wings, landing gear and terrain (Volume 3), flying
the ships as a pilot (User Manual). The Dragonfly flies without its inner systems. TransX, the
instrument for planning interplanetary flights, is MIT licensed and could follow after 1.0. The C++ graphics client is never consulted
(`PORTING.md`).
