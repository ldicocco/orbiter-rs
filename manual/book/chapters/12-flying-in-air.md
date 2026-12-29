# Chapter 12 · Flying in Air

> [!NOTE]
> **Status.** All of this works today, except for damage: no ship breaks yet, however hard you pull.
> The box with your ship shows `Gear`, `Brake` and `Trim`. The numbers in this chapter are
> calculated from the data of Orbiter's Delta-glider, or measured in the simulator.

In space nothing holds you back, and nothing helps you. In air, both change. The air slows you down,
heats you and shakes you. But it also carries you for free, stops your turning, and lets you steer
without fuel. A ship with wings can use all of that, if you know a little about wings.

If you have flown aircraft, or a flight simulator for aircraft, you know most of this. Read the
parts about speed and height anyway. Spaceplanes fly where aircraft do not.

## What a wing does

![A wing in the airflow: lift acts across the airflow, and drag acts along it.](../images/ch12-forces.svg)

A wing meets the air at a small angle and turns the air downward. The air pushes back. We split this
push into two parts:

- **Lift** acts at right angles to the airflow. In level flight it carries the weight.
- **Drag** acts along the airflow and slows you down.

The angle between the wing and the oncoming air is the **angle of attack**, written α (alpha), or
`AOA` on instruments. It is *not* the angle between the nose and the horizon. A ship can fly with
its nose level and sink steeply; then the air comes from below, and the angle of attack is large.

How strong the lift is depends on four things: the size of the wing, which is fixed; the density of
the air; the speed, squared; and the angle of attack. Twice the speed gives four times the lift. As
a pilot you control the speed and the angle.

## Stall

![The lift of the Delta-glider for each angle of attack: beyond 20 degrees it falls.](../images/ch12-lift-curve.svg)

More angle gives more lift, but only up to a limit. In the Delta-glider, the best angle is 20
degrees. Beyond it, the air can no longer follow the wing, and the lift *falls* while the drag
grows. This is a **stall**. The ship sinks, and pulling the nose up, which is what your hand wants
to do, makes it worse.

> [!IMPORTANT]
> If the ship sinks although the nose is high, push the nose **down** (`Numpad 8`) and give thrust
> (`Numpad +`). First speed, then height.

In normal flight you use angles between 3 and 12 degrees. Large angles are for landing, and for the
reentry, where you want the drag (Chapter 25).

## Speed and height

The air gets thinner quickly. Every five and a half kilometers its density falls by half. To get the
same lift in thin air you must fly faster.

![The speed at which the wings carry a full Delta-glider, at three angles of attack.](../images/ch12-speed-and-height.svg)

At sea level, a full Delta-glider with ten degrees of angle of attack needs 88 meters per second,
which is 317 kilometers per hour. At 30 kilometers it needs 735. To the left of the curve the ship
sinks, and to the right it climbs, or you can lower the nose.

Three things follow:

1. **Take-off needs speed.** On the runway, wait for 150 meters per second before you pull the nose
   up. A full ship still needs some seconds then, until it is fast enough to be carried.
2. **High up, a wing needs patience.** On the climb to orbit, the wings help you up to about 30
   kilometers. Above that the engines do the work alone, and above 60 the flaps and rudders hardly
   act; use the thrusters.
3. **Coming down, you are fast up high and slow down low.** That is the art of the whole landing,
   and Chapter 25 is about it.

The instruments show two speeds. The **ground speed** (`GS`) is relative to the ground. The **true
airspeed** (`TAS`) is relative to the air, which turns with the planet. In orbit people speak of a
third one, the orbital speed, which does not turn with it. Before a launch in Florida your orbital
speed is already 408 meters per second, while the airspeed is zero.

## Steering with air

![The control surfaces of the Delta-glider: one pair of flaps with three jobs, and two rudders.](../images/ch12-surfaces.svg)

Movable parts at the rear edge of the wings turn the ship. You move them with the same keys and the
same stick as the thrusters:

| Keys | In space | In air |
|---|---|---|
| `Numpad 2`, `Numpad 8` | thrusters pitch | elevator: nose up, down |
| `Numpad 4`, `Numpad 6` | thrusters bank | ailerons: roll left, right |
| `Numpad 1`, `Numpad 3` | thrusters yaw | rudder: nose left, right |
| `Alt`+`Numpad /` | – | switch the surfaces on or off |
| `Insert`, `Delete` | – | trim: nose down, nose up |

Thrusters and surfaces work at the same time if both are switched on. In dense air the surfaces are
far stronger, so switch the thrusters off with `Ctrl`+`Numpad /` and save their fuel. At a height of
40 to 60 kilometers the air alone is too weak, and you want both. On the way down, that is the
stretch on which ships begin to tumble.

Unlike in space, **the turning ends when you let go**. The air slows every rotation, and the tail
pulls the nose into the airflow, like the feathers of an arrow. The ship wants to fly straight. That
is stability, and it is why flying in air feels easy after a week in orbit.

**Trim** is a small, lasting deflection of the elevator. If you must hold `Numpad 2` all the time to
stay level, tap `Delete` until you need not hold it anymore. The box with your ship shows it, as
`Trim +20%`. Before you take off, put it in the middle. Before a reentry pull it all the way, to
`+100%`, because there the nose must stay high for half an hour (Chapter 25). A forgotten trim is a
common reason why a ship does not do what you want.

## Flying a curve

In air you do not turn with the rudder. You **roll**, and the lift, which points out of the roof,
pulls you around:

1. Roll to the side to which you want to go, with `Numpad 4` or `Numpad 6`.
2. Stop the roll at 30 degrees.
3. Pull a little with `Numpad 2`, because part of the lift now acts sideways, and what is left must
   still carry the ship.
4. Roll back a little before you reach the new heading.

Spaceplanes make wide curves. At 150 meters per second and 30 degrees of bank the circle has a
radius of four kilometers. At 1,000 meters per second it is 177. At that speed, one does not turn
around to have another look at the runway.

## The airbrake

`B` opens the airbrake of the Delta-glider by half, and once more completely. `Ctrl`+`B` closes it
in the same steps. Its flaps split open and the rudders spread, and the drag grows without much
change in the lift. Use it to come down steeply without getting faster, and to become slow after
touchdown. Close it before you give thrust.

The original can also simulate damage, and orbiter-rs will from M5 on. Then the ship has limits. The
wing of a full Delta-glider breaks at about 6.7 times its normal load, and the hull at the pressure
that the air has at sea level at 700 meters per second. In other words: do not dive with full
thrust, and do not pull hard at high speed.

## Take-off, in short

The scenario `Checklists/Quickstart` places you on a runway in Florida, with the nose to the
northwest.

1. Look at the trim, which should be in the middle, and at the RCS mode, which should be `OFF`.
2. Hold `Numpad +`, press `Ctrl`, let go of both. The ship rolls. Keep it in the middle with the
   rudders, `Numpad 1` and `Numpad 3`. They need the wind of the flight. While the ship is slow, tap
   the brake of one wheel instead, `,` for the left and `.` for the right. The nose wheel cannot be
   steered.
3. At 150 meters per second, press `Numpad 2` gently until the nose is ten degrees up, and hold it
   there. A ship with full tanks leaves the ground at 207 meters per second, after 2.8 of the 5.1
   kilometers. With half of the load it is 187 after 1.5 kilometers, and nearly empty 170 after 0.9.
4. When the ship climbs, raise the landing gear with `G`.
5. Reduce the thrust if you only want to look around. At full thrust you will be faster than sound
   in half a minute.

## The approach

Landing a spaceplane means arriving at the right place, at the right height, at the right speed.
Chapter 25 covers the way from orbit; here are the last kilometers. The runways in Florida were
built for the Space Shuttle, which came down without engines and therefore steeply. Its lights guide
you too.

![The last part of the landing of the Space Shuttle: steep, then a flare, then almost flat.](../images/ch12-approach.svg)

Two sets of lights tell you whether you are on the right path. They show it by their colors, without
any instrument.

![What the two sets of lights look like when you are too high, right, or too low.](../images/ch12-lights.svg)

1. **Line up** with the runway at a distance of 15 kilometers or more. The HSI helps you with that
   (Chapter 16).
2. **The steep part.** Fly toward the PAPI lights, which stand two kilometers before the runway. Two
   white and two red lights mean that you are on the 20 degree path. More white: too high. More red:
   too low. Hold the speed with the airbrake.
3. **Landing gear** down with `G`, below 300 meters per second.
4. **The flare.** At a height of about 75 meters raise the nose slowly, until the path is almost
   flat. Now look at the second set, the VASI: a red bar and three white lights. When the white ones
   are on the bar, you are right.
5. **Touch down** with 100 to 150 meters per second and a few degrees of nose up. Let the nose come
   down. Up to 200 are possible on this runway, because in the simulator it is 5.1 kilometers long.
6. **Brake** with the airbrake, and below 150 meters per second with the wheel brakes, `,` and `.`
   together. One alone turns the ship to its side.

With engines you may of course come in on a flatter path, as airliners do. Most runways in the
simulator are long enough for all your mistakes in speed, and none for those in direction.

> [!NOTE]
> Real wings get a little extra lift when they are close to the ground. Orbiter does not simulate
> this ground effect, and orbiter-rs does not either. The ship settles a little harder than an
> aircraft would.

## In air without wings

Capsules and stages have drag, but almost no lift. They fall, and at some point a parachute has to
help. And the Moon has no air at all: there, wings are dead weight, and you land on the hover
engines or on the main engine. Mars lies in between. Its air is as thin at the ground as ours is at
30 kilometers. Wings work there, but only at speeds at which no one wants to touch the ground. The
Delta-glider lands there on its hover engines, with the wings helping until shortly before.

Volume 3 derives all of this, from the thinning air (Chapter 1) and the wing (Chapter 3) to the
touchdown (Chapter 10).

## In short

- Speed first, then angle. Beyond 20 degrees the lift falls.
- Roll to turn. Trim instead of holding the key.
- Thrusters off in dense air, on again above 40 kilometers.
- Two white, two red.
