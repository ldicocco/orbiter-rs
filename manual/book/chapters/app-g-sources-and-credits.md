# Appendix G · Sources and Credits

Nothing in this simulator began with us. This appendix says who made the things on which it stands,
where the facts of this manual come from, and what you may do with it.

## Martin Schweiger and Orbiter

Martin Schweiger wrote Orbiter while working at University College London. The first version
appeared in late 2000: a space flight game that obeys the laws of physics, and free of charge. New
versions followed for two decades.

| Version | Year |
|---|---|
| First release | late 2000 |
| Orbiter 2006 | 2006 |
| Orbiter 2010 | 2010 |
| Orbiter 2016 | 2016 |
| Source code published under the MIT license | 27 July 2021 |
| Orbiter 2024 | 31 December 2024 |
| Orbiter 2026 | 29 December 2026 |

Since 2021 the community develops the program together. orbiter-rs is a port of this open version;
the exact state that it follows is named in the file `upstream.toml` of the repository. It is an
independent project, neither part of the original nor endorsed by its authors. If you like how it
flies, you like their work. If something is wrong, it is probably ours.

## The people behind the ships

| What | Who |
|---|---|
| Models of the Delta-glider and the Shuttle-A, textures of the Dragonfly | Roger "Frying Tiger" Long |
| Systems and panels of the Dragonfly, cockpit of the Shuttle-A | Radu Poenaru |
| Shuttle-PB | Balázs Patyi |
| Space Shuttle Atlantis, models | Michael Grosberg, Don Gallagher, Damir Gulesich |
| Atlantis, robot arm and MMU | Robert Conley |
| Atlantis, extensions | David Hopkins, Douglas Beachy |
| International Space Station | Andrew Farnaby |
| Mir | Jason Benson |
| Hubble Space Telescope | David Sundstrom |
| LDEF | Don Gallagher |
| TransX | Duncan Sharpe, Steve Arch |
| XRSound | Doug Beachy |
| Planets from SPICE | Alex Frost |
| Moons of Mars, Uranus and Neptune | Carl Romanik |

The names are those in the original's documentation. It lists more, and also thanks the many who
tested, translated, answered questions in the forum and kept its servers running.

## The community

Around the simulator there grew a library of ships, bases and missions that no company could have
paid for. A few names that you will meet again and again: *AMSO* and *NASSP*, which rebuild the
Apollo flights; the *XR* ships of Altea Aerospace, with every system in the cockpit; *OrbiterSound*
from Dan's Orbiter Page, without which space was silent for years; and *Orb*, a tool that installs
add-ons. They are made for the original.

- The original's source code: <https://github.com/orbitersim/orbiter>
- Its website: <https://openorbiter.space>
- The forum: <https://www.orbiter-forum.com/>
- The wiki: <https://www.orbiterwiki.org>
- Add-ons: <https://orbiter-mods.com>

## Science inside

| Subject | Source |
|---|---|
| Orbits of the planets | VSOP87, P. Bretagnon and G. Francou, Bureau des Longitudes, Paris |
| Orbit of the Moon | ELP 2000-82B, M. Chapront-Touzé and J. Chapront, Bureau des Longitudes, Paris |
| Orbits of Jupiter's large moons | E15, J. H. Lieske, Jet Propulsion Laboratory |
| Orbits of Saturn's large moons | TASS 1.7, A. Vienne and L. Duriez |
| Gravity field of the Earth | EGM96, NASA and NIMA |
| Gravity fields of Mercury, Venus, the Moon, Mars and Vesta | radio tracking of space probes, published by NASA's Planetary Data System |
| The sum over such a field | S. Pines, 1973; written for Orbiter by Matthew Hume |
| Heights on the Earth | SRTM, NASA |
| Heights on the Moon | LOLA, NASA |
| Heights on Mars | MOLA, NASA |
| Positions for comparison | JPL Horizons |
| Coastlines in the drawings of the Map MFD | Natural Earth, public domain, simplified |
| Position of the Moon in the drawings of the Transfer MFD | the short series in Jean Meeus, *Astronomical Algorithms* |

Thanks to all who publish such data for everybody. Volume 1, Appendix I has the books and papers
behind the formulas.

## Sources of this manual

- **The original's documentation:** its *User Manual* and the older texts in its folder `Doc`. We
  took facts from them, such as keys, frequencies and data of ships. The sentences are our own.
- **The original's source code and files.** If the documentation and the code disagreed, the code
  counts, because it is what flies. Where that matters, the text says so.
- **Calculations and flights.** Some numbers of the missions in Part V are computed, and others come
  from flights in the simulator with a small program as the pilot. Both use the masses, engines and
  wings of the original's ships. A note at the beginning of each chapter says which is which.
- **For the history:** the article *Orbiter (video game)* in Wikipedia,
  <https://en.wikipedia.org/wiki/Orbiter_(video_game)>, and "Review: Orbiter space flight
  simulator", *The Space Review*, 14 November 2005, <https://www.thespacereview.com/article/494/1>.
- **Martin Schweiger's own description:** a paper on the simulator and its use in teaching,
  <http://orbit.medphys.ucl.ac.uk/press/orbiter.pdf>.

The figures are drawings made by a program for this manual. None is a picture from the original, and
a drawn instrument is not a screenshot, even if it looks like one. Real screenshots of orbiter-rs
say so in their captions.

## Software and fonts

orbiter-rs is written in [Rust](https://www.rust-lang.org) and stands on the engine
[Bevy](https://bevy.org), the graphics library wgpu and the mathematics library glam. The PDF of
this manual is made with [pandoc](https://pandoc.org) and [Typst](https://typst.app).

The PDF is set in Charter, with headings in Avenir Next and keys in Menlo and formulas in New
Computer Modern Math; the figures use STIX Two Math and Helvetica Neue. On a computer without these
fonts the free ones Libertinus Serif, New Computer Modern and DejaVu Sans Mono take their place.

## How it was made

Most of the program and of this manual was written with [Claude
Code](https://claude.com/claude-code), an AI tool by Anthropic. The author set the goals and made
the decisions. You do not have to take the results on trust: tests compare the program with the
original's code and with JPL's numbers.

## Licenses

| What | License | In short |
|---|---|---|
| Program | MIT or Apache 2.0, as you like | use, change and sell it; keep the notice |
| Parts translated from Orbiter | MIT, © Martin Schweiger; for the fields of gravity © Matthew Hume, for the sound © Douglas Beachy and contributors, for the planets from SPICE © Alex Frost | the same; the notices stay with them (`LICENSE-ORBITER`) |
| Kernels with the paths of planets and moons | by the Jet Propulsion Laboratory, free for everybody by the rules of NAIF | the script fetches them; what it cuts out is marked as changed |
| Text and figures of this manual and of the books | CC BY-NC-SA 4.0 | pass on and change with the name of the source, under the same license, not commercially |
| Textures, models and add-ons of the original | those of their authors | they are not part of this repository |

The full texts are in the root folder of the repository. The short words in the table do not replace
them.

## And you

If you find a mistake in this manual, report it: a wrong key or a wrong number costs somebody an
evening. How to do that is written in `CONTRIBUTING.md`. People who test on a system that we do not
have, or who fly one of the missions in Part V in the original and compare the numbers, help most of
all.
