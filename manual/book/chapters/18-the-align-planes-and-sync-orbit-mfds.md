# Chapter 18 · The Align Planes and Sync Orbit MFDs

> [!NOTE]
> **About the pictures.** The simulator's own code has drawn the screens in this chapter, but with
> other colors and with numbered marks.

To meet another ship you have to agree with it about three things: the *plane* of the orbit, its *shape*,
and the *time*. This chapter is about the instruments for the first and the last. The **Align Planes
MFD** tells you when and how long to burn so that your orbit turns into the plane of the target. The **Sync
Orbit MFD** then tells you when both of you are at the same place. Do it in this order: turning a
plane is expensive, and the second instrument is useless as long as the planes differ.

## Two planes, one line

All orbits around the Earth have the Earth's center in their plane. Two such planes always cut each
other in a line through the center, the **line of nodes**. Only on this line are you in both planes
at once, and so only there can a burn turn one plane into the other.

![Two orbits whose planes cut each other in the line of nodes: at the ascending node the burn goes against the normal, at the descending node along it.](../images/ch18-planes.svg)

You pass the line twice in each revolution. At the **ascending node** (AN) you come up through the
target's plane; there you have to push *down*, against the normal of your orbit (NML−, key `'`). At
the **descending node** (DN) you go down through it, and you push *up*, along the normal (NML+, key
`;`). The normal is the direction that stands at a right angle on your orbit (Chapter 11).

The price depends on your speed and on the angle: in a low orbit about **134 m/s for each degree**.
That is much. This is why it pays to launch into the right plane from the beginning.

## The Align Planes MFD

Key on the mode page: `A`.

![The Align Planes MFD: the plane of the ship differs from that of the space station by 0.62 degrees, and the next node comes in 861 seconds.](../images/ch18-align.svg)

| | On the screen | Meaning |
|---|---|---|
| 1 | Ref Earth, Tgt ISS | the reference body and the target |
| 2 | Current, Target, Relative | inclination and longitude of the ascending node of both planes, always measured from the ecliptic. **RInc**, the *relative inclination*, is the angle between the planes; R says how fast it changes |
| 3 | Node encounter | dA: the angle from you to each node; TtN: the *time to the node*, in s |
| 4 | line to P | your ship on its orbit |
| 5 | yellow line AN–DN | the line of nodes |
| 6 | Thrust 320.0kN | the force of your main engine, from which the length of the burn is computed |
| 7 | the last lines | the burn: Dir, the direction; dV, how much the speed must change, in m/s; BT, the *burn time* in s; TtB, the *time to burn*, in s |

**RInc is the number that counts.** The aim is 0.

TtB is a little shorter than TtN. A burn needs time, and half of it should happen before the node
and half after it. When it is time, the word *[BURN]* appears in the line.

| Button | Key | What it does |
|---|---|---|
| `REF` | `R` | choose the reference body |
| `AR` | `A` | follow the body that pulls most strongly |
| `TGT` | `T` | choose a target |
| `ELS` | `E` | type a plane instead of a target: its inclination and the longitude of its ascending node |
| `MOD` | `M` | what the ship is doing: Orbit, Ballist (it is still climbing) or Surface. In the mode Auto the instrument sees it by itself |

With `ELS` you can go into a plane in which nobody flies yet. A small window asks for the two
numbers in degrees, with a space between them, such as `51.6 120`. Both are measured from the
ecliptic, like the numbers in the column *Target*, and not from the equator. `Enter` takes them, and
`Esc` closes the window. As the name of the target the display then shows `[Custom]`.

### Before the launch

On the ground the instrument is a launch clock. The Earth carries you around, and with you your
future orbit. Twice a day the launch site passes through the target's plane. A launch at such a
moment needs no expensive correction later.

![The rotation of the Earth carries the launch site through the plane of the target's orbit twice a day.](../images/ch18-launch.svg)

On the ground, the times count down to these two moments: launch toward the northeast at the DN and
toward the southeast at the AN. The word *[LAUNCH]* appears at the right time. During the climb,
watch RInc. It says how far the plane that you are making is from that of the target. If your
latitude is higher than the inclination of the target, you never pass through its plane. The
instrument then shows CE, the *closest encounter*, the moment with the smallest error.

### Using it in orbit

1. Choose the target with `TGT`. Read RInc. Below 0.1° you can go on to the next section.
2. See which node comes first: the smaller TtB.
3. Turn to the direction in its line: `'` for NML−, `;` for NML+. Do it early; a turn takes a
   minute.
4. Use time warp until TtB is about 30 seconds, then go back to real time (Chapter 5).
5. When *[BURN]* appears, fire the main engine at full power, and look only at RInc. It falls. R
   shows how fast.
6. Stop when RInc no longer falls. It never becomes exactly 0. If it begins to rise, you have gone
   on too long.
7. For large angles, divide the work over several nodes.

**Reading the screen.** The planes differ by 0.62°. The next node is the AN, in 861 seconds. The
burn goes toward NML−, needs 83.17 m/s, takes 3.8 seconds and begins in 859 seconds.

## The Sync Orbit MFD

Key on the mode page: `Y`.

Now you and the target are in the same plane, like two runners in the same stadium. You are not at
the same place, and driving toward it does not help: if you accelerate, you rise, your way gets
longer, and you fall behind. **Lower is faster.** To catch up, go lower and wait; to let the target
come, go higher.

![Lower is faster: after a quarter of the target's revolution, the ship on the lower orbit has gained on the target.](../images/ch18-phasing.svg)

The Sync Orbit MFD chooses one place, the *reference axis*, and lists when you will be there, and
when the target will be there. You have to make two of these times equal.

![The Sync Orbit MFD: the table with the arrival times of the ship and of the space station at the reference axis.](../images/ch18-sync.svg)

| | On the screen | Meaning |
|---|---|---|
| 1 | Ref: Sh periapsis | which place is the reference axis: here the lowest point of your own orbit |
| 2 | RAnm | the angle from your periapsis to the axis |
| 3 | DLng | the angle from you to the target, seen from the planet: negative means that the target is behind you |
| 4 | Dist, RVel | the distance and the relative speed |
| 5 | DTmin | the smallest difference in time in the table, in s |
| 6 | Ob, Sh-ToR, Tg-ToR | the table: the number of the revolution, and the times until the ship (Sh) and the target (Tg) reach the axis. The best pair is yellow |
| 7 | RInc | the angle between the planes; red above 1° |
| 8 | bright line | the reference axis |
| 9 | dark green line | the direction to your ship |
| 10 | yellow line | the direction to the target |

| Button | Key | What it does |
|---|---|---|
| `TGT` | `T` | choose the target |
| `MOD` | `M` | the axis: Intersect 1 or 2 (where the two orbits cross), the periapsis or apoapsis of the ship (Sh) or of the target (Tg), or Manual |
| `LEN` | `N` | asks how many revolutions the table shall list, from 1 to 18 |
| `R-`, `R+` | `,`, `.` | turn the axis, in the mode Manual |

### Which axis?

Two ships meet only where their orbits touch or cross. If the orbits cross, choose *Intersect 1* or *Intersect
2*. If yours is lower everywhere, first lift one of its ends to the height of the target; this end
is then the axis, for example *Sh apoapsis*. With any other axis you arrive at the same time, but at
different heights.

### How to make the times equal

A burn at the axis changes your period, and nothing else that matters here. You come back to the
axis earlier or later, in every revolution by the same amount.

- You arrive **earlier** than the target: burn **prograde** at the axis. You go higher, and your
  next revolution takes longer.
- You arrive **later** than the target: burn **retrograde**, but look at PeA before the air gets
  you.

### Reading it

In the first row you arrive in 5,273 seconds and the station in 5,381, so you are 108 seconds early.
Your period is longer than that of the station, and you lose some 13 seconds in each revolution. In
row 4 the difference is only 56.71 seconds. This pair is yellow, and DTmin repeats it.

You can wait: after eight revolutions the rest is gone almost by itself. Or you can help. If you
burn prograde at the axis in row 0, you can choose when to meet:

| Meeting after | Burn at the axis |
|---|---|
| 1 revolution | 43 m/s |
| 2 revolutions | 18 m/s |
| 4 revolutions | 6 m/s |

Patience is a fuel. And a strong burn is paid twice, because you have to brake again at the meeting.

One thing is still wrong on this screen: at your periapsis the station flies some 55 km above you.
For a real meeting, change the axis to *Intersect 1* first, and do the same with the times that you
find there.

### Using it

1. Choose the target, and check RInc. Above 1°, return to the first half of this chapter.
2. Choose the axis with `MOD`. If five lines are not enough, take more with `LEN`.
3. Coast to the axis. When the time in the first row is near zero, burn slowly and watch **DTmin**.
   It falls while the best pair moves together. Stop when it is below 1 second.
4. Wait for the revolution in yellow. Check DTmin on the way, and correct at the axis with the small
   thrusters.
5. Near the axis, watch Dist, and stop relative to the target when it is close: Chapter 23.

## Common mistakes

- **Burning at the wrong place.** Away from the nodes a plane burn turns the orbit around another
  line. RInc hardly falls, and the fuel is gone.
- **Mixing up `;` and `'`.** If RInc rises from the first second, stop: you are pushing the wrong
  way.
- **Syncing first, aligning afterward.** The plane burn disturbs the times. Align first.
- **Chasing the target with the engine.** Pointing at it and burning works only for the last
  kilometers.
- **An axis where the orbits do not meet.** DTmin 0 and Dist 60 km means: right time, wrong height.
- **Choosing the wrong yellow pair.** The rows may differ: you on revolution 3, the target on
  revolution 4. That is right; the times count, not the numbers.
