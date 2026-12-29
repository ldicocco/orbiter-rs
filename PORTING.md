# Porting

This port follows one exact state of [orbitersim/orbiter](https://github.com/orbitersim/orbiter),
named in [upstream.toml](upstream.toml). `python3 tools/upstream.py fetch` gets it.

## What stays and what changes

**Stays:** the physics, with its constants and compromises; the file formats; the instruments,
keys and autopilots, as a pilot sees them.

**Changes:** the structure. Classes become components, systems and functions; the user
interface, the rendering, the sound and the plugins are written anew.

If the port computes something *differently on purpose*, the code says so:

```rust
// DIVERGES: the original adds 66.184 s, the difference of 2009 to 2012.
```

Without such a comment, a difference from the original is a bug.

## Rules

1. **Every module names its origin** in its first lines, and `tools/upstream.py check` enforces
   it:

   ```rust
   //! Port of: Src/Orbiter/TimeData.cpp, Src/Orbiter/TimeData.h
   //! Not ported: the counter of frames per second
   ```

   or, for code that the original does not have, `//! New: why`.
2. **Items name their C++ counterpart** where that helps to find it: `/// C++: SimT1`.
3. **Physics is tested against the original.** `oracle/` runs the C++ code and writes golden
   vectors to `golden/`; `orbiter-golden` reads them. A tolerance is as tight as the
   arithmetic allows and is never raised just to pass.
4. **The Rust is idiomatic.** Port the behavior, not the lines: standard traits, iterators,
   `Option` instead of sentinels, enums instead of flags, small structs instead of long
   parameter lists. Keep the order of sums where the last digits are compared.
5. **Licenses.** Only files under the MIT license are ported: `Src/Orbiter`, `Src/Celbody`,
   `Src/Vessel`, `Src/Module`, `Src/Plugin`, `Orbitersdk` and the manuals, unless a file says
   otherwise. **`OVP/D3D9Client` is under the LGPL/GPL: do not port, translate or paraphrase
      anything from it,** and do not read it while you write the renderer. TransX and other
   add-ons have licenses of their own; check them first. Look at the first lines of every file:
   some name another author, whose notice belongs into `LICENSE-ORBITER` and the module
   (`PinesGrav.cpp`), and some say "All rights reserved" (`Atlantis/Common.cpp`, `ExtMFD`, `Notes`,
   `LuaInline`), so ask before you port them.
6. **Data** of the original (meshes, textures, scenarios) is not copied into this repository.
   `tools/upstream.py data` collects it from the pinned commit. Tests that need it are marked with
   `#[ignore = "needs the original's files …"]`, and examples with `// harness: run data`.

## The oracle

```sh
make -C oracle golden    # compile the original's files and write golden/*.json
make -C oracle check     # do the same and compare with the files in the repository
```

It needs a C++17 compiler and `upstream/`. `cargo test` needs neither. `golden/horizons.json` is the
only file from another source: `tools/horizons.py` asked JPL's Horizons for it.

## Moving the pin

1. `python3 tools/upstream.py status` lists the commits since the pin and the ported files that
   they touch.
2. Read those differences, change the port, and set the new commit and date in `upstream.toml`.
3. `python3 tools/upstream.py fetch`, then `make -C oracle check`. If numbers changed, find out
   why before writing new golden files.
4. `cargo test -p orbiter-core --test catalogue -- --ignored` compares the built-in catalogue of
   bodies with the configuration files.

## Ported so far

<!-- ported:start -->
| Rust module | Ported from | Not ported |
|---|---|---|
| `crates/orbiter-app/src/control.rs` | `Src/Orbiter/Orbiter.cpp` | the wishes that need an instrument panel or a dialog |
| `crates/orbiter-app/src/options.rs` | `Src/Orbiter/cmdline.cpp` | the options for settings, logs and extensions; a run without a window |
| `crates/orbiter-app/src/panel.rs` | `Src/Orbiter/MenuInfoBar.cpp` | the menu, which opens dialogs (Volume 2); the counter of frames |
| `crates/orbiter-core/src/aerodynamics.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/OrbiterAPI.cpp` | a wing whose module computes all six forces and torques at once (`FORCE_AND_MOMENT`), which no ship of the original has; the Reynolds number, which no ship uses; the torques of the old flight model, which are zero in every file |
| `crates/orbiter-core/src/almanac.rs` | `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Psys.cpp` | bodies that move by integration, which the original has planned and not finished; the theories of small moons that exist only as programs for 32-bit Windows |
| `crates/orbiter-core/src/animation.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/archive.rs` | `Src/Orbiter/ZTreeMgr.cpp`, `Src/Orbiter/elevmgr.cpp` | — |
| `crates/orbiter-core/src/atlas.rs` | `Src/Orbiter/VectorMap.cpp`, `Src/Orbiter/Planet.cpp` | the sets of markers in `Config/<Body>/Marker` |
| `crates/orbiter-core/src/atmosphere.rs` | `Src/Celbody/Atmosphere/EarthAtm2006/EarthAtm2006.cpp`, `Src/Celbody/Atmosphere/MarsAtm2006/MarsAtm2006.cpp`, `Src/Celbody/Atmosphere/VenusAtm2006/VenusAtm2006.cpp`, `Src/Orbiter/Planet.cpp`, `Src/Orbiter/Celbody.cpp` | the model NRLMSISE-00; wind, which the original has switched off |
| `crates/orbiter-core/src/attachment.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/attitude.rs` | `Src/Orbiter/Vecmat.cpp`, `Src/Orbiter/Util.h`, `Src/Orbiter/Vesselbase.cpp` | the attitude as a matrix, which the original keeps beside the quaternion; what the ship measures near the ground (`SurfParam`), except for the angles |
| `crates/orbiter-core/src/autopilot.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/base/lights.rs` | `Src/Orbiter/Baseobj.cpp` | — |
| `crates/orbiter-core/src/base/pads.rs` | `Src/Orbiter/Baseobj.cpp` | — |
| `crates/orbiter-core/src/base/shapes.rs` | `Src/Orbiter/Baseobj.cpp` | `PRELOAD`: every mesh is read when somebody comes near |
| `crates/orbiter-core/src/base/trains.rs` | `Src/Orbiter/Baseobj.cpp` | — |
| `crates/orbiter-core/src/base.rs` | `Src/Orbiter/Base.cpp`, `Src/Orbiter/Baseobj.cpp`, `Src/Orbiter/Planet.cpp` | the flat tiles of old bases (`SURFTILELIST`), which the terrain replaces; shadows as flat triangles on the ground |
| `crates/orbiter-core/src/camera.rs` | `Src/Orbiter/Camera.cpp`, `Src/Orbiter/Camera.h` | seats whose view is tilted, and leaning forward in them (Volume 4); the list of presets; the height of the ground below an observer (Volume 3); cameras that a plugin controls |
| `crates/orbiter-core/src/clouds.rs` | `Src/Orbiter/Planet.cpp` | `BrightenClouds` and `CloudMicrotextureAlt`, which tell a graphics client how to paint |
| `crates/orbiter-core/src/collision.rs` | `Src/Orbiter/CollisionCore.cpp`, `Src/Orbiter/Vessel.cpp` | ships that are not cut into convex pieces, of which the original tests single points against triangles |
| `crates/orbiter-core/src/composite.rs` | `Src/Orbiter/SuperVessel.cpp` | — |
| `crates/orbiter-core/src/config.rs` | `Src/Orbiter/Config.cpp`, `Src/Orbiter/Util.cpp` | the settings of the program, which are in the same file |
| `crates/orbiter-core/src/constants.rs` | `Src/Orbiter/Astro.h`, `Orbitersdk/include/OrbiterAPI.h` | the functions of `Astro.h`, which are in `dates.rs` and `frames.rs` |
| `crates/orbiter-core/src/constellations.rs` | `Src/Orbiter/CelSphereAPI.cpp` | the borders of the constellations; lists of markers; the drawing |
| `crates/orbiter-core/src/contact.rs` | `Src/Orbiter/Vessel.cpp` | a nose wheel that steers, which the original has switched off; its older model of the contact, the only one that knows a largest force of the brakes |
| `crates/orbiter-core/src/dates.rs` | `Src/Orbiter/Astro.h`, `Src/Orbiter/Astro.cpp` | `FloatStr` and `SciStr`, which write numbers for the instruments (Volume 2, Chapter 10); `DistStr` (`units.rs`); `Obliquity`, which nobody calls; the frames (`frames.rs`) |
| `crates/orbiter-core/src/docking.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/MfdDocking.cpp` | — |
| `crates/orbiter-core/src/e15.rs` | `Src/Celbody/Galsat/Lieske.cpp`, `Src/Celbody/Galsat/Galsat.cpp` | `barcor`, the way from Jupiter to the barycenter, which follows from the masses of the moons |
| `crates/orbiter-core/src/elements.rs` | `Src/Orbiter/Element.cpp`, `Src/Orbiter/Element.h` | the values that change with time (`Update`), which are results here and not fields; reading elements from a file (Volume 1, Chapter 10); `PlaneCoeffs`, which is the angular momentum |
| `crates/orbiter-core/src/elevation.rs` | `Src/Orbiter/elevmgr.cpp` | linear interpolation instead of the spline, and the hook with which a graphics client changes heights |
| `crates/orbiter-core/src/elp82.rs` | `Src/Celbody/Moon/ELP82.cpp`, `Src/Celbody/Moon/Moon.cpp` | the terms for the tides, relativity and the pulls of the planets; the original has the first two switched off and never had the third |
| `crates/orbiter-core/src/encke.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/BodyIntegrator.cpp` | the original's version of Encke's method, which has mistakes and is switched off (Volume 1, Chapter 18) |
| `crates/orbiter-core/src/engine.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/ephemeris.rs` | `Orbitersdk/include/CelBodyAPI.h`, `Src/Celbody/Vsop87/Vsop87.cpp` | the flags that describe the answer in every call; here the type of the answer is always the same |
| `crates/orbiter-core/src/exhaust.rs` | `Src/Orbiter/Vessel.cpp`, `Orbitersdk/include/OrbiterAPI.h` | pictures of flames and puffs that a ship brings with it |
| `crates/orbiter-core/src/files.rs` | `Src/Orbiter/Config.cpp` | the settings that move the folders elsewhere |
| `crates/orbiter-core/src/flight.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp` | the turn of the ship by gravity (Volume 2, Chapter 2) |
| `crates/orbiter-core/src/forecast.rs` | `Src/Orbiter/MfdTransfer.cpp` | — |
| `crates/orbiter-core/src/frames.rs` | `Src/Orbiter/Body.h`, `Src/Orbiter/Body.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Vecmat.h`, `Src/Orbiter/Vecmat.cpp`, `Src/Orbiter/Astro.cpp` | vectors, matrices and quaternions, which come from `glam` (`tests/vecmat.rs` compares them with the original's); `Equ2Ecl` and `Ecl2Equ`, which are a [`turn`]; everything in these files that is not geometry |
| `crates/orbiter-core/src/gravity.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vecmat.h`, `Src/Orbiter/Celbody.cpp` | the positions of the bodies inside a step (`InterpolatePosition`), which are in `flight.rs` |
| `crates/orbiter-core/src/ground_track.rs` | `Src/Orbiter/VectorMap.cpp` | — |
| `crates/orbiter-core/src/harmonics.rs` | `Src/Orbiter/PinesGrav.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp` | — |
| `crates/orbiter-core/src/hud.rs` | `Src/Orbiter/hud.cpp`, `Src/Orbiter/hud.h` | the glass of a virtual cockpit (Volume 4); a reference or a docking port whose name is typed |
| `crates/orbiter-core/src/hull.rs` | `Src/Orbiter/Vessel.cpp` | the pieces around a docking port, which the original cuts once more |
| `crates/orbiter-core/src/integrators.rs` | `Src/Orbiter/BodyIntegrator.cpp`, `Src/Orbiter/Rigidbody.cpp` | the rotation, which only needs another [`Motion`] (Volume 2, Chapter 2); Encke's method, which is in `encke.rs`; the integrators that the original calls deprecated |
| `crates/orbiter-core/src/jacchia/fits.rs` | `Src/Celbody/Atmosphere/EarthAtmJ71G/EarthAtmJ71G.cpp` | — |
| `crates/orbiter-core/src/jacchia.rs` | `Src/Celbody/Atmosphere/EarthAtmJ71G/EarthAtmJ71G.cpp` | — |
| `crates/orbiter-core/src/kepler.rs` | `Src/Orbiter/Element.cpp`, `Src/Orbiter/Element.h` | the memory of the last solution (`priv_ea0`), which is an argument here |
| `crates/orbiter-core/src/looks.rs` | `Src/Orbiter/Body.cpp`, `Src/Orbiter/Planet.cpp` | the horizon, clouds, the lights of cities and all pictures larger than the globe (Volume 3) |
| `crates/orbiter-core/src/maneuvers.rs` | `Src/Orbiter/MfdAlign.cpp`, `Src/Orbiter/Element.cpp` | — |
| `crates/orbiter-core/src/mesh.rs` | `Src/Orbiter/Mesh.cpp` | writing them; everything that prepares a mesh for Direct3D |
| `crates/orbiter-core/src/mfd/align.rs` | `Src/Orbiter/MfdAlign.cpp` | a plane from two typed numbers (Volume 4) |
| `crates/orbiter-core/src/mfd/chart.rs` | `Src/Orbiter/Mfd.cpp`, `Src/Orbiter/MfdOrbit.cpp` | — |
| `crates/orbiter-core/src/mfd/docking.rs` | `Src/Orbiter/MfdDocking.cpp` | — |
| `crates/orbiter-core/src/mfd/hsi.rs` | `Src/Orbiter/MfdHsi.cpp` | — |
| `crates/orbiter-core/src/mfd/map.rs` | `Src/Orbiter/MfdMap.cpp`, `Src/Orbiter/VectorMap.cpp` | the sets of markers in `Config/<Body>/Marker`; the window with a large map (Volume 4) |
| `crates/orbiter-core/src/mfd/orbit.rs` | `Src/Orbiter/MfdOrbit.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-core/src/mfd/radios.rs` | `Src/Orbiter/MfdComms.cpp` | — |
| `crates/orbiter-core/src/mfd/surface.rs` | `Src/Orbiter/MfdSurface.cpp` | — |
| `crates/orbiter-core/src/mfd/sync.rs` | `Src/Orbiter/MfdSync.cpp` | a length of the list that is typed as a number |
| `crates/orbiter-core/src/mfd/transfer.rs` | `Src/Orbiter/MfdTransfer.cpp` | a number of steps that is typed |
| `crates/orbiter-core/src/mfd/vtol.rs` | `Src/Orbiter/MfdLanding.cpp` | — |
| `crates/orbiter-core/src/mfd.rs` | `Src/Orbiter/Mfd.cpp`, `Src/Orbiter/Defpanel.cpp` | colors from `Config/MFD/Default.cfg`; displays with another number of buttons (Volume 4) |
| `crates/orbiter-core/src/radio.rs` | `Src/Orbiter/Nav.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/rendezvous.rs` | `Src/Orbiter/MfdSync.cpp` | — |
| `crates/orbiter-core/src/rigid.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/BodyIntegrator.cpp` | the last resort against a spin that explodes (`vmag_max`), which these integrators do not need; ships that are docked to each other (Volume 2, Chapter 15) |
| `crates/orbiter-core/src/rotation.rs` | `Src/Orbiter/Celbody.cpp` | the turn between the node on the plane of precession and that on the ecliptic (`rotation_off`), which disappears when the turns are multiplied as they are |
| `crates/orbiter-core/src/scenario.rs` | `Src/Orbiter/State.cpp`, `Src/Orbiter/Vesselstatus.cpp`, `Src/Orbiter/Vessel.cpp` | what the lines mean that are not about places. They stay as they are |
| `crates/orbiter-core/src/ships.rs` | `Src/Vessel/ShuttlePB/ShuttlePB.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Vessel/DeltaGlider/GearSubsys.cpp`, `Src/Vessel/DeltaGlider/DockingSubsys.cpp`, `Src/Vessel/DeltaGlider/AerodynSubsys.cpp` | the other parts that move on the Delta-glider, its cockpit and its scramjets (Volume 4) |
| `crates/orbiter-core/src/sources.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Rigidbody.cpp` | the list that a ship keeps and renews every minute; here it is made anew for every step |
| `crates/orbiter-core/src/stars.rs` | `Src/Orbiter/CelSphereAPI.cpp` | the linear way to choose the brightness; the constellations, which are in `constellations.rs` |
| `crates/orbiter-core/src/stations.rs` | `Src/Orbiter/Nav.cpp`, `Src/Orbiter/Base.cpp`, `Src/Orbiter/MfdHsi.cpp` | — |
| `crates/orbiter-core/src/surroundings.rs` | `Src/Orbiter/Vesselbase.cpp` | wind, which the original has switched off |
| `crates/orbiter-core/src/system.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Element.cpp` | what only the picture needs (Volume 1, Chapter 21); surface bases (Volume 3) |
| `crates/orbiter-core/src/tass17.rs` | `Src/Celbody/Satsat/Tass17.cpp`, `Src/Celbody/Satsat/Satsat.cpp` | the way from Saturn to the barycenter, which follows from the masses of the moons; `edered`, which is an [`Orbit`] |
| `crates/orbiter-core/src/tiles.rs` | `Src/Orbiter/elevmgr.cpp`, `Src/Orbiter/ZTreeMgr.cpp` | — |
| `crates/orbiter-core/src/time.rs` | `Src/Orbiter/TimeData.h`, `Src/Orbiter/TimeData.cpp` | the counter of frames per second (Bevy measures it) |
| `crates/orbiter-core/src/units.rs` | `Src/Orbiter/Astro.cpp` | `SciStr`, `AngleStr` |
| `crates/orbiter-core/src/vessel.rs` | `Src/Orbiter/Vessel.cpp` | lights and sounds (Volume 4) |
| `crates/orbiter-core/src/vsop87.rs` | `Src/Celbody/Vsop87/Vsop87.cpp`, `Src/Celbody/Vsop87/Vsop87.h` | — |
| `crates/orbiter-sim/src/air.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Planet.cpp` | — |
| `crates/orbiter-sim/src/animations.rs` | `Src/Vessel/Common/Instrument.cpp` | the switches in the cockpit that start them (Volume 4) |
| `crates/orbiter-sim/src/attachments.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/autopilots.rs` | `Src/Orbiter/Vessel.cpp` | modules that replace a program by their own (`clbkNavProcess`) |
| `crates/orbiter-sim/src/bases.rs` | `Src/Orbiter/Base.cpp`, `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Planet.cpp` | — |
| `crates/orbiter-sim/src/celestials.rs` | `Src/Orbiter/Body.h`, `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Psys.cpp` | bodies that move by integration, which the original has planned and not finished; surface bases (Volume 3) |
| `crates/orbiter-sim/src/collisions.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/composites.rs` | `Src/Orbiter/SuperVessel.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-sim/src/displays/align.rs` | `Src/Orbiter/MfdAlign.cpp` | a plane from two typed numbers (Volume 4) |
| `crates/orbiter-sim/src/displays/docking.rs` | `Src/Orbiter/MfdDocking.cpp` | a target whose name is typed |
| `crates/orbiter-sim/src/displays/hsi.rs` | `Src/Orbiter/MfdHsi.cpp` | — |
| `crates/orbiter-sim/src/displays/map.rs` | `Src/Orbiter/MfdMap.cpp`, `Src/Orbiter/VectorMap.cpp` | a target whose name is typed; writing the settings into a scenario |
| `crates/orbiter-sim/src/displays/orbit.rs` | `Src/Orbiter/MfdOrbit.cpp` | — |
| `crates/orbiter-sim/src/displays/radios.rs` | `Src/Orbiter/MfdComms.cpp` | — |
| `crates/orbiter-sim/src/displays/surface.rs` | `Src/Orbiter/MfdSurface.cpp` | — |
| `crates/orbiter-sim/src/displays/sync.rs` | `Src/Orbiter/MfdSync.cpp` | a length of the list that is typed as a number |
| `crates/orbiter-sim/src/displays/transfer.rs` | `Src/Orbiter/MfdTransfer.cpp` | a number of steps that is typed, and buttons for steps that are half as long |
| `crates/orbiter-sim/src/displays/vtol.rs` | `Src/Orbiter/MfdLanding.cpp` | — |
| `crates/orbiter-sim/src/displays.rs` | `Src/Orbiter/Mfd.cpp`, `Src/Orbiter/Pane.cpp` | names typed on the keyboard; more than twelve functions in a mode; displays in windows of their own and on panels (Volume 4) |
| `crates/orbiter-sim/src/docking.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Psys.cpp` | ports that move with their ship's parts, and those that a module keeps closed |
| `crates/orbiter-sim/src/engines.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Vesselstatus.cpp` | — |
| `crates/orbiter-sim/src/feet.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp` | a wheel brake that stays pulled (Volume 4) |
| `crates/orbiter-sim/src/ground.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/hud.rs` | `Src/Orbiter/Pane.cpp` | the brightness of the display; displays that a module draws itself |
| `crates/orbiter-sim/src/jump.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vessel.cpp` | the choice between several ways to move the ships (`PROP_ORBITAL_…`) |
| `crates/orbiter-sim/src/lib.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Body.h` | — |
| `crates/orbiter-sim/src/loading.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vessel.cpp` | the blocks for cockpits (Volume 4), and writing those for instruments. They are kept as text |
| `crates/orbiter-sim/src/outfit.rs` | `Src/Orbiter/Vessel.cpp` | the lines that a module reads itself (they are kept as text) |
| `crates/orbiter-sim/src/pilot.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/Vessel.cpp` | joysticks |
| `crates/orbiter-sim/src/predictions.rs` | `Src/Orbiter/MfdTransfer.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-sim/src/radio.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Nav.cpp` | — |
| `crates/orbiter-sim/src/ships.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Psys.cpp` | everything that a ship can do by itself (Volume 2) |
| `crates/orbiter-sim/src/turning.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/vessels.rs` | `Src/Orbiter/Vessel.cpp` | lights (Volume 4) |
| `crates/orbiter-view/src/camera.rs` | `Src/Orbiter/Camera.cpp`, `Src/Orbiter/Orbiter.cpp` | the panels of a cockpit and the seats of its passengers (Volume 4) |
| `crates/orbiter-view/src/displays.rs` | `Src/Orbiter/Defpanel.cpp`, `Src/Orbiter/Pane.cpp` | larger and smaller displays; more than two of them (Volume 4) |
| `crates/orbiter-view/src/hud.rs` | `Src/Orbiter/Pane.cpp` | the brightness of the display; displays that a module draws itself |
| `crates/orbiter-view/src/input.rs` | `Src/Orbiter/Keymap.cpp`, `Src/Orbiter/Keymap.h` | the actions that need an instrument panel or a dialog; writing the file `keymap.cfg` when the program ends |
<!-- ported:end -->
