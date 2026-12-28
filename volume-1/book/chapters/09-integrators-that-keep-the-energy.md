# Chapter 9 · Integrators That Keep the Energy

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 8. *Orbiter:* `Src/Orbiter/BodyIntegrator.cpp` (`SY2_LinAng` to `SY8_LinAng`), `Rigidbody.cpp` (`SetPropagator`).
> *Programs:* `ch09_century`.

Let the Earth go around the Sun for a million years with the excellent method of order 4. Every
step is accurate to many digits. But every step is wrong in the *same direction*, and after
long enough the Earth is somewhere else. A much simpler method, the one that Chapter 1 used by
accident, makes larger errors and is still there after a million years. Accuracy and
faithfulness are different things.

**In this chapter you will learn:**

- why some methods keep the energy and others lose it
- what a symplectic method is, with a picture instead of a definition
- how Orbiter builds methods of order 4, 6 and 8 from the leapfrog
- how the simulator chooses a method and a number of substeps for every ship
- which method is right for a flight and which for a million years

## Drift and swing

![The error of the energy during 100 revolutions with 40 steps each. The method of order 4 drifts away, the leapfrog swings and returns.](../images/ch09-drift.svg)

## Kick, drift, kick

The leapfrog changes only the velocity (a kick), then only the position (a drift), then the
velocity again. Each part is a shear of the plane of position and velocity, and a shear keeps
areas. So does the whole step, and a method that keeps areas cannot spiral. It follows
*exactly* an orbit with a slightly different energy.

## Higher orders

Yoshida found in 1990 that three leapfrogs, of which the middle one goes *backward*, make a
method of order 4:

$$
w_1 = \frac{1}{2 - \sqrt[3]{2}}, \qquad w_0 = -\sqrt[3]{2}\thinspace w_1, \qquad 2 w_1 + w_0 = 1.
$$

`SY4`, `SY6` and `SY8` in Orbiter are such chains.

## Choosing

`RigidBody::SetPropagator` looks at the length of the step and at the angle that the ship
would turn in it. By default it takes RK2 up to 0.5 seconds, RK4 up to 10, RK6 up to 100 and
RK8 beyond, and divides the step into at most 10 substeps. In the settings a user can choose
other methods, the symplectic ones too.

Is a varying step still symplectic? No. That is one reason why Orbiter's defaults are the
Runge–Kutta methods, and a good exercise.

## At work

`ch09_century` lets the Moon go around the Earth for a century with four methods and compares
energy, size and *phase*. The symplectic ones keep the first two and still lose the third.

## Open questions

- Show the areas in phase space with a small animation in the simulator, or are two static
  figures enough?
