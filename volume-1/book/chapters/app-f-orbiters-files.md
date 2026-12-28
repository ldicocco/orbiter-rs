# Appendix F · Orbiter's Files

The formats that this port reads, as far as Volume 1 needs them. Meshes and textures are described
in Volume 2, Chapter 6, and terrain tiles in Volume 3, Appendix C. The User Manual, Appendices B and
C describe the same files for people who only want to edit them.

## Common rules

- Text, one item per line: `Key = Value`. Upper and lower case do not matter, neither in keys nor in
  file names.
- A semicolon begins a comment.
- The order of items does not matter, except in lists. If a key appears twice, the first one counts.
  A line `END_PARSE` hides everything after it.
- Lists are enclosed by `BEGIN_NAME` and `END_NAME`.
- A number is as long as it can be, and what follows it is ignored: `39.5s` is 39.5. `TRUE` and
  `FALSE` are the truth values. In our port, a value that should be a number and does not begin like
  one is an error with the name of the file and the line. The original takes the default.
- Vectors are three numbers separated by spaces.

## Folders

| Folder | Contents |
|---|---|
| `Config/` | planetary systems and celestial bodies; `Config/<Planet>/Base/` their surface bases |
| `Config/Vessels/` | classes of ships |
| `Scenarios/` | scenarios, in subfolders |
| `Meshes/` | shapes of ships and buildings, `.msh` |
| `Textures/`, `Textures2/` | images `.dds`, and surface tiles of planets |
| `GravityModels/` | coefficients of gravity fields, `.tab` |
| `Script/` | Lua scripts |
| `Flights/` | recorded flights |

## A planetary system: `Sol.cfg`

```text
Name = Sol
Star1 = Sun
Planet1 = Mercury
Planet3 = Earth
Earth:Moon1 = Moon
Planet4 = Mars
Mars:Moon1 = Phobos
```

`StarN`, `PlanetN` and `<Planet>:MoonN` name the configuration files of the bodies.

## A celestial body: `Earth.cfg`

| Key | Meaning | Unit |
|---|---|---|
| `Name`, `Module` | name; the DLL that computes its path and atmosphere | |
| `Mass`, `Size` | mass and mean radius | kg, m |
| `AlbedoRGB` | color as seen from afar | |
| `ErrorLimit` | terms of the series that are smaller are left out: a share of the distance | |
| `SamplingInterval` | time between two evaluations of the series; a curve connects them (Chapter 11) | s |
| `EllipticOrbit`, `HasElements` | use a Kepler orbit; elements follow | |
| `SemiMajorAxis`, `Eccentricity`, `Inclination`, `LongAscNode`, `LongPerihelion`, `MeanLongitude`, `Epoch` | the elements | m, –, rad |
| `ElReference` | their frame: `ParentEquator` or the ecliptic | |
| `JCoeff` | coefficients of the oblate shape, $J_2$ first. They refer to the *mean* radius `Size`, while most tables use the radius of the equator (Chapter 15) | |
| `GravModelPath`, `GravCoeffCutoff` | file in `GravityModels/`, and the highest degree to use. Without the second one, the first is ignored | |
| `SidRotPeriod`, `SidRotOffset` | period of rotation; angle at the reference date | s, rad |
| `Obliquity`, `LAN`, `LAN_MJD` | tilt of the axis; its direction; the date for which it holds | rad, rad, MJD |
| `PrecessionPeriod`, `PrecessionObliquity`, `PrecessionLAN` | the slow turn of the axis, and around what | days, rad, rad |
| `AtmPressure0`, `AtmDensity0`, `AtmGasConstant`, `AtmGamma`, `AtmAltLimit` | the simple atmosphere | Pa, kg/m³, J/(kg K), –, m |
| `AtmColor0`, `AtmHorizonAlt`, `AtmHazeExtent` ... | how the air looks | |
| `MinElevation`, `MaxElevation`, `ElevationResolution` | limits of the terrain | m |
| `CloudAlt`, `CloudRotPeriod`, `CloudShadowDepth` | clouds | m, s, – |
| `RingMinRadius`, `RingMaxRadius` | rings | radii |
| `MaxPatchResolution`, `TileFormat` | surface textures | |

Lists: `BEGIN_SURFBASE` (folders with bases), `BEGIN_OBSERVER` (places for spectators),
`BEGIN_NAVBEACON` (radio beacons).

## A field of gravity: `GravityModels/*.tab`

The format is SHADR, in which NASA publishes such fields. Numbers are separated by commas. The first
line describes the whole field:

| Place | Meaning | Unit |
|---|---|---|
| 1, 2 | the radius and the gravitational parameter to which the coefficients refer | km, km³/s² |
| 3 | the error of the parameter | km³/s² |
| 4, 5 | the highest degree and the highest order | |
| 6 | 1, if the coefficients are normalized | |
| 7, 8 | latitude and longitude of reference | degrees |

Every other line has a degree $n$, an order $m$, the coefficients $C _{nm}$ and $S _{nm}$, and the
errors of both. The lines are sorted by degree, then by order, and begin with $n = 1$. The extension
of the file is `.tab`, `.sha` or `.a01`; it does not matter.

## A series for a planet or a moon

The coefficients of the orbital theories are in `Config/<body>/Data/`, one format for each theory:
`Vsop87B.dat` and `Vsop87E.dat` (Chapter 11), `ELP82.dat`, `ephem_e15.dat` and `tass17.dat` (Chapter
12). They are tables of numbers without keys, made once and not meant to be edited.

## A scenario: `*.scn`

```text
BEGIN_DESC
Text that the launchpad shows.
END_DESC

BEGIN_ENVIRONMENT
  System Sol
  Date MJD 52006.7485132526
END_ENVIRONMENT

BEGIN_FOCUS
  Ship GL-NT
END_FOCUS

BEGIN_CAMERA ... END_CAMERA
BEGIN_HUD ... END_HUD
BEGIN_MFD Left ... END_MFD

BEGIN_SHIPS
GL-NT:Deltaglider
  STATUS Landed Moon
  ...
END
END_SHIPS
```

There is no `=` here: a line is a key followed by its values. Descriptions may also be HTML
(`BEGIN_HYPERDESC`) or a link to a help file (`BEGIN_URLDESC`). A date is given as `MJD`, `JD` or
`JE` (Julian epoch, such as 2000.0). Without a date the scenario starts now.

A ship begins with `Name:Class` and ends with `END`.

| Line | Meaning |
|---|---|
| `STATUS Orbiting Earth` | in space, with this reference body |
| `STATUS Landed Earth` | on the ground |
| `RPOS x y z`, `RVEL x y z` | position and velocity relative to the body, in m and m/s, in the axes of the ecliptic |
| `ELEMENTS a e i Ω ϖ L t` | instead of these, an orbit: m, –, four angles in degrees, MJD |
| `AROT x y z` | attitude as three angles, in degrees |
| `VROT x y z` | angular velocity, in degrees per second |
| `POS lng lat`, `HEADING h`, `ALT a` | place, compass direction and altitude on the ground |
| `BASE name:pad` | the landing pad |
| `FUEL f`, `PRPLEVEL i:f ...` | how full the tanks are, from 0 to 1 |
| `THLEVEL i:f ...` | setting of the engines |
| `DOCKINFO i:j,name ...` | dock number `i` is connected to dock `j` of a ship |
| `ATTACHED i:j,name` | attached to a parent |
| `NAVFREQ`, `XPDR`, `IDS` | radio settings, in steps of 0.05 MHz above 108 MHz |

Everything else belongs to the class of the ship, for example `GEAR` and `NOSECONE` of the
Delta-glider. The port keeps lines that it does not understand and writes them back.

## A class of ships: `Config/Vessels/*.cfg`

| Key | Meaning | Unit |
|---|---|---|
| `Module` | the DLL with the ship's behavior; missing for simple ships | |
| `BaseClass` | take everything from another class first | |
| `MeshName`, `Size`, `Mass`, `MaxFuel` | shape, radius, mass without fuel, fuel | , m, kg, kg |
| `Isp` | speed of the exhaust, called specific impulse | m/s |
| `MaxMainThrust`, `MaxRetroThrust`, `MaxHoverThrust`, `MaxAttitudeThrust` | thrust | N |
| `Inertia`, `CrossSections`, `RotResistance` | moments of inertia per mass; areas; damping | m², m², – |
| `TouchdownPoints` | three points on which it stands | m |
| `CameraOffset` | the pilot's eyes | m |
| `DockRef`, `DockDir`, `DockRot` or `BEGIN_DOCKLIST` | docks: place, direction, up | m |
| `BEGIN_ATTACHMENT` | points for payloads | m |

Most ships of the original need more than that and are written in C++. Those cannot be loaded. They
have to be ported, one by one (Volume 4), and only their meshes and configuration files are used.
