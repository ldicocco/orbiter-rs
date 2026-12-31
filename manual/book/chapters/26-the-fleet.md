# Chapter 26 · The Fleet

> [!NOTE]
> **About the data.** All of them are those of the original simulator, from its ship files. You can
> fly every ship of this chapter. Only the Dragonfly is not complete: its panels, its fuel cells,
> its supply of air and its antennas are missing.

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

The numbers hold for empty space and full tanks. The two Delta-gliders carry four passengers here,
340 kilograms together; without them they weigh 24.5 and 26.5 tons. Close to the ground the engines
of the Delta-glider reach only 80 percent of their thrust.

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
| `Ctrl`+`K` | doors in front of the retro engines, which do not work without this |
| `Alt`+`K` | ladder, behind the nose cone |
| `Ctrl`+`L` | beacons: position lights, red flashes, strobes |
| `Alt`+`L` | search light: for docking, for landing, off |
| `B` / `Ctrl`+`B` | airbrakes out / in, one step |
| `D` | radiators |
| `Ctrl`+`Space` | a window with all of these switches |

The switch for the rudders (AF CTRL) is a dial on the panel, and `Alt`+`Numpad /` turns it too. With
damage switched on (`--damage`, or in the launchpad) the ship no longer forgives everything: the
wings carry at most 16 kilopascals upward and 10 downward, and from a dynamic pressure of 300
kilopascals on, parts come off.

**The autopilot for the air** is at the left on the main panel, below the letters AAP. It has three
rows: ALT for the altitude in meters, SPD for the speed in meters per second, and HDG for the
heading in degrees. The switch below a number makes it larger at its right half and smaller at its
left half, faster and faster while you hold the button of the mouse. The small button beside the
number turns this part of the autopilot on or off, and you can use one, two or all three of them. It
steers with the rudders and the main engines, so the dial AF CTRL has to stand on ON, and it needs
air and speed. It does not land, and it does not see mountains. Try it with
`Delta-glider/DG-S ready for takeoff`: set the speed to 250 and the altitude to 3000, press both
buttons, and the ship takes off by itself. With `G` you take in the gear.

![The Delta-glider climbs on autopilot. The instrument at the left shows an altitude of 3000 meters and a speed of 250 meters per second.](../images/screens/ch26-air-autopilot.png)

**DG-S:** the same ship with two additional ramjets, which the original calls scramjets. Each gives
up to 325 kN. They breathe air, work only between about Mach 2.5 and Mach 7.8, and have their own
tank of 2.5 tons. Their throttle is `Alt`+`Numpad +` and `Alt`+`Numpad -`. Keep the dynamic pressure
near 70 kilopascals: climb if it is higher, sink if it is lower. They save rocket fuel on the way
up, but this ship is two tons heavier. Start with `Delta-glider/DG-S ready for takeoff`.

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
| `Alt`+`Numpad 0` / `Alt`+`Numpad .` | turn the pods ahead / back (new) |
| `Alt`+`C` | safety of the clamps: SAFE or ARM (new) |
| `Alt`+`1` to `Alt`+`6` | open a clamp, or take the container in front of it (new) |

![A screenshot of the Shuttle-A's main panel, with its gray ball for the attitude and its levers on drums.](../images/screens/ch26-shuttle-a-panel.png)

**Pods.** Three buttons on the panel turn both pods: RETRO, HVR and FWD. The switches beside them
turn one or both as long as you hold them. A half turn needs 16 seconds. For a start from the Earth
with containers you need the pods in the position HVR, together with the hover engines. Turn them
ahead only when the ship has speed.

**Cargo.** You release and take up containers on the panel above your head: first the switch from
SAFE to ARM, then the button of the container. L1 to L3 are on the left side, R1 to R3 on the right.
The keys `1` to `3` belong to the right side, from the front to the back, and `4` to `6` to the
left. To take one up, its hook has to be within 0.6 meters of the clamp. A container that falls
through air opens two parachutes by itself. It still arrives with 260 kilometers per hour.

**The ball** beside the levers shows where the nose points. The dial FRAME chooses against what: the
ecliptic, the equator, the orbit, the horizon, or one of the two radio receivers. The dial TARGET
puts a goal under the red needles. Fly the needles into the middle, and the nose points there. With
OFFSET you add degrees to the angles; the switch FRM/TGT beside it says whether to those of the ship
or of the goal, and RESET brings them back to zero.

**The levers** of the engines are in pairs. If you take a pair in the middle, both levers move. At
the left or at the right, only one does.

> [!TIP]
> As in the original, cargo only makes the ship heavier, wherever it hangs. If you want it harder,
> start the program with `--cargo-in-place`. Then six containers pull the tail down, and you have to
> balance the ship with the lever of the front hover engine, at about three quarters.

**Scenarios:** `Shuttle-A/Shuttle-A Launch`, `Shuttle-A/ISS Approach`, `Shuttle-A/Shuttle-A Moon`,
`Shuttle-A/Olympus spaceport on Mars`, and `Shuttle-A/Shuttle-A Drop`, in which you drop containers
over the sea. `Tutorials/ADI training` is about the ball.

## Shuttle-PB and Dragonfly

![The two small ships: the lively Shuttle-PB and the tug Dragonfly.](../images/ch26-small.svg)

**Shuttle-PB.** One seat, half a ton, and two and a half times the acceleration of gravity. It has
no gear, no panel of its own and no special keys, and it starts and lands on its hover engines. It
has no rudders, and you steer it with the thrusters in the air, too. Because it is so simple, it was
the first ship of orbiter-rs. It has a twin, `ScriptPB`: the same ship, written in the script
language Lua, as an example for people who want to build their own. You find it in the scenario
editor.

**Dragonfly.** A tug for work in orbit: it moves satellites and parts of stations. It has no main
engine at all, only thrusters of 1 kN in three pods, and so a change of 100 m/s takes nine minutes.
Its delta-v of 1.8 km/s is enough for visits, not for journeys. Never fly it into the air. In the
original its panels simulate electricity, fuel cells and air supply in detail. Those are not here,
so you fly it with the glass cockpit, and it never runs out of air. Begin with the scenario
`Dragonfly/Dragonfly`. `Dragonfly/Station building` shows its real work.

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

![Atlantis on its pad in Florida, in the light of the evening: the orbiter, the orange tank, and the two white boosters.](../images/screens/ch26-atlantis-pad.png)

**How to launch:** start `Demo/Atlantis Ascent AP`. The left display belongs to the ascent
autopilot. If another one is open, press `Left Shift`+`F1` and then `Left Shift`+`B`.

1. Choose the azimuth with the buttons `AZ-` and `AZ+`, and the altitude with `AL-` and `AL+`. The
   display shows the inclination of the orbit that you will get. East, 90°, gives 28.6°, and less is
   not possible from Florida. For the ISS take 42.9°.
2. If you want a round orbit at the end, press `OM2`, so that it says "OMS2 scheduled: yes".
3. Press `L`, "Launch". After four seconds the boosters burn, and from then on nobody can stop it.

The shuttle turns on its back and climbs to the east. The boosters leave after 126 seconds, at an
altitude of 46 kilometers. After 345 seconds it turns upright. The main engines stop after a good
eight minutes, and ten seconds later the tank goes. A quarter of an hour after that, at the highest
point, the small engines make the orbit round. This takes almost seven minutes. Then the autopilot
switches itself off. `T` makes all of this faster, and the program slows down by itself when
something leaves.

You can take over at any time with the button `DA` and give it back with `EA`. Until the tank is
gone, the stick turns the engines and not the small thrusters.

![The commander's seat during the ascent. The left display compares the flight with the plan. The glass in front of the window shows the head-up display.](../images/screens/ch26-atlantis-cockpit.png)

**The cockpit** has three places. `Ctrl` with the left and the right arrow key changes between the
commander and the pilot, and `Ctrl`+`Down` goes to the place at the back, with windows to the
payload bay. There are ten displays with five buttons each. The sixth button, `PG`, shows the next
five.

**The payload bay.** Open its doors with `K`; they need more than two minutes. On the panel R13L,
beside the place at the back, you can do it step by step, as the crews did: first both switches for
the motors, then the one for the doors. The radiators need power from both systems, their latches
have to be open, and the doors as well. The doors do not close as long as the antenna or a radiator
is outside.

**The arm** takes satellites that have a handle. `Ctrl`+`Space` opens a window with its six joints.
Each has two buttons, and moves as long as you hold one of them. `8` closes or opens the hand if a
handle is closer than half a meter. `9` folds the arm. If the satellite is in its place in the bay
when you open the hand, the clamp takes it.

![A screenshot of Atlantis with its arm outside. The window on the right has two buttons for each of the six joints.](../images/screens/ch26-atlantis-arm.png)

**A walk.** `E` sends an astronaut outside, to the port in the bay, and from then on you fly the
astronaut. `Ctrl`+`D` leaves the port. The jets are weak, so start slowly. To come back, dock at the
same port and press `E` again. With `F3` you can always change to the shuttle.

**To visit a station:** the port is in the payload bay and points up. You approach with the roof
first.

| Key | What it does |
|---|---|
| `J` | throws away the boosters, then the tank, then the load in the bay |
| `G` | landing gear, after the tank is gone |
| `K` | doors of the payload bay |
| `Ctrl`+`B` | speed brake |
| `Ctrl`+`U` | antenna for the radio link |
| `8` / `9` | robot arm: grab or release / fold |
| `E` | an astronaut goes outside, or comes back |
| `Ctrl`+`Space` | a window with the doors, the lamps and the robot arm |

> [!IMPORTANT]
> Atlantis needs a limited amount of fuel, as it is when you start the program. With endless fuel
> its tank would never become lighter, and the flight plan would be wrong.

**Scenarios:** `Space Shuttle Atlantis/Launch into Sunrise`,
`Space Shuttle Atlantis/Atlantis final approach`, `Space Shuttle Atlantis/Atlantis cockpit` with a
satellite in the bay, `Space Shuttle Atlantis/Atlantis MMU Satellite Repair`, and
`Demo/Atlantis Ascent AP`.

## Stations

![The three stations; mind the different scales.](../images/ch26-stations.svg)

| | ISS | Mir | Luna-OB1 |
|---|---|---|---|
| Mass | 450 t | 124 t | 1,000 t |
| Orbit | Earth, 364 km, 51.6° | Earth, 300 km | Moon, 500 km, over the poles |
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
| Hubble Space Telescope | 10.9 t | `Ctrl`+`1` antennas, `Ctrl`+`2` cover, `Ctrl`+`3` solar arrays; catch it with the Shuttle |
| LDEF | 2.5 t | a real satellite with experiments, brought home by a Shuttle; transponder 131.50 |
| Leonardo | 1.8 t | a cargo module with a docking port |
| Carina | 5 t | a satellite for the payload bay |
| MMU | 0.2 t | the "backpack" for astronauts: 12 kilograms of gas, jets of 1.5 N |
| Quadcopter | 2 kg | a drone for the air above a base; tilts up to 45° |
| Solar Sail | 100 kg | flies without fuel, on the pressure of sunlight |

## The Quadcopter

![The Quadcopter over the Kennedy Space Center.](../images/screens/ch26-quadcopter.png)

Four rotors, a battery and two kilograms. It flies only where there is air, and it steers itself:
your stick does not say how the rotors turn, but how the ship shall lean. Begin with
`Quadcopter/Quadcopter at KSC`.

- **Up and down:** the lever of the main engine. In the middle the ship keeps its height, at the
  upper end it climbs with 5 meters per second, and at the lower end it sinks as fast. At the
  beginning the lever is at the lower end, and the ship stands.
- **Ahead, back and aside:** the stick or the numeric keypad. The ship leans by up to 45°, and flies
  to where it leans. Let go, and it is level again. It keeps on gliding for a while.
- **Turning:** the rudder.

In the terminal (Chapter 8) you can give it orders, for example `v = vessel.get_focusinterface()`,
and then `v:set_alt(50)` for a height above the ground, `v:set_heading(90)` or
`v:set_course(90, 10)` for a flight to the east with 10 meters per second. `v:set_alt()` with
nothing in the brackets gives the height back to you.

## The solar sail

![The solar sail above the Earth. At the end of each mast is a paddle that steers it.](../images/screens/ch26-sail.png)

A mirror with a diameter of one kilometer and a mass of 100 kilograms. It has no engine and no tank.
Sunlight pushes it with seven newtons, which changes its speed by six kilometers per second in a
day. Begin with the scenario `Navigation/Space Physics/Solar sail`, in an orbit around the Earth.

**Steering.** At the ends of the four masts are paddles, which are mirrors as well. The stick, or
the keys for turning in the numeric keypad, moves them, and if you let go, they stop the turn. The
sail is slow: it turns by a fifth of a degree in a second at most, and it needs a minute or two to
begin. In the shadow of the Earth there is no light, and the stick does nothing.

**The instrument.** Press `Shift`+`F1` and then `Shift`+`W` for the page *Solar sail*. A yellow mark
shows from where the light comes. The mirror pushes the sail away from the lit side, so tilt it to
where you want to go. The green circle is the best tilt for a push to the side, 35 degrees.

![The page of the sail on the right display.](../images/screens/ch26-sail-mode.png)

**Climbing in an orbit.** A sail that never turns wins nothing: on one half of the orbit the light
pushes it forward, and on the other half it brakes. Turn the edge to the Sun while you fly toward
it, and tilt the sail while you fly away from it. High time warp makes the work shorter, but give
the sail time to follow.

> [!NOTE]
> **Different from the original.** There only a script can move the paddles, and the sail has no
> instrument. The original forgets that a tilted mirror also catches less light, so a pilot who
> tilts far gets less push here. And the sail always feels the light, whatever the setting *Sunlight
> pushes every ship, not only sails* says. That one is about all other ships (Chapter 4).

## Which one should you take?

- **The first flight at all:** Shuttle-PB or Delta-glider in space, Delta-glider on a runway.
- **Launch, dock, land:** Delta-glider.
- **Much cargo to the Moon:** Shuttle-A.
- **Assemble something in orbit:** Dragonfly.
- **As it really was:** Atlantis, with patience and a checklist.

Add-on ships for the original are Windows programs and will not run here (Appendix F). How a ship
gets its data is the subject of Volume 2, Chapter 3; the four large ones are built in
Volume 4, Chapters 1 to 5.
