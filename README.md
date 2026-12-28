# orbiter-rs

A port of the space flight simulator [Orbiter](https://github.com/orbitersim/orbiter) to
idiomatic Rust and [Bevy](https://bevy.org), and a book that builds it step by step.

In Orbiter a ship that stops its engine keeps moving, and a ship that wants to catch up with
another one has to slow down. The port keeps the physics, compared with the original digit by
digit, and the file formats, so that scenarios and planets made for Orbiter can be loaded. The
program around them is new. It is developed on macOS; Linux and Windows are scheduled
([ROADMAP.md](ROADMAP.md)).

![The simulator's first picture: the Earth in sunlight, with its atmosphere.](volume-1/book/images/screens/ch01-first-light.png)

> [!NOTE]
> **Early days.** So far there are the foundations: the simulated clock, the update of the
> world, the border between simulation and picture, the tests against the original, and the
> first scene above. Nothing can be flown yet.

## The books

*Slow Down to Catch Up* explains both the code and the physics behind it, for readers who
know mathematics and physics from the end of high school and some Rust. The *User Manual* is
for people who only want to fly.

<!-- volumes:start -->
| Book | Title | Contents | Read |
|---|---|---|---|
| [Volume 1](volume-1/README.md) | Orbits | chapters: 3 written, 20 as sketches; appendices: 9 written, 1 as a sketch | [PDF](volume-1/book/Slow-Down-to-Catch-Up-Volume-1.pdf) · [chapters](volume-1/README.md#contents) |
| [Volume 2](volume-2/README.md) | Ships | chapters: 19 as sketches; 4 appendices | [PDF](volume-2/book/Slow-Down-to-Catch-Up-Volume-2.pdf) · [chapters](volume-2/README.md#contents) |
| [Volume 3](volume-3/README.md) | Air and Ground | chapters: 17 as sketches; 3 appendices | [PDF](volume-3/book/Slow-Down-to-Catch-Up-Volume-3.pdf) · [chapters](volume-3/README.md#contents) |
| [Volume 4](volume-4/README.md) | The Program | chapters: 16 as sketches; 3 appendices | [PDF](volume-4/book/Slow-Down-to-Catch-Up-Volume-4.pdf) · [chapters](volume-4/README.md#contents) |
| [User Manual](manual/README.md) | How to Fly the Simulator | 27 chapters; 7 appendices | [PDF](manual/book/Orbiter-rs-User-Manual.pdf) · [chapters](manual/README.md#contents) |
<!-- volumes:end -->

A chapter marked as a *sketch* is planned, with its ideas, formulas and figures, but not
written. The appendices are complete, and useful on their own: formulas, tables of planets and
delta-v, instruments, file formats.

## Running it

You need [Rust](https://rustup.rs). On Linux, Bevy needs a few packages
([Volume 1, Appendix A](volume-1/book/chapters/app-a-setup.md)).

```sh
cargo run --release                             # the simulator, such as it is
cargo run -p volume-1 --example ch01_orbit      # an example of the book
cargo test -p orbiter-core -p orbiter-sim       # physics and world, without a window
```

## What is where

| Folder | Contents |
|---|---|
| [crates/orbiter-core](crates/orbiter-core) | the formulas: pure functions in `f64`, without an engine |
| [crates/orbiter-sim](crates/orbiter-sim) | the simulated world, with Bevy's ECS and without a window |
| [crates/orbiter-view](crates/orbiter-view) | the picture: it reads the world and never changes it |
| [crates/orbiter-app](crates/orbiter-app) | the program |
| [crates/orbiter-golden](crates/orbiter-golden), [golden](golden), [oracle](oracle) | results of the original's C++ code, and the programs that produce them |
| `volume-1` to `volume-4`, [manual](manual) | the books, with their examples |
| [figures](figures) | the program that draws the figures |
| [tools](tools) | building the books, running the examples, following the original |

[PORTING.md](PORTING.md) lists what has been ported from which file, and the rules for it.
[CONTRIBUTING.md](CONTRIBUTING.md) says how to help.

## Credits and license

Orbiter was created by **Martin Schweiger**, who published its source code under the MIT license
in 2021, and is developed further by its community at
[orbitersim/orbiter](https://github.com/orbitersim/orbiter). Whatever is right about the
physics here is owed to them. This port is an independent project, not affiliated with or
endorsed by them.

- Code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Parts of it are
  translated from Orbiter, whose copyright notice and license are in
  [LICENSE-ORBITER](LICENSE-ORBITER).
- Text and figures of the books: [CC BY-NC-SA 4.0](LICENSE-CC-BY-NC-SA).
