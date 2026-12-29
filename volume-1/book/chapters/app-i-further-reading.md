# Appendix I · Further Reading

## Orbital mechanics

- Roger R. Bate, Donald D. Mueller, Jerry E. White, *Fundamentals of Astrodynamics* (Dover, 1971).
  Short, cheap and clear. The best second book after this volume.
- Howard D. Curtis, *Orbital Mechanics for Engineering Students* (Elsevier). More examples, with
  programs.
- David A. Vallado, *Fundamentals of Astrodynamics and Applications* (Microcosm). The reference for
  details: frames, times, disturbances.
- Richard H. Battin, *An Introduction to the Mathematics and Methods of Astrodynamics* (AIAA).
  Beautiful mathematics by the engineer behind the guidance of Apollo.
- Ulrich Walter, *Astronautics* (Springer). Physics of the whole flight, from the engine to
  re-entry.

## Astronomy with a computer

- Jean Meeus, *Astronomical Algorithms* (Willmann-Bell, 2nd edition 1998). Dates, planets, moons and
  eclipses, with worked numbers to check a program against.
- Oliver Montenbruck, Eberhard Gill, *Satellite Orbits* (Springer, 2000). Accurate models of forces
  and the integrators for them.
- P. Bretagnon, G. Francou, "Planetary theories in rectangular and spherical variables. VSOP87
  solutions", *Astronomy & Astrophysics* 202 (1988), 309–315.
- M. Chapront-Touzé, J. Chapront, "The lunar ephemeris ELP 2000", *Astronomy & Astrophysics* 124
  (1983), 50–62.
- J. H. Lieske, "Galilean satellite ephemerides E5", *Astronomy & Astrophysics Supplement* 129
  (1998), 205–217. E15 in Orbiter's files is a later set of numbers for the same theory.
- A. Vienne, L. Duriez, "TASS1.6: Ephemerides of the major Saturnian satellites", *Astronomy &
  Astrophysics* 297 (1995), 588–605. Orbiter has version 1.7, with Hyperion.
- S. Pines, "Uniform representation of the gravitational potential and its derivatives", *AIAA
  Journal* 11 (1973), 1508–1511: the method of Chapter 15.
- Galileo Galilei, *The Sidereal Messenger* (1610), translated by E. S. Carlos,
  `https://www.gutenberg.org/ebooks/46036`. His drawings are the oldest test of our moons.
- JPL Horizons, `https://ssd.jpl.nasa.gov/horizons/`, computes the position of nearly everything in
  the solar system. Our tests use it as a judge.
- Fred Espenak's pages at NASA, `https://eclipse.gsfc.nasa.gov`, have the paths of all eclipses and
  the transits of Mercury and Venus for thousands of years: the judge of Chapter 23.
- The U.S. Naval Observatory, `https://aa.usno.navy.mil`, computes phases of the Moon, and when the
  Sun and the Moon rise and set at any place.

## Numerical integration

- Ernst Hairer, Christian Lubich, Gerhard Wanner, *Geometric Numerical Integration* (Springer). Why
  some methods keep the energy.
- Haruo Yoshida, "Construction of higher order symplectic integrators", *Physics Letters A* 150
  (1990), 262–268.
- Erwin Fehlberg's reports for NASA from the 1960s contain Runge–Kutta methods of high order like
  those in Orbiter.

## Orbiter

- The source code: `https://github.com/orbitersim/orbiter`. Its folder `Doc` has the *Technical
  Reference*, with chapters about gravity fields, precession, composite bodies and collisions, and
  the manuals.
- The community's website, `https://openorbiter.space`, and the forum,
  `https://www.orbiter-forum.com`, where most add-ons can be found.
- Martin Schweiger, "Orbiter Technical Notes: Dynamic State Vector Propagation" (2006), about the
  integrators.
- "Review: Orbiter space flight simulator", *The Space Review*, 14 November 2005,
  `https://www.thespacereview.com/article/494/1`: how the program looked to a space journalist of
  the time.
- The article about Orbiter in Wikipedia, `https://en.wikipedia.org/wiki/Orbiter_(video_game)`,
  gives an overview of versions and add-ons.

## Rust and Bevy

- *The Rust Programming Language*, `https://doc.rust-lang.org/book/`.
- Bevy's book and examples, `https://bevy.org`. The examples in the repository are the best
  documentation of the engine.

## Other simulators and tools

- *GMAT*, NASA's General Mission Analysis Tool: open source, for real missions.
- *Celestia* and *Stellarium*: the sky without flying.
- *Kerbal Space Program* teaches the same maneuvers in a small invented solar system. Its orbits
  switch from one center to the next at the sphere of influence; Orbiter always adds all forces.
