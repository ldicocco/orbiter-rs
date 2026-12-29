# Chapter 17 · The Docking and VOR/VTOL MFDs

> [!NOTE]
> **Status.** The Docking MFD works, and the simulator's own code has drawn its screen here, with
> other colors and numbered marks. The VOR/VTOL MFD comes with milestone M4, when there are bases to
> land on; its screen is a drawing of how it will look.

Docking and landing on a pad are the same task in two directions. You have to arrive at a
point, at the right place, slowly, and with the right side first. Both instruments show it in
the same way: a round dial that says how far you are off to the side, and two bars that say
how far away you are and how fast you come.

## The Docking MFD

Key on the mode page: `D`.

The instrument needs to know the docking port. There are four sources, and a yellow tag in the title
line says which one is in use:

| Tag | Source | Range | Gives you |
|---|---|---|---|
| IDS | the *instrument docking system* of a port, received by a radio | 20 km, or what the scenario says | everything |
| VIS | the eyes and cameras of your crew | 100 m | everything, without a radio |
| XPDR | the transponder of a ship or station | 1,000 km | only the distance and the closing speed |
| TGT | you have chosen a ship with the button `TGT` | any | everything, without a radio |

When the ports are joined the tag says DOCKED. NO SIGNAL means that the receiver hears no
station.

![The Docking MFD: 62 meters before port 2 of the space station, a little off the approach path and rolled by six degrees.](../images/ch17-docking.svg)

| | On the screen | Meaning |
|---|---|---|
| 1 | IDS, NAV1 108.10MHz, IDS D-02 ISS | the source, the receiver with its frequency, and the port: number 2 of the ISS |
| 2 | hD, vD; hV, vV | *horizontal* and *vertical distance* to the approach path in m, and the speeds across it in m/s |
| 3 | cross | the approach path. You have to go where it is |
| 4 | circle | the edge of the *approach cone*. Green: the path is inside, all is well; red: you are too far off |
| 5 | yellow arrow | the direction and speed of your drift across the path |
| 6 | × | the direction in which the port expects your nose |
| 7 | triangle at the rim | the *roll*: turn the ship until it is at the top. It appears when the nose points correctly within 5°, and turns from red to white when the roll is right within 2.5° |
| 8 | bar DST | the distance between the two ports, in m |
| 9 | bar CVEL | the *closing velocity* in m/s: yellow when you approach, green when you go away |
| 10 | Y, P, B | the angles that are still missing: *yaw*, *pitch* and *bank*, in degrees |

The small arrows in the numbers say which way: hD →1.85 means that the path is 1.85 m to your
right, vV ↓0.050 that you drift down at five centimeters per second.

![The approach from the side: the vertical distance to the path, the drift, the pitch angle, the distance and the closing speed, and the cone that gets narrower toward the port.](../images/ch17-corridor.svg)

### Three things to correct, two ways to fly

The dial shows three independent errors at once. This is confusing for the first ten minutes and
obvious ever after:

![The three signs on the dial and what to do about each of them: move toward the cross, brake against the arrow, turn toward the oblique cross.](../images/ch17-corrections.svg)

- The **cross** and the **arrow** are about *moving*. You need the thrusters in translation
  mode.
- The **×** and the **triangle** are about *turning*. You need them in rotation mode.

`Numpad /` changes between the two. The keys do different things in the two modes:

| Keys | Translation | Rotation |
|---|---|---|
| `Numpad 1`, `3` | left, right | yaw left, yaw right |
| `Numpad 2`, `8` | up, down | nose up, nose down |
| `Numpad 6`, `9` | forward, back | `6`: roll right |
| `Numpad 4` | | roll left |

With `Ctrl` the thrusters use a tenth of their force. For docking this is the normal case.

> [!IMPORTANT]
> Turn first, then move. The thrusters push along the axes of the *ship*. As long as the × is
> not in the middle, "right" on the dial is not quite "right" of your thrusters.

### The scales

The rings of the dial are not evenly spaced. From one to the next, the value grows ten times. So the
cross can be read at a kilometer as well as at a meter. The rings are labeled with powers of ten,
and so the display says *10^x m* and *10^x m/s*:

| Ring | Green number, for the cross | Yellow number, for the arrow |
|---|---|---|
| innermost | 0: 1 m | −1: 0.1 m/s |
| second | 1: 10 m | 0: 1 m/s |
| third | 2: 100 m | 1: 10 m/s |
| rim | 3: 1,000 m | 2: 100 m/s |

The scale of the × is an even one, and reaches 20° at the rim.

The bars work in the same way: 1 beside the bar DST means 10 m, 2 means 100 m. For the last meters
press `SCL`: all scales become ten times finer, and the × reaches the rim at 4°.

### The buttons

| Button | Key | What it does |
|---|---|---|
| `DCK` | `D` | takes your next docking port, if your ship has more than one |
| `NAV` | `N` | takes the next radio receiver |
| `VIS` | `V` | looks for the nearest port with the eyes, within 100 m |
| `TGT` | `T` | choose a ship without a radio; the display takes its free port that is nearest to you now, and stays with it |
| `SCL` | `S` | fine or coarse scales |
| `HUD` | `H` | HUD to docking mode, with the same receiver |

### Reading it

On the screen you are 62.4 m from the port and close in at 0.42 m/s; at this speed it would take two
and a half minutes. The path is 1.85 m to the right and 0.62 m below. The arrow points in the same
direction: you drift right at 11 cm/s and down at 5 cm/s, so you are already on your way to the
middle. In about 15 seconds you will be there, and by then the drift must be gone. The nose has to
go 1.6° to the right and 0.9° down, and the ship has to roll 6° to the right. The circle is green:
you are in the cone.

### Using it: the last kilometer

1. Tune a receiver to the IDS frequency of the port (Chapter 20). Within its range the dial comes to
   life. Without a radio, use `TGT`.
2. Stop first. Turn the thrusters to rotation, bring the × to the middle, then the triangle to the
   top.
3. Change to translation. Push toward the cross. When it is near the middle, push against the arrow
   until the arrow has disappeared.
4. Now close in. A good rule: no faster in m/s than a hundredth of the distance in meters, so 1 m/s
   at 100 m and 0.5 m/s at 50 m.
5. Below 5 m, less than 0.1 m/s. Correct only with `Ctrl`.
6. At contact the tag changes to DOCKED. To leave, press `Ctrl`+`D`.

A port catches you at any speed, as in Orbiter. If you want it harder, start the program with
`--strict-docking`: then you must arrive with less than 0.1 m/s, within 10 cm of the middle, less
than 4° crooked, and almost without rotation. The whole maneuver, from far away to the port, is in
Chapter 23.

## The VOR/VTOL MFD

Key on the mode page: `L`.

This is the instrument for landing vertically: on the Moon, on Mars or on a pad at the Cape, with
hover engines. It looks straight down. **You are always in the middle of the dial**, and the pad
moves. It also shows the way to a radio beacon (VOR), as a second HSI that is easy to read.

![A drawing of the VOR/VTOL MFD as it will look, not a screenshot: a ship 312 meters above the Moon, 184 meters from a pad of Brighton Beach.](../images/ch17-vtol.svg)

| | On the screen | Meaning |
|---|---|---|
| 1 | NAV1 132.20MHz, VTOL Pad-01 Brighton Beach | the receiver, its frequency, and the transmitter: pad 1 of the base Brighton Beach |
| 2 | DIST, DIR; HSPD | the distance to the pad over the ground in m, its direction from your nose in degrees clockwise, and your horizontal speed in m/s |
| 3 | green cross with a line | the pad. Up on the dial is where the nose points |
| 4 | yellow arrow | your horizontal speed: its direction and size |
| 5 | circle | the cone over the pad. Green inside; red outside |
| 6 | bar ALT | your altitude above the pad in m |
| 7 | bar VSPD | the vertical speed in m/s: yellow when you sink, green when you rise, red when you sink too fast |

The rings and the bars again count in powers of ten: the ring with the white 2 is
100 m for the cross, and the same ring with the yellow 1 is 10 m/s for the arrow.

![The cone over a landing pad, and the fastest descent that is still allowed at each altitude: a tenth of the altitude per second.](../images/ch17-cone.svg)

Two rules are built into the colors:

- **Stay in the cone.** It is 20 m wide on each side at the ground and gets wider by 20 m for
  every 100 m of altitude.
- **Sink no faster than a tenth of your altitude per second.** 30 m/s at 300 m, 3 m/s at 30 m. If you
  keep the rule, the bar never turns red, and you touch down gently.

There is one button, `NAV` (`N`), which takes the next receiver.

### Reading it

You hover down to Brighton Beach on the Moon. The altitude is 312 m, and you sink at 8.60 m/s;
31 m/s would be allowed, so the bar is yellow, not red. The pad is 184 m away, 24° to the right
of the nose. At 312 m the cone is 82 m wide on each side. The circle is red, because you are
outside. The arrow points a little farther to the right than the pad, with 12.40 m/s. In about 15
seconds you will be there, and by then you must have stopped.

### Using it

1. Turn the ship until the cross is at the top of the dial. Then "forward" is toward the pad.
2. Fly forward. Keep the hover engines at a thrust that holds the altitude.
3. When the arrow is as long as the way to the cross, begin to brake. On this scale, this is one
   tenth: 10 m/s at 100 m.
4. Over the pad, take the arrow back to the middle. Reduce the hover thrust a little, and sink along
   the cone.
5. Below 20 m, sink at 1 m/s. Switch off the engines when the ship stands.

## Common mistakes

- **Flying against the cross.** The cross is the path, not your ship. Go to it.
- **Chasing the cross without looking at the arrow.** You arrive with speed, and shoot past. The
  arrow decides.
- **Moving and turning at once.** Every change of the attitude changes what "right" means.
- **Forgetting which mode the thrusters are in.** If the ship turns when it should move, press
  `Numpad /`.
- **The wrong port.** The gates and the dial lead you perfectly to a port that is taken. Read the
  number in the second line.
- **A docking port in your blind spot.** On some ships the port is not at the nose. The dial always
  refers to the *port*, not to your eyes.
- **Hovering with the thrust of the Earth.** On the Moon a sixth of it is enough.
