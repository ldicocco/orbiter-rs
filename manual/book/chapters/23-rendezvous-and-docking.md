# Chapter 23 · Rendezvous and Docking

> [!NOTE]
> **About the numbers.** They are computed for the orbits of the scenario, and a test flight in the
> simulator agrees with them up to the braking. The speeds of the last kilometers are a proposal.

You are in the same orbit as the station, but not at the same place: it is ahead of you by a sixth
of a turn. This chapter closes the gap. It has three parts that feel quite different. First you plan
and wait for hours, then you brake, and then you fly the last kilometers slowly and by hand, until
the two docking ports touch with a tenth of a meter per second.

You need the Sync Orbit MFD (Chapter 18), the Docking MFD (Chapter 17) and the radio (Chapter 20).
The linear mode of the thrusters is in Chapter 9.

## Where you begin

This is the end of Chapter 21: a round orbit 360 kilometers high, in the plane of the ISS. The
numbers in this chapter belong to this place. If you do not want to launch every time, you have
three other places to begin:

- `Tutorials/DG-ISS Sync Dock`: you are in the plane of the ISS already, on an ellipse between 307
  and 442 kilometers, and the station is 8° *behind* you. Make the orbit round first, 364 kilometers
  high (Chapter 22). The radio is tuned.
- The end of Chapter 22, after you have gone down to 364 kilometers. The plane is right, and the
  station is anywhere.
- `Demo/DG ISS Approach`: you are 580 meters from the station, almost at rest. Begin with the
  section "The approach". Here the five ports have the frequencies 108.05 to 108.25 MHz, and NAV1 is
  tuned to 108.10, port 2.

From another place the times and the size of the burn are different, but the steps are the same.

Two things must be right before you plan anything:

- `RInc` below 0.5° (Align Planes MFD, Chapter 22);
- a round orbit at the station's altitude: `Ecc` below 0.005.

## The plan

The station is **58.2° ahead**, 6,800 kilometers along the orbit. (`DLng` in the Sync Orbit MFD is
this angle; when it is negative, the station is behind you.) If you point at it and burn, you will
not come closer: more speed lifts your orbit, a higher orbit takes longer, and you fall back. So you
use exactly that. You burn prograde *here* and fly an ellipse with a longer period. You return to
this place later than you would have, and the station has gone further in the meantime. After a few
loops it arrives here in the same second as you.

![The chosen ellipse: three loops of 117 minutes for you, while the station makes three turns of 92 minutes and five sixths of a fourth.](../images/ch23-phasing.svg)

How many loops is your choice. A single one is quick and expensive, many are cheap and slow:

![Each additional loop makes the burn smaller and the wait longer; the low way below the station's orbit is cheap, but it leads through the upper air and takes more than sixteen hours.](../images/ch23-waiting.svg)

| Loops | First burn | Highest point | Until the meeting |
|---:|---:|---:|---:|
| 1 | 1,193 m/s | 7,111 km | 2 h 49 min |
| 2 | 765 m/s | 3,908 km | 4 h 20 min |
| **3** | **564 m/s** | **2,772 km** | **5 h 52 min** |
| 4 | 447 m/s | 2,189 km | 7 h 24 min |
| 5 | 371 m/s | 1,834 km | 8 h 55 min |

The angle depends on the minute of your launch: every minute earlier or later changes it by almost
four degrees. The Sync Orbit MFD computes with your own angle, so follow the instrument, not the
table.

You pay twice, because you must brake by the same amount when you arrive. Three loops cost 1.1 km/s
in total and half a ton of fuel. For the Delta-glider that is little, and with time warp six hours
are a few minutes.

![The rendezvous as a timeline; the times count from the first burn.](../images/ch23-timeline.svg)

## The first burn

1. Open the Sync Orbit MFD on the right (right `Shift`+`F1`, then right `Shift`+`Y`) and select the
   target `ISS` with right `Shift`+`T`.
2. Press right `Shift`+`M` until the first line says `Ref: Sh periapsis`. The meeting place is now
   the lowest point of your ellipse, and that is where you will burn.
3. Press `[` for prograde and wait until the ship is steady.
4. Burn with full thrust, about 33 seconds, and watch the two columns of the list. `Sh-ToR` are the
   times until you pass the meeting place, now and after each further loop; `Tg-ToR` are the same
   times for the station. The numbers on the left grow while you burn.
5. The two times that fit best turn yellow. Stop when **line 2 on the left equals line 3 on the
   right**, about 21.1k just after the burn. (The lines count from 0, so line 2 is your third
   passage.) Use small thrust at the end and look at `DTmin`: it is the difference in seconds.
6. Finish with the thrusters: `Numpad /` for LIN, then short pushes with `Numpad 6` until `DTmin` is
   below 1.

Take the last step seriously. The station flies 7.7 kilometers in a second. And 1 m/s too much in
this burn makes you ten seconds late after three loops, that is, 77 kilometers.

![Sync Orbit five minutes after the burn: your third passage of the meeting place and the station's fourth happen at the same time.](../images/ch23-sync-mfd.svg)

## Waiting

Warp. Once in every loop, near the lowest point, return to normal time and correct `DTmin` with the
thrusters. The earlier you correct, the cheaper it is.

During the last loop, prepare the radio. Open the COM/NAV MFD (`Shift`+`F1`, then `Shift`+`C`).
Select a receiver with `Shift`+`,` and `Shift`+`.`, change whole megahertz with `Shift`+`-` and
`Shift`+`=`, and fractions with `Shift`+`[` and `Shift`+`]`:

| Receiver | Frequency | What it hears |
|---|---|---|
| NAV1 | 131.30 MHz | the transponder of the ISS, up to 1,000 km away |
| NAV2 | 137.40 MHz | the docking system of port 1, up to 20 km away, if the scenario says nothing else; 10 km in `Checklists/Mission 1` |

The other ports of the ISS are 137.30, 137.20, 137.10 and 137.00 MHz.

## Meet and brake

You come from behind and from above, as on a slide, and arrive with 564 m/s. Seen from the station,
the last six minutes look like this:

![The last minutes before the meeting, seen from the station: the ship comes down from behind and would pass with 564 m/s.](../images/ch23-arrival.svg)

1. Return to normal time ten minutes before the meeting.
2. Press `H` until the head-up display shows the docking mode, and `Ctrl`+`R` until it uses NAV1.
   The box with the name `ISS` is the station, and the number under it is the distance. The marker
   `V[ISS]` is the direction in which you move relative to it, with the speed under it; `-V[ISS]` is
   the opposite direction.
3. Turn the ship until the nose points at **`-V[ISS]`**. The main engines now push against your
   relative motion. Here the ship must look backward.
4. Begin to brake with full thrust when the distance is about **13 kilometers**. The burn lasts 33
   seconds, and you need about 9 kilometers to stop.
5. Keep the nose on `-V[ISS]`; it wanders at the end. Below 20 m/s use small thrust. Stop below 1
   m/s.

You should now hang a few kilometers from the station, almost at rest. If it is more than 10
kilometers, turn toward the box, go there with 40 m/s, and brake again.

> [!IMPORTANT]
> Do not count on the last second. The rule for every braking maneuver is distance = speed squared
> divided by twice the deceleration. With 17 m/s², that is 9.4 kilometers for 564 m/s, 300 meters
> for 100 m/s, and 3 meters for 10 m/s.

## The approach

Now set the head-up display to NAV2 with `Ctrl`+`R`, and open the Docking MFD (`Shift`+`F1`, then
`Shift`+`D`); choose NAV2 there with `Shift`+`N`. As soon as you are within the range of the port,
the yellow field says `IDS`, and ten rectangles appear in space. They stand on the axis of the
docking port, one every 50 meters from 50 to 500 meters. The double line is the side that must be *up*.

![The view ahead at 620 meters, zoomed in: the gates lead from the lower left to the port, and the marker V shows that you are drifting past the station on its right.](../images/ch23-view.svg)

1. Open the nose cone with `K`: the docking port of the Delta-glider is under it. Open the doors of
   the retro engines with `Ctrl`+`K` as well, because you will brake with them. The head-up display
   of the original blinks until it is open. Neither program checks it at the moment of contact, but
   a careful pilot does.
2. Go to the outermost gate first, not to the station. If the gates stand on the far side, fly
   around the station with a distance of at least 500 meters.
3. Turn the ship until it looks along the axis of the gates, and stop all rotation with `Numpad 5`.
4. Change the thrusters to **LIN** with `Numpad /`. From now on the ship keeps its direction, and
   you only shift it: `Numpad 6` forward, `Numpad 9` back, `Numpad 1` and `3` left and right,
   `Numpad 2` and `8` up and down. Together with `Ctrl` they push with a tenth of their strength.
5. Close in as the red line in the next figure says. Reduce your speed *before* each distance.

![The steps of the approach against the speeds from which the retro engines and the thrusters can just bring the ship to a stop: all steps stay well below.](../images/ch23-closing.svg)

| Distance | Closing speed | Time |
|---|---:|---:|
| 10 km to 3 km | 40 m/s | 3 min |
| 3 km to 500 m | 10 m/s | 4 min |
| 500 m to 100 m | 2 m/s | 3 min |
| 100 m to 20 m | 0.5 m/s | 3 min |
| 20 m to 5 m | 0.2 m/s | 1 min |
| the rest | 0.1 m/s | 1 min |

You will drift sideways and up or down although you did nothing. That is no mistake of yours. You
and the station are on slightly different orbits, and they pull apart. Correct in small pushes, one
direction at a time.

## The last hundred meters

Look at the Docking MFD now, not out of the window.

![The Docking MFD at 60 meters: the green cross says where the axis of the port is, the white cross where the nose should point, and the triangle on the rim shows the bank angle.](../images/ch23-docking-mfd.svg)

Three things must go to the middle, in this order:

1. **The white ×: direction.** It is red as long as you are more than 2.5° off. In ROT mode, turn
   toward it until it is in the center. `Y` and `P` at the bottom show the remaining yaw and pitch.
2. **The white triangle: bank.** It appears when the direction is right within 5°. Roll until it is
   at the top, at 0°. `B` goes to 0.
3. **The green +: position.** In LIN mode, shift toward it. `hD` and `vD` are the distances from the
   axis, `hV` and `vV` the sideways speeds. The yellow arrow shows where the drift is taking you: it
   should point at the cross and become short.

The circle around the middle is the permitted cone: 5.6 meters wide at 60 meters, less and less
toward the port. As long as the cross is inside, it is green; outside, it turns red. Press
`Shift`+`S` for the fine scale when everything is close to the center.

Keep `CVEL` below **0.1 m/s** at the end, and let the ship glide. Do not steer in the last meter.
When the ports are closer than half a meter, they catch, and the MFD shows ` DOCKED `.

Welcome aboard. To leave, press `Ctrl`+`D`, wait until you are ten meters away, and then go back
slowly with `Numpad 9`.

## If it goes wrong

| What you see | What it means | What to do |
|---|---|---|
| no pair of times fits | the ellipse is far from the right one | burn on, or count one loop more |
| `RInc` is red | the planes differ by more than 1° | align them again at the next node, before you warp |
| you are too fast | you braked too late | keep burning toward `-V[ISS]`; you pass the station, stop on the other side and come back |
| the distance grows although you push toward it | you have waited too long on another orbit | brake to 0 relative to the station first, then start again |
| `NO SIGNAL` in the Docking MFD | wrong frequency, wrong receiver, or too far | check COM/NAV; the docking system reaches 10 km here |
| the cross runs away when you push | the ship is in ROT, or upside down | check the mode; bring the bank to 0 first |
| the ship begins to turn slowly | leftover rotation | ROT, `Numpad 5`, back to LIN |

> [!WARNING]
> If you are closer than 100 meters and something is not right, do not hurry. Push back with
> `Numpad 9` until the distance grows, sort it out, and try again. The station has time.

## Why it works

Two ships in the same circle never meet, because they are equally fast. To meet, one of them must
take another time for one loop, and only the size of the orbit decides about that: larger means
longer (Volume 2, Chapter 13). The strange curves of the approach, where braking makes you fall
ahead and accelerating makes you rise, are the same effect on a small scale (also
Volume 2, Chapter 13). How the ports find and hold each other, and why two docked ships then move as
one, is the subject of Volume 2, Chapters 14 and 15.
