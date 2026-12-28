# Volume 2 · Ships

Bodies that turn, engines and fuel, a pilot at the controls: from a tumbling box to a ship with
autopilots, a head-up display and multifunction displays that changes its orbit, meets a
space station, docks, and flies to the Moon.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — A Body with an Engine**

| | Chapter |
|---|---|
| 1 | [Turning in Space](book/chapters/01-turning-in-space.md) *(sketch)* |
| 2 | [Torque and Tumbling](book/chapters/02-torque-and-tumbling.md) *(sketch)* |
| 3 | [What Is a Vessel?](book/chapters/03-what-is-a-vessel.md) *(sketch)* |
| 4 | [The Rocket Equation](book/chapters/04-the-rocket-equation.md) *(sketch)* |
| 5 | [Keys, Sticks and Thrusters](book/chapters/05-keys-sticks-and-thrusters.md) *(sketch)* |
| 6 | [Ships You Can See](book/chapters/06-ships-you-can-see.md) *(sketch)* |
| 7 | [First Flight: The ShuttlePB](book/chapters/07-first-flight-the-shuttlepb.md) *(sketch)* |

**Part II — Instruments**

| | Chapter |
|---|---|
| 8 | [Autopilots](book/chapters/08-autopilots.md) *(sketch)* |
| 9 | [The Head-Up Display](book/chapters/09-the-head-up-display.md) *(sketch)* |
| 10 | [A Canvas for Instruments](book/chapters/10-a-canvas-for-instruments.md) *(sketch)* |
| 11 | [The Orbit MFD](book/chapters/11-the-orbit-mfd.md) *(sketch)* |
| 12 | [Changing an Orbit](book/chapters/12-changing-an-orbit.md) *(sketch)* |

**Part III — Meeting Others**

| | Chapter |
|---|---|
| 13 | [Slow Down to Catch Up](book/chapters/13-slow-down-to-catch-up.md) *(sketch)* |
| 14 | [Docking](book/chapters/14-docking.md) *(sketch)* |
| 15 | [Two Ships, One Body](book/chapters/15-two-ships-one-body.md) *(sketch)* |
| 16 | [Attachments and Payloads](book/chapters/16-attachments-and-payloads.md) *(sketch)* |

**Part IV — Far Away**

| | Chapter |
|---|---|
| 17 | [To the Moon](book/chapters/17-to-the-moon.md) *(sketch)* |
| 18 | [Between the Planets](book/chapters/18-between-the-planets.md) *(sketch)* |
| 19 | [Capstone: From Low Orbit to the ISS](book/chapters/19-from-low-orbit-to-the-iss.md) *(sketch)* |

**Appendices**

| | Chapter |
|---|---|
| A | [The Formulas of Flight in Space](book/chapters/app-a-the-formulas-of-flight-in-space.md) |
| B | [Tables of Delta-v](book/chapters/app-b-tables-of-delta-v.md) |
| C | [HUD and MFD Modes](book/chapters/app-c-hud-and-mfd-modes.md) |
| D | [The Keyboard](book/chapters/app-d-the-keyboard.md) |
<!-- toc:end -->

## Running the examples

Each example is a small program that prints its results. From the root of the repository:

```sh
cargo run -p volume-2 --example appb_delta_v
python3 tools/run_examples.py --volume 2      # all of them, compared with code/output/
```
