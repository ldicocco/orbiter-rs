# Appendix F · Coming from Orbiter

You know the original Orbiter, perhaps for twenty years. Then you know most of orbiter-rs as well:
the same physics, the same instruments, the same scenarios, nearly the same keys. This appendix says
what stays, what changes, and what you will miss.

## What stays the same

- **The physics.** Gravity of all bodies at once, gravity fields that are not round, the same
  integrators, the same air models. The results are compared with those of the original's own code,
  number by number. A maneuver that you know by heart works here with the same values. Gravity
  fields are off, as in the original at first. A setting switches them on (Appendix C).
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
| Launchpad | a Windows dialog, and a second window for the flight | the first page of the program, in the same window |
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
configuration file, bases, meshes, textures and planets. In the original you unpack such an add-on
into the folder of the program, and its files mix with all others. Here every add-on stays in a
folder of its own in *Add-ons*, and a switch turns it off (Chapter 4).

The plugins that come with the original are such programs, too. The scenario editor, the performance
meter, the sound and the scripts are a part of orbiter-rs. *TransX*, MFDs in windows of their own,
the remote control for the engines of other ships, the graphs of flight data and head tracking are
missing.

**Scripts in Lua** run here, and so do ships that are scripts (Chapter 8). All scripts of the
original work, except those that draw. About 400 of its functions are there. What is missing are
pictures, panels and MFDs that a script draws, meshes that it changes, sounds, and lamps. Appendix B
of Volume 4 has the whole list.

For a new ship there is a file that says more than a `.cfg` file can: thrusters, wings, doors, lamps
and tanks (Appendix C). Only what such a file cannot say needs a program, and this is a crate in
Rust, not a DLL (Volume 4, Chapter 10).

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
  speed should have brought it. The port has a repaired version, but it does not use it by itself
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
- The original's theory for the moons of Saturn gives speeds that do not fit its places, by 0.1 to
  0.3 meters per second. Here the speed follows from the places.
- During one step, a planet moves along a curve that fits its places and speeds at both ends. The
  original halves the step several times and uses the places only.
- A saved scenario keeps every line of the file from which the flight began, also comments and
  settings that nobody understands, and changes only the lines about things that have changed. The
  original writes a new file. Positions are saved with all digits and not in millimeters, so a
  flight that is saved and loaded goes on exactly as it would have.
- Folders of bases that belong to a certain kind of scenario (`CONTEXT`) are never used. Those for a
  certain time are.

### What is different when you fly

You will notice these in the cockpit:

- **Choosing something.** Where the original opens a menu over an MFD, the display itself shows a
  list, with the nearest things first, and you press a digit (Chapter 14). The line *By name* is
  missing. You can type a name for the head-up display (Chapter 13), and numbers for `ELS` and `LEN`
  (Chapter 18).
- **Two displays, two memories.** Each display keeps the settings of its own modes. In the original
  a mode on the right begins with what was set last on the left.
- **Orbit MFD.** The reference follows the body that pulls most, until you choose one yourself. In
  the original this needs `AR` first.
- **Sync Orbit MFD.** The original computes the angle between two orbits from their elements, which
  is not exact if the planes are different, and one of its angles has a wrong sign. Both are
  repaired.
- **Transfer MFD.** It has 12 buttons instead of 14. `STP` makes the steps twice as long, and after
  the longest ones it returns to the shortest. The path begins again after each change of the plan,
  so you need `UPD` only if you want it anew. A new line `Min` says how close it comes to the
  target. And the path begins when the burn is planned, from the place where the ship will be then.
  In the original it begins there, but at the present time, and near the Moon this can make a
  difference of more than a thousand kilometers. The original's steps also contain a mistake, and
  its path ends beside the right place (Volume 2, Chapter 17).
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
  itself. In the original both happen at once. On the Shuttle-PB, the same thrusters raise the nose
  and bank the ship, and in the original these two commands disturb each other. The autopilots
  reckon with the strength of the thrusters that fire. The original often takes the ones on the
  other side, which are equally strong on all its ships. And they leave a ship alone that stands on
  the ground.
- **Head-up display.** When you turn your head, all of it stays in view, not only the marks for
  directions. The bars of the ladder stand in their true directions, and not at equal distances. The
  gates before a port are cut off at the edge of the window and do not disappear. A ship that does
  not move has no velocity mark.
- **Cargo.** A load on a turning ship has the velocity of its own place, so it flies off in the
  right direction when you let it go. A ship that is docked somewhere cannot become a load.
- **Ships with a DLL.** A ship of an add-on whose DLL the port cannot use is there, with everything
  that the file of its class says. It cannot do what only its program could do.

### In air and on the ground

- **Air.** The model of the Earth's air is that of the original, together with the mistakes in its
  tables. A repaired version is there, too, for people who want to know (Volume 3, Appendix B).
  There is no wind, and nothing burns.
- **High time warp in air.** The forces of the air are computed again for each part of a long step,
  so a ship does not tumble only because the time runs faster.
- **Wheels and struts.** They are the springs of the original, with the same friction. The friction
  counts for each foot and does not depend on your frame rate, and neither does the moment at which
  a ship comes to rest. The nose wheel cannot be steered; use the rudders and the wheel brakes, as
  in the original.
- **Collisions.** Ships that hit each other bounce and turn, as in the original. Here a fast ship
  cannot jump through another one between two pictures. Near a docking port a contact is forgiven,
  and two ships that begin inside each other may leave without being thrown away. Buildings are
  solid, too, and so are trains with the word `COLLISION` in their base, such as the monorail of
  Brighton Beach. The original does not read the word there.
- **Bases.** A word that the program does not know in a file of a base is reported and skipped, and
  the objects after it are still there. The lamps of runways stand on the ground. In the original
  some of them are under it. The posts of railways reach down to the ground, also on a hill. Nothing
  comes more than 1,000 times in a row, whatever the file says.
- **Radio.** All antennas count as standing at sea level. That changes the distance to a beacon by a
  few meters, and by more only if you are close to one in the mountains.
- **Map MFD.** The list of targets shows bases, ships and moons together. The dim line, where you
  have been, begins when the display does.
- **VOR/VTOL MFD.** A mark that is outside the circle stays at its edge.
- **Align Planes MFD on the ground.** South of the equator the original exchanges the names of the
  two moments at which you can launch. The times are the same.

### The Delta-glider and its cockpits

- **Accidents.** As in the original, wings and flaps break only if you ask for it, here with the
  option `--damage`. The dice begin with the same number in every flight, so an accident can be
  repeated. When the left aileron fails, the original takes away the force of the right one. Here
  each has its own.
- **Air in the cabin.** The pressures behind the valves do not depend on the time warp. In the
  original, one long step can give another result than many short ones.
- **Paint.** All gliders have the standard paint. The line `SKIN` of a scenario does nothing.
- **Ramjets.** The flames of the DG-S follow each engine. In the original both follow the left one.
- **The size of a panel.** `Ctrl` with the wheel makes a panel larger or smaller in small steps. The
  original changes between two sizes.
- **Texts on a panel** are written with as many pixels as your screen has.
- **The angle of attack.** The tape follows at once, and it shows zero while the ship stands still.
  In the original it needs a second for 20 degrees.
- **Turns.** The scale for the torque shows what really turns the ship, also in air and on the
  ground.
- **The gear lever** can be clicked anywhere in its slot.
- **Clicking in the virtual cockpit.** Round buttons have a small square for the mouse, and not a
  ball. A lever goes to the place of the mouse. In the original it moves as far as the mouse does.
- **The mouse in a cockpit.** The left button turns your head, too, where nothing is under it.
- **People.** You never see your own head, also not from the seat of a passenger.
- **The warning lamp** in the virtual cockpit works. In the original it stays dark.
- **Switches without a use.** The dials for the gimbals and for the balance of the hover engines,
  the pump, the brightness of the head-up display and the switch that folds it away do nothing.

### The Shuttle-A

- **Keys** for the pods and the clamps, which the original has only on its panels (Appendix A).
- **Cargo.** Its mass counts in the center of the ship, as in the original. With the option
  `--cargo-in-place` it counts where it hangs.
- **Clamps** take the nearest container that fits, and not the first one in the scenario. A
  container that you release from a turning ship keeps the velocity of its place.
- **Standing.** The ship stands on all four ends of its skids, and they do not slide ahead as if on
  ice. In the original it leans until something wakes it.
- **The ball.** Runways count as stations, too. The marks for the rates do not jump when the ship
  passes north.
- **Dials** have two sides, like those of the Delta-glider: the left one turns back, the right one
  on. The original uses the left and the right mouse button.
- **The window for the propellant** shows how much speed the fuel is really worth. The original
  multiplies the share of the fuel by the speed of the exhaust.
- **The virtual cockpit.** The switch for the inner door of the airlock works. The window for the
  legs says UP and DOWN.
- **Flames.** Those of the thrusters that bank the ship point to where their gas goes.

### Atlantis

- **The launch** is the same with every time warp and on every computer. In the original, the
  engines turn faster if the computer draws more pictures, and at a high time warp the shuttle
  misses its orbit. Here, the program takes short steps while a shuttle climbs.
- **The plane** of the ascent always goes through the pad. In the original it goes through the place
  where the shuttle is when you open the display for the first time.
- **`J`** does nothing on the pad. The original remembers it and drops the boosters when they burn.
- **On the pad** the shuttle is bolted down until the boosters burn.
- **The small engines** for the orbit work until the landing, also in a scenario that begins in the
  air.
- **On its belly** the shuttle does not slide ahead as if on ice.
- **Displays.** You reach every display that you see, and not only those in front of your seat. The
  brightness cannot be changed. The word ACT has a frame, because our screens cannot write in black.
  The time never shows 60 seconds. For the last burn the display shows the time after liftoff at
  which it begins. An azimuth goes on beyond north. The page with the engines shows the right
  booster the right way round.
- **The head-up display** is on the glass, and its marks are in their true directions. The words
  about the engines are below the middle, and also in the glass cockpit.
- **The smoke** of the boosters has new numbers, because those of the original may not be copied.
- **The astronaut** does not begin to roll while moving to the right. In the original, two of the
  jets are four centimeters too low.

### Sails, satellites and other small ships

- **The push of sunlight.** The original forgets that a tilted mirror catches less light. So a sail
  that is tilted by 60 degrees gets half of the push that it has there. Straight toward the Sun both
  are the same.
- **Light and shadow.** For ships without a sail, the light is a setting in both programs. The solar
  sail feels it here in any case. A ship that touches the ground does not feel it here.
- **Steering the sail.** In the original a script moves the paddles, and here it is the stick. The
  original also draws the paddles as if they turned the other way.
- **The Dragonfly** flies without its panels, fuel cells and air supply.
- **The wheel Luna-OB1** turns as its scenarios say, in both programs. The line `ZrotFreq` in its
  file does nothing in either of them.

### What you see

- **The sky.** Its color is computed from the air, the light and the height, and not taken from the
  colors in the file of the planet. So `AtmColor0` and its relatives do nothing. Venus has no
  visible air.
- **Dusk.** The camera opens slowly when it gets dark, like an eye. The option `--exposure` makes
  the picture brighter or darker (Appendix C).
- **Clouds, shadows and rings.** Clouds have shadows, the Moon turns red in the shadow of the Earth,
  and the rings of Saturn darken the planet. How dark a shadow is follows from the sky, and not from
  `ShadowDepth`.
- **Fire and smoke.** Trails have no holes at high speed, and smoke spreads on the ground. The glow
  of a reentry begins much earlier than in the original, but only where the air can really become
  hot enough.

### The launchpad, saving and the joystick

- One window does everything. The original hides the launchpad and opens another window. Without the
  original's files, our launchpad opens and asks for them.
- The planets can be seen without a ship: this is a line in the list.
- `Ctrl`+`S` never overwrites anything. In the original the numbers begin at `0001` again after
  every start. A saved shuttle also remembers where its engines point; the original forgets it, and
  the ship shakes when you continue.
- The settings are in a file `settings.toml` with other names (Appendix C). An option on the command
  line works for this one time and never comes into the file.
- Every axis of a joystick can get any task, and two devices work together. The original knows one
  device and one arrangement. It has a button that makes the stick a rudder, and we do not.
- `--headless` flies as fast as the computer can. The original waits for the clock on the wall,
  unless every step has a fixed length.

### The windows

- **They open with other keys** where a Mac or a notebook has no `F` keys to spare, and all of them
  are in the menu (Chapter 8). None of them stops the time, except where it says so.
- **The orbit in the scenario editor** has the height of the lowest point and the true anomaly. The
  original has the semi-major axis and the mean longitude, which say nothing on a parabola.
- **The performance meter** shows how long each part of a frame takes, and not only the frames per
  second (Chapter 8).
- **The place over the ground** has its velocities in meters per second. In the original they are
  degrees per second, which are different everywhere.
- **The attitude** is that of the head-up display: heading, pitch and bank over the horizon below
  the ship. In the original it has three angles in the axes of the ecliptic.
- **A new ship** begins at the planet of the ship that you fly, and not always at the Earth.
- **A jump to another date** moves docked ships with the orbit of their common center. The original
  takes the orbit of the first of them.
- **The map** grows and shrinks around the place under the mouse, and not around its middle. A click
  takes what is nearest. The original asks first for a base, then for a ship and then for a moon.
- **Forces** have words and numbers beside their arrows, and not letters.
- **Help** is a list of the keys that is made from the program itself, so it is always right. The
  help files of the original are not shown.

### Recordings, pictures and videos

- **Nothing is overwritten.** The original asks whether it shall replace a recording with the same
  name. Here the new one gets a number.
- **A film ends for each ship** when its own track ends, and the others play on. In the original it
  ends for all of them with the first one.
- **More is recorded:** propellant, jumps to another date, ships that appear and disappear, docking,
  lamps, the arm of Atlantis, and doors that you have stopped halfway. The original does not know
  these lines and skips them.
- **Written at the end.** The original writes its files while you fly. Here they are written when
  you stop the recording or leave the flight.
- **A ship that stands** in a film for hours stays on the ground. In the original it sinks into it
  and comes back, if it has landed during the film.
- **The end of an old film** can be above or below the ground of today, because the mountains have
  changed. "DG to the moon" ends 200 meters above Brighton Beach. Then the ship is put on the
  ground.
- **The editor for notes** is one list, and an event is a line of text (Chapter 8).
- **A video runs evenly.** While its pictures are made, the simulator does not look at the clock on
  the wall, and the sound comes in a file of its own. There is no JPEG and no BMP, and no picture
  for the clipboard.

### Sound

The recordings are those of XRSound, but the program that plays them is new.

- **Sound needs time.** In the original you hear everything at once, wherever it is. Here the
  thunder of a launch comes late, and a ship that flies past sounds lower afterwards.
- **Sounds get quieter as in nature,** half the pressure at twice the distance. The original takes a
  quarter, so its engines end after some 600 meters. In the settings you can have both rules.
- **The sonic boom** is for the people outside, when the cone passes them. In the original you hear
  it in your own cockpit at Mach 1.
- **Docked ships** are one hull. You hear the engines of the other one in space, too.
- **"Contact"** is also said if no receiver is tuned to the port.
- **The warning for the gear** comes every four seconds, and not without a pause.
- **Brakes** make a noise only on the ground.
- **Files that are missing** are replaced by simple sounds that the program makes itself.
- The sound does not switch off autopilots at high time warp. In the original it does this above 100.

### Scripts

- **The terminal** is a window. There is no console and no *Terminal MFD*, and no MFD can be a
  script.
- **A script stays in its cage.** It reads the files of the simulator, and writes only into the
  folder *Script files*. If it opens one of its files again, it gets its own version. `os.execute`
  and its relatives are not there.
- **A script that never pauses** is stopped after some ten million steps of its program, about a
  tenth of a second. In the original the simulator waits for it.
- **`oapi.exit`** ends the script, and not the program.
- **Chance.** `math.random` begins with the same numbers in every flight, so that a flight can be
  repeated.
- **Wings** that are functions are measured once, before the flight, at one density of the air.
- **Friction.** `get_touchdownpoints` returns the two numbers for the friction of a foot under their
  right names. In the original they are shifted by one.
- **A ship that no longer exists** gives an error, and not a crash.
- **The Quadcopter** is a script here. In the original it is a DLL.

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

### Planets: theories, or SPICE

The newest version of the original can take the positions of planets and moons from SPICE, the data
of NASA's navigators. Here both ways exist. Without anything else, orbiter-rs uses the classic
theories, VSOP87 for the planets and ELP82 for the Moon, as the original did for most of its
history. Then the Earth is up to 70 kilometers from its place and Jupiter 1500, and nobody in a
cockpit will notice it. The moons of Mars, Uranus and Neptune are on fixed ellipses, because the
original has their theories only as Windows programs, and those of Uranus and Triton can be on the
wrong side of their planet.

With the add-on from `tools/kernels.py` (Chapter 2) the bodies are where the newest original has
them, to a few meters. Three things are different there:

- When a kernel ends, or when a flight begins outside of its years, the original closes the program.
  Here a theory or an ellipse takes over, the planets leap by some kilometers, and your ship comes
  along.
- The original asks its kernels every few minutes and interpolates; the key `Interval` says how
  often. Here they are asked in each step, and this key means nothing.
- `Kernel` may name files of other kinds, such as leap seconds. They are not necessary, and nobody
  looks for them.

## Moving in

1. **Keep your installation.** orbiter-rs only reads its files, and you can point it to the folder
   of the original for scenarios and textures (Chapter 2).
2. **Try your favorite scenario.** All ships of the original are there. If one of an add-on needs
   its DLL, the launchpad says so before you begin.
3. **Check the keys on a notebook.** Without a numeric keypad you need the space bar or an external
   keyboard. Chapter 10 has the details.
4. **Recordings.** Copy a folder from `Flights` and its scenario into the folder with your own
   flights (Chapter 4), and watch it (Chapter 8). The files are the same.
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
- XRSound has been part of the program since the version of 2024. The older OrbiterSound was an
  add-on.

## Will it replace the original?

No, and it does not want to. The original has twenty-five years of add-ons and a community that
develops it. If you have Windows and want to fly Apollo with every switch, stay there. If you have a
Mac or Linux, if you want to read how it all works, or if you want to build something yourself in
Rust, you are right here.
