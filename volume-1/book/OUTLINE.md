# Outline of Volume 1 · Orbits

Chapters 1 to 15 are written (milestone M1), the others are sketches.

The scope of every chapter. The sketches in `src/` have the details; this page is for seeing the
volume as a whole, and for deciding where something belongs.

**The reader can afterward** compute where a body is and will be, judge how exact the result is,
load a solar system from Orbiter's files, run it as an ECS world, and look at it.

**The program can afterward** show the Sun, planets and moons at any date between about 1000
and 3000, with time warp and all camera modes, and read the ships of a scenario without flying
them. This is milestone M2 (`ROADMAP.md`).

| Chapter | Physics | Program | Original |
|---|---|---|---|
| 1 Falling Around the World | why orbits exist, circular speed | a page of code; the crates | – |
| 2 Vectors, Handedness and Frames | frames, rotations | `glam`, the single mirror | `Vecmat` |
| 3 Time | UTC, TT, dates | `SimClock` | `Astro`, `TimeData` |
| 4 Golden Vectors | – | the oracle, tolerances | all |
| 5 Gravity and the Two-Body Problem | $\mathbf{h}$, energy, escape | invariants as tests | `Psys` |
| 6 Kepler's Clock | areas, anomalies | Newton's method | `Element` |
| 7 Six Numbers for an Orbit | conics, elements | state ↔ elements | `Element` |
| 8 Stepping Through Time | – | Runge–Kutta as tables | `BodyIntegrator` |
| 9 Integrators That Keep the Energy | phase space | symplectic methods, choice of method | `BodyIntegrator`, `Rigidbody` |
| 10 Reading Orbiter's Files | – | parser, errors | `Config` |
| 11 Where the Planets Are | perturbed planets | series, sampling | `Vsop87` |
| 12 The Moon and the Moons | lunar theory, resonance | trait `Ephemeris` | `ELP82`, `Galsat`, `Tass17` |
| 13 A Turning Earth | days, precession, ground track | rotation of a body | `Celbody` |
| 14 Many Bodies | tides, influence, Lagrange points | the sum over all bodies, without a list | `Psys`, `Rigidbody` |
| 15 Lumpy Planets | J2, gravity fields | Pines's method | `PinesGrav` |
| 16 Bodies as Entities | – | components, relations | `Body`, `Celbody` |
| 17 The Update Order | – | custom schedule, two states | `Psys::Update` |
| 18 Time Warp and Stable Orbits | Encke | stabilized mode | `Rigidbody` |
| 19 Loading a Scenario | – | parse, spawn, save | `State` |
| 20 A Million Kilometers in f32 | – | floating origin, depth | – |
| 21 Spheres, Sunlight and Stars | radiometry, magnitudes | first renderer | `CelSphereAPI` |
| 22 Looking Around | – | camera modes, actions | `Camera` |
| 23 An Orrery You Can Trust | eclipses as tests | the application | – |

Not here: attitude and rotation of ships (Volume 2, Chapters 1 and 2), atmospheres (Volume 3),
terrain (Volume 3), user interface beyond a bar for the time (Volume 4).
