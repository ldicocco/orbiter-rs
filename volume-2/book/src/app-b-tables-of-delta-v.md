# Tables of Delta-v

What does it cost to go somewhere, and what can the ships pay? The tables are the output of one
program, `appb_delta_v`, which uses the bodies of Volume 1, Appendix B. A test compares every number
with the saved output.

All tables make the same assumptions: burns are sudden, orbits are circles in one plane, there is no
air, and flights between two bodies are put together from conic sections. Real flights cost a little
more. Use the numbers for plans and for checks, and keep some percent in the tank.

## The map

![What it costs from one place to the next, in kilometers per second. Add the numbers along the way.](../images/appb-map.svg)

The way down costs as much as the way up if there is no air. Where there is air, it brakes for
nothing: from Mars or the Moon back to the Earth only the start has to be paid.

The first step is an ideal number. A real rocket needs about 9.2 to 9.5 kilometers per second from
the ground into a low orbit around the Earth, because it fights gravity for some minutes and pushes
through the air. The rotation of the Earth gives back up to 0.46.

## Raising an orbit

From a circle 400 kilometers above the Earth to a higher one:

```text
{{#include ../../code/output/appb_delta_v.txt:1:10}}
```

The altitude of 20,200 kilometers is that of the navigation satellites, 35,793 is the geostationary
orbit, and the last line is the distance of the Moon, without the Moon.

![The two burns of a transfer in units of the first circular speed. The sum has a maximum at a ratio of 15.6. Beyond it, going farther is cheaper.](../images/appb-costs.svg)

```rust
{{#include ../../../crates/orbiter-core/src/maneuvers.rs:hohmann}}
```

## Turning the plane

In meters per second, for circular orbits at the given altitudes in kilometers:

```text
{{#include ../../code/output/appb_delta_v.txt:12:21}}
```

The angle 28.5° is the latitude of Cape Canaveral, and 51.6° is the inclination of the ISS. A ship
on the way from an orbit with 28.5° to the geostationary orbit turns the plane together with the
second burn. That costs 1825 meters per second instead of 1457 + 1514.

## Low orbits

```text
{{#include ../../code/output/appb_delta_v.txt:23:35}}
```

- *1 m/s moves far side* is the change of the altitude on the opposite side of the orbit for a push
  of one meter per second forward or backward. For the Earth, remember 3.5 kilometers.
- *Leave* is the burn from the circle to the speed of escape.
- *Ground to orbit* is the ideal way from the surface: a start with circular speed at the height
  zero, half an ellipse, and a second burn.

The Moon's numbers are close to those of the landings: Apollo's lunar module needed about 1.85
kilometers per second for the ascent.

## To the Moon

From 400 kilometers above the Earth to the Moon, for different times of flight:

```text
{{#include ../../code/output/appb_delta_v.txt:37:44}}
```

*Arrive with* is the speed relative to the Moon before the Moon pulls, *capture* is the burn 100
kilometers above the Moon that is just enough to stay, and *circle* is the burn into a round orbit
at this altitude.

The table takes the mean distance of the Moon. When it is near or far, the first burn changes by
about five meters per second.

## To the planets

Along half an ellipse from a circle 400 kilometers above the Earth to a low orbit (100 kilometers
high at Mercury, 300 at Venus and Mars, 5000 at the giants):

```text
{{#include ../../code/output/appb_delta_v.txt:46:54}}
```

A negative lead angle means that the planet is behind the Earth at the start. The orbits are taken
as circles, so the real windows differ, for Mars between 3.5 and 3.9 kilometers per second for the
first burn. Nobody flies to Neptune in thirty years. Voyager 2 took twelve, with three planets on
the way that helped. And 17 kilometers per second for a low orbit around Jupiter is one reason why
probes there stay on long ellipses.

```rust
{{#include ../../code/examples/appb_delta_v.rs:leave}}
```

## What the ships can do

```text
{{#include ../../code/output/appb_delta_v.txt:56:62}}
```

The masses and engines are those of the original's ships. *Acceleration* is that of the main engines
in m/s², with full and with empty tanks. The last columns are the burn time and the propellant for
100 meters per second with full tanks.

Four of the five ships are science fiction. Their engines have exhaust speeds of 30 to 50 kilometers
per second and at the same time the thrust of a jet. Real engines have one or the other: chemical
ones reach 4.5 kilometers per second, ion engines 30 to 50 with the push of a sheet of paper.
Atlantis has the real numbers, and with 500 meters per second, planning begins to matter.

The propellant of the attitude thrusters is counted as part of the empty mass. The Delta-glider S
has a second kind of propellant for its ramjets, which is counted in the same way.
