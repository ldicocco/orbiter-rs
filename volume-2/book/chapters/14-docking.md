# Chapter 14 · Docking

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 5, 9, 10 and 13. *Orbiter:* `Src/Orbiter/MfdDocking.cpp`, `Nav.cpp`,
> `Vessel.cpp` (`Dock`, `PostUpdate`). *Programs:* `ch14_docking`.

The station fills the window. It weighs 450 tons, you weigh one, and between you there are fifty
meters and a speed that you should not notice. The last part of a rendezvous has no more
surprises from orbital mechanics. It is a matter of six numbers that must all become zero at the
same time: three for the place and three for the attitude.

**In this chapter you will learn:**

- how a docking port is described by a point and two directions
- how to compute the six errors that a pilot has to correct
- how the Docking MFD fits ten centimeters and a kilometer on one small screen
- how a radio finds the port
- when the simulator says "docked"

## Two ports

![Two ports before docking. The approach directions point at each other, and the up directions are parallel.](../images/ch14-ports.svg)

A port has a reference point, an approach direction $\mathbf{d}$ pointing out of the ship, and a
direction $\mathbf{u}$ at a right angle to it that says which side is up. When two ships are
docked, the points coincide, the $\mathbf{d}$ are opposite and the $\mathbf{u}$ are parallel.
That determines the attitude and the place of one ship relative to the other completely.

## The instrument

![The Docking MFD 62 meters before the port, drawn from a computed state. The green cross marks the approach path, the red X the attitude error, the yellow arrow the sideways motion.](../images/ch14-screen.svg)

The trick of the display is its scale. The circles stand for 0.1, 1, 10 and 100 meters and so
on, so the same picture serves at one kilometer and at ten centimeters. A distance $d$ is drawn
at the radius

$$
\frac{R}{4}\left(\log_{10} d + 1\right)
$$

with the radius $R$ of the outer circle, which means 1000 meters. The `SCL` button makes
everything ten times finer.

The recipe for the pilot: turn the ship until the X is in the middle, move it with the small
thrusters until the cross is there too, turn it until the arrowhead on the rim points up,
and keep the closing speed low.

![The corridor in which the cross is green has a half angle of 5 degrees. Heights and lengths have the same scale.](../images/ch14-corridor.svg)

## How fast?

![A ShuttlePB that brakes with its two hundred newtons can stop in time below the orange line. The blue line is a rule of thumb.](../images/ch14-braking.svg)

The limit is $v = \sqrt{2 a d}$ with the braking acceleration $a$. Nobody flies there. A good
rule is a hundredth of the distance per second, and not less than a few centimeters per second
at the end.

## Radios

Every station has transmitters. The transponder XPDR identifies it from up to 1000 kilometers.
Each port can have an instrument docking system, IDS, with a range of 20 kilometers by default. The
receivers of the ship are tuned between 108.00 and 140.00 MHz in steps of 0.05, and the strength
of a signal falls with the square of the distance. When a receiver hears an IDS, the display and
the head-up display know which port is meant.

## In Orbiter

In every frame a ship looks at one other ship and measures the distance between their ports. There
are two rules for the capture. The older one docks when the ports are closer than half a meter
and not moving apart. The current one waits until the distance, having been below half a meter,
begins to grow, which is the moment when the reference points have passed each other. Neither
asks for the angle or the speed. A Delta-glider that flies through a port sideways at 10 meters
per second is docked, and neatly aligned a moment later.

This forgiveness is a feature for beginners. The port keeps it as the default and gets a strict
mode with limits for the angle, the sideways offset and the speed.

After undocking the two ships fly apart with a speed that is shared according to their masses,
and for one second they do not dock again.

## At work

`ch14_docking` flies an approach with a simple controller and prints the six errors. The same run
in the simulator can be watched on the display.

## Open questions

- One ship per frame, as in the original, or all pairs with a spatial search? With fifty ships
  all pairs are only a few hundred distances.
- What are good limits for the strict mode? Real systems accept a few centimeters per
  second sideways and a few degrees (check).
