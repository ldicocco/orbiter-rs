# Chapter 12 · Changing an Orbit

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 7, 8 and 11. *Orbiter:* `Src/Orbiter/MfdAlign.cpp`.
> *Programs:* `ch12_maneuvers`, `appb_delta_v`.

A ship in orbit is not where it wants to be. It is too low, or its orbit is not round, or it is
tilted against the orbit of the station by two degrees. Each of these errors has its own
remedy, a burn at the right place in the right direction, and each remedy has a price in
meters per second. This chapter is the craftsman's part of space flight.

**In this chapter you will learn:**

- how to compute the burn for any change of size and shape
- why the cheapest way up takes half a revolution
- why turning the plane is so expensive, and where it is cheapest
- how long before the point the engine has to start
- how the Align Planes MFD turns this into a countdown

## Up and down

![A Hohmann transfer. Two burns along the velocity, half a revolution apart.](../images/ch12-transfer.svg)

The tool for everything in one plane is the vis-viva equation. It gives the speed before and
after a burn, and the difference is the price. For the way from a circle with radius $r_1$ to
one with radius $r_2$ that Walter Hohmann described in 1925,

$$
\Delta v_1 = \sqrt{\frac{\mu}{r_1}}\left(\sqrt{\frac{2 r_2}{r_1+r_2}} - 1\right),
$$

$$
\Delta v_2 = \sqrt{\frac{\mu}{r_2}}\left(1 - \sqrt{\frac{2 r_1}{r_1+r_2}}\right).
$$

Both burns point forward, and yet the ship is slower at the end than at the beginning. The way
from 400 kilometers to the geostationary orbit takes 5.3 hours and costs 3.86 kilometers per
second.

For small changes in a low orbit around the Earth a rule of thumb is enough: *one meter
per second moves the opposite side by 3.5 kilometers.*

## Turning the plane

![Two orbits with different planes meet at two nodes. A turn of the plane replaces one velocity by another of the same length.](../images/ch12-plane.svg)

The plane can only be turned at a point that belongs to both planes, at one of the nodes. The
velocity keeps its length and changes its direction by the angle $i$ between the planes:

$$
\Delta v = 2 v \sin\frac{i}{2}.
$$

One degree in a low orbit costs 134 meters per second, sixty degrees as much as the whole orbital
speed. It is cheaper where the ship is slow, so satellites turn their plane high up, together
with the second burn of the transfer.

If the engine always pushes along the normal of the *current* orbit, the direction of the push
turns with the orbit, and the sum is $\Delta v = v\thinspace i$, with the angle in radians. The
difference is one percent at 28 degrees.

## Engines need time

All these formulas assume a sudden push. A real burn takes minutes, and one half of it happens
too early and the other half too late. So one starts half a burn time before the point.

![What a long burn wastes, for a burn along the velocity from a circular orbit 400 km high, integrated. Losses grow with the square of the burn time.](../images/ch12-losses.svg)

For the Delta-glider the loss on the way to the Moon is a few meters per second. Atlantis, with
its weak orbital engines, would lose a kilometer per second if it had the fuel for the flight at
all. Real probes with weak engines divide the burn over several revolutions.

## In Orbiter

The Align Planes MFD shows the relative inclination `RInc`, its rate, the time to the next node
and the time that the burn will take. It uses $v\thinspace i$, because its pilot holds the ship normal
to the orbit, and starts the burn half its duration before the node. At the ascending node
the ship must point antinormal, at the descending node normal. A display with `[BURN]` tells
when. On the ground the same instrument waits for the plane of the target to pass over the launch
site.

For changes of size and shape the original has no planning at all. One burns and watches the
Orbit MFD. It works surprisingly well.

## At work

`ch12_maneuvers` flies a transfer and a plane change with a Delta-glider and compares cost and
time with the formulas, once with sudden and once with real burns. Appendix B has tables.

## Open questions

- A maneuver planner like the ones in some add-ons would be a new feature. The function for it
  exists after this chapter. Does it belong into the simulator or into a plugin?
