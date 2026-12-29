# Appendix F · Coming from Orbiter

> [!NOTE]
> **Status.** This appendix describes the plan. Today the program shows the solar system at any
> date, with time warp and the camera modes for looking from outside; it opens Orbiter's scenarios
> and moves their ships along their orbits, but it cannot fly them. Chapter 1 has the current state,
> and Volume 1, Appendix G says which part of the original went where.

You know the original Orbiter, perhaps for twenty years. Then you know most of orbiter-rs as well:
the same physics, the same instruments, the same scenarios, nearly the same keys. This appendix says
what stays, what changes, and what you will miss.

## What stays the same

- **The physics.** Gravity of all bodies at once, gravity fields that are not round, the same
  integrators, the same air models. The results are compared with those of the original's own code,
  number by number. A maneuver that you know by heart works here with the same values. Gravity
  fields are off at first, as in the original, and one setting switches them on (Appendix C).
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
| Keyboard | a keyboard with a numeric keypad | also a compact layout, planned for notebooks without a keypad |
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

- **Long steps.** At a high time warp, both programs move a ship along its perfect ellipse when a step
  is longer than a hundredth of a revolution. The original also contains the better way, Encke's
  method, but it is switched off. We found three mistakes in it. One of them is still
  active: if an engine runs at a high warp, the ship gets the right speed, but it is not where this
  speed should have brought it. The port
  has a repaired version, tested but not yet chosen (Volume 1, Chapter 18).
- **The ground.** The ships of the original stand on springs. As long as ships here have no shape, one
  that hits the ground simply stays there and turns with the planet.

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
  settings that nobody understands, and changes only what is different. The original writes a new
  file. Positions are saved with all digits and not in millimeters, so a flight that is saved and
  loaded goes on exactly as it would have.
- Folders of bases that belong to a certain time or a certain kind of scenario are not told apart yet.

The camera has some differences, too:

- Outside, the left mouse button turns the view as well as the right one, and the arrow keys work
  without `Ctrl`, because `Ctrl` with an arrow changes between desktops on a Mac.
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
2. **Try your favorite scenario.** If a ship is missing, the program is meant to name it and leave
   it out.
3. **Check the keys on a notebook.** Without a numeric keypad you need the compact layout or an
   external keyboard. Chapter 10 has the details.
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
