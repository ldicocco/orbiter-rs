# Chapter 8 · Autopilots

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 2 and 5. *Orbiter:* `Src/Orbiter/Vessel.cpp` (`UpdateThrustForces`,
> `SetNavMode`). *Programs:* `ch08_autopilots`.

To stop a turning ship by hand you need three keys and a feeling for all three at once. To
hold it prograde while it goes around the Earth you need patience, because the right direction
moves by four degrees every minute. The original has seven small autopilots for such work. They
have no plan and no memory. In every step each of them looks at the ship and decides which
thrusters to fire.

**In this chapter you will learn:**

- how a controller turns an error into a command
- why the obvious controller overshoots
- what the seven autopilots of the original compute
- why a slow turn may be the better one
- how an autopilot stays a component and not a special case

## Directions

![The six directions that an autopilot can hold. They belong to the orbit, not to the ship.](../images/ch08-directions.svg)

Prograde is the direction of the velocity relative to the reference body. The normal is at a
right angle to the orbital plane, north for an orbit that goes east. In the left-handed
coordinates of the original it is $\mathbf{v}\times\mathbf{r}$. The autopilots for prograde,
retrograde, normal and antinormal also turn the ship about its long axis, so that its top points
away from the planet.

## Stop turning

"Kill rotation" asks which torque would stop the turn within this step,

$$
T_x = -\frac{J_x w_x}{\Delta t} + (J_y - J_z)\thinspace  w_y w_z,
$$

and the same for the other axes. The second term is the one from Euler's equations. The answer
is always far too large, so it is divided by ten times the greatest torque of the thrusters, and
the level is cut off at one.

![A ShuttlePB with full tanks stops a turn about all three axes. Full thrust at first, and then a soft end.](../images/ch08-killrot.svg)

The factor of ten makes the end soft. The autopilot switches itself off when the ship turns more
slowly than 0.00001 radians per second.

## Turn to a direction

![Two ways to turn by 90 degrees, as paths in the plane of angle and rate. Both start at the lower right and end at the lower left.](../images/ch08-turn.svg)

The original wants the rate to be proportional to the angle that is left, a quarter of a degree
per second for each degree, and never more than 5 degrees per second. The thrusters work with at
most 40 percent. This is not the fastest turn, which would accelerate for half of the way and
brake for the other half. It is slow and calm, it wastes little fuel, and it never overshoots,
even when the inertia is not known well.

The fastest turn would follow the curve

$$
w = \sqrt{2\thinspace \alpha\thinspace \theta},
$$

with the angular acceleration $\alpha$ of the thrusters. "Hold level" uses such a square root,
with a small part of the full acceleration.

## Hold the altitude

The seventh autopilot moves the hover engines. It wants a vertical speed of a tenth of the
altitude error per second, at most 20 meters per second, and an acceleration that reaches this
speed within one second. It works in air as well as over the Moon, if the ship is level.

## In Orbiter

The modes are bits of one number, `navmode`. Prograde, retrograde, normal, antinormal and level
exclude each other. "Hold altitude" is independent. "Kill rotation" ends the others, except
"hold level". A module can answer `clbkNavProcess` and take over a mode, and a scenario stores
active modes in the line `NAVMODE`.

One gap is worth knowing. For docked ships, "kill rotation" uses the inertia of the whole
composite, but the modes that hold a direction use only that of the ship itself (Chapter 15). A
small ship that tries to turn a station expects a turn that does not come.

## In Rust

An `Autopilot` component holds an `enum` for the exclusive modes and an `Option` for the
altitude. That states the rules of the bits in types: two directions at once cannot be written
down. The controller is a pure function from state to levels, and the figures of this chapter
already use such functions.

## At work

`ch08_autopilots` starts from a tumbling ship and prints time, fuel and overshoot for every mode,
and for the fastest possible turn.

## Open questions

- Do we keep the original's laws or offer better ones? Both: the originals by default, because
  pilots know their feeling, and a comparison in this chapter.
- At high time warp a controller becomes unstable, because its steps are too long. When does it
  have to give up?
