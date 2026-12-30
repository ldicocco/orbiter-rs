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
   `Src/Vessel`, `Src/Module`, `Src/Plugin`, `Sound/XRSound`, `Orbitersdk` and the manuals, unless
   a file says otherwise. **`OVP/D3D9Client` is under the LGPL/GPL: do not port, translate or
   paraphrase anything from it,** and do not read it while you write the renderer. TransX and other
   add-ons have licenses of their own; check them first. Look at the first lines of every file:
   some name another author, whose notice belongs into `LICENSE-ORBITER` and the module
   (`PinesGrav.cpp`, `spice.cpp`), and some say "All rights reserved" (`Atlantis/Common.cpp`,
   `ExtMFD`, `Notes`, `LuaInline`), so ask before you port them.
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
   they touch, and new files beside ported ones. `status OLD NEW` does the same for any two tags or
   commits (Volume 4, Chapter 15).
2. Read those differences, change the port, and set the new commit and date in `upstream.toml`.
3. `python3 tools/upstream.py fetch`, then `make -C oracle check`. If numbers changed, find out
   why before writing new golden files.
4. `cargo test -p orbiter-core --test catalogue -- --ignored` compares the built-in catalogue of
   bodies with the configuration files.

## Ported so far

<!-- ported:start -->
| Rust module | Ported from | Not ported |
|---|---|---|
| `crates/orbiter-app/src/choices.rs` | `Src/Orbiter/Config.cpp` | — |
| `crates/orbiter-app/src/control.rs` | `Src/Orbiter/Orbiter.cpp` | — |
| `crates/orbiter-app/src/desk/camera.rs` | `Src/Orbiter/DlgCamera.cpp` | buttons that turn and move the camera, which mouse and keys do |
| `crates/orbiter-app/src/desk/controls.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Vessel/ShuttleA/ShuttleA.cpp`, `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp` | a window of its own for every class of ships |
| `crates/orbiter-app/src/desk/cues.rs` | `Src/Orbiter/PlaybackEd.cpp` | a page of its own for every kind of event |
| `crates/orbiter-app/src/desk/editor.rs` | `Src/Plugin/ScnEditor/Editor.cpp` | pages that a ship brings along; pictures of the ships |
| `crates/orbiter-app/src/desk/facts.rs` | `Src/Orbiter/DlgInfo.cpp` | — |
| `crates/orbiter-app/src/desk/functions.rs` | `Src/Orbiter/DlgFunction.cpp` | — |
| `crates/orbiter-app/src/desk/helpers.rs` | `Src/Orbiter/OptionsPages.cpp` | — |
| `crates/orbiter-app/src/desk/map.rs` | `Src/Orbiter/DlgMap.cpp` | landmarks from the files of markers |
| `crates/orbiter-app/src/desk/meter.rs` | `Src/Plugin/Framerate/Framerate.cpp` | — |
| `crates/orbiter-app/src/desk/pictures.rs` | `Src/Orbiter/DlgCapture.cpp` | — |
| `crates/orbiter-app/src/desk/recorder.rs` | `Src/Orbiter/DlgRecorder.cpp` | — |
| `crates/orbiter-app/src/desk/save.rs` | `Src/Plugin/ScnEditor/Editor.cpp` | — |
| `crates/orbiter-app/src/desk/settings.rs` | `Src/Orbiter/DlgOptions.cpp` | — |
| `crates/orbiter-app/src/desk/ships.rs` | `Src/Orbiter/DlgFocus.cpp` | — |
| `crates/orbiter-app/src/desk/time.rs` | `Src/Orbiter/DlgTacc.cpp`, `Src/Plugin/ScnEditor/Editor.cpp` | — |
| `crates/orbiter-app/src/desk.rs` | `Src/Orbiter/MenuInfoBar.cpp`, `Src/Orbiter/DlgMgr.cpp`, `Src/Orbiter/DialogWin.cpp` | pictures instead of words; a menu that slides out of its edge |
| `crates/orbiter-app/src/extensions.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/OrbiterAPI.cpp`, `Src/Orbiter/DlgFunction.cpp` | libraries that are loaded while the program runs. A plugin is a part of the program |
| `crates/orbiter-app/src/films.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/FlightRecorder.cpp`, `Src/Orbiter/GraphicsAPI.cpp` | — |
| `crates/orbiter-app/src/gauge.rs` | `Src/Plugin/Framerate/Framerate.cpp` | — |
| `crates/orbiter-app/src/headless.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/console_ng.cpp` | the commands that one can type during the flight |
| `crates/orbiter-app/src/joystick.rs` | `Src/Orbiter/Input.cpp`, `Src/Orbiter/Di7frame.cpp` | — |
| `crates/orbiter-app/src/launchpad/pages.rs` | `Src/Orbiter/Launchpad.cpp`, `Src/Orbiter/TabScenario.cpp`, `Src/Orbiter/OptionsPages.cpp` | the pages for modules and for the display; the pictures in the descriptions |
| `crates/orbiter-app/src/launchpad.rs` | `Src/Orbiter/Launchpad.cpp` | — |
| `crates/orbiter-app/src/lib.rs` | `Src/Orbiter/Orbiter.cpp` | — |
| `crates/orbiter-app/src/logbook.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/TabScenario.cpp` | the picture of the last moment |
| `crates/orbiter-app/src/options.rs` | `Src/Orbiter/cmdline.cpp` | short options in one word, such as `-Px`; settings from the standard input; the options for the display and for modules |
| `crates/orbiter-app/src/panel.rs` | `Src/Orbiter/MenuInfoBar.cpp` | — |
| `crates/orbiter-app/src/pictures.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/DlgCapture.cpp` | pictures for the clipboard; other formats than PNG |
| `crates/orbiter-app/src/questions.rs` | `Src/Orbiter/Select.cpp` | — |
| `crates/orbiter-app/src/scripts.rs` | `Src/Plugin/LuaConsole/LuaConsole.cpp`, `Src/Plugin/LuaConsole/ConsoleInterpreter.cpp` | a menu that a script opens |
| `crates/orbiter-app/src/sounds.rs` | `Sound/XRSound/src/XRSoundDLL.cpp` | — |
| `crates/orbiter-app/src/stage.rs` | `Src/Orbiter/Orbiter.cpp` | — |
| `crates/orbiter-app/src/work.rs` | `Src/Orbiter/DlgCamera.cpp`, `Src/Orbiter/DlgTacc.cpp`, `Src/Orbiter/DlgFocus.cpp`, `Src/Plugin/ScnEditor/Editor.cpp` | — |
| `crates/orbiter-core/src/aerodynamics.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/OrbiterAPI.cpp` | a wing whose module computes all six forces and torques at once (`FORCE_AND_MOMENT`), which no ship of the original has; the Reynolds number, which no ship uses; the torques of the old flight model, which are zero in every file |
| `crates/orbiter-core/src/almanac.rs` | `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Psys.cpp` | bodies that move by integration, which the original has planned and not finished; the theories of small moons that exist only as programs for 32-bit Windows |
| `crates/orbiter-core/src/animation.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/archive.rs` | `Src/Orbiter/ZTreeMgr.cpp`, `Src/Orbiter/elevmgr.cpp` | — |
| `crates/orbiter-core/src/ascent.rs` | `Src/Vessel/Atlantis/Atlantis/AscentAP.cpp`, `Src/Vessel/Atlantis/Atlantis_SRB/Atlantis_SRB.cpp` | — |
| `crates/orbiter-core/src/atlas.rs` | `Src/Orbiter/VectorMap.cpp`, `Src/Orbiter/Planet.cpp` | the sets of markers in `Config/<Body>/Marker` |
| `crates/orbiter-core/src/atmosphere.rs` | `Src/Celbody/Atmosphere/EarthAtm2006/EarthAtm2006.cpp`, `Src/Celbody/Atmosphere/MarsAtm2006/MarsAtm2006.cpp`, `Src/Celbody/Atmosphere/VenusAtm2006/VenusAtm2006.cpp`, `Src/Orbiter/Planet.cpp`, `Src/Orbiter/Celbody.cpp` | the model NRLMSISE-00; wind, which the original has switched off |
| `crates/orbiter-core/src/attachment.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/attitude.rs` | `Src/Orbiter/Vecmat.cpp`, `Src/Orbiter/Util.h`, `Src/Orbiter/Vesselbase.cpp` | the attitude as a matrix, which the original keeps beside the quaternion; what the ship measures near the ground (`SurfParam`), except for the angles |
| `crates/orbiter-core/src/autopilot.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/ball.rs` | `Src/Vessel/ShuttleA/attref.cpp`, `Src/Vessel/ShuttleA/adiball.cpp` | — |
| `crates/orbiter-core/src/base/lights.rs` | `Src/Orbiter/Baseobj.cpp` | — |
| `crates/orbiter-core/src/base/pads.rs` | `Src/Orbiter/Baseobj.cpp` | — |
| `crates/orbiter-core/src/base/shapes.rs` | `Src/Orbiter/Baseobj.cpp` | `PRELOAD`: every mesh is read when somebody comes near |
| `crates/orbiter-core/src/base/trains.rs` | `Src/Orbiter/Baseobj.cpp` | — |
| `crates/orbiter-core/src/base.rs` | `Src/Orbiter/Base.cpp`, `Src/Orbiter/Baseobj.cpp`, `Src/Orbiter/Planet.cpp` | the flat tiles of old bases (`SURFTILELIST`), which the terrain replaces; shadows as flat triangles on the ground |
| `crates/orbiter-core/src/blocks.rs` | `Src/Orbiter/State.cpp`, `Src/Orbiter/Pane.cpp` | — |
| `crates/orbiter-core/src/cabin.rs` | `Src/Vessel/DeltaGlider/PressureSubsys.cpp` | the jet of air from a hatch that opens in space |
| `crates/orbiter-core/src/camera.rs` | `Src/Orbiter/Camera.cpp`, `Src/Orbiter/Camera.h` | seats whose view is tilted; cameras that a plugin controls |
| `crates/orbiter-core/src/catalog.rs` | `Src/Orbiter/TabScenario.cpp` | — |
| `crates/orbiter-core/src/clouds.rs` | `Src/Orbiter/Planet.cpp` | `BrightenClouds` and `CloudMicrotextureAlt`, which tell a graphics client how to paint |
| `crates/orbiter-core/src/collision.rs` | `Src/Orbiter/CollisionCore.cpp`, `Src/Orbiter/Vessel.cpp` | ships that are not cut into convex pieces, of which the original tests single points against triangles |
| `crates/orbiter-core/src/composite.rs` | `Src/Orbiter/SuperVessel.cpp` | — |
| `crates/orbiter-core/src/config.rs` | `Src/Orbiter/Config.cpp`, `Src/Orbiter/Util.cpp` | the settings of the program, which are in the same file |
| `crates/orbiter-core/src/constants.rs` | `Src/Orbiter/Astro.h`, `Orbitersdk/include/OrbiterAPI.h` | the functions of `Astro.h`, which are in `dates.rs` and `frames.rs` |
| `crates/orbiter-core/src/constellations.rs` | `Src/Orbiter/CelSphereAPI.cpp` | the borders of the constellations; lists of markers; the drawing |
| `crates/orbiter-core/src/contact.rs` | `Src/Orbiter/Vessel.cpp` | a nose wheel that steers, which the original has switched off; its older model of the contact, the only one that knows a largest force of the brakes |
| `crates/orbiter-core/src/damage.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp` | the top hatch that jams and is torn off in a strong wind |
| `crates/orbiter-core/src/dates.rs` | `Src/Orbiter/Astro.h`, `Src/Orbiter/Astro.cpp` | `FloatStr`, `SciStr` and `DistStr`, which write numbers for the instruments (`units.rs`); `Obliquity`, which nobody calls; the frames (`frames.rs`) |
| `crates/orbiter-core/src/description.rs` | `Src/Orbiter/TabScenario.cpp` | descriptions in help files of Windows (`URLDESC`) |
| `crates/orbiter-core/src/docking.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/MfdDocking.cpp` | — |
| `crates/orbiter-core/src/e15.rs` | `Src/Celbody/Galsat/Lieske.cpp`, `Src/Celbody/Galsat/Galsat.cpp` | `barcor`, the way from Jupiter to the barycenter, which follows from the masses of the moons |
| `crates/orbiter-core/src/editing.rs` | `Src/Plugin/ScnEditor/Editor.cpp` | the elements of another date than that of the simulation |
| `crates/orbiter-core/src/elements.rs` | `Src/Orbiter/Element.cpp`, `Src/Orbiter/Element.h` | the values that change with time (`Update`), which are results here and not fields; reading elements from a file, which is in `system.rs`; `PlaneCoeffs`, which is the angular momentum |
| `crates/orbiter-core/src/elevation.rs` | `Src/Orbiter/elevmgr.cpp` | linear interpolation instead of the spline, and the hook with which a graphics client changes heights |
| `crates/orbiter-core/src/elp82.rs` | `Src/Celbody/Moon/ELP82.cpp`, `Src/Celbody/Moon/Moon.cpp` | the terms for the tides, relativity and the pulls of the planets; the original has the first two switched off and never had the third |
| `crates/orbiter-core/src/encke.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/BodyIntegrator.cpp` | the original's version of Encke's method, which has mistakes and is switched off (Volume 1, Chapter 18) |
| `crates/orbiter-core/src/engine.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/ephemeris.rs` | `Orbitersdk/include/CelBodyAPI.h`, `Src/Celbody/Vsop87/Vsop87.cpp` | the flags that describe the answer in every call; here the type of the answer is always the same |
| `crates/orbiter-core/src/exhaust.rs` | `Src/Orbiter/Vessel.cpp`, `Orbitersdk/include/OrbiterAPI.h` | pictures of flames and puffs that a ship brings with it |
| `crates/orbiter-core/src/files.rs` | `Src/Orbiter/Config.cpp` | the settings that move the folders elsewhere |
| `crates/orbiter-core/src/flight.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp` | the turn of the ship by gravity, which is in `rigid.rs` |
| `crates/orbiter-core/src/forecast.rs` | `Src/Orbiter/MfdTransfer.cpp` | — |
| `crates/orbiter-core/src/frames.rs` | `Src/Orbiter/Body.h`, `Src/Orbiter/Body.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Vecmat.h`, `Src/Orbiter/Vecmat.cpp`, `Src/Orbiter/Astro.cpp` | vectors, matrices and quaternions, which come from `glam` (`tests/vecmat.rs` compares them with the original's); `Equ2Ecl` and `Ecl2Equ`, which are a [`turn`]; everything in these files that is not geometry |
| `crates/orbiter-core/src/gimbal.rs` | `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/Atlantis/Atlantis_Tank/Atlantis_Tank.cpp` | — |
| `crates/orbiter-core/src/gravity.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vecmat.h`, `Src/Orbiter/Celbody.cpp` | the positions of the bodies inside a step (`InterpolatePosition`), which are in `flight.rs` |
| `crates/orbiter-core/src/ground_track.rs` | `Src/Orbiter/VectorMap.cpp` | — |
| `crates/orbiter-core/src/harmonics.rs` | `Src/Orbiter/PinesGrav.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp` | — |
| `crates/orbiter-core/src/hud.rs` | `Src/Orbiter/hud.cpp`, `Src/Orbiter/hud.h`, `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp` | — |
| `crates/orbiter-core/src/hull.rs` | `Src/Orbiter/Vessel.cpp` | the pieces around a docking port, which the original cuts once more |
| `crates/orbiter-core/src/integrators.rs` | `Src/Orbiter/BodyIntegrator.cpp`, `Src/Orbiter/Rigidbody.cpp` | the rotation, which only needs another [`Motion`] (`rigid.rs`); Encke's method, which is in `encke.rs`; the integrators that the original calls deprecated |
| `crates/orbiter-core/src/jacchia/fits.rs` | `Src/Celbody/Atmosphere/EarthAtmJ71G/EarthAtmJ71G.cpp` | — |
| `crates/orbiter-core/src/jacchia.rs` | `Src/Celbody/Atmosphere/EarthAtmJ71G/EarthAtmJ71G.cpp` | — |
| `crates/orbiter-core/src/kepler.rs` | `Src/Orbiter/Element.cpp`, `Src/Orbiter/Element.h` | the memory of the last solution (`priv_ea0`), which is an argument here |
| `crates/orbiter-core/src/lamps.rs` | `Orbitersdk/include/OrbiterAPI.h`, `Src/Orbiter/LightEmitter.cpp`, `Src/Vessel/DeltaGlider/LightSubsys.cpp` | the light of the instruments and the flood light in the cockpit |
| `crates/orbiter-core/src/looks.rs` | `Src/Orbiter/Body.cpp`, `Src/Orbiter/Planet.cpp` | — |
| `crates/orbiter-core/src/maneuvers.rs` | `Src/Orbiter/MfdAlign.cpp`, `Src/Orbiter/Element.cpp` | — |
| `crates/orbiter-core/src/markers.rs` | `Src/Orbiter/Planet.cpp` | the shapes and sizes of the marks; the newer lists in `Label.tree`, which the original's installation does not bring along; marks in the sky |
| `crates/orbiter-core/src/mesh.rs` | `Src/Orbiter/Mesh.cpp` | everything that prepares a mesh for Direct3D |
| `crates/orbiter-core/src/mfd/align.rs` | `Src/Orbiter/MfdAlign.cpp` | — |
| `crates/orbiter-core/src/mfd/ascent.rs` | `Src/Vessel/Atlantis/Atlantis/AscentAP.cpp` | the third and the fourth page, which are empty |
| `crates/orbiter-core/src/mfd/chart.rs` | `Src/Orbiter/Mfd.cpp`, `Src/Orbiter/MfdOrbit.cpp` | — |
| `crates/orbiter-core/src/mfd/docking.rs` | `Src/Orbiter/MfdDocking.cpp` | — |
| `crates/orbiter-core/src/mfd/hsi.rs` | `Src/Orbiter/MfdHsi.cpp` | — |
| `crates/orbiter-core/src/mfd/map.rs` | `Src/Orbiter/MfdMap.cpp`, `Src/Orbiter/VectorMap.cpp` | the sets of markers in `Config/<Body>/Marker` |
| `crates/orbiter-core/src/mfd/orbit.rs` | `Src/Orbiter/MfdOrbit.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-core/src/mfd/radios.rs` | `Src/Orbiter/MfdComms.cpp` | — |
| `crates/orbiter-core/src/mfd/surface.rs` | `Src/Orbiter/MfdSurface.cpp` | — |
| `crates/orbiter-core/src/mfd/sync.rs` | `Src/Orbiter/MfdSync.cpp` | — |
| `crates/orbiter-core/src/mfd/transfer.rs` | `Src/Orbiter/MfdTransfer.cpp` | a number of steps that is typed |
| `crates/orbiter-core/src/mfd/vtol.rs` | `Src/Orbiter/MfdLanding.cpp` | — |
| `crates/orbiter-core/src/mfd.rs` | `Src/Orbiter/Mfd.cpp`, `Src/Orbiter/Defpanel.cpp` | colors from `Config/MFD/Default.cfg` |
| `crates/orbiter-core/src/panel/drum.rs` | `Src/Vessel/ShuttleA/sliderpair.cpp` | — |
| `crates/orbiter-core/src/panel/globe.rs` | `Src/Vessel/ShuttleA/adiball.cpp` | — |
| `crates/orbiter-core/src/panel/strip.rs` | `Src/Vessel/DeltaGlider/InstrVs.cpp`, `Src/Vessel/ShuttleA/InstrVs.cpp` | — |
| `crates/orbiter-core/src/panel.rs` | `Src/Vessel/DeltaGlider/DGSwitches.cpp`, `Src/Vessel/DeltaGlider/Horizon.cpp`, `Src/Vessel/DeltaGlider/InstrHsi.cpp`, `Src/Vessel/DeltaGlider/InstrAoa.cpp`, `Src/Vessel/DeltaGlider/InstrVs.cpp`, `Src/Vessel/DeltaGlider/MomentInd.cpp` | — |
| `crates/orbiter-core/src/parachute.rs` | `Src/Vessel/ShuttleA/ShuttleA_PL/ShuttleA_pl.cpp` | — |
| `crates/orbiter-core/src/radiation.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vessel.cpp`, `Src/Vessel/Solarsail/Solarsail.cpp` | — |
| `crates/orbiter-core/src/radio.rs` | `Src/Orbiter/Nav.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/ramjet.rs` | `Src/Vessel/DeltaGlider/ScramSubsys.cpp` | — |
| `crates/orbiter-core/src/recording/events.rs` | `Src/Orbiter/FlightRecorder.cpp`, `Src/Orbiter/PlaybackEd.cpp` | — |
| `crates/orbiter-core/src/recording/files.rs` | `Src/Orbiter/FlightRecorder.cpp` | — |
| `crates/orbiter-core/src/recording.rs` | `Src/Orbiter/FlightRecorder.cpp` | — |
| `crates/orbiter-core/src/rendezvous.rs` | `Src/Orbiter/MfdSync.cpp` | — |
| `crates/orbiter-core/src/rigid.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/BodyIntegrator.cpp` | the last resort against a spin that explodes (`vmag_max`), which these integrators do not need; ships that are docked to each other (`composite.rs`) |
| `crates/orbiter-core/src/rotation.rs` | `Src/Orbiter/Celbody.cpp` | the turn between the node on the plane of precession and that on the ecliptic (`rotation_off`), which disappears when the turns are multiplied as they are |
| `crates/orbiter-core/src/scenario.rs` | `Src/Orbiter/State.cpp`, `Src/Orbiter/Vesselstatus.cpp`, `Src/Orbiter/Vessel.cpp` | what the lines mean that are not about places. They stay as they are |
| `crates/orbiter-core/src/settings.rs` | `Src/Orbiter/Config.cpp`, `Src/Orbiter/Config.h` | settings for things that this program does in another way, or not yet. Appendix C of Volume 4 has the complete list |
| `crates/orbiter-core/src/ships/atlantis.rs` | `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/Atlantis/Atlantis/Atlantis.h`, `Src/Vessel/Atlantis/Atlantis_SRB/Atlantis_SRB.cpp`, `Src/Vessel/Atlantis/Atlantis_Tank/Atlantis_Tank.cpp` | the glow of the air around it when it comes back |
| `crates/orbiter-core/src/ships/glider.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.h`, `Src/Vessel/DeltaGlider/GearSubsys.cpp`, `Src/Vessel/DeltaGlider/DockingSubsys.cpp`, `Src/Vessel/DeltaGlider/AerodynSubsys.cpp`, `Src/Vessel/DeltaGlider/ScramSubsys.cpp`, `Src/Vessel/DeltaGlider/MainRetroSubsys.cpp`, `Src/Vessel/DeltaGlider/PressureSubsys.cpp`, `Src/Vessel/DeltaGlider/LightSubsys.cpp`, `Src/Vessel/DeltaGlider/ThermalSubsys.cpp` | the temperatures of 13 parts of the ship, for which the radiator would be there; main engines that tilt; hover engines that balance the ship |
| `crates/orbiter-core/src/ships/mmu.rs` | `Src/Vessel/MMU/mmu.cpp` | — |
| `crates/orbiter-core/src/ships/shuttle_a.rs` | `Src/Vessel/ShuttleA/ShuttleA.cpp`, `Src/Vessel/ShuttleA/ShuttleA.h`, `Src/Vessel/ShuttleA/ShuttleA_PL/ShuttleA_pl.cpp` | the name on the hull |
| `crates/orbiter-core/src/ships.rs` | `Src/Vessel/ShuttlePB/ShuttlePB.cpp`, `Src/Vessel/HST/HST.cpp`, `Src/Vessel/Dragonfly/Dragonfly.cpp`, `Src/Vessel/Sphere/Sphere.cpp` | what is inside a Dragonfly |
| `crates/orbiter-core/src/sound/book.rs` | `Sound/XRSound/src/XRSoundConfigFileParser.cpp`, `Sound/XRSound/src/Utils/ConfigFileParser.cpp` | what the settings of this program decide (the volume of everything, silence in space), and the logs |
| `crates/orbiter-core/src/sound.rs` | `Sound/XRSound/src/VesselXRSoundEngine.cpp`, `Sound/XRSound/src/XRSoundEngine.cpp`, `Sound/XRSound/src/XRSound.h` | sounds that belong to a program and not to a ship, and those that a ship brings itself (they need plugins) |
| `crates/orbiter-core/src/sources.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Rigidbody.cpp` | the list that a ship keeps and renews every minute; here it is made anew for every step |
| `crates/orbiter-core/src/spice.rs` | `Src/Celbody/SPICE/spice.cpp` | the keys `GM` and `GMSystem`, because our files have the masses, and `Beginning` and `Ending`, because the kernels say themselves for which time they hold; the reading of a whole year in advance |
| `crates/orbiter-core/src/stars.rs` | `Src/Orbiter/CelSphereAPI.cpp` | the linear way to choose the brightness; the constellations, which are in `constellations.rs` |
| `crates/orbiter-core/src/stations.rs` | `Src/Orbiter/Nav.cpp`, `Src/Orbiter/Base.cpp`, `Src/Orbiter/MfdHsi.cpp` | — |
| `crates/orbiter-core/src/stick.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/Input.cpp` | a button that makes a rudder out of the stick |
| `crates/orbiter-core/src/surroundings.rs` | `Src/Orbiter/Vesselbase.cpp` | wind, which the original has switched off |
| `crates/orbiter-core/src/system.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Element.cpp` | — |
| `crates/orbiter-core/src/tass17.rs` | `Src/Celbody/Satsat/Tass17.cpp`, `Src/Celbody/Satsat/Satsat.cpp` | the way from Saturn to the barycenter, which follows from the masses of the moons; `edered`, which is an [`Orbit`] |
| `crates/orbiter-core/src/tiles.rs` | `Src/Orbiter/elevmgr.cpp`, `Src/Orbiter/ZTreeMgr.cpp` | — |
| `crates/orbiter-core/src/time.rs` | `Src/Orbiter/TimeData.h`, `Src/Orbiter/TimeData.cpp` | the counter of frames per second, which is in `timing.rs` |
| `crates/orbiter-core/src/timing.rs` | `Src/Plugin/Framerate/Framerate.cpp` | — |
| `crates/orbiter-core/src/units.rs` | `Src/Orbiter/Astro.cpp` | `SciStr`, `AngleStr` |
| `crates/orbiter-core/src/vessel.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-core/src/vsop87.rs` | `Src/Celbody/Vsop87/Vsop87.cpp`, `Src/Celbody/Vsop87/Vsop87.h` | — |
| `crates/orbiter-extras/src/sail.rs` | `Src/Vessel/Solarsail/Solarsail.cpp`, `Src/Vessel/Solarsail/SolarSail.h` | the sail that billows |
| `crates/orbiter-script/src/air_pilot.rs` | `Src/Vessel/DeltaGlider/AAPSubsys.cpp`, `Src/Vessel/DeltaGlider/DGLua.cpp` | — |
| `crates/orbiter-script/src/arithmetic.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/asking.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/draft.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp`, `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/helm.rs` | `Src/Vessel/ScriptVessel/ScriptVessel.cpp` | panels, cockpits and displays that a script draws; what happens when the picture of a ship begins and ends; light that pushes in a way of its own |
| `crates/orbiter-script/src/interpreter.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp`, `Script/oapi_init.lua` | — |
| `crates/orbiter-script/src/quadcopter.rs` | `Src/Vessel/Quadcopter/Quadcopter.cpp`, `Src/Vessel/Quadcopter/Quadcopter.h` | — |
| `crates/orbiter-script/src/questions.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp`, `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/scripts.rs` | `Src/Orbiter/Script.cpp` | — |
| `crates/orbiter-script/src/simulation/bodies.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/camera.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/displays.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/files.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp`, `Src/Orbiter/OrbiterAPI.cpp` | — |
| `crates/orbiter-script/src/simulation/keys.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/notes.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/radio.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/ships.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/time.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/simulation/tools.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp`, `Src/Orbiter/OrbiterAPI.cpp` | — |
| `crates/orbiter-script/src/simulation.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/tables.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp`, `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/values.rs` | `Src/Module/LuaScript/LuaInterpreter/Interpreter.cpp` | — |
| `crates/orbiter-script/src/vessel/air.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/vessel/docks.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/vessel/own.rs` | `Src/Vessel/DeltaGlider/DGLua.cpp`, `Src/Vessel/ShuttleA/ShuttleALua.cpp` | — |
| `crates/orbiter-script/src/vessel/parts.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/vessel/places.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/vessel/shape.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/vessel/status.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-script/src/vessel.rs` | `Src/Module/LuaScript/LuaInterpreter/lua_vessel_mtd.cpp` | — |
| `crates/orbiter-sim/src/air.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Planet.cpp` | — |
| `crates/orbiter-sim/src/air_pilot.rs` | `Src/Vessel/DeltaGlider/AAPSubsys.cpp` | — |
| `crates/orbiter-sim/src/animations.rs` | `Src/Vessel/Common/Instrument.cpp` | — |
| `crates/orbiter-sim/src/arm.rs` | `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/MMU/mmu.cpp` | — |
| `crates/orbiter-sim/src/ascent.rs` | `Src/Vessel/Atlantis/Atlantis/AscentAP.cpp` | — |
| `crates/orbiter-sim/src/attachments.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/autopilots.rs` | `Src/Orbiter/Vessel.cpp` | modules that replace a program by their own (`clbkNavProcess`) |
| `crates/orbiter-sim/src/bases.rs` | `Src/Orbiter/Base.cpp`, `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Planet.cpp` | — |
| `crates/orbiter-sim/src/bay.rs` | `Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp` | the window with a picture of the panel |
| `crates/orbiter-sim/src/cabin.rs` | `Src/Vessel/DeltaGlider/PressureSubsys.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp` | — |
| `crates/orbiter-sim/src/cargo.rs` | `Src/Vessel/ShuttleA/ShuttleA.cpp` | — |
| `crates/orbiter-sim/src/celestials.rs` | `Src/Orbiter/Body.h`, `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Psys.cpp` | bodies that move by integration, which the original has planned and not finished |
| `crates/orbiter-sim/src/cockpit_light.rs` | `Src/Vessel/DeltaGlider/LightSubsys.cpp` | — |
| `crates/orbiter-sim/src/collisions.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/composites.rs` | `Src/Orbiter/SuperVessel.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-sim/src/cues.rs` | `Src/Orbiter/FlightRecorder.cpp`, `Src/Vessel/DeltaGlider/GearSubsys.cpp`, `Src/Vessel/ShuttleA/ShuttleA.cpp`, `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp` | `HUD` (the head-up display belongs to whoever watches), `CARGO GRAPPLE` (a line `ATTACH` or `DETACH` says the same) |
| `crates/orbiter-sim/src/damage.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Vessel/DeltaGlider/FailureSubsys.cpp` | — |
| `crates/orbiter-sim/src/displays/align.rs` | `Src/Orbiter/MfdAlign.cpp` | — |
| `crates/orbiter-sim/src/displays/ascent.rs` | `Src/Vessel/Atlantis/Atlantis/AscentAP.cpp` | — |
| `crates/orbiter-sim/src/displays/docking.rs` | `Src/Orbiter/MfdDocking.cpp` | a target whose name is typed |
| `crates/orbiter-sim/src/displays/hsi.rs` | `Src/Orbiter/MfdHsi.cpp` | — |
| `crates/orbiter-sim/src/displays/map.rs` | `Src/Orbiter/MfdMap.cpp`, `Src/Orbiter/VectorMap.cpp` | a target whose name is typed |
| `crates/orbiter-sim/src/displays/orbit.rs` | `Src/Orbiter/MfdOrbit.cpp` | — |
| `crates/orbiter-sim/src/displays/radios.rs` | `Src/Orbiter/MfdComms.cpp` | — |
| `crates/orbiter-sim/src/displays/surface.rs` | `Src/Orbiter/MfdSurface.cpp` | — |
| `crates/orbiter-sim/src/displays/sync.rs` | `Src/Orbiter/MfdSync.cpp` | — |
| `crates/orbiter-sim/src/displays/transfer.rs` | `Src/Orbiter/MfdTransfer.cpp` | a number of steps that is typed, and buttons for steps that are half as long |
| `crates/orbiter-sim/src/displays/vtol.rs` | `Src/Orbiter/MfdLanding.cpp` | — |
| `crates/orbiter-sim/src/displays.rs` | `Src/Orbiter/Mfd.cpp`, `Src/Orbiter/Pane.cpp` | more than twelve functions in a mode; displays in windows of their own |
| `crates/orbiter-sim/src/docking.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Psys.cpp` | ports that move with their ship's parts, and those that a module keeps closed |
| `crates/orbiter-sim/src/editing.rs` | `Src/Plugin/ScnEditor/Editor.cpp` | the window itself, which belongs to the program; pages that a ship brings along |
| `crates/orbiter-sim/src/engines.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Vesselstatus.cpp` | — |
| `crates/orbiter-sim/src/facts.rs` | `Src/Orbiter/DlgInfo.cpp` | — |
| `crates/orbiter-sim/src/feet.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp` | — |
| `crates/orbiter-sim/src/forces.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/ground.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/hud.rs` | `Src/Orbiter/Pane.cpp` | the brightness of the display; displays that a module draws itself |
| `crates/orbiter-sim/src/jump.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/lamps.rs` | `Src/Vessel/DeltaGlider/LightSubsys.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp` | — |
| `crates/orbiter-sim/src/lib.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Body.h` | — |
| `crates/orbiter-sim/src/loading.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/modules.rs` | `Orbitersdk/include/VesselAPI.h`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/noises.rs` | `Sound/XRSound/src/SoundPreSteps.cpp`, `Sound/XRSound/src/DefaultSoundGroupPreSteps.cpp`, `Sound/XRSound/src/AnimationState.h` | what goes on in real time and depends on the camera (the fans, the radio, the music, the radar), which is in `orbiter-view`; switching off the autopilots at a high time warp, which has nothing to do with sound |
| `crates/orbiter-sim/src/orders.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/outfit.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/panels/atlantis.rs` | `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp` | the brightness of the displays |
| `crates/orbiter-sim/src/panels/ball.rs` | `Src/Vessel/ShuttleA/attref.cpp`, `Src/Vessel/ShuttleA/adictrl.cpp`, `Src/Vessel/ShuttleA/adiball.cpp` | — |
| `crates/orbiter-sim/src/panels/cockpit.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Vessel/DeltaGlider/dg_vc_anim.h`, `Src/Vessel/DeltaGlider/DGSwitches.cpp`, `Src/Vessel/DeltaGlider/AerodynSubsys.cpp`, `Src/Vessel/DeltaGlider/DockingSubsys.cpp`, `Src/Vessel/DeltaGlider/FailureSubsys.cpp`, `Src/Vessel/DeltaGlider/FuelMfd.cpp`, `Src/Vessel/DeltaGlider/GearSubsys.cpp`, `Src/Vessel/DeltaGlider/HoverSubsys.cpp`, `Src/Vessel/DeltaGlider/HudCtrl.cpp`, `Src/Vessel/DeltaGlider/LightSubsys.cpp`, `Src/Vessel/DeltaGlider/MainRetroSubsys.cpp`, `Src/Vessel/DeltaGlider/MfdSubsys.cpp`, `Src/Vessel/DeltaGlider/PressureSubsys.cpp`, `Src/Vessel/DeltaGlider/RcsSubsys.cpp`, `Src/Vessel/DeltaGlider/ScramSubsys.cpp` | the dials and displays for the gimbals of the main engines and for the balance of the hover engines; the ways to hold an altitude; the cooling loop; the brightness of the head-up display, and the switch that folds it away |
| `crates/orbiter-sim/src/panels/glider.rs` | `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Vessel/DeltaGlider/AerodynSubsys.cpp`, `Src/Vessel/DeltaGlider/AAPSubsys.cpp`, `Src/Vessel/DeltaGlider/AirlockSwitch.cpp`, `Src/Vessel/DeltaGlider/DockingSubsys.cpp`, `Src/Vessel/DeltaGlider/FailureSubsys.cpp`, `Src/Vessel/DeltaGlider/FuelMfd.cpp`, `Src/Vessel/DeltaGlider/GearSubsys.cpp`, `Src/Vessel/DeltaGlider/HoverSubsys.cpp`, `Src/Vessel/DeltaGlider/HudCtrl.cpp`, `Src/Vessel/DeltaGlider/LightSubsys.cpp`, `Src/Vessel/DeltaGlider/MainRetroSubsys.cpp`, `Src/Vessel/DeltaGlider/MfdSubsys.cpp`, `Src/Vessel/DeltaGlider/PressureSubsys.cpp`, `Src/Vessel/DeltaGlider/RcsSubsys.cpp`, `Src/Vessel/DeltaGlider/ScramSubsys.cpp` | the dials and displays for the gimbals of the main engines and for the balance of the hover engines; the cooling loop; the brightness of the head-up display |
| `crates/orbiter-sim/src/panels/readings.rs` | `Src/Vessel/Common/Instrument.cpp`, `Src/Vessel/DeltaGlider/FailureSubsys.cpp` | — |
| `crates/orbiter-sim/src/panels/shuttle_a/room.rs` | `Src/Vessel/ShuttleA/ShuttleA.cpp` | — |
| `crates/orbiter-sim/src/panels/shuttle_a/texts.rs` | `Src/Vessel/ShuttleA/ShuttleA.cpp`, `Src/Vessel/ShuttleA/adictrl.cpp`, `Src/Vessel/ShuttleA/needlepair.cpp` | — |
| `crates/orbiter-sim/src/panels/shuttle_a.rs` | `Src/Vessel/ShuttleA/ShuttleA.cpp`, `Src/Vessel/ShuttleA/InstrVs.cpp`, `Src/Vessel/ShuttleA/adiball.cpp`, `Src/Vessel/ShuttleA/adictrl.cpp`, `Src/Vessel/ShuttleA/airlockswitch.cpp`, `Src/Vessel/ShuttleA/auxpodctrl.cpp`, `Src/Vessel/ShuttleA/dockcvrswitch.cpp`, `Src/Vessel/ShuttleA/gearswitch.cpp`, `Src/Vessel/ShuttleA/hudbutton.cpp`, `Src/Vessel/ShuttleA/mfdbutton.cpp`, `Src/Vessel/ShuttleA/navbutton.cpp`, `Src/Vessel/ShuttleA/needlepair.cpp`, `Src/Vessel/ShuttleA/payloadctrl.cpp`, `Src/Vessel/ShuttleA/rcsswitch.cpp`, `Src/Vessel/ShuttleA/sliderpair.cpp`, `Src/Vessel/ShuttleA/switches.cpp` | — |
| `crates/orbiter-sim/src/panels/texts.rs` | `Src/Vessel/DeltaGlider/FuelMfd.cpp`, `Src/Vessel/DeltaGlider/HoverSubsys.cpp`, `Src/Vessel/DeltaGlider/MfdSubsys.cpp`, `Src/Vessel/DeltaGlider/PressureSubsys.cpp`, `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp` | — |
| `crates/orbiter-sim/src/panels/workbench.rs` | `Src/Vessel/Common/Instrument.cpp` | — |
| `crates/orbiter-sim/src/panels.rs` | `Src/Vessel/Common/Instrument.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `Src/Orbiter/Panel2D.cpp`, `Src/Orbiter/VCockpit.cpp` | areas that repaint their texture themselves |
| `crates/orbiter-sim/src/parachutes.rs` | `Src/Vessel/ShuttleA/ShuttleA_PL/ShuttleA_pl.cpp` | — |
| `crates/orbiter-sim/src/pilot.rs` | `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/playback.rs` | `Src/Orbiter/FlightRecorder.cpp`, `Src/Orbiter/SuperVessel.cpp` | — |
| `crates/orbiter-sim/src/pods.rs` | `Src/Vessel/ShuttleA/ShuttleA.cpp` | — |
| `crates/orbiter-sim/src/predictions.rs` | `Src/Orbiter/MfdTransfer.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-sim/src/radiation.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-sim/src/radio.rs` | `Src/Orbiter/Vessel.cpp`, `Src/Orbiter/Nav.cpp` | — |
| `crates/orbiter-sim/src/ramjets.rs` | `Src/Vessel/DeltaGlider/ScramSubsys.cpp`, `Src/Vessel/DeltaGlider/MainRetroSubsys.cpp`, `Src/Vessel/DeltaGlider/DeltaGlider.cpp` | — |
| `crates/orbiter-sim/src/recorder.rs` | `Src/Orbiter/FlightRecorder.cpp`, `Src/Orbiter/Orbiter.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/session.rs` | `Src/Orbiter/Orbiter.cpp` | — |
| `crates/orbiter-sim/src/ships.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Psys.cpp` | — |
| `crates/orbiter-sim/src/stack.rs` | `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp`, `Src/Vessel/Atlantis/Atlantis/AscentAP.cpp`, `Src/Vessel/Atlantis/Atlantis_SRB/Atlantis_SRB.cpp`, `Src/Vessel/Atlantis/Atlantis_Tank/Atlantis_Tank.cpp` | the end of a tank that has fallen below the mean radius (it stays where it comes down) |
| `crates/orbiter-sim/src/turning.rs` | `Src/Orbiter/Rigidbody.cpp`, `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-sim/src/vessels.rs` | `Src/Orbiter/Vessel.cpp` | — |
| `crates/orbiter-view/src/camera.rs` | `Src/Orbiter/Camera.cpp`, `Src/Orbiter/Orbiter.cpp` | — |
| `crates/orbiter-view/src/displays.rs` | `Src/Orbiter/Defpanel.cpp`, `Src/Orbiter/Pane.cpp` | larger and smaller displays |
| `crates/orbiter-view/src/hud.rs` | `Src/Orbiter/Pane.cpp`, `Src/Vessel/Atlantis/Atlantis/Atlantis.cpp` | the brightness of the display; displays that a module draws itself |
| `crates/orbiter-view/src/input.rs` | `Src/Orbiter/Keymap.cpp`, `Src/Orbiter/Keymap.h` | writing the file `keymap.cfg` when the program ends |
| `crates/orbiter-view/src/landmarks.rs` | `Src/Orbiter/Planet.cpp` | the shapes of the marks; a choice of single lists |
| `crates/orbiter-view/src/saving.rs` | `Src/Orbiter/Camera.cpp`, `Src/Orbiter/Pane.cpp` | — |
| `crates/orbiter-view/src/sound/cabin.rs` | `Sound/XRSound/src/SoundPreSteps.cpp`, `Sound/XRSound/src/DefaultSoundGroupPreSteps.cpp` | — |
| `crates/orbiter-view/src/sound/library.rs` | `Sound/XRSound/src/DefaultSoundGroupPreSteps.cpp` | music in the order of the names |
| `crates/orbiter-view/src/sound/speaker.rs` | `Sound/XRSound/src/XRSoundEngine.cpp` | irrKlang and miniaudio, the libraries behind the original. We have Kira |
| `crates/orbiter-view/src/sound.rs` | `Sound/XRSound/src/VesselXRSoundEngine.cpp`, `Sound/XRSound/src/XRSoundEngine.cpp` | — |
<!-- ported:end -->
