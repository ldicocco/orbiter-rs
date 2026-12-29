# Chapter 26 · The Fleet

> [!NOTE]
> **Status.** You can fly the Delta-glider and the Shuttle-PB today, in space and in air, and the
> DG-S without its scramjets. Of the special keys, `G`, `K`, `B` and `Ctrl`+`B` work; the airlocks,
> the hatch, the radiators and the dialog wait for M5. The other ships follow with M5, too (Volume
> 4): you see them, and they keep to their orbits, but they have no engines. The stations and most
> satellites are complete, with their ports. All data on these pages are those of the original
> simulator, from its ship files.

Orbiter comes with ships of two kinds. Some could be built only in the future: their engines are ten
times better than real ones, and they fly to the Moon with one tank. Others are real and have real
limits. This chapter introduces them all: what they can do, what they are good for, and which keys
are special.

![The five ships to scale, seen from above.](../images/ch26-sizes.svg)

## The ships in one table

| | Delta-glider | DG-S | Shuttle-A | Shuttle-PB | Dragonfly | Atlantis in orbit |
|---|---:|---:|---:|---:|---:|---:|
| Empty mass (t) | 11.0 | 13.0 | 13.0 | 0.5 | 7.0 | 77.6 |
| Main fuel (t) | 12.9 | 10.4 | 71.5 | 0.75 | 4.0 | 13.4 |
| Full mass (t) | 24.8 | 26.8 | 87.2 | 1.25 | 11.0 | 91.0 |
| Main thrust (kN) | 2 × 160 | 2 × 160 | 2 × 1,064 | 30 | none | 2 × 26.7 |
| Hover thrust (kN) | 183 | 183 | 2 × 745 | 2 × 7.5 | none | none |
| Exhaust speed (km/s) | 40 | 40 | 33 | 50 | 4 | 3.1 |
| Change of speed (km/s) | 29.3 | 19.6 | 56.6 | 45.8 | 1.8 | 0.5 |
| Flies in air | yes | yes | badly | yes | no | yes |
| Lands on | wheels, pad | wheels, pad | pad | pad | nothing | wheels |

The *change of speed*, delta-v, is the most honest number of a spaceship. It says how many
kilometers per second you can still gain or lose, and so where you can go. You need about 9.5 for
the way from the ground into orbit, 3.1 from there to the Moon, and 0.1 to come home.

![Range against strength: to the right lie the ships that reach far, at the top those that push hard.](../images/ch26-performance.svg)

The numbers hold for empty space and full tanks. Close to the ground the engines of the Delta-glider
reach only 80 percent of their thrust.

## Delta-glider

![The Delta-glider from above and from the side.](../images/ch26-delta-glider.svg)

**Good for:** everything. This is the ship to learn with, and the ship of the missions in this
manual. It starts from a runway or straight up from a pad, flies to every orbit, docks, lands on the
Moon and comes home as a glider.

**Data:** 18.7 × 17.9 × 4.9 meters. Two main engines, two retro engines of 34 kN each, three hover
engines (110 kN in front and 2 × 36.3 kN at the back), thrusters of 2.5 kN with their own tank of
600 kilograms. The docking port is in the nose, under the cone.

| Key | What it does |
|---|---|
| `G` | landing gear |
| `K` | nose cone, which covers the docking port |
| `O` / `Ctrl`+`O` | outer / inner door of the airlock |
| `U` | hatch on the roof |
| `B` / `Ctrl`+`B` | airbrakes out / in, one step |
| `D` | radiators |
| `Ctrl`+`Space` | dialog with all of these switches |

The switch for the rudders (AF CTRL) is a dial on the panel; until there are panels, use
`Alt`+`Numpad /`. Damage will be a switch in the launchpad (M5): then the wings carry at most 16
kilopascals upward and 10 downward, an open hatch jams or tears off in dense air, and the ship no
longer forgives everything.

**DG-S:** the same ship with two additional scramjets of 325 kN. They breathe air, work only between
about Mach 3 and Mach 8, and have their own tank of 2.5 tons. They save rocket fuel on the way up,
but only with practice. Start with `Delta-glider/DG-S ready for takeoff`.

**Scenarios:** `Delta-glider/Cape Canaveral`, `Delta-glider/Brighton Beach`,
`Delta-glider/Docked at ISS`, `Delta-glider/Venus descent`.

## Shuttle-A

![The Shuttle-A with six containers, and the directions in which its pods push.](../images/ch26-shuttle-a.svg)

**Good for:** carrying. A freighter for the Moon, Mars and the stations, with room for six
containers of 20 tons. It can lift off the Earth, but it has no wings, and in the air it is a brick
with strong engines. On the Moon it is at home.

**Data:** 35.0 × 15.4 × 6.9 meters. Full with six containers it weighs 207 tons, and the delta-v
falls from 56.6 to 14.0 km/s. Main tank 71.5 tons, thruster tank 2.7 tons. Two pods of 385 kN on the
sides turn by 180°: they push forward, up, or backward as brakes.

| Key | What it does |
|---|---|
| `G` | landing struts out and in |
| `K` | cover of the docking port |
| `O` / `Ctrl`+`O` | outer / inner door of the airlock |
| `Ctrl`+`Numpad 0` / `Ctrl`+`Numpad .` | pod thrust up / down |

You release and take up cargo on the overhead panel: first the switch from SAFE to ARM, then the
container. The direction of the pods is set on the panel as well.

**Scenarios:** `Shuttle-A/Shuttle-A Launch`, `Shuttle-A/ISS Approach`, `Shuttle-A/Shuttle-A Moon`,
`Shuttle-A/Olympus spaceport on Mars`.

## Shuttle-PB and Dragonfly

![The two small ships: the lively Shuttle-PB and the tug Dragonfly.](../images/ch26-small.svg)

**Shuttle-PB.** One seat, half a ton, and two and a half times the acceleration of gravity. It has
no gear, no panel of its own and no special keys, and it starts and lands on its hover engines. It
has no rudders, and you steer it with the thrusters in the air, too. Because it is so simple, it was
the first ship of orbiter-rs. The original also has a twin, `ScriptPB`: the same ship, written in
the script language Lua, as an example for people who want to build their own.

**Dragonfly.** A tug for work in orbit: it moves satellites and parts of stations. It has no main
engine at all, only thrusters of 1 kN in three pods, and so a change of 100 m/s takes nine minutes.
Its delta-v of 1.8 km/s is enough for visits, not for journeys. Never fly it into the air. Its
panels simulate electricity, fuel cells and air supply in detail; whoever likes switches will like
the scenario `Dragonfly/Dragonfly`. `Dragonfly/Station building` shows its real work.

## Space Shuttle Atlantis

![Atlantis at the launch, and the orbiter from above.](../images/ch26-atlantis.svg)

**Good for:** respect. This is the real Space Shuttle, with real masses and engines. It launches
upright, throws away its boosters and its tank, and has only half a kilometer per second left in
orbit. You choose the orbit at the launch, or never.

| Part | Mass | Thrust |
|---|---:|---:|
| Two boosters | 88 t empty, 502 t fuel, each | 14,100 kN each |
| External tank | 30 t empty, 729 t fuel | – |
| Three main engines | in the orbiter | 2,171 kN each |
| Two OMS engines | 13.4 t fuel | 26.7 kN each |
| Orbiter | 77.6 t, up to 30 t payload | – |

**How to launch:** open an MFD, press `Shift`+`F1` and select the ascent autopilot with `Shift`+`B`.
Set the azimuth and the altitude there and press `Shift`+`L`. The boosters separate after 126
seconds, and the tank is empty after nine minutes, at 110 kilometers. The dock is in the payload bay
and points up: you approach a station with the roof first. In the virtual cockpit there are ten
MFDs, and `Ctrl` with the arrow keys changes the seat.

| Key | What it does |
|---|---|
| `J` | drops the boosters, or the tank, by hand |
| `G` | landing gear |
| `K` | doors of the payload bay |
| `Ctrl`+`B` | speed brake |
| `Ctrl`+`U` | antenna for the radio link |
| `Ctrl`+`Space` | dialogs, among others for the robot arm |
| `8` / `9` | robot arm: grab or release / back to the middle |

> [!IMPORTANT]
> Atlantis needs *Limited fuel* in the Launchpad. With endless fuel its tank never becomes lighter,
> and the flight plan is wrong.

**Scenarios:** `Space Shuttle Atlantis/Launch into Sunrise`,
`Space Shuttle Atlantis/Atlantis final approach`, `Demo/Atlantis Ascent AP`.

## Stations

![The three stations; mind the different scales.](../images/ch26-stations.svg)

| | ISS | Mir | Luna-OB1 |
|---|---|---|---|
| Mass | 450 t | 124 t | 1,000 t |
| Orbit | Earth, 364 km, 51.6° | Earth, 306 km | Moon, 500 km, over the poles |
| Transponder | 131.30 MHz | 132.10 MHz | 132.70 MHz |
| Docks | five, 137.00 to 137.40 | three, 135.00 to 135.20 | two, 136.00 and 136.20 |

- **ISS:** a finished station with five docking ports. This is the usual goal in an orbit around the
  Earth.
- **Mir:** the real one burned up in March 2001. Here it lives on, in an orbit that lies almost in
  the plane of the planets. It is a good start for interplanetary flights.
- **Luna-OB1:** a wheel 500 meters wide that turns once in 36 seconds. At its rim you would weigh
  eight tenths of your weight on the Earth. The docks are on the axis, and the ship must turn with
  it. This works well with ships whose dock lies on their long axis; the Delta-glider's port is a
  little off, and it swings.

## Satellites, cargo and small things

![Smaller vehicles and payloads, each with its own scale.](../images/ch26-cargo.svg)

| Vehicle | Mass | What it is |
|---|---:|---|
| Hubble Space Telescope | 10.9 t | `1` antennas, `2` cover, `3` solar arrays; catch it with the Shuttle |
| LDEF | 2.5 t | a real satellite with experiments, brought home by a Shuttle; transponder 131.50 |
| Leonardo | 1.8 t | a cargo module with a docking port |
| Carina | 5 t | a satellite for the payload bay |
| MMU | 0.2 t | the "backpack" for astronauts: 12 kilograms of gas, jets of 1.5 N |
| Quadcopter | 2 kg | a drone for the air above a base; tilts up to 45° |
| Solar Sail | see below | flies without fuel, on the pressure of sunlight |

The sail needs the option *Radiation pressure* in the Launchpad. Its acceleration is tiny, and its
scenario `Navigation/Space Physics/Solar sail` is a lesson in patience and time warp. The original's
documents disagree about its size: its file gives 100 kilograms, its manual 1,000.

## Which one should you take?

- **The first flight at all:** Shuttle-PB or Delta-glider in space, Delta-glider on a runway.
- **Launch, dock, land:** Delta-glider.
- **Much cargo to the Moon:** Shuttle-A.
- **Assemble something in orbit:** Dragonfly.
- **As it really was:** Atlantis, with patience and a checklist.

Add-on ships for the original are Windows programs and will not run here (Appendix F). How a ship
gets its data is the subject of Volume 2, Chapter 3; the four large ones are built in
Volume 4, Chapters 1 to 5.
