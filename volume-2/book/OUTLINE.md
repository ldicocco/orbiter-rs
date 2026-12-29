# Outline of Volume 2 · Ships

The scope of every chapter. The chapters in `src/` have the details; this page is for seeing the
volume as a whole, and for deciding where something belongs.

**The reader can afterward** describe the attitude and rotation of a body, compute what a
maneuver costs and when to burn, plan a rendezvous, dock, and say how the instruments get
their numbers.

**The program can afterward** fly a ShuttlePB and a Delta-glider in space with keyboard, autopilots,
head-up display and multifunction displays, bring them to the ISS, dock them, and send them to the
Moon. This is milestone M3 (`ROADMAP.md`).

| Chapter | Physics | Program | Original |
|---|---|---|---|
| 1 Turning in Space | attitude, quaternions | `DQuat`, the sign convention in one place | `Vecmat`, `Rigidbody` |
| 2 Torque and Tumbling | inertia, Euler's equations, gravity gradient | rigid body with six degrees of freedom | `Rigidbody` |
| 3 What Is a Vessel? | – | a ship as a tree of entities, order of the systems | `Vessel` |
| 4 The Rocket Equation | thrust, exhaust speed, propellant | tanks and thrusters, changing mass | `Vessel` |
| 5 Keys, Sticks and Thrusters | torque from pairs of thrusters | actions, keymap, thruster groups | `Keymap`, `Orbiter` |
| 6 Ships You Can See | – | `.msh` loader, animations | `Mesh`, `Vessel` |
| 7 First Flight: The ShuttlePB | what one push does to an orbit | the first ship, end to end | `ShuttlePB` |
| 8 Autopilots | control, overshoot | navigation modes as systems | `Vessel` |
| 9 The Head-Up Display | projection | marks as data | `hud` |
| 10 A Canvas for Instruments | – | software canvas, texture, refresh | `DrawAPI`, `Mfd` |
| 11 The Orbit MFD | osculating elements, projections, shares of gravity | the first display | `MfdOrbit` |
| 12 Changing an Orbit | Hohmann, plane change, long burns | maneuver functions, Align Planes MFD | `MfdAlign` |
| 13 Slow Down to Catch Up | phasing, Clohessy–Wiltshire | Sync Orbit MFD | `MfdSync` |
| 14 Docking | braking, fields of radio transmitters | ports, Docking MFD, capture | `MfdDocking`, `Nav`, `Vessel` |
| 15 Two Ships, One Body | conservation laws, inertia of a composite | relation between ships, composite body | `SuperVessel` |
| 16 Attachments and Payloads | velocity of a point of a turning body | parent and child, robot arm | `Vessel`, `Atlantis` |
| 17 To the Moon | patched conics, free return | Transfer MFD, search for the burn | `MfdTransfer` |
| 18 Between the Planets | windows, escape, Lambert's problem | Lambert solver, porkchop plot | – |
| 19 From Low Orbit to the ISS | everything | a mission as a test | scenario `DG ISS Approach` |

Not here: launch, air and landing (Volume 3), contact with the ground and collisions between ships
(Volume 3, Chapters 10 and 11), joysticks, the large ships, panels and virtual cockpits, plugins
(Volume 4). The surface instruments (Surface, HSI, VOR/VTOL and Map MFD) are listed in Appendix C
and explained in Volume 3, Chapters 5 and 13.
