# Chapter 22 · Changing Your Orbit

> [!NOTE]
> **Status.** You can fly this chapter today, exactly as it is written here. The numbers are
> computed from the ship's state in the scenario, and a test flight in the simulator agrees with
> them.

An orbit is not a road on which you can steer. You change it with short burns, and then you
wait while the ship falls along the new path. There are only a few such maneuvers, and every
journey in this book is made of them. In this chapter you fly them one after the other: make
an orbit round, make it higher, and turn its plane until it fits that of the space station.

Chapter 9 explains the engines, Chapter 11 the autopilots, and Chapters 15 and 18 the two
instruments that you will look at.

## Three rules

![Burning along the flight lifts the other side of the orbit, burning against it lowers the other side, and burning across it turns the plane.](../images/ch22-directions.svg)

1. **A burn changes the other side.** You always come back to the place where you burned. Push
   *prograde*, along your flight, and the opposite side of the orbit rises. Push *retrograde*,
   against your flight, and it falls.
2. **Heights are changed at the ends.** Burn at the highest point to move the lowest one, and
   at the lowest point to move the highest one. Anywhere else you move both, and turn the
   ellipse as well.
3. **Planes are changed at the crossings.** Two orbits around the same planet cross at two
   places, the *nodes*. Only there can a burn across the orbit turn one plane into the other.

To burn, always do the same five things: turn the ship with an autopilot, warp until shortly
before the point, return to normal time, burn while you watch *one* number, and stop.

## The scenario

Start `Delta-glider/DG Mk4 in orbit`. You are in GL-01, in space, on 14 March 2001. Open the Orbit
MFD on the left; press left `Shift`+`D` if it shows `PeR` and `ApR`, so that you read altitudes.
The display on the right stays dark, because the scenario asks for the Surface MFD, which comes with
M4; you will need it only in exercise 3. You see:

| Reading | Value | In words |
|---|---:|---|
| `PeA` | 161.6k | the lowest point is 162 km high: there is still a trace of air |
| `ApA` | 562.2k | the highest point is 562 km high |
| `Ecc` | 0.0297 | the orbit is a slightly flattened circle |
| `T` | 5.498k | one orbit lasts 92 minutes |
| `ApT` | 2.529k | you reach the highest point in 42 minutes |
| `Vel` | 7.919k | your speed is 7.9 km/s |

The ship weighs 19 tons, and 7.1 tons of that are fuel for the main engines. They can change your
speed by 19 km/s in total. That is more than enough for the Moon and back.

![The orbits of this chapter with their altitudes drawn three times too large: from the dashed ellipse to the first circle, up along the red half ellipse, and into the second circle.](../images/ch22-ladder.svg)

## Exercise 1: make the orbit round

The orbit touches the air at its lowest point. Lift that point by a burn at the highest one.

1. Press `[` for prograde. The ship turns its nose into the direction of flight and holds it
   there.
2. Press `T` a few times to warp. Return to normal time with `R` when `ApT` falls below 60.
3. When `ApT` is 3, press and hold `Numpad +`. Watch **`PeA`**: it rises from 162 kilometers,
   by about 60 kilometers in every second.
4. Let go when `PeA` nearly equals `ApA`. That takes **114 m/s**, or 7 seconds.

![The Orbit MFD ten seconds before the first burn: the ship is at the highest point, and the burn will lift the lowest one.](../images/ch22-orbit-mfd.svg)

`Ecc` is close to 0 now, and `Alt` hardly changes any more. The two marks on the ellipse, the
filled one for the lowest and the open one for the highest point, begin to jump around: in a
round orbit no point is the lowest.

> [!TIP]
> The last second is too long at full thrust. Stop early, press `Ctrl`+`Numpad +` for a moment
> to set a few percent of thrust, and end the burn with `Numpad *`.

## Exercise 2: climb to 1,000 kilometers

You need two burns now: one that lifts the other side to the new altitude, and one over there
that brings the first side after it. This is the *Hohmann transfer*, the cheapest way between
two circles.

1. Stay prograde. You can start anywhere, because the orbit is round.
2. Burn until `ApA` reads **1.000M**: 115 m/s, 7 seconds.
3. Now `ApT` counts down from 3.0k. Warp for 50 minutes, to 60 seconds before the highest
   point.
4. At `ApT` 3, burn again until `PeA` is 1.000M as well: 113 m/s, 7 seconds.

Look at `Vel` before and after. In the low circle you flew at 7.58 km/s, in the high one you
fly at 7.35 km/s. You have burned twice *along* your flight and are slower than before: the
climb has eaten more speed than the engines gave. That is why nobody catches a station ahead
by simply accelerating toward it, and why Chapter 23 exists.

To go down again, do the same with `]`, retrograde: first burn at any point until `PeA` is
right, second burn at the lowest point until `ApA` has followed.

## Exercise 3: turn the plane

The station flies in another plane. Switch the display on the right on with right `Shift`+`Esc`,
open the Align Planes MFD there (right `Shift`+`F1`, then right `Shift`+`A`), and select the
target `ISS` with right `Shift`+`T`.

![The two orbits lie in planes that are inclined by 24 degrees to each other; they cross at the two nodes, and only there can a burn turn one into the other.](../images/ch22-planes.svg)

`RInc` says **24.24°**. That is a large angle; real spacecraft avoid even a few degrees. For
this ship it is one long burn.

1. Look at the block *Node encounter*. It lists the ascending node `AN`, where you cross the
   station's plane upward, and the descending node `DN`, with the angle and the time to each.
   The first line is the one that comes next.
2. Look at the same line in the table below: it names the direction. For `AN` it is `NML-`:
   press `'`. For `DN` it is `NML+`: press `;`. The ship turns until it lies across its path.
3. Warp until `TtB` is about 60. `TtB` is the time to the *beginning* of the burn. It comes
   earlier than the node by half of the burn, because a burn of three minutes should have the
   node in its middle.
4. When `TtB` reaches 0, the word `[BURN]` appears in its place. Hold `Ctrl`+`Numpad +` until
   the engines run at full thrust, and let them run.
5. Watch **`RInc`**. The burn takes three minutes and 1.4 tons of fuel. Below 2°, reduce the
   thrust. Stop when `RInc` does not fall any more.

![Align Planes 200 seconds before the node: what to do is in the line at the bottom, turn to NML-, wait 110 seconds, burn for 180.](../images/ch22-align-mfd.svg)

The instrument says 180 seconds, but you will need only about 174. It calculates with the mass that
the ship has now, and the ship becomes lighter while it burns.

If something remains, half a degree perhaps, repeat the maneuver at the next node, 52 minutes later.
And look at `Ecc`: it has grown to about 0.008, and `ApA` to 1.12M. That is normal after such a long
burn: the plane turns under the ship, and the nose follows, but never exactly. If you like, make the
orbit round again as in exercise 1.

### What a plane change costs

You have just spent **3.1 km/s**, nearly fourteen times as much as for the climb to 1,000
kilometers. A plane change turns your whole speed into a new direction, and 7 km/s are hard
to turn. As a rule of thumb, in a low orbit one degree costs 130 m/s.

![The cost of a plane change grows with the angle; the Delta-glider can pay for 24 degrees easily, while the Space Shuttle could afford less than four.](../images/ch22-price.svg)

From that follow three habits of thrifty pilots:

- Launch into the right plane, as in Chapter 21. There the turning Earth does the work.
- Turn planes where you are slow: high up, or at the highest point of an ellipse. The same turn
  at the station's altitude would cost 140 m/s more than here.
- If you want to climb as well, climb first and turn at the top.

## The whole flight

![The burns of this chapter in order, with the times from the start of the scenario.](../images/ch22-timeline.svg)

| Burn | Where | Direction | Watch | Speed change | Fuel |
|---|---|---|---|---:|---:|
| 1 | highest point | prograde `[` | `PeA` = `ApA` | 114 m/s | 53 kg |
| 2 | anywhere | prograde `[` | `ApA` = 1.000M | 115 m/s | 54 kg |
| 3 | highest point | prograde `[` | `PeA` = 1.000M | 113 m/s | 52 kg |
| 4 | node | antinormal `'` or normal `;` | `RInc` = 0 | 3,111 m/s | 1,385 kg |

You end in the plane of the station, but 640 kilometers above it. If you wish, go down with
two retrograde burns (exercise 2, backward) to 364 kilometers and continue with Chapter 23.

## If it goes wrong

| What you see | What it means | What to do |
|---|---|---|
| `PeA` falls while you burn | the nose points backward | stop, press `[`, wait until the ship has turned |
| `ApA` and `PeA` both rise | you burn too long, or not at an end | stop; go on at the next highest point |
| `PeA` is below 100k | the orbit now goes through the air | burn prograde *at once*, wherever you are |
| `RInc` grows | wrong node or wrong direction | stop; press the other one of `;` and `'` |
| `RInc` stops falling at some degrees | you are too far from the node | stop and finish at the next node |
| `Ecc` is far above 0.01 after the plane change | the nose was not exactly across the path | make the orbit round again as in exercise 1 |

> [!WARNING]
> At high warp the ship covers a kilometer in the blink of an eye. Never burn while the time
> is warped, and never warp past a maneuver "just to save the last minute".

## Why it works

Gravity and speed decide the shape of an orbit, and you can only touch the speed. More speed at
one place means more energy, and the orbit answers by becoming larger on the opposite side
(Volume 1, Chapter 7; Volume 2, Chapter 12). A burn across the flight adds no energy. It only
tips the arrow of your velocity, and with it the plane that contains the arrow and the center
of the Earth (Volume 2, Chapter 12). The amount of fuel follows from the rocket equation: each
kilogram gives a little more speed than the one before, because the ship is lighter (Volume 2,
Chapter 4).
