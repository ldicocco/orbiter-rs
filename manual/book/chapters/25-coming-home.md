# Chapter 25 · Coming Home

> [!NOTE]
> **Status.** Planned for milestone M4. Today there is no air in the simulator, no wing and no
> runway. The path of the entry is computed with the lift, the drag and the masses of the
> original's Delta-glider and a standard atmosphere. The speeds of the approach are to be confirmed
> in flight.

On the way up you had engines. On the way down you have height and speed, far more than you
want, and one hour later both must be zero, on a strip of concrete 5 kilometers long. This
chapter flies from the station Mir to runway 33 at Cape Canaveral.

The flight has four parts: a very small burn, half a turn of falling, sixteen minutes in the hot
upper air, and a landing like that of an airplane. You need the Map MFD (Chapter 16), flying in
air (Chapter 12), the HSI (Chapter 16) and radio navigation (Chapter 20).

## Where you begin

Load `Checklists/Mission 3 - Deorbit`. It is 15 March 2001, 21:10 UT. The Delta-glider is docked
to Mir in an orbit 303 to 309 kilometers high; it has 18 percent of its main fuel, 2.3 tons, and
a mass of 14.2 tons.

![The mission as a timeline; the times count from the burn.](../images/ch25-timeline.svg)

## Which pass?

The runway does not come to you. Your orbit is fixed among the stars, the Earth turns below it, and
only on some passes the track leads close to Florida. Open the Map MFD with the target
`Cape Canaveral` and compare your track with its position. These are the next passes:

| Pass of the Cape, after the start | Distance to the side | Useful? |
|---|---:|---|
| 23 min | 627 km | too soon to brake for it |
| **1 h 59 min** | **235 km south** | **yes** |
| 3 h 35 min | 258 km | yes, the second chance |
| 5 h 10 min | 716 km | possible, with a lot of banking |

The wings can take you up to 1,600 kilometers to the side, so 235 is easy. We take the
second pass.

![The way home on the map: the burn over the west coast of Australia, the first air over the Pacific, and the runway behind it.](../images/ch25-track.svg)

## The burn

You must hit the air at a flat angle. Too flat, and the ship skips off like a stone on water and
comes down somewhere else. Too steep, and the loads become large. The dial for this angle is the
lowest point of your orbit, `PeA`, and you must put it *into* the air: to **40 kilometers**.

![The choice: a small burn gives a long, gentle flight, a large one a short and steep one; above a lowest point of about 75 kilometers the ship skips off the air.](../images/ch25-choice.svg)

1. Undock with `Ctrl`+`D`, wait until you are 50 meters away, and push yourself further with
   `Numpad 9` in LIN.
2. Close the nose cone (`K`) and the radiators (`D`). Both must be closed in the air.
3. Warp until **1 hour 14 minutes** after the start. You are over the Indian Ocean, shortly before
   the west coast of Australia (116° east, 27° south).
4. Press `]` for retrograde and wait until the ship is steady. Look out of the window: Mir must not
   be in your way.
5. At 1 hour 15 minutes burn **79 m/s**. With full thrust this is only 3.5 seconds, so use a quarter
   of the thrust (`Ctrl`+`Numpad +`) and look at `PeA` in the Orbit MFD. Stop at 40 kilometers.

> [!IMPORTANT]
> After this burn you are going to land, somewhere. For as long as you are above 100 kilometers,
> you can still change your mind with one push of the main engines forward.

If you missed the moment, wait one more turn: at 2 hours 50 minutes the next chance comes.

![From the burn to the runway: two thirds of the way you fall, the last third you fly in the air.](../images/ch25-geometry.svg)

## Falling

You have 28 minutes. Use them:

1. Press `[` for prograde and then `L`, so that the wings are level and the belly points down.
2. Raise the nose **40°** above the horizon and hold it there with small pushes. The broad belly
   must meet the air, not the nose.
3. Left MFD: Surface. Right MFD: Map with the target Cape Canaveral; the last line shows the
   distance `Dst`.
4. Turn the head-up display to the surface mode with `H`.

At 120 kilometers `Dst` should be about **6,600 km**. If the difference is only a few hundred
kilometers, the wings settle it.

## Through the upper air

Now you exchange speed for heat and distance. There is one plan that tells you whether you are
right: a list of distances, with the height and the speed that belong to them.

![The entry: height against speed, with the distance still to go; each point is a check for you.](../images/ch25-profile.svg)

| To go | Height | Speed |
|---:|---:|---:|
| 6,000 km | 108 km | 7.5 km/s |
| 4,000 km | 79 km | 7.4 km/s |
| 3,000 km | 71 km | 7.2 km/s |
| 2,000 km | 62 km | 6.5 km/s |
| 1,000 km | 52 km | 4.5 km/s |
| 500 km | 44 km | 2.7 km/s |
| 300 km | 39 km | 1.5 km/s |
| 200 km | 34 km | 0.9 km/s |
| 100 km | 20 km | 0.8 km/s |

**The trick is banking.** The wings of the Delta-glider are good, too good: with 40° of attack at
this speed the lift is larger than the weight, and you would climb out of the air again. So you
lay the ship on its side. The lift then points to the left or right, and only a small part of it
still holds you up.

![Banking, seen from behind: the lift stays the same, but the steeper the ship lies, the less of it holds the ship up.](../images/ch25-bank.svg)

1. At **83 kilometers**, 33 minutes after the burn, roll to the left with `Numpad 4` to about
   **80°**. Hold the nose 40° above the direction of flight.
2. Look at the vertical speed in the Surface MFD. It should be about **−60 m/s**. Sinking too
   fast: less bank. Too slowly, or even climbing: more bank.
3. Compare height, speed and distance with the list. **Too short** (you are slower than the list
   at the same distance): bank less, fly higher, brake less. **Too long:** bank more.
4. Banking also turns you. When the nose points more than 10° away from the direction to the Cape,
   roll over to the other side, quickly and through the level attitude. Since the track passes
   south of the Cape, begin with a left bank.
5. The load grows to **3.7 g** at 41 kilometers, with 350 kilometers to go. That is the hardest
   moment. The wings carry six times more.
6. At **50 kilometers** the rudders become effective. Switch the thrusters off with
   `Ctrl`+`Numpad /`, and see that the dial AF CTRL on the panel is ON.
7. Below Mach 10 let the nose come down slowly. At **Mach 3**, 35 kilometers high, level the wings.
   Now you are a glider.

> [!TIP]
> Do not chase the numbers. Change the bank by 5°, wait ten seconds, look again. Air at this height
> is thin, and everything answers late.

## The approach

Below 500 kilometers tune the radios in the COM/NAV MFD: **NAV1 112.70** (the VOR beacon KSCX at the
Cape) and **NAV2 134.20** (the instrument landing system of runway 33). Open the HSI MFD
(`Shift`+`F1`, `Shift`+`H`). Leave the left dial on NAV1; select the right one with `Shift`+`F` and
set it to NAV2 with `Shift`+`N`.

You arrive at 10 kilometers with about 250 m/s. From here the ship glides 60 kilometers without
engines, six meters forward for each meter down. If you are too high, use the airbrakes: `B` moves
them out in steps, `Ctrl`+`B` in.

![The pattern: from the southwest over the coast, a wide turn to the left, and sixteen kilometers straight on to runway 33.](../images/ch25-pattern.svg)

1. Fly to a point about 16 kilometers southeast of the runway, on the line of its middle, and arrive
   there 1,500 meters high with 150 m/s. Engines may help; you have fuel.
2. Turn left with 25° of bank onto **330°**.
3. The right dial of the HSI wakes up within 30 kilometers. The vertical bar is the line of the
   runway, the horizontal bar the slope: **fly toward the bars**. Both in the center mean: you are
   on the line and on the 4° slope.

![The HSI twelve kilometers before the runway: the runway's line is a little to the right, and the glide path lies above the ship.](../images/ch25-hsi.svg)

![The slope of four degrees: 280 meters high at four kilometers, 1,119 at sixteen.](../images/ch25-slope.svg)

4. Gear down with `G` below 300 m/s; it takes seven seconds.
5. Hold **120 m/s** and sink with 8 m/s. With gear and brakes out this needs about 5 to 10 percent
   of thrust.
6. **At 30 meters** raise the nose gently until you sink with less than 2 m/s. Let the ship settle
   on the main wheels, at 100 to 110 m/s (to be confirmed in flight).
7. Let the nose come down, airbrakes fully out with `B`, thrust to zero with `Numpad *`. Below
   100 m/s press the wheel brakes `,` and `.` **together**.

> [!NOTE]
> The lights beside the runway were built for the Space Shuttle, which came down without
> engines. The four lights far before the runway (PAPI) show a slope of **20°** and end two
> kilometers before the threshold: two white and two red mean that you are on it. The short bars
> beside the runway (VASI) show the last 1.5°. On our 4° slope the PAPI is all red. That
> is right, and no reason to climb.

![The lights at the runway: PAPI for the steep glide, VASI for the last flat part.](../images/ch25-lights.svg)

Stop. Look around. You have been to space and came back with the same ship.

## If it goes wrong

| What you see | What it means | What to do |
|---|---|---|
| height grows again below 80 km | too much lift upward | bank more, up to 90°; lower the nose a little |
| 1,000 km to go, but only 3 km/s | too short | wings level, nose down to 10° above the flight path (to be confirmed in flight). If that is not enough, main engines |
| over the Cape with 1.5 km/s | too long | turn a wide circle while banked; it takes speed and height |
| load above 6 g | too steep, or the nose pulled too fast | lower the angle of attack, bank less |
| the ship tumbles below 50 km | thrusters off, rudders not on | AF CTRL to ON; `Ctrl`+`Numpad /` on, `Numpad 5`, start again |
| the horizontal bar at the top | you are below the slope | thrust, level flight until the bar comes to the center |
| the runway is not in front at 300 m | bad approach | full thrust, `G`, once around: you have engines |

`Challenges/Challenge 4 - Entry and landing` takes away the last sentence: there you have hardly any
fuel. The Space Shuttle has its own scenarios, `Space Shuttle Atlantis/Atlantis reentry 1` and `2` and
`Atlantis final approach`; it glides worse, and it always gets only one try.

## Why it works

In orbit you have a speed of nearly eight kilometers per second, and only the air can take it away
for nothing; the engines would need almost as much as at the launch. Air brakes with the square of
the speed and with its density, and the density doubles with every five kilometers downward. So
there is a narrow band of heights in which the brake is strong enough and not yet too strong.
Banking keeps you in this band. Volume 3, Chapter 6 calculates the corridor, Chapter 3 lift and
drag, Chapter 13 the radio beams of the runway, and Chapter 10 the touchdown.
