# Chapter 4 · The Shuttle-A

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 1 and 2; Volume 2, Chapter 16. *Orbiter:*
> `Src/Vessel/ShuttleA/ShuttleA.cpp`, `ShuttleA.h`. *Programs:* `ch04_freighter`.

The Shuttle-A is a truck. A cabin in front, engines behind, and between them a skeleton that
carries six containers. It was made for places with little gravity and no air, such as the Moon
and Mars, and it can just lift itself on Earth, if you do not load it.

In the original it is the first ship whose *mass* is interesting: with fuel and cargo, it weighs
sixteen times as much as without. (Who made it is said in the original's manual, and the
finished chapter will say it too.)

**In this chapter you will learn:**

- how cargo changes what a ship can do, and where
- how to fly with engines that turn
- how the parts of a ship can be entities of their own
- how a parachute lands a container

## Three jobs for one engine

Besides its main and hover engines, the ship has two *pods* on the sides, with 385
kilonewtons each. They turn by 180 degrees.

![The pods of the Shuttle-A in three positions. The same two engines brake the ship, lift it, or push it forward.](../images/ch04-pods.svg)

At the angle $\varphi$ the force on the ship is

$$
\mathbf{F} = F\thinspace (0,\ \sin\varphi,\ -\cos\varphi),
$$

in Orbiter's axes: the second is up, the third is forward. Turning takes time, 0.2 radians per
second by hand. A ship that goes from flying to hovering must start to turn its engines 8
seconds early, and in between the force points somewhere else. The chapter works out this
maneuver and lets the reader fly it.

Engines that turn must not disturb the balance of the ship. In the original both pods act at the
height and the length of the center of mass, seven meters to the left and to the right of it.
As long as they push equally hard, the ship does not turn, whatever their angle. The section
after the next one takes this comfort away.

## How much can it lift?

The two numbers that matter are the force of the engines and the mass they carry:

$$
a = \frac{F}{m_\text{ship} + m_\text{fuel} + n\thinspace m_\text{container}} .
$$

A container has a mass of up to 20 tonnes here, and the ship 87 tonnes with full tanks.

![Acceleration of the full Shuttle-A straight up in a vacuum, with zero to six containers of 20 tonnes. It must be larger than gravity.](../images/ch04-lift.svg)

On the Moon, six containers are no problem. On Earth, the figure allows three with the hover
engines and six with the pods. In the air at sea level it is less: the engines lose a tenth of
their thrust, and then it is two containers, or six with a margin of one percent.

In space the same mass costs speed. Without cargo, the $\Delta v$ is 57 km/s, with all
containers 14.

## Cargo is not a number

In the original the ship adds the masses of its containers to its own empty mass, whenever one
is taken or dropped, by hand. Where in the ship a container hangs does not matter to the
physics: the center of mass stays in the middle, however unevenly the ship is loaded.

In our port a container is an entity that is attached to another (Volume 2, Chapter 16). Mass,
center of mass and inertia of the whole come from the parts:

$$
\mathbf{r}_c = \frac{\sum_i m_i \mathbf{r}_i}{\sum_i m_i} .
$$

This is more honest, and it is a deviation from the original: a ship with one container on the
left will turn to the left when it accelerates. The option for the "easy" flight model will
switch it off.

## Down by parachute

A container that falls through an atmosphere opens a small parachute after 8 seconds and a
large one later. For the physics, a parachute is an airfoil with much drag and no lift. For the
picture, it is a mesh that appears. The speed at which it reaches the ground follows from the
balance of weight and drag, as in Volume 3, Chapter 3:

$$
v = \sqrt{\frac{2mg}{\rho\thinspace c_D A}} .
$$

## In Orbiter

The six containers grapple whatever is closer than 0.6 meters and points in the right
direction. The rules are in `ShuttleA.cpp`, next to a remark by the author on the amount of
fuel, "oau !?", which tells you that ship numbers are sometimes a matter of taste.

The instruments of this ship still copy small bitmaps with `oapiBlt`, the older technique. It is
the test for the format of Chapter 2: if the Shuttle-A needs new kinds of instruments, the format
was made for one ship only.

## At work

`ch04_freighter` prints for each body of the solar system how many containers the ship can lift
from it.

## Open questions

- Should cargo of different masses come from the scenario file, or from the container's own
  configuration?
- Dropping a container changes the inertia of the ship in one step. Does the attitude autopilot
  survive that?
