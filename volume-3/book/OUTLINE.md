# Outline of Volume 3 · Air and Ground

The scope of every chapter. The texts are in `src/`; this page is for seeing the volume as a whole,
and for deciding where something belongs.

**The reader can afterward** compute the air at any altitude, turn a shape and an angle into
forces, plan a launch and an entry, read a planet's tiles and heights, explain how a sky gets
its color, and judge how exact each of these is.

**The program can afterward** take off from a runway, fly to orbit and to the Moon, land on
wheels or on legs, collide, find a base by radio, and show all this with terrain, atmosphere,
clouds, shadows and exhaust. This is milestone M4 (`ROADMAP.md`), and it is reached.

| Chapter | Physics | Program | Original |
|---|---|---|---|
| 1 Air That Thins | equilibrium, scale height, dynamic pressure, terminal speed | exponential atmosphere from a planet file | `Planet` (`GetAtmParam`) |
| 2 Real Atmospheres | layers, geopotential altitude, solar activity, decay of orbits | trait for atmospheres, porting a model with mistakes | `Celbody/Atmosphere/*` |
| 3 Lift and Drag | angle of attack, slip, stall, induced and wave drag | airfoils as data, forces at reference points | `Vessel` (`UpdateAerodynamicForces`) |
| 4 Flying with Surfaces | stability, trim, phugoid | control surfaces, passing control from thrusters | `Vessel`, `DeltaGlider` |
| 5 Climbing to Orbit | losses, gravity turn, max q, launch azimuth | guidance to an altitude | `Atlantis` (`AscentAP`), `MfdSurface` |
| 6 Coming Home | corridor, deceleration, heating, banking | entry as an experiment, prediction | `Vessel`, `MfdMap` |
| 7 A Quadtree of a Planet | – | tiles, choice of level, archives, loading in the background | `ZTreeMgr` |
| 8 Mountains | – | elevation tiles, interpolation, one ground for physics and picture | `elevmgr` |
| 9 Drawing a Planet | horizon | origins per tile, mesh, skirts, culling, water and night lights | data only |
| 10 Touching Down | springs, damping, friction | contact points, the state "landed" | `Vessel` (`AddSurfaceForces`) |
| 11 Colliding | impulse, closest approach | broad phase, GJK, EPA, swept tests | `CollisionCore` |
| 12 Bases | curvature | reader and builder for base files | `Base`, `Baseobj` |
| 13 Finding the Runway | great circles, approach angles | transmitters, HSI, PAPI | `Nav`, `MfdHsi` |
| 14 Blue Sky, Red Sunset | Rayleigh and Mie scattering, transmittance | tables for the sky, light for each body | parameters only |
| 15 Shadows, Clouds and Rings | umbra, penumbra | cloud layer, ring shadows, shadow maps | `lighting.tex` |
| 16 Fire | power of the air | particle streams, plasma | `PARTICLESTREAMSPEC` |
| 17 Capstone: From Cape Canaveral to Brighton Beach | landing without air | the whole flight in one run, error budget | scenarios |

The appendices are complete: A formulas, B tables of the atmospheres, C file formats of tiles,
archives, elevations, labels and bases, D answers to the exercises.

**License.** The renderer (Chapters 9, 14, 15 and 16) rests on published methods and on the
interfaces and parameters in `Src/Orbiter`. The source of the D3D9 client has another license
and is not used.

**Order.** Chapters 1 to 6 need only Volume 2. Chapters 7 and 8 come before 9 and 10, and 12
before 13. Chapter 14 can be written any time after Volume 1, Chapter 21.

Not here: cockpits and real ships (Volume 4, Part I), the instruments in general (Volume 2,
Chapters 9 to 11), sound (Volume 4), wind and weather beyond what the original has, volumes of
clouds, damage by heat.
