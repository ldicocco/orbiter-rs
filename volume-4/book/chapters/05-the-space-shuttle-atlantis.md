# Chapter 5 · The Space Shuttle Atlantis

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 4; Volume 2, Chapters 4, 8 and 15; Volume 3, Chapter 5. *Orbiter:*
> `Src/Vessel/Atlantis/` with `Atlantis.cpp`, `AscentAP.cpp`, `Atlantis_SRB.cpp`,
> `Atlantis_Tank.cpp`. *Programs:* `ch05_ascent`.

All ships so far had engines from the future. The Space Shuttle flew, 135 times, and its
numbers are real: chemical engines, more than nine tenths of the takeoff mass gone after eight
and a half minutes, and not much left for mistakes. In Orbiter it is a ship in four pieces, and its
ascent is flown by an autopilot whose source is among the best reading in the original.

**In this chapter you will learn:**

- why a rocket for orbit is mostly fuel, with the numbers of a real one
- why engines must push through the center of mass, and what happens if you forget it
- how an autopilot flies a prescribed ascent
- how several ships become one, and come apart in flight

## Two thousand tonnes

![The masses of the Space Shuttle at launch, as in the original's source. Of 2028 tonnes, 91 are the orbiter.](../images/ch05-masses.svg)

At launch, two solid boosters and three main engines push with 28.4 meganewtons at sea level,
of which the boosters give 82 percent. The thrust is 1.43 times the weight. That does not sound
like much, and it does not have to be: the mass falls by about ten tonnes in every second.

![The acceleration that the crew feels during the ascent. The engines are throttled twice: once to protect the ship from the air, and at the end to protect the crew.](../images/ch05-acceleration.svg)

The dip after 35 seconds is on purpose. It is the time of the greatest dynamic pressure, and
the engines go down to two thirds until it is over.

## Pushing through the center of mass

The main engines sit at the tail of the orbiter. The tank with all their fuel hangs below its
belly. If the engines pushed along the orbiter, the whole stack would turn head over heels. So
they are tilted until the line of their thrust passes through the common center of mass.

![The orbiter with its tank after the boosters have left, seen from the side. As the tank empties, the center of mass moves toward the orbiter, and the engines follow it.](../images/ch05-balance.svg)

The condition is that the torques cancel,

$$
\sum_i (\mathbf{r}_i - \mathbf{r}_c) \times \mathbf{F}_i = \mathbf{0},
$$

and it gives a tilt of 17 degrees after the boosters are gone. This has a consequence that is
easy to miss. The ship does not accelerate where its nose points, but 17 degrees away from
there. An autopilot that ignores it flies into the sea.

![Two simulated ascents with the pitch angles of the original's autopilot, without air resistance. The lower one ignores that the thrust is not parallel to the ship.](../images/ch05-ascent.svg)

We learned this the honest way: the first version of the program behind the figure did crash.
The original's autopilot has a constant for it, `pitch_ofs`, with the value 15.1 degrees.

## Flying from a table

The ascent program is a table: at 20 seconds a pitch of 76.8 degrees, at 60 seconds 51.8, at
140 seconds 22.7, and so on to 530 seconds. Between the entries it interpolates. The launch
azimuth follows from the wanted inclination $i$ and the latitude $\varphi$ of the launch site,

$$
\sin\beta = \frac{\cos i}{\cos\varphi},
$$

with a correction for the turning Earth. After 345 seconds the ship rolls heads up. The engines
stop when the *highest* point of the orbit reaches its target. The lowest is still inside the
atmosphere, so the tank burns up. A burn of the small engines near the top makes the orbit
round.

## Four ships in one

The boosters, the tank and the orbiter are separate vessels, joined by docking ports. Volume 2,
Chapter 15 showed how docked ships move as one body. To separate them means to undock them, and
to give the boosters a push outward. The original does it with thrusters of three meganewtons
that burn some of the booster's own fuel, with an invented exhaust velocity so large that hardly
any mass is lost.

In our port, a stage is an entity, and losing it is a message with a time. The order inside
one step matters: thrust off, undock, new center of mass, new tilt of the engines.

## The arm

In orbit the shuttle has an arm with six joints, by Robert Conley. It moves by *inverse
kinematics*: you say where the hand shall go, and the program finds the angles.

## In Orbiter

The booster's thrust over time comes from the report on the Columbia accident, as a comment
says. The empty orbiter, the tank and the engines use published numbers.

One file of this ship, `Common.cpp`, says "All rights reserved" instead of naming the MIT
license like the others. We will ask before we port from it.

## At work

`ch05_ascent` flies the figure above and prints the orbit at the end.

## Open questions

- With the real data, does the port reach the same orbit as the original, within a kilometer?
  This will be a golden test of the whole chain: atmosphere, engines, autopilot, docking.
- The joints of the arm have limits. What does it do when the target is out of reach?
