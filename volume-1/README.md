# Volume 1 · Orbits

From a falling ball to a solar system on the screen: frames and time, two bodies, numerical
integration, planets and moons, the simulated world, and its first pictures.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — A World of Numbers**

| | Chapter |
|---|---|
| 1 | [Falling Around the World](book/chapters/01-falling-around-the-world.md) |
| 2 | [Vectors, Handedness and Frames](book/chapters/02-vectors-handedness-and-frames.md) |
| 3 | [Time](book/chapters/03-time.md) |
| 4 | [Golden Vectors](book/chapters/04-golden-vectors.md) *(sketch)* |

**Part II — Two Bodies**

| | Chapter |
|---|---|
| 5 | [Gravity and the Two-Body Problem](book/chapters/05-gravity-and-the-two-body-problem.md) *(sketch)* |
| 6 | [Kepler's Clock](book/chapters/06-keplers-clock.md) *(sketch)* |
| 7 | [Six Numbers for an Orbit](book/chapters/07-six-numbers-for-an-orbit.md) *(sketch)* |
| 8 | [Stepping Through Time](book/chapters/08-stepping-through-time.md) *(sketch)* |
| 9 | [Integrators That Keep the Energy](book/chapters/09-integrators-that-keep-the-energy.md) *(sketch)* |

**Part III — The Solar System**

| | Chapter |
|---|---|
| 10 | [Reading Orbiter's Files](book/chapters/10-reading-orbiters-files.md) *(sketch)* |
| 11 | [Where the Planets Are](book/chapters/11-where-the-planets-are.md) *(sketch)* |
| 12 | [The Moon and the Moons](book/chapters/12-the-moon-and-the-moons.md) *(sketch)* |
| 13 | [A Turning Earth](book/chapters/13-a-turning-earth.md) *(sketch)* |
| 14 | [Many Bodies](book/chapters/14-many-bodies.md) *(sketch)* |
| 15 | [Lumpy Planets](book/chapters/15-lumpy-planets.md) *(sketch)* |

**Part IV — The World as an ECS**

| | Chapter |
|---|---|
| 16 | [Bodies as Entities](book/chapters/16-bodies-as-entities.md) *(sketch)* |
| 17 | [The Update Order](book/chapters/17-the-update-order.md) *(sketch)* |
| 18 | [Time Warp and Stable Orbits](book/chapters/18-time-warp-and-stable-orbits.md) *(sketch)* |
| 19 | [Loading a Scenario](book/chapters/19-loading-a-scenario.md) *(sketch)* |

**Part V — Seeing It**

| | Chapter |
|---|---|
| 20 | [A Million Kilometers in f32](book/chapters/20-a-million-kilometers-in-f32.md) *(sketch)* |
| 21 | [Spheres, Sunlight and Stars](book/chapters/21-spheres-sunlight-and-stars.md) *(sketch)* |
| 22 | [Looking Around](book/chapters/22-looking-around.md) *(sketch)* |
| 23 | [Capstone: An Orrery You Can Trust](book/chapters/23-an-orrery-you-can-trust.md) *(sketch)* |

**Appendices**

| | Chapter |
|---|---|
| A | [Setup](book/chapters/app-a-setup.md) |
| B | [Constants and Bodies](book/chapters/app-b-constants-and-bodies.md) |
| C | [Frames, Units and Signs](book/chapters/app-c-frames-units-and-signs.md) |
| D | [A Refresher in Mathematics and Physics](book/chapters/app-d-a-refresher-in-mathematics-and-physics.md) |
| E | [The Formulas of Orbital Mechanics](book/chapters/app-e-the-formulas-of-orbital-mechanics.md) |
| F | [Orbiter's Files](book/chapters/app-f-orbiters-files.md) |
| G | [From Orbiter to Rust](book/chapters/app-g-from-orbiter-to-rust.md) |
| H | [Glossary](book/chapters/app-h-glossary.md) |
| I | [Further Reading](book/chapters/app-i-further-reading.md) |
| J | [Answers to the Exercises](book/chapters/app-j-answers-to-the-exercises.md) *(sketch)* |
<!-- toc:end -->

## Running the examples

Each example is a small program that prints its results. From the root of the repository:

```sh
cargo run -p volume-1 --example ch01_orbit
python3 tools/run_examples.py --volume 1      # all of them, compared with code/output/
```
