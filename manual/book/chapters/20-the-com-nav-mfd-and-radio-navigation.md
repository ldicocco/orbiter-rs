# Chapter 20 · The COM/NAV MFD and Radio Navigation

> [!NOTE]
> **Status.** The COM/NAV MFD works, and so do all transmitters: those of ships, docking ports, bases
> and runways, and more than 3,000 beacons on the Earth. The simulator's own code has drawn the screen
> in this chapter, with other colors and numbered marks.

Some instruments compute what they show. Others *listen*. The HSI, the VOR/VTOL MFD, the Docking MFD and
the docking mode of the HUD need a radio signal from the place where you want to go. Your
ship has a few radio receivers for this, called NAV1, NAV2 and so on. If an instrument
stays empty, the reason is almost always here: a receiver that is not tuned.

## The COM/NAV MFD

Key on the mode page: `C`.

![The COM/NAV MFD: four receivers, of which only the first one hears a signal, the transponder of the space station.](../images/ch20-com-nav.svg)

| | On the screen | Meaning |
|---|---|---|
| 1 | NAV1: 131.30 MHz | a receiver and its frequency. The selected one is yellow |
| 2 | XPDR ISS | what it hears: the kind of transmitter and its name |
| 3 | five boxes | the strength of the signal |
| 4 | `-----------` | nothing to hear on this frequency, at this place |
| 5 | XPDR: 108.00 MHz | your own *transponder*: the frequency on which you send, so that others can find you |

Most ships have two to four receivers. Each keeps its frequency until you change it, and a scenario
can bring them along (`NAVFREQ`, Appendix B).

| Button | Key | What it does |
|---|---|---|
| `SL-`, `SL+` | `,`, `.` | select the receiver above or below; the last line is the transponder |
| `<`, `>` | `[`, `]` | 0.05 MHz down or up |
| `<<`, `>>` | `-`, `=` | 1 MHz down or up |
| `SC<`, `SC>` | `Z`, `X` | scan down or up, until a signal is found |

The frequencies go from 108.00 to 140.00 MHz in steps of 0.05 MHz.

## Five kinds of transmitters

| Name | Stands for | Where | Range | Listen with |
|---|---|---|---|---|
| **VOR** | very high frequency omnidirectional range | at bases and as beacons in the country | differs, typically 500 km | HSI, VOR/VTOL |
| **ILS** | instrument landing system | at the threshold of a runway, one for each direction | 30 km | HSI |
| **VTOL** | vertical takeoff and landing | on a landing pad | 30 km | VOR/VTOL |
| **IDS** | instrument docking system | at a docking port | 20 km, or what the scenario says | Docking, HUD |
| **XPDR** | transponder | in a ship or a station | 1,000 km | Docking, HUD |

![How far the five kinds of transmitters reach: the transponders of ships and stations farthest, the docking ports least.](../images/ch20-ranges.svg)

The ranges have a reason: they fit the work. A transponder leads you to a station; the
docking system takes over when you are near. A VOR leads you to a base; the ILS takes over for the
last kilometers.

### VOR: a lighthouse with directions

A VOR sends in all directions, and your receiver can tell in which direction from the beacon
you are. The lines around the beacon are called *radials* and are counted like a compass. The
instruments turn this around and show the direction *to* the beacon, the bearing.

![The radials around a beacon, counted clockwise from north: a ship on radial 240 has the beacon in the direction 060, and it does not matter where its nose points.](../images/ch20-radials.svg)

With one VOR you can fly to a place. The signal also carries the distance, so one beacon is enough to know
where you are.

### ILS: two beams to the runway

A runway sends two beams. One lies over the center line and shows left and right. The other
rises from the threshold at 4° and shows too high and too low. Where they cross is the way
down.

![The two beams of a runway: from above, the needle reaches its stop at ten degrees to the side; from the side, drawn steeper than it is, the glide slope at four degrees with its limits of two degrees.](../images/ch20-landing-system.svg)

On the 4° slope your altitude is **70 m for each kilometer** that is left: 700 m at 10 km,
350 m at 5 km. This rule works even if the instrument does not.

Both ends of a runway may send on the same frequency, like those of Cape Canaveral. Then you hear the end
that is nearer, and this is the one ahead of you. If they have two frequencies, tune the right one, or
you are led to the other end.

### IDS and XPDR: docking

An IDS belongs to one port. A station with five ports has up to five frequencies. The XPDR belongs to
the whole ship and does not know anything about ports. That is why it gives you only the distance and the
speed (Chapter 17). Tune both: NAV1 to the transponder for the long way, NAV2 to the port for the end.

## The five boxes

![The boxes of the signal strength for a beacon with a range of 500 kilometers: one box at the edge, five boxes nearer than nine kilometers.](../images/ch20-signal.svg)

One box means that you have just come into range. Each further box means that the rest of the way
has become shorter by a factor of 2.7. The boxes only show how near you are. A signal with one box
is as exact as one with five.

## Finding a frequency

- `SC>` finds a signal without any list, but it cannot find what is out of range.
- The scenario file has the frequencies of ships and stations, in the lines `XPDR` and `IDS`. They
  are channels: 0 is 108.00 MHz, and each step is 0.05 MHz (Appendix B).
- Later, with the windows of Chapter 8, `Ctrl`+`I` will open the object information of a ship, a
  station or a base, and `Ctrl`+`M` a map with all beacons. The Map MFD shows
  beacons, too, if you turn on *Navaid markers* (Chapter 16).

These frequencies are used in the chapters of this book:

| Transmitter | Frequency |
|---|---|
| VOR KSCX, Cape Canaveral | 112.70 MHz |
| ILS runway 33, Cape Canaveral | 134.20 MHz |
| VOR LBB, Brighton Beach on the Moon | 116.30 MHz |
| landing pads of Brighton Beach | 132.20 to 132.70 MHz |
| ISS, transponder | 131.30 MHz |
| ISS, docking port 1 | 137.40 MHz |
| ISS, docking port 2 | 137.30 MHz |

> [!NOTE]
> The frequencies of ships and stations belong to the scenario, not to the ship. In another scenario
> the same station may send on others. The table is for the scenarios with a flight to the ISS; on
> the screen of Chapter 17, taken from a scenario close to the station, port 2 sends on 108.10 MHz.

## Reading it: the screen

The ship flies 950 km ahead of the ISS. NAV1 is selected and hears the transponder of the
station. There is only one box, because 950 km is almost the end of its range of 1,000 km. The other
three receivers are already tuned to ports of the station: 137.30, 137.00 and 137.40 MHz. They hear
nothing, and this is right, because the ports are much too far away. When the ship comes near, the
names will appear by themselves.

## Using it: tune the station

You want the port 1 of the ISS, 137.40 MHz, on NAV1, and the receiver stands at 108.00.

1. Hold the left `Shift` and press `F1`, then `C`: the COM/NAV MFD appears on the left.
2. Press `.` or `,` with `Shift` until NAV1 is yellow.
3. Press `=` with `Shift` twenty-nine times, or hold it, until you read 137.00.
4. Press `]` with `Shift` eight times: 137.40.
5. Far away there is only the line of dashes. When you come into the range of the port, its name
   appears, and the Docking MFD comes to life.

## Using it: tune the runway

You come home to Cape Canaveral and want runway 33 on NAV2.

1. Hold the left `Shift` and press `F1`, then `C`: the COM/NAV MFD appears on the left.
2. Press `.` with `Shift` until NAV2 is yellow.
3. Suppose it stands at 112.70. Press `=` with `Shift` twenty-two times, or hold it, until you read 134.70.
4. Press `[` with `Shift` ten times: 134.20.
5. Beyond 30 km there is only the line of dashes. Go on flying, and tune NAV1 to the VOR in the
   meantime: 112.70.
6. Open the HSI (`F1`, `H`), and choose the receivers for the two dials with `NAV`.
7. At 30 km the name *ILS Rwy 33 Cape Canaveral* appears, and the bar of the glide slope comes to life.

Do the tuning in orbit, where you have time, and not during the approach, where you have
none.

## Common mistakes

- **Expecting a signal too early.** The dashes do not mean that the frequency is wrong. Compare the
  distance with the table of ranges.
- **Tuning the transponder instead of a receiver.** The last line of the list is what *you*
  send. Changing it does not find anything.
- **The right frequency in the wrong receiver.** The instruments each listen to the receiver
  that you chose *in the instrument*. Press its `NAV` button until the name appears.
- **Two transmitters on one frequency.** Then you hear the stronger one, which is not always the
  one you want. Read the name.
- **Looking for runways on the Moon.** Most bases without air have pads, not runways. Tune
  a VTOL frequency.
