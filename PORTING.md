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
| `crates/orbiter-core/src/almanac.rs` | `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Psys.cpp` | bodies that move by integration, which the original has planned and not finished; the theories of small moons that exist only as programs for 32-bit Windows |
| `crates/orbiter-core/src/config.rs` | `Src/Orbiter/Config.cpp`, `Src/Orbiter/Util.cpp` | the settings of the program, which are in the same file |
| `crates/orbiter-core/src/constants.rs` | `Src/Orbiter/Astro.h`, `Orbitersdk/include/OrbiterAPI.h` | the functions of `Astro.h`, which are in `dates.rs` and `frames.rs` |
| `crates/orbiter-core/src/dates.rs` | `Src/Orbiter/Astro.h`, `Src/Orbiter/Astro.cpp` | `FloatStr`, `SciStr` and `DistStr`, which write numbers for the instruments (Volume 2, Chapter 10); `Obliquity`, which nobody calls; the frames (`frames.rs`) |
| `crates/orbiter-core/src/e15.rs` | `Src/Celbody/Galsat/Lieske.cpp`, `Src/Celbody/Galsat/Galsat.cpp` | `barcor`, the way from Jupiter to the barycenter, which follows from the masses of the moons |
| `crates/orbiter-core/src/elements.rs` | `Src/Orbiter/Element.cpp`, `Src/Orbiter/Element.h` | the values that change with time (`Update`), which are results here and not fields; reading elements from a file (Volume 1, Chapter 10); `PlaneCoeffs`, which is the angular momentum |
| `crates/orbiter-core/src/elp82.rs` | `Src/Celbody/Moon/ELP82.cpp`, `Src/Celbody/Moon/Moon.cpp` | the terms for the tides, relativity and the pulls of the planets; the original has the first two switched off and never had the third |
| `crates/orbiter-core/src/ephemeris.rs` | `Orbitersdk/include/CelBodyAPI.h`, `Src/Celbody/Vsop87/Vsop87.cpp` | the flags that describe the answer in every call; here the type of the answer is always the same |
| `crates/orbiter-core/src/files.rs` | `Src/Orbiter/Config.cpp` | the settings that move the folders elsewhere |
| `crates/orbiter-core/src/frames.rs` | `Src/Orbiter/Body.h`, `Src/Orbiter/Body.cpp`, `Src/Orbiter/Vesselbase.cpp`, `Src/Orbiter/Vecmat.h`, `Src/Orbiter/Vecmat.cpp`, `Src/Orbiter/Astro.cpp` | vectors, matrices and quaternions, which come from `glam` (`tests/vecmat.rs` compares them with the original's); `Equ2Ecl` and `Ecl2Equ`, which are a [`turn`]; everything in these files that is not geometry |
| `crates/orbiter-core/src/gravity.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Vecmat.h`, `Src/Orbiter/Celbody.cpp` | the positions of the bodies inside a step (`InterpolatePosition`), which come with the world made of entities (Volume 1, Chapter 17) |
| `crates/orbiter-core/src/harmonics.rs` | `Src/Orbiter/PinesGrav.cpp`, `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp` | — |
| `crates/orbiter-core/src/integrators.rs` | `Src/Orbiter/BodyIntegrator.cpp`, `Src/Orbiter/Rigidbody.cpp` | the rotation, which only needs another [`Motion`] (Volume 2, Chapter 2); Encke's method (Volume 1, Chapter 18); the integrators that the original calls deprecated |
| `crates/orbiter-core/src/kepler.rs` | `Src/Orbiter/Element.cpp`, `Src/Orbiter/Element.h` | the memory of the last solution (`priv_ea0`), which is an argument here |
| `crates/orbiter-core/src/rotation.rs` | `Src/Orbiter/Celbody.cpp` | the turn between the node on the plane of precession and that on the ecliptic (`rotation_off`), which disappears when the turns are multiplied as they are |
| `crates/orbiter-core/src/scenario.rs` | `Src/Orbiter/State.cpp`, `Src/Orbiter/Vesselstatus.cpp` | everything else that a scenario contains (Volume 1, Chapter 19) |
| `crates/orbiter-core/src/sources.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Rigidbody.cpp` | the list that a ship keeps and renews every minute; here it is made anew for every step |
| `crates/orbiter-core/src/system.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Celbody.cpp`, `Src/Orbiter/Element.cpp` | what only the picture needs (Volume 1, Chapter 21); atmospheres (Volume 3); surface bases (Volume 3) |
| `crates/orbiter-core/src/tass17.rs` | `Src/Celbody/Satsat/Tass17.cpp`, `Src/Celbody/Satsat/Satsat.cpp` | the way from Saturn to the barycenter, which follows from the masses of the moons; `edered`, which is an [`Orbit`] |
| `crates/orbiter-core/src/time.rs` | `Src/Orbiter/TimeData.h`, `Src/Orbiter/TimeData.cpp` | the counter of frames per second (Bevy measures it) |
| `crates/orbiter-core/src/vsop87.rs` | `Src/Celbody/Vsop87/Vsop87.cpp`, `Src/Celbody/Vsop87/Vsop87.h` | — |
| `crates/orbiter-sim/src/lib.rs` | `Src/Orbiter/Psys.cpp`, `Src/Orbiter/Body.h` | everything but the order of an update (`PlanetarySystem::Update`) and its two states (`S0`, `S1`); the bodies and forces come with Volume 1, Part IV |
<!-- ported:end -->
