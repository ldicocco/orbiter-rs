# Appendix G · From Orbiter to Rust

For readers who know the original's source code, and for those who want to read it next to this
book. `PORTING.md` in the root of the repository has the current table of ported files, made from
the headers of the Rust modules.

## Classes and where their parts went

| Original | Port | Volume, chapter |
|---|---|---|
| `Vector`, `Matrix`, `Quaternion` | `glam::DVec3`, `DMat3`, `DQuat` | 1, 2 |
| `LocalToGlobal`, `GlobalToLocal` | `Frame` in `orbiter_core::frames` | 1, 2 |
| `EquatorialToLocal`, `LocalToEquatorial`, `Orthodome` | `Place` and its method `course_to` | 1, 2 |
| `date2mjd`, `mjddate`, `DateStr`, `UTC_CT_diff` | `Date` and the functions in `orbiter_core::dates` | 1, 3 |
| `StateVectors` | `State` and `NextState`, components | 1, 17 |
| `TimeData` | `orbiter_core::time::SimClock`, resource `Clock` | 1, 3 |
| `Elements` | `Elements`, the six numbers, and `Orbit`, with everything that follows from them | 1, 6 and 7 |
| `RigidBody` (integrators) | `enum Method` in `orbiter_core::integrators` | 1, 8 and 9 |
| `GetItemString`, `GetItemReal` and the rest of `Config.cpp` | `Config` and `Item` in `orbiter_core::config`, `Installation` in `files` | 1, 10 |
| `CELBODY`, `CELBODY2` | trait `Ephemeris` | 1, 11 |
| `VSOPOBJ`; the modules `Moon`, `Galsat`, `Satsat` | `Vsop87`; `Elp82`, `E15`, `Tass17` | 1, 11 and 12 |
| `CelestialBody::Update`, `RelTrueAndBaryState` | `Almanac::states_at` | 1, 12 |
| `CelestialBody::UpdatePrecession`, `UpdateRotation` | `Spin::attitude_at` | 1, 13 |
| `GFieldData`, `ScanGFieldSources`, `Gacc_intermediate` | `Source` and `sources::acceleration`; no list | 1, 14 |
| `PinesGravProp`, `SingleGacc_perturbation` | `Harmonics` | 1, 15 |
| `CelestialBody`, `Planet` | `CelestialBody` in `orbiter_core::system`; in the world, entities with components | 1, 10 and 16 |
| `PlanetarySystem` | `System` in `orbiter_core::system`; the ECS world, schedule `SimStep` | 1, 10 and 17 |
| `State`, `VESSELSTATUS2` | `Scenario`, `Ship` and `Whereabouts`; `Loaded` puts them into the world | 1, 10 and 19 |
| `Camera` | `Tracker`, `GroundObserver` and `enum TrackMode` in `orbiter_core::camera`; resource `Observer` | 1, 22 |
| `Keymap` | `enum Action` and resource `Keymap` in `orbiter_view::input` | 1, 22 |
| `MenuInfoBar` | the two boxes of text in the program's `panel` | 1, 23 |
| `VesselBase`, `Vessel` | many components and systems | 2, 3 |
| `SuperVessel` | an entity of its own with relations | 2, 15 |
| `HUD`, `Instrument` (MFD) | canvas and widgets | 2, 9 to 12 |
| `ZTreeMgr`, `ElevationManager` | `tiles`, `archive` and `elevation` in `orbiter_core` | 3, 7 and 8 |
| `Launchpad`, dialogs | windows made with egui | 4, 6 and 7 |
| `VESSEL` (API for add-ons) | plugins and Lua | 4, 10 and 11 |

## Vectors

| `Vecmat.h` | glam |
|---|---|
| `a & b` or `dotp(a, b)` | `a.dot(b)` |
| `crossp(a, b)` | `a.cross(b)` |
| `a.length()`, `a.length2()` | `a.length()`, `a.length_squared()` |
| `a.unit()`, `a.unify()` | `a.normalize()`, `a = a.normalize()` |
| `mul(R, a)`, `tmul(R, a)` | `r * a`, `r.transpose() * a` |
| `R.premul(A)`, `R.postmul(A)` | `r = a * r`, `r = r * a` |
| `R.Set(rot)` with three angles | `frames::attitude(angles)` |
| `Quaternion(qvx, qvy, qvz, qs)` | `DQuat::from_xyzw(-qvx, -qvy, -qvz, qs)` |

`Matrix` stores rows, `DMat3` columns. The signs of a quaternion change on the way (Chapter 2), and
then products have the same order. Golden vectors check both; do not trust a reading of the code
there.

## Idioms

| C++ in the original | Rust in the port |
|---|---|
| global variables `td`, `g_psys`, `g_camera` | resources, passed to systems |
| `extern` in the middle of a function | a parameter |
| pointers from a ship to its planet | `Entity`, a relation |
| virtual functions | components; a trait where add-ons need it |
| `bool Calc(..., double *result)` | `Option<f64>`, `Result<_, Error>` |
| flags in a `DWORD` | an `enum`, or a `bool` with a name |
| a sentinel such as `1e20` or `-1` | `Option` |
| `char cbuf[256]` and `sscanf` | `&str`, iterators, `parse` |
| `#ifdef` for an experiment | nothing; the experiment is in Git |
| `static` counters inside functions | fields |

## Names

Names of physical quantities follow the book: `position`, `velocity`, `mass`. If the original's name
helps to find something, the documentation of the Rust item says it, as in "C++: `SimT1`".

## Numbers

- `double` is `f64`, `float` is `f32`, `DWORD` is `u32`. An index is a `usize`.
- Sums keep the order of the original where golden vectors compare the last digits.
- `pow(x, 3.0)` is `x.powi(3)`, which may differ in the last digit. The test decides whether it
  matters.
