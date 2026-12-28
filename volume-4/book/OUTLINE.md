# Outline of Volume 4 · The Program

The scope of every chapter. The sketches in `src/` have the details; this page is for seeing the
volume as a whole, and for deciding where something belongs.

**The reader can afterward** build a complex ship out of small systems, describe an instrument
panel as data, write a plugin or a script for the simulator, read a SPICE kernel, measure where the
time of a frame goes, and publish a program for macOS, Linux and Windows.

**The program can afterward** do what a user of Orbiter expects from it: choose a flight on the
Launchpad, sit in the cockpits of the Delta-glider, the Shuttle-A and Atlantis, record and replay
flights, be heard, and be extended by people who have not read its source. This is milestone M5,
version 1.0 (`ROADMAP.md`).

| Chapter | Physics | Program | Original |
|---|---|---|---|
| 1 The Delta-glider | ramjets, dynamic pressure, failure rates | a ship as components and systems | `DeltaGlider` |
| 2 Panels | – | texture coordinates, panels as data | `Panel2D`, `DeltaGlider` |
| 3 The Virtual Cockpit | a display at infinity | picking with rays, two scales in one picture | `VCockpit`, `Camera` |
| 4 The Shuttle-A | thrust to weight, moving center of mass, parachutes | cargo as entities | `ShuttleA` |
| 5 The Space Shuttle Atlantis | mass budget, thrust through the center of mass, ascent | stages, ascent autopilot | `Atlantis` |
| 6 The Launchpad | – | states, settings, finding the data | `Launchpad`, `Config`, `cmdline` |
| 7 Dialogs and Tools | what a new date means for an orbit | commands as messages, `egui` | `DlgMgr`, `ScnEditor` |
| 8 Recording a Flight | Hermite interpolation, slerp | sampling by change, reading old flights | `FlightRecorder` |
| 9 Sound | loudness, air, Mach cone | a plugin that only listens | `XRSound` |
| 10 Vessels as Plugins | turning stations, Coriolis | the ways to extend a Rust program | `ModuleAPI`, `VesselAPI` |
| 11 Scripting with Lua | damped control | coroutines, a safe interface | `LuaScript`, `ScriptVessel` |
| 12 Ephemerides from SPICE | integrated ephemerides | Chebyshev series, binary files | `SPICE` |
| 13 Performance | cost of a force | budgets, profiles, parallel systems | `Rigidbody`, `PinesGrav` |
| 14 macOS, Linux and Windows | – | packages, signatures, tests on real systems | – |
| 15 Keeping Up with Orbiter | – | the pin, the oracle, reports upstream | all |
| 16 The Verdict | – | what worked, in numbers | all |

Appendix A maps the C++ interface to components and systems, Appendix B lists the Lua interface, and
Appendix C the command line, the settings and the folders. They are complete, except that they
describe a plan: whoever writes a chapter corrects them.

## Order of work

The chapters need not be written in order. Chapter 14 is worth doing early: the program should be
built and started on all three systems long before 1.0. Chapter 6 is useful as soon as somebody else
tries the program. Chapter 12 needs only Volume 1. Chapter 10 comes after three ships at least, because
an interface that was made for one ship fits one ship.

## Not here

How ships move, dock and carry loads (Volume 2), wings, landing gear and terrain (Volume 3), flying
the ships as a pilot (User Manual). The original's smaller ships, among them the Dragonfly, the
Solar Sail and the Quadcopter, are exercises. TransX, the instrument for planning interplanetary
flights, is MIT licensed and could follow after 1.0. The C++ graphics client is never consulted
(`PORTING.md`).
