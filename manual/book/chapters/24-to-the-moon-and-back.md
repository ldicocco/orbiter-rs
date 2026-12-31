# Chapter 24 · To the Moon and Back

> [!NOTE]
> **About the numbers.** The way out is computed with the gravity of the Earth and the Moon, on a
> round lunar orbit. The landing, the start and the way home come from a flight in the simulator: a
> small program was the pilot and followed the steps that you read here
> (`volume-3/code/examples/manual_ch24.rs`). Every start day will give you slightly different
> numbers.

Three days there, three days back, and one landing on hover engines in the light of the Earth. The
Delta-glider can do it with one tank, and you need not be a better pilot than in the last two
chapters: the flight consists of ten burns, most of them shorter than a minute, with a lot of time
warp between them.

You need the Transfer MFD (Chapter 19), the Orbit MFD (Chapter 15), the Map MFD (Chapter 16) and,
for the last kilometers, the VOR/VTOL MFD (Chapter 17).

## Where you begin

You are in a round orbit at 265 kilometers, with 19.2 tons of ship and fuel left. The first item of
the list is the most important:

- The plane of your orbit contains the Moon: `RInc` against the target `Moon` below 0.5° in the
  Align Planes MFD. From Cape Canaveral you can launch straight into this plane on most days,
  exactly as in Chapter 21 with the Moon as the target. Later the correction is expensive.
- `Ecc` below 0.005.
- Gear up, nose cone closed, radiators open (`D`).

If you would like to begin in orbit, take the following scenario. The ship is in the right plane,
and the burn is due a quarter of an hour after the start. Copy the text into a file with the name
`To the Moon.scn` in the folder `Scenarios` (Appendix B explains this format):

```text
BEGIN_ENVIRONMENT
  System Sol
  Date MJD 61500.25
END_ENVIRONMENT

BEGIN_FOCUS
  Ship GL-01
END_FOCUS

BEGIN_CAMERA
  TARGET GL-01
  MODE Cockpit
  FOV 60.00
END_CAMERA

BEGIN_HUD
  TYPE Orbit
  REF AUTO
END_HUD

BEGIN_MFD Left
  TYPE Transfer
  REF Earth
  TARGET Moon
END_MFD

BEGIN_MFD Right
  TYPE Orbit
  PROJ Ship
  REF Earth
  TARGET Moon
END_MFD

BEGIN_SHIPS
GL-01:DeltaGlider
  STATUS Orbiting Earth
  ELEMENTS 6636010 0.0005 5.1889 322.6371 60 159.8968 61500.25
  AROT -174.730 19.930 -86.653
  VROT -0.06692 0 0
  PRPLEVEL 0:0.589 1:1
END
END_SHIPS
```

The original has flights to the Moon, too, but they are not the best place to begin. In
`Navigation/Lunar transfer/Lunar transfer 1` you sit in a Shuttle-A, for which the numbers of this
chapter do not hold. `Challenges/Challenge 2 - Lunar transfer` begins on the day on which you start
it, so its plane contains the Moon only on a few days of the month. `Tutorials/DG to the moon` is a
recorded flight that lands at the same base as we do. It is worth watching first (Chapter 8).

![The whole flight to scale: the Moon moves 43° during the three days, and the burn takes place when it is still 129° ahead of the place where you start.](../images/ch24-transfer.svg)

![The mission as a timeline; the first times count from the burn that leaves the Earth.](../images/ch24-timeline.svg)

## Aim at a place where the Moon is not yet

A flight that just reaches the Moon's distance takes five days. With a few meters per second more it
takes a bit over three. We choose **3,130 m/s**.

1. Open the Transfer MFD on the left (left `Shift`+`F1`, then left `Shift`+`X`). The reference is
   `Earth`; select the target `Moon` with left `Shift`+`T`.
2. Switch on the hypothetical orbit (HTO) with left `Shift`+`X`. A dashed ellipse appears. It is the
   orbit you *would* get.
3. Raise `Dv` with left `Shift`+`=` to 3.130k. Hold the keys, and the numbers run faster.
4. Now turn the ellipse with left `Shift`+`,` and `Shift`+`.` until the two values `TLi` are equal:
   the one of your orbit on the left, and the one of the Moon on the right. Then you and the Moon
   will be at the crossing at the same time.

![The Transfer MFD ten minutes before the burn: both values TLi say 276.97 degrees, so ship and Moon reach the crossing together.](../images/ch24-transfer-mfd.svg)

This drawing ignores the Moon's gravity, and so it is only the first aim. For the second one, switch
to the numerical trajectory with left `Shift`+`M`. It shows how the path is really bent near the
Moon, and it is computed again after every change. If it ends before the Moon, make its steps longer
with `Shift`+`Z`. Then change `Dv` and `TLe` by single steps until the path passes just in front of
the Moon, and the line `Min` says about **1.86M**: that is 120 kilometers above the ground, because
the Moon has a radius of 1,738 kilometers.

> [!TIP]
> In the scenario above, `TLe` 220° and `Dv` 3.150k do this. You arrive after 2.7 days, a little
> earlier than in the tables of this chapter, and a little faster.

## The burn that leaves the Earth

1. Press `[` for prograde two minutes before `DTe` reaches zero.
2. The burn takes **181 seconds**. Half of it belongs before the calculated place: begin 90 seconds
   early, with full thrust.
3. Watch `Dv` fall. At 50 m/s reduce the thrust, at 2 m/s change to the thrusters in LIN, and stop
   at zero. You have used 1,447 kilograms of fuel.
4. Switch the HTO off with left `Shift`+`X`. The MFD now shows your real orbit and its real meeting
   place.

You are fast now, 10.9 km/s, and lose speed with every minute. After one hour you are 23,000
kilometers away and make 5.7 km/s; after one day 205,000 kilometers and only 1.5 km/s.

| Time | Distance from the Earth | Distance from the Moon |
|---:|---:|---:|
| 12 h | 133,000 km | 267,000 km |
| 24 h | 205,000 km | 210,000 km |
| 48 h | 303,000 km | 119,000 km |
| 66 h | 355,000 km | 54,000 km |

## Correct on the way

How exact was the burn? **One meter per second** more or less moves the point where you pass the
Moon by about 1,000 kilometers. That sounds worse than it is, because the same push also corrects
it, and early pushes are cheap.

- **After two hours** refresh the numerical path with `Shift`+`U`, look at `Min`, and bring it back
  to 1.86M with a few meters per second. A test flight in the simulator needed 7 m/s.
- **After 66 hours** you come into the realm of the Moon: from now on, an orbit around the Moon
  describes your path better than an orbit around the Earth. Change the reference of the Orbit MFD
  to `Moon` (`Shift`+`R`). It shows an open curve, and `PeA` is the height at which you will pass.
  Turn the ship at a right angle to the flight, to the left or right, and push until `PeA` is **120
  kilometers**.
- **Now the base.** Open the Map MFD with the reference `Moon` and look at your track. It must pass
  over Brighton Beach, at 41° north and 33° west. Push along `;` (normal) or `'` (antinormal) until
  it does. So far out this costs roughly 70 m/s, 30 kilograms of fuel. The same turn in the low
  orbit would cost over 1,100.

> [!TIP]
> Do this in turns: plane first, then `PeA`, then the plane again. Each push changes the other value
> a little.

> [!NOTE]
> With `AR` (automatic reference) the Orbit MFD shows the body that pulls most strongly at the ship.
> Between about 259,000 and 356,000 kilometers from the Earth this is the *Sun*, and its ellipse
> says nothing about your flight. Choose the `Earth` yourself with `REF`, and later the `Moon`.

## If you do nothing

Then you pass behind the Moon, and it throws you back toward the Earth. With exactly the right
speed, 3,143.6 m/s in our example, you even come back into the air without any further burn.

![The free return, drawn so that the Earth and the Moon stand still: out in 69 hours, around the Moon, and home.](../images/ch24-eight.svg)

The first Apollo flights to the Moon used such paths, so that a failed engine would not have been
the end. Yours, with 3,130 m/s, also comes back, but it misses the air; a small burn on the way home
corrects that. It is good to know which burn you can afford to miss.

## Into orbit around the Moon

![The arrival: at the lowest point behind the Moon, 47 seconds of thrust bend the open path into a circle.](../images/ch24-capture.svg)

1. Ten minutes before the lowest point (`PeT` = 600) press `]` for retrograde.
2. You arrive with 2,488 m/s, and a circle at this height needs 1,624. So the burn is **863 m/s**,
   47 seconds. Begin 24 seconds before the lowest point with full thrust.
3. `Ecc` falls below 1: you are caught. `ApA` appears and comes down quickly. Stop when it is 120
   kilometers, too.

This is the one burn that you must not miss. If you did, you are on the way home: continue with the
way back, or brake later and accept a long ellipse.

The Moon turns under your orbit, but only by about one degree per loop. One loop takes two hours.

> [!TIP]
> With the setting *Planets pull as they are* (Chapter 5), do not leave a ship in a low orbit for
> weeks. The Moon is lumpy, and an orbit 100 kilometers high can come down by itself: with an
> inclination of 11 degrees within three weeks. With 86 degrees it stayed up for all three months of
> our test.

## The landing

There is no air, so nothing brakes you, nothing carries you, and nothing stops you from flying very
low and very fast. First tune the radios in the COM/NAV MFD: **116.30 MHz** for the VOR beacon of
Brighton Beach (`LBB`, 500 km) and **132.20 MHz** for pad 1. Pads 2 to 6 follow in steps of 0.10
MHz.

> [!WARNING]
> Altitudes in orbit count from the Moon's *mean radius*, and the ground is higher or lower.
> Brighton Beach lies about 2.5 kilometers lower. Mountains can be several kilometers higher. Near
> the ground trust only the altitude above ground (Surface MFD).

1. Wait until your track leads over the base. If it passes too far to the side, one or two loops
   later the Moon has turned the base closer to it.
2. **57 minutes before the base**, half an orbit away, burn 24 m/s retrograde. Your lowest point is
   now 15 kilometers high and lies over the base. Warp.
3. At 15 kilometers you make 1,700 m/s. Turn to retrograde with `]`, and look at `DST` of the VOR.
   Give full thrust at **84 kilometers**.
4. Keep the nose exactly on the horizon, by hand as soon as you begin to sink. The main engines
   brake, and the hover engines carry you (`Numpad 0`). You need little at first, because at this
   speed the ship nearly flies around the Moon, and 27 kN at the end.
5. After **85 seconds** you have 100 m/s left, are 13.7 kilometers above the base, and have 6
   kilometers to go. Engines off. Turn the nose forward and level the ship with `L`, and open the
   doors of the retro engines with `Ctrl`+`K`. From 3 kilometers on take away the rest of the speed
   with the retro engines, so that you stand above the pad.
6. Go down with 85 m/s, straight. Below 1.3 kilometers above the pad slow down: a good rule is *one
   fifteenth of the altitude*, 40 m/s at 600 meters, 10 at 150, 1 at 15.
7. Gear down with `G` at 2 kilometers. In the VTOL display center the cross with the thrusters in
   LIN. Land with 1 m/s, and take the hover engines back to zero.

![The landing: the solid line is the height, the dashed line the speed over the ground.](../images/ch24-touchdown.svg)

From the full thrust to the ground it takes five minutes. Our flight touched down ten centimeters
from the middle of the pad; a program has steady hands. The landing costs 927 kilograms of fuel,
most of it for braking. Hovering is the part that you can waste: each minute costs 40 kilograms.

![A screenshot of the program: a Delta-glider on a pad of Brighton Beach. Behind it stands a hangar.](../images/screens/ch24-pad.png)

## Is there enough fuel?

![The fuel of the whole round trip: the climb from the Earth needs more than everything else together, and 2.2 tons are left at the end.](../images/ch24-fuel.svg)

More than half of the round trip's fuel is gone before you are in your first orbit. The reserve of
2.2 tons is worth nearly 7 km/s, because the ship is light by then. So use it: hover longer, fly to
another pad, take the faster way home.

These numbers are for a flight without help. With the usual settings, the landing pad on the Moon
fills your tanks, and then there is more than enough. If you want to do it like us, switch off *Landing
pads fill the tanks* on the launchpad (Chapter 4).

## Back to the Earth

1. **Start.** Hover engines up to 50 meters, turn to the **east**, a heading of 90°, gear up, then
   full main thrust with the nose 20° above the horizon. At a height of 3 kilometers lower the nose
   to 5°. Without air you do not need to climb first: only over the mountains. After two minutes
   `ApA` says 120 kilometers. Engines off; make the orbit round at the highest point. All of this
   needs 1,830 m/s.
2. **Homeward.** Press `[` and burn **900 m/s**, 44 seconds, when the Map shows you at **90° west**.
   That is the edge of the Moon as the Earth sees it. You leave the Moon with one kilometer per
   second.
3. **Why there?** The Moon runs around the Earth, also with about one kilometer per second. To fall
   home, you must leave it *backward*, against its motion, so that almost nothing of that speed is
   left. The push at the western edge sends you out on the other side, backward and a little toward
   the Earth.
4. **16 hours later** you leave the realm of the Moon. Set the reference of the Orbit MFD to
   `Earth` and look at `PeA`. Do not be alarmed if it is negative: one degree more or less at the
   burn is worth more than 1,000 kilometers here. Turn the ship at a right angle to the flight, and
   push. Each meter per second changes `PeA` by about 57 kilometers. Our flight needed 17 m/s for
   265 kilometers.
5. **One day before the arrival** look again, because the Sun and the Moon have pulled, too: another
   16 m/s. Four hours before, one is enough.
6. **Arrival.** Three days after the burn you come back with 10.9 km/s. Real capsules now dive into
   the air. You have fuel, so do it gently: at the lowest point burn retrograde, 3,137 m/s, 145
   seconds. Begin half of it before the point. You are as high as in the beginning, but in another
   plane.
7. Look at `Inc` in the Orbit MFD with the frame `EQU`. If it is larger than 28.6°, your track
   passes over Cape Canaveral, and you go home with Chapter 25. In our flight it was 73°.

> [!NOTE]
> The original does not calculate heat, so a direct entry with 11 km/s would not burn your ship. The
> loads would still be there: without lift in the right direction the ship would either dive too
> steeply or skip out again. Save the flight before (`Ctrl`+`S`), and try it.

## If it goes wrong

| What you see | What it means | What to do |
|---|---|---|
| *No intersection*, and `TLi` is N/A | `Dv` is too small, the ellipse does not reach the Moon | raise `Dv` above 3.120k |
| `RInc` is several degrees | your plane does not contain the Moon | burn at one of the two points where the orbits cross, or align first |
| you pass the Moon at 10,000 km | burn not exact, no correction | correct at once; every hour makes it more expensive |
| `PeA` at the Moon is negative | you would hit it | push away from the Moon, across the flight |
| you brake and `ApA` does not appear | `Ecc` is still above 1 | keep burning |
| too fast over the base | braked too late | full thrust until you stand, then fly back low; it costs fuel, not the ship |
| the ship sinks faster and faster | hover thrust below the weight | `Numpad 0`; if in doubt, up first, then think |

## Why it works

Halfway to the Moon you are still a satellite of the Earth, on a very long ellipse whose upper end
lies behind the Moon's orbit. The Moon catches nobody: whoever comes from outside also leaves again,
unless they brake. The two burns with which you go into the ellipse and out of it are those of
Chapter 22, only larger. Volume 2, Chapter 17 calculates the way with you, Volume 1, Chapter 14
explains the numerical path with two centers of gravity, and Volume 3, Chapter 10 treats the
touchdown.
