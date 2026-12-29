# Appendix F · Coming from Orbiter

> [!NOTE]
> **Status.** Everything in the sections about flying is true today, in space, in air and on the
> ground. Panels, sound, the launchpad, saving, joysticks and extensions are still missing. Chapter
> 1 has the current state, and Volume 1, Appendix G says which part of the original went where.

You know the original Orbiter, perhaps for twenty years. Then you know most of orbiter-rs as well:
the same physics, the same instruments, the same scenarios, nearly the same keys. This appendix says
what stays, what changes, and what you will miss.

## What stays the same

- **The physics.** Gravity of all bodies at once, gravity fields that are not round, the same
  integrators, the same air models. The results are compared with those of the original's own code,
  number by number. A maneuver that you know by heart works here with the same values. Gravity
  fields are off, as in the original at first; the setting that switches them on comes with M5
  (Appendix C).
- **The instruments.** All standard MFDs with the same letters, buttons and abbreviations, and the
  three modes of the head-up display.
- **The keys of the ship.** Everything on the numeric keypad, `[` `]` `;` `'`, `L`, `A`, `H`, `T`,
  `R`, and both `Shift` keys for the two MFDs (Appendix A).
- **The ships.** Delta-glider, Shuttle-A, Shuttle-PB, Dragonfly, Atlantis and the stations with
  their masses, engines and frequencies (Chapter 26).
- **Scenarios and configuration files.** `.scn` and `.cfg` files are read in the original format,
  also those that you wrote yourself, as long as their ships exist here (Appendices B and C).

## What is different

| Subject | Original | orbiter-rs |
|---|---|---|
| Systems | Windows | macOS, Linux and Windows |
| Language and engine | C++, own graphics clients | Rust, Bevy |
| Add-ons | DLL modules | Rust plugins and Lua scripts; no DLLs |
| Graphics | built-in client, D3D9 client | one renderer |
| Launchpad | a Windows dialog | a screen of the program (M5) |
| Without a ship | not possible | the solar system, with a list of bodies and a bar for the date |
| Dialogs | Windows dialogs | windows inside the picture |
| Keyboard | a keyboard with a numeric keypad | also a compact layout for notebooks: hold the space bar (Chapter 10) |
| Units and numbers in files | the same | the same |

### Add-ons

This is the largest difference, and it will hurt. An add-on for Orbiter with its own ship is usually
a DLL: a piece of a Windows program that expects to find the original around it. It cannot run on
another system and in another program. So there will be **no** XR ships, no AMSO and no NASSP,
unless somebody rewrites them.

What can be taken over are the parts without a program: scenarios, ships that consist only of a
configuration file, bases, meshes, textures and planets. Lua scripts are planned for Volume 4; how
much of the original's script functions will be there is not decided.

> [!IMPORTANT]
> An add-on belongs to its author. That a file can be read does not mean that you may pass it on.
> Look into its license first.

### Where the numbers differ on purpose

orbiter-rs does not copy known mistakes. If a result differs from the original on purpose, it is
written down. Seven cases matter for pilots:

- **The clock.** If a scenario has no date, the original starts with your computer's time. It adds a
  fixed 66.184 seconds to change it to the uniform time of astronomy. That was right between 2009
  and 2012; since 2017 the correct value is 69.184. orbiter-rs uses the table of leap seconds. The
  difference of three seconds moves the ISS by 23 kilometers. Scenarios with a date are not
  affected.
- **The date on the screen.** The original cuts off fractions of a second, and because of rounding
  about half of all full seconds appear one second too early. Before 17 November 1858 its hours are
  negative. In orbiter-rs both are repaired.
- **Distances on the ground.** If two places have exactly the same latitude, the original takes the
  difference of their longitudes for the distance. At 60 degrees north this is twice the way along
  the parallel. orbiter-rs computes the shortest way.
- **Weak pulls.** The original keeps a list of bodies for every ship, and leaves out what pulls with
  less than a millionth of the whole. But such a body still moves the Earth. For a satellite near
  the Earth this is Jupiter. A geostationary satellite is 2 kilometers off after a month, and 319
  kilometers after a year. orbiter-rs counts every body for every ship, always.
- **Missing or damaged files.** If a file of gravity is missing, the original writes a line into its
  log, and the planet becomes a ball. If a number in a configuration file is no number, it takes a
  default without a word. A planet without a mass gets one kilogram. orbiter-rs tells you which file
  and which line are wrong.

- **Long steps.** At a high time warp, both programs move a ship along its perfect ellipse when a
  step is longer than a hundredth of a revolution. The original also contains the better way,
  Encke's method, but it is switched off. We found three mistakes in it. One of them is still
  active: if an engine runs at a high warp, the ship gets the right speed, but it is not where this
  speed should have brought it. The port has a repaired version, tested but not yet chosen
  (Volume 1, Chapter 18).
- **Mountains.** The original computes the slope of the ground twice as steep as it is, so a ship on
  a gentle hill slides away. Here a slope is what the map says, and a ship that is put onto it
  stands along it and not upright.

The rest is too small to notice in the cockpit. We list it for people who compare digits:

- The elements of an orbit are computed with other formulas, which keep more digits for round orbits
  and for orbits in the plane of the equator. The place on a path that leaves a planet very fast is
  also found where the original gives up too early.
- Between two calculations, planets move along a smooth curve. The original chooses its points when
  the simulation gets there, so the last digits depend on your frame rate. Here the points are
  always at the same times, and a flight can be repeated exactly.
- The speed of the Moon has a small mistake in the original: 50 *micrometers* per second for every
  century before or after the year 2000.
- Jupiter and Saturn also move a little around their moons. The sum over all moons differs by 300
  meters and by 3 kilometers from the original's short formulas.
- Orbits of moons that are given on the equator of their planet use the equator of the date of these
  numbers, not that of the day on which you start.
- For planets that are described by the few numbers `JCoeff`, all of them count. The original uses
  the first three at most, and stops at a very small one.
- During one step, a planet moves along a curve that fits its places and speeds at both ends. The
  original halves the step several times and uses the places only.
- A saved scenario keeps every line of the file from which the flight began, also comments and
  settings that nobody understands, and changes only the lines about things that have changed. The
  original writes a new file. Positions are saved with all digits and not in millimeters, so a
  flight that is saved and loaded goes on exactly as it would have.
- Folders of bases that belong to a certain kind of scenario (`CONTEXT`) are never used yet. Those
  for a certain time are.

### What is different when you fly

You will notice these in the cockpit:

- **Choosing something.** Where the original opens a small window for a name or a number, the
  display itself shows a list, with the nearest things first, and you press a digit. You cannot type
  a name yet (Chapter 14).
- **Two displays, two memories.** Each display keeps the settings of its own modes. In the original
  a mode on the right begins with what was set last on the left.
- **Orbit MFD.** The reference follows the body that pulls most, until you choose one yourself. In
  the original this needs `AR` first.
- **Sync Orbit MFD.** The original computes the angle between two orbits from their elements, which
  is not exact if the planes are different, and one of its angles has a wrong sign. Both are
  repaired. The list grows in steps of five.
- **Transfer MFD.** It has 12 buttons instead of 14. `STP` makes the steps twice as long, and after
  the longest ones it returns to the shortest. The path begins again after each change of the plan,
  so you need `UPD` only if you want it anew. A new line `Min` says how close it comes to the
  target. And the path begins when the burn is planned, from the place where the ship will be then.
  In the original it begins there, but at the present time, and near the Moon this makes a
  difference of more than a thousand kilometers (Volume 2, Chapter 17).
- **Docking MFD.** The sideways velocities stay right while the ship turns. `TGT` takes the free
  port of a ship that is nearest to you.
- **Docking.** A port catches a ship at every time warp, and it notices each ship in each step. Like
  the original it does not ask how fast you are. With the option `--strict-docking` it does.
- **Undocking.** If several ports are in use, `Ctrl`+`D` opens the first one, without a question.
- **Two ships as one.** When ships dock, their common momentum and rotation stay as they were,
  however many there are. The heavy ship keeps its place, and the light one moves to it. In the
  original it is the one that was asked first, so a station can jump.
- **Autopilots.** They stay calm at a high time warp. When ships are docked, they reckon with the
  mass of all of them. Kill rotation has a wrong sign in the original, which nobody notices in
  flight. If *level* is on and you press `Numpad 5`, the ship first stops turning and then levels
  itself. In the original both happen at once. And the autopilots leave a ship alone that stands on
  the ground.
- **Head-up display.** When you turn your head, all of it stays in view, not only the marks for
  directions. The gates before a port are cut off at the edge of the window and do not disappear. A
  ship that does not move has no velocity mark.
- **Cargo.** A load on a turning ship has the velocity of its own place, so it flies off in the
  right direction when you let it go. A ship that is docked somewhere cannot become a load.
- **Other ships.** Ships that the port cannot fly yet are there, in their own shape, but nothing on
  them moves and nobody can sit in them.

### In air and on the ground

- **Air.** The model of the Earth's air is that of the original, together with the mistakes in its
  tables. A repaired version is there, too, for people who want to know (Volume 3, Appendix B).
  There is no wind yet, and nothing breaks or burns.
- **High time warp in air.** The forces of the air are computed again for each part of a long step,
  so a ship does not tumble only because the time runs faster.
- **Wheels and struts.** They are the springs of the original, with the same friction. The friction
  counts for each foot and does not depend on your frame rate, and neither does the moment at which
  a ship comes to rest. The nose wheel cannot be steered; use the rudders and the wheel brakes, as
  in the original.
- **Collisions.** Ships that hit each other bounce and turn, as in the original. Here a fast ship
  cannot jump through another one between two pictures. Near a docking port a contact is forgiven,
  and two ships that begin inside each other may leave without being thrown away. Buildings are
  solid, too.
- **Bases.** A word that the program does not know in a file of a base is reported and skipped, and
  the objects after it are still there. The lamps of runways stand on the ground. In the original
  some of them are under it. The posts of railways reach down to the ground, also on a hill.
- **Radio.** All antennas count as standing at sea level. That changes the distance to a beacon by a
  few meters, and by more only if you are close to one in the mountains.
- **Map MFD.** The list of targets shows bases, ships and moons together. The dim line, where you
  have been, begins when the display does.
- **VOR/VTOL MFD.** A mark that is outside the circle stays at its edge.
- **Align Planes MFD on the ground.** South of the equator the original exchanges the names of the
  two moments at which you can launch. The times are the same.

### What you see

- **The sky.** Its color is computed from the air, the light and the height, and not taken from the
  colors in the file of the planet. So `AtmColor0` and its relatives do nothing. Venus has no
  visible air yet.
- **Dusk.** The camera opens slowly when it gets dark, like an eye. The option `--exposure` makes
  the picture brighter or darker (Appendix C).
- **Clouds, shadows and rings.** Clouds have shadows, the Moon turns red in the shadow of the Earth,
  and the rings of Saturn darken the planet. How dark a shadow is follows from the sky, and not from
  `ShadowDepth`.
- **Fire and smoke.** Trails have no holes at high speed, and smoke spreads on the ground. The glow
  of a reentry begins much earlier than in the original, but only where the air can really become
  hot enough. Flames do not light the ship or the ground yet.

### Only in the digits

These differences show only when you compare numbers:

- The mass of a ship is that of the middle of each step while it burns, and an engine stops exactly
  when its tank is empty. A long burn ends within one meter per second of the original's.
- The attitude of a turning ship is computed without the small corrections that the original makes
  in every step. At a high time warp a step is cut into up to 1,000 parts instead of 10.
- Ships on the ground turn with their planet, and their rotation says so.
- A docked group of ships has its full moment of inertia. The original keeps three of the six
  numbers.
- Radio signals end sharply at their range. In the original dice decide near the limit.
- A key acts in the picture in which you press it, and not in the next one.
- In `keymap.cfg`, `LCTRL` and `RCTRL` mean either `Ctrl` key.
- A scenario also saves which autopilots are working, and empty tanks as empty. The numbers in the
  line `SIMORBIT` of old scenarios are understood as they were meant (Appendix B).
- If a file with the shape of a ship has a mistake, the program names the file and the line.

### The camera

It has some differences, too:

- The left mouse button turns the view as well as the right one. The arrow keys work without `Ctrl`
  outside and without `Alt` in the cockpit, because `Ctrl` with an arrow changes between desktops on
  a Mac.
- A scenario that says nothing about the camera begins outside.
- When you go to another target, the camera flies there and turns on the way. The original turns at
  once and then moves evenly in meters, which would be over in the first instant between planets.
- With the mode for absolute directions, a jump to another date never turns the picture upside down.
- How quickly the camera starts to turn does not depend on the speed of your computer.

And the program starts without a ship, and even without the original's files.

One thing is strange, and we have *not* changed it. The real Jupiter turns once in 10 hours. The
original's classic configuration file says 3 hours 45, with a comment that this is not an accident,
and the newer file for SPICE has the right time. orbiter-rs reads the classic file as it is. The
number changes the clouds below you and the height of a synchronous orbit, not the flight to
Jupiter.

### Planets: VSOP87 first, SPICE later

The newest version of the original can take the positions of planets and moons from SPICE, the data
of NASA's navigators. orbiter-rs begins with the classic theories, VSOP87 for the planets and ELP82
for the Moon, as the original did for most of its history. SPICE follows with Volume 4. For flights
inside the solar system you will not notice a difference in the cockpit. An exact comparison with a
scenario from the newest original can differ by a few kilometers.

## Moving in

1. **Keep your installation.** orbiter-rs only reads its files, and you can point it to the folder
   of the original for scenarios and textures (Chapter 2).
2. **Try your favorite scenario.** Today you can fly its Delta-gliders and Shuttle-PBs. Other ships
   appear if their files are there, and wait for a later version.
3. **Check the keys on a notebook.** Without a numeric keypad you need the space bar or an external
   keyboard. Chapter 10 has the details.
4. **Recordings.** Playing old recordings back is planned for M5 (Chapter 8).
5. **Report what feels different.** You know how the original behaves, and this knowledge is rare. A
   short scenario and two numbers, the original's and ours, are the best possible report.

## Habits from other versions

If your last version was Orbiter 2006 or 2010, some things are new to you because the original
itself has changed:

- Since 2016 planets have real mountains. Altitude above the *mean radius* and above the *ground*
  are now different numbers, and Brighton Beach lies 2.5 kilometers below zero.
- A ship can touch the ground with many points instead of three: it can tip over and slide down a
  hill.
- The textures of the planets are much larger and stored in a different form.
- XRSound is part of the 2024 version; the older OrbiterSound was an add-on.

## Will it replace the original?

No, and it does not want to. The original has twenty-five years of add-ons and a community that
develops it. If you have Windows and want to fly Apollo with every switch, stay there. If you have a
Mac or Linux, if you want to read how it all works, or if you want to build something yourself in
Rust, you are right here.
