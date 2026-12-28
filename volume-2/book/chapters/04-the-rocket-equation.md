# Chapter 4 · The Rocket Equation

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 3. *Orbiter:* `Src/Orbiter/Vessel.cpp` (`UpdateThrustForces`,
> `GetThrusterIsp`). *Programs:* `ch04_rocket`, `appb_delta_v`.

You sit on a sledge on perfectly smooth ice, with a pile of stones. There is nothing to push
against, but you can throw stones. Each one that flies off backward gives you a little speed
forward, and it also makes the sledge lighter, so that the next stone does more. A rocket is
that sledge. Its stones are molecules, and all of space flight suffers from the fact that you
have to carry the stones that you have not thrown yet.

**In this chapter you will learn:**

- how to derive the rocket equation from the conservation of momentum
- why the exhaust speed matters more than anything else
- what specific impulse is, and why it comes in two units
- how thrust, flow and mass change during a burn
- which of Orbiter's ships are possible, and which are not

## Throwing

![Three fifths of the mass is thrown away. The more pieces, the more speed, and a rocket with its stream of tiny pieces is the limit.](../images/ch04-throwing.svg)

If the mass $dm$ leaves with the speed $v_e$ relative to the ship, the momentum that it takes
away is the momentum that the ship gains: $m\thinspace dv = -v_e\thinspace dm$. Added up from the start mass $m_0$
to the end mass $m_1$, this is the equation that Konstantin Tsiolkovsky published in 1903:

$$
\Delta v = v_e \ln\frac{m_0}{m_1}.
$$

Neither the thrust nor the time appears in it. A weak engine reaches the same speed as a strong
one, only later.

![The speed that a rocket can gain grows with the logarithm of its mass ratio. Ships of the original are marked.](../images/ch04-ratio.svg)

The logarithm is cruel. To gain twice its exhaust speed, a rocket
must be 86 percent propellant, and for three times the exhaust speed 95 percent. The way out is to drop what is
empty, and so rockets have stages.

## Thrust and flow

The thrust is $F = \dot m v_e$. Orbiter calls $v_e$ the specific impulse and gives it in meters
per second. Engineers divide by $g_0 = 9.80665$ m/s² and get seconds: the 453 seconds of
the Shuttle's main engines are 4442 meters per second.

![A ShuttlePB burns its whole tank with full thrust. The thrust is constant, and the acceleration grows because the ship gets lighter.](../images/ch04-tank.svg)

The burn time for a given $\Delta v$ follows from the flow:

$$
t = \frac{m_0 v_e}{F}\left(1 - e^{-\Delta v / v_e}\right).
$$

For small maneuvers $t \approx m_0\thinspace \Delta v / F$ is good enough, and it is the formula in the
original's Align Planes MFD.

## In air

A nozzle works against the pressure outside. The original reduces the thrust in proportion to
the pressure $p$,

$$
F = F_\text{vac}\left(1 - p\thinspace \frac{v_{e,\text{vac}} - v_{e,\text{ref}}}{p_\text{ref}\thinspace  v_{e,\text{vac}}}\right),
$$

and leaves the flow as it is, so a rocket at sea level burns the same amount and gets less for it.
The Shuttle's engines lose a fifth.

## In Orbiter

Every thruster has a place, a direction, a maximal thrust in vacuum, a tank and an exhaust
speed. In a step the function `UpdateThrustForces` computes for each of them the level, the
force, the torque, and the propellant, which is subtracted at once. When a tank runs dry within
the step, the original still grants the thrust of the whole step and sets the tank to zero.
With "unlimited fuel" the subtraction is left out.

The ships have generous engines. The Delta-glider's exhaust leaves with 40 kilometers per
second, nearly ten times the best chemical engines. With real engines it would have a
$\Delta v$ of about 3 kilometers per second instead of 30, and the simulator would be a
simulator of waiting for tankers. Atlantis, whose data are real, has 500 meters per second in
orbit, and every flight with it teaches thrift.

## At work

`ch04_rocket` burns a tank step by step and compares the speed with the equation for several step
lengths. `appb_delta_v` (Appendix B) prints what the ships can pay and what the journeys cost.

## Open questions

- The force of a step uses the mass at the beginning of the step. Using the mean mass would make
  the result exact, and different from the original. The size of the difference decides.
