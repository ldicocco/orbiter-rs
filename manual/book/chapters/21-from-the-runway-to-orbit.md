# Chapter 21 · From the Runway to Orbit

> [!NOTE]
> **Status.** Planned for milestone M4. Today the simulator cannot fly this mission: there are ships
> and engines, but no runway and no air yet. The numbers in this chapter come from a computed flight
> with the Delta-glider's masses, engines and wings, and will be compared with a real one as soon as
> there is one.

In this mission you take the Delta-glider from the runway of the Kennedy Space Center into an
orbit 360 kilometers high, in the plane of the International Space Station. It takes twelve
minutes with the engines running, half an hour of coasting, and one short burn. Chapter 23
continues from there to the station.

You should be able to take off and turn (Chapter 12), to read the Surface HUD (Chapter 13) and
the Orbit MFD (Chapter 15), and to warp time (Chapter 5).

## The scenario

Start `Checklists/Mission 1 - DG to ISS`. It is 15 March 2001, 13:29 UT, and your ship GL-01
stands at the beginning of runway 33, fueled and with four people on board: 24.8 tons.

You are early on purpose. The station's orbit keeps its direction among the stars, while the
Earth turns below it and carries the runway eastward. Twice a day the runway passes through
the plane of the orbit, and only then can you climb straight into it. The first time is
105 minutes after the start of the scenario, at 15:14 UT.

![The plane of the station's orbit is a line on the map that moves west while the Earth turns; the launch window is the moment in which it reaches the runway.](../images/ch21-window.svg)

## The plan

![The mission as a timeline; the times count from the moment in which you open the throttle.](../images/ch21-timeline.svg)

An orbit is not a place high above the air. It is a speed: 7.7 kilometers per second, nearly
all of it sideways. A good climb therefore has two parts: first up, to leave the thick air
behind, and then along the horizon, to gain speed. These are the numbers of the whole flight:

| Time | Event | Altitude | Speed in the air |
|---|---|---:|---:|
| 0:00 | full thrust | 0 | 0 |
| 0:16 | rotate, after 1.3 km of runway | 0 | 152 m/s |
| 0:43 | nose to 70° | 1 km | 293 m/s |
| 2:29 | nose to 20° | 30 km | 441 m/s |
| 3:40 | hold the climb near zero | 50 km | 1.0 km/s |
| 5:20 | climb slowly | 48 km | 2.2 km/s |
| 8:00 | climb slowly | 65 km | 4.3 km/s |
| 11:36 | engines off | 92 km | 7.6 km/s |
| 42:08 | second burn, 6 seconds | 360 km | 7.3 km/s |

They assume that you fly straight ahead without a turn and without wind. Your own flight will
take somewhat longer; ten or twenty seconds more or less do no harm.

## Before the start

1. Open the Orbit MFD on the left (left `Shift`+`F1`, then left `Shift`+`O`). Select the
   station as the target with `Shift`+`T` and the name `ISS`. Press `Shift`+`F` until the
   screen says `Frm EQU`, so that angles count from the equator, and `Shift`+`D` for distances
   from the center of the Earth: the names in the column become `PeR` and `ApR`.
2. Open the Map MFD on the right (right `Shift`+`F1`, then right `Shift`+`M`) and select the
   ISS there too. The curve on the map is the track of the station over the ground.
   With every orbit it lies further west, closer to Florida.
3. Press `H` until the head-up display shows the Surface mode.
4. Warp with `T` until 15:07 UT, then return to normal time with `R`. Be generous: at 100
   times normal speed, one second of not looking costs nearly two minutes.
5. Wait for **15:08**. That is six minutes *before* the runway meets the plane, and it is
   right: the climb lasts nearly twelve minutes, and its middle should be in the window.

## Up

1. Hold `Ctrl`+`Numpad +` until the main engines run at full thrust. With `Ctrl` the throttle
   stays where you leave it; without it, the engines run only as long as you press the key.
   Steer along the center line with `Numpad 1` and `Numpad 3`.
2. At **150 m/s** pull the nose up with `Numpad 2`, gently, to 10° on the pitch ladder. The
   ship lifts off by itself.
3. Retract the gear with `G`.
4. Turn right to a heading of **140°**. Bank with `Numpad 6`, pull with `Numpad 2`, and roll
   back with `Numpad 4` about 10° before you arrive. At this speed and 60° of bank the turn
   takes nearly a minute. Do not let the nose drop below the horizon.
5. At an altitude of about 1 kilometer, raise the nose to **70°** and keep it there. The ship
   climbs through 10 kilometers after 84 seconds and through 30 kilometers after two and a
   half minutes.

![The first 170 kilometers, true to scale: a steep climb out of the thick air, then a long flat run on which the ship gains its speed.](../images/ch21-climb.svg)

## Along

1. Above **30 kilometers** the control surfaces have almost no air left to push against. Turn
   on the reaction control system with `Ctrl`+`Numpad /` if it is off, and check that it is in
   the mode ROT; `Numpad /` alone changes between ROT and LIN.
2. Lower the nose to **20°** and correct the heading to 140°. The ship still climbs from its
   momentum. Its climb becomes slower and nearly ends at 50 kilometers.
3. Now look at the vertical speed on the Surface MFD. Keep it between 0 and +100 m/s with
   small changes of the nose: up when it falls, down when it grows. You will need a pitch
   between 20° and nearly 0°, less and less with time. The faster you go, the more your path
   bends with the Earth, and the less thrust you need to stay up.
4. Bring the Align Planes MFD to the right side (`F1` and `A` with the right `Shift`, target
   `ISS`) and watch
   `RInc`, the angle between your plane and the station's. If it stops falling, steer a few
   degrees to the side on which it falls again.

![Altitude and speed of the computed climb, next to a flight that was recorded in the original; the pilot of that flight stayed lower and used about the same amount of fuel.](../images/ch21-profile.svg)

> [!TIP]
> Fly by the vertical speed, not by the pitch angle. If you are at 50 kilometers and the ship
> climbs with 200 m/s, you are wasting thrust on altitude that you do not need yet.

## Engines off

During the last minutes the Orbit MFD becomes the important instrument. The green ellipse
grows out of the Earth on the far side, and `ApR`, the distance of its highest point, begins
to run. At the end it gains more than 50 kilometers every second.

1. When `ApR` passes 6.6M, reduce the thrust to about a quarter with `Ctrl`+`Numpad -`, and put
   a finger on `Numpad *`, which stops the engines.
2. Press it at **6.731M**. That is 360 kilometers above the ground and the altitude of the
   station's orbit.

If you are late, press `Numpad -` for a moment. The retro engines take back about 12
kilometers every second.

![The Orbit MFD in the second in which the engines stop: the highest point is right, the lowest point is still almost at the ground, and the inclination equals that of the station.](../images/ch21-cut-off.svg)

You are in space now, but not in orbit. The lowest point of your path is only 16 kilometers
above the ground on the other side of the Earth. Without another burn you would be back in the
air in about an hour.

## The second burn

1. Change the head-up display to Orbit mode with `H` and press `[`. The autopilot turns the
   nose *prograde*, that is, in the direction of flight.
2. Watch `ApT`, the time to the highest point: about 30 minutes. Warp, but come back to normal
   time when `ApT` is below 60.
3. At `ApT` 3 press `Numpad +` and hold it. `PeR` climbs quickly. The burn needs only
   **101 m/s**: 6 seconds and 49 kilograms of fuel.
4. Let go when `Ecc` is smallest or `PeR` has reached 6.73M, whichever comes first. Use `Ctrl`
   with small thrust for the last bit, if you like it exact.

![The path from the runway to the highest point, with altitudes drawn too large: the second burn turns the ellipse into a circle; without it, the ship falls back into the air.](../images/ch21-insertion.svg)

You are in orbit: 360 kilometers high, 92 minutes for one turn. Of the 12.9 tons in the main
tank, 7.3 are left. That is enough for everything in the next chapters.

## The last fraction of a degree

`RInc` in the Align Planes MFD will not be exactly zero. Up to half a degree is good, and more
than one is worth a correction. Every degree costs about 135 m/s, 8 seconds of thrust.

1. In the Align Planes MFD, look which node comes next: `AN`, the ascending node, or `DN`, the
   descending one.
2. For `AN`, press `'` (antinormal, `NML-` on the screen). For `DN`, press `;` (normal,
   `NML+`). Wait until the ship has turned.
3. Warp to the node, and burn when `TtB`, the time to the burn, reaches 0.
4. Stop when `RInc` does not fall any more. Chapter 22 explains this maneuver in detail.

## If it goes wrong

| What you see | What it means | What to do |
|---|---|---|
| the ship does not lift off at 150 m/s | the nose is too low | pull further, up to 15°; there are 3 kilometers of runway left |
| the ship tumbles above 30 km | the wings have lost the air | reaction control on, `Numpad 5` to stop the rotation, then slowly back to the horizon |
| it sinks at 50 km | too little pitch | nose to 25° until the vertical speed is positive; below 40 km the air costs you much speed |
| `ApR` is far beyond 6.731M | the engines stopped late | turn retrograde (`]`) and burn back at once, or accept it: a higher orbit is an orbit too |
| `RInc` is 3° or more | wrong time or wrong heading | with this ship you can afford 400 m/s; with others, wait for the next window: 15 hours later toward the northeast, a day later in this direction |
| you missed the window | the plane is west of the runway | launch anyway for practice, or warp to 06:30 UT of the next day and fly to the northeast, heading 43° |

## Why it works

At 7.7 km/s the ground curves away below you as fast as you fall: that is all an orbit is
(Volume 1, Chapter 1). The steep beginning saves the energy that thick air would take (Volume
3, Chapter 5). The coast to the highest point is there because a burn changes the *opposite*
side of the orbit the most: 101 m/s at the top lift the bottom by 345 kilometers (Volume 2,
Chapter 12). And the ship can do all this in one piece only because its engines throw their
exhaust out at 40 kilometers per second, nine times faster than those of the Space Shuttle.
In that respect it is science fiction; the orbits are not (Volume 2, Chapter 4).
