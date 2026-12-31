# orbiter-rs

A port of the space flight simulator [Orbiter](https://github.com/orbitersim/orbiter) to idiomatic
Rust and [Bevy](https://bevy.org), and a book that builds it step by step.

In Orbiter a ship that stops its engine keeps moving, and a ship that wants to catch up with another
one has to slow down. The port keeps the physics, compared with the results of the original's own
code, and the file formats, so that planets and scenarios made for Orbiter can be read. The program
around them is new. It is developed on macOS and tested on Linux. On Windows it is built and tested
by machines, but no person has flown it there yet ([ROADMAP.md](ROADMAP.md)).

![A Delta-glider climbs away from the Earth, 30 kilometers high, with both main engines at full thrust.](volume-3/book/images/screens/ch16-climb.png)

> [!NOTE]
> **Everything that was planned for version 1.0 is there.** You choose a flight on the launchpad and
> sit down in the cockpit of the Delta-glider, the Shuttle-A or the Space Shuttle Atlantis. You take
> off, reach orbit, meet the space station, dock, land on the Moon, and come home through the air to
> a runway. The solar system around you is right at any date, with eclipses where the almanac says,
> and with mountains, clouds and the lights of cities if you have the maps of an installed Orbiter.
> Flights can be saved and recorded, there is sound, and a joystick works. New ships are text files,
> plugins in Rust or scripts in Lua. There are
> [packages](https://github.com/ldicocco/orbiter-rs/releases) for macOS, Windows and Linux. [What is
> still missing](ROADMAP.md#what-is-missing) is a list as well.

## The books

*Falling Around the World* explains both the code and the physics behind it, for readers who know
mathematics and physics from the end of high school and some Rust. The *User Manual* is for people
who only want to fly.

<!-- volumes:start -->
| Book | Title | Contents | Read |
|---|---|---|---|
| [Volume 1](volume-1/README.md) | Orbits | 23 chapters; 10 appendices | [PDF](volume-1/book/Falling-Around-the-World-Volume-1.pdf) · [chapters](volume-1/README.md#contents) |
| [Volume 2](volume-2/README.md) | Ships | 19 chapters; 5 appendices | [PDF](volume-2/book/Falling-Around-the-World-Volume-2.pdf) · [chapters](volume-2/README.md#contents) |
| [Volume 3](volume-3/README.md) | Air and Ground | 17 chapters; 4 appendices | [PDF](volume-3/book/Falling-Around-the-World-Volume-3.pdf) · [chapters](volume-3/README.md#contents) |
| [Volume 4](volume-4/README.md) | The Program | 16 chapters; 4 appendices | [PDF](volume-4/book/Falling-Around-the-World-Volume-4.pdf) · [chapters](volume-4/README.md#contents) |
| [User Manual](manual/README.md) | How to Fly the Simulator | 27 chapters; 7 appendices | [PDF](manual/book/Orbiter-rs-User-Manual.pdf) · [chapters](manual/README.md#contents) |
<!-- volumes:end -->

The appendices are useful on their own: formulas, tables of planets and delta-v, instruments, file
formats, the interface for scripts. Every number in the books that a program prints comes from a
program in this repository, and a script compares them again after every change.

## Running it

If you only want to fly, take a [package](https://github.com/ldicocco/orbiter-rs/releases). The
[User Manual, Chapter 2](manual/book/chapters/02-installing.md) says which one, and what else it
needs.

To build the program, you need [Rust](https://rustup.rs). On Linux, Bevy needs a few packages
([Volume 1, Appendix A](volume-1/book/chapters/app-a-setup.md)).

```sh
cargo run --release                             # the simulator, which begins with the launchpad
cargo run -p volume-1 --example ch01_orbit      # an example of the book
cargo test -p orbiter-core -p orbiter-sim       # physics and world, without a window
```

Planets, moons and scenarios come from Orbiter's own files, which are not part of this repository.
Without them, the simulator has only the Earth and the Moon to show. A script collects them from the
original's repository (about 400 MB; it needs Python 3.11 or newer). The detailed maps with
mountains are not in there. If you have an installed Orbiter, 2016 or later, `tiles` connects its
maps.

```sh
python3 tools/upstream.py fetch
python3 tools/upstream.py data                  # makes the folder data/
python3 tools/upstream.py tiles /path/to/Orbiter   # if you have one: real maps and mountains
python3 tools/upstream.py sounds                # recordings of engines, voices and music, 210 MB
cargo run --release -- --look-at Saturn
cargo run --release -- --look-at Earth --date 2026-08-12T17:30      # the shadow of the Moon
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
cargo run --release -- --scenario "Checklists/Quickstart"           # on a runway in Florida
```

`python3 tools/package.py` makes a package for the system on which it runs: a `.dmg`, a `.deb`, or
an installer for Windows. `python3 tools/kernels.py` fetches NASA's own paths of the planets, which
agree with JPL's Horizons to about twenty meters.

Outside, drag to turn, scroll to come closer, click a name to go there, and press `T` to make the
time run faster. `F1` leads into the cockpit and out of it. The
[User Manual, Chapter 3](manual/book/chapters/03-your-first-minutes.md) shows more.

The same numbers can be had in a terminal. This program prints where everything is at the date of a
scenario, or at a date such as `2026-12-28`:

```sh
cargo run --release -p orbiter-core --example positions -- data "Scenarios/Space Stations/ISS.scn"
```

This is a part of what it says:

```text
Wed Mar 14 00:43:47 2001, MJD 51982.03041

body       around         distance longitude latitude      km/s
Mercury    Sun         0.464904 AU   247.412   -2.300    39.047
Venus      Sun         0.719164 AU   163.362    3.389    35.223
Earth      Sun         0.994198 AU   173.491   -0.000    29.950
Moon       Earth         382671 km   230.406    3.996     1.026
Mars       Sun         1.586202 AU   215.216    0.458    23.159
...

ISS           358.2 km above Earth, at 4.11° S 167.41° E, 7.700 km/s, once around in 91.7 minutes
STS-101       358.2 km above Earth, at 4.11° S 167.41° E, 7.700 km/s, once around in 91.7 minutes
Leonardo      near Earth, attached to another ship
```

## Using the physics in your own program

`orbiter-core` knows no engine. It uses the vectors of `glam`, and three small crates that help with
files. It is not on crates.io yet:

```toml
[dependencies]
orbiter-core = { git = "https://github.com/ldicocco/orbiter-rs" }
```

```rust
use orbiter_core::almanac::Almanac;
use orbiter_core::dates::Date;
use orbiter_core::files::{FileError, Installation};
use orbiter_core::system::System;

fn main() -> Result<(), FileError> {
    let orbiter = Installation::new("/path/to/Orbiter");
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;

    let states = almanac.states_at(Date::new(2026, 12, 28).mjd());
    for (body, state) in system.bodies.iter().zip(&states) {
        println!("{} is at {}", body.name, state.position);
    }
    Ok(())
}
```

`cargo doc -p orbiter-core --no-deps --open` shows the rest, sorted by questions.

## How far to trust it

The original's C++ code computes thousands of reference values, and the tests compare ours with
them. Where the port differs on purpose, the code says so and the
[User Manual, Appendix F](manual/book/chapters/app-f-coming-from-orbiter.md) lists it. Against JPL's
Horizons, on four dates between 1900 and 2090:

| Bodies | Largest error |
|---|---|
| Earth, Moon | 83 km, 39 km |
| Mercury, Venus, Mars | 673 km |
| Jupiter, Saturn | 1,816 km |
| Uranus, Neptune | 51,401 km, which are 2.4 arcseconds |
| the four large moons of Jupiter | 3,076 km |
| the large moons of Saturn, without Hyperion | 2,069 km |

[Volume 1, Chapters 11 and 12](volume-1/README.md#contents) say how this was measured, and which
moons are worse.

## What is where

| Folder | Contents |
|---|---|
| [crates/orbiter-core](crates/orbiter-core) | the formulas: pure functions in `f64`, without an engine |
| [crates/orbiter-sim](crates/orbiter-sim) | the simulated world, with Bevy's ECS and without a window |
| [crates/orbiter-view](crates/orbiter-view) | the picture: it reads the world and never changes it |
| [crates/orbiter-app](crates/orbiter-app) | the program |
| [crates/orbiter-extras](crates/orbiter-extras) | ships that come as plugins, such as the solar sail |
| [crates/orbiter-script](crates/orbiter-script) | scripts in Lua, with the functions of the original |
| [templates/cricket](templates/cricket) | a ship of your own: copy it, and change it |
| [crates/orbiter-golden](crates/orbiter-golden), [golden](golden), [oracle](oracle) | results of the original's C++ code, and the programs that produce them |
| `volume-1` to `volume-4`, [manual](manual) | the books, with their examples |
| [figures](figures) | the program that draws the figures |
| [tools](tools), [packaging](packaging) | building the books, running the examples, following the original, measuring, making packages |

[PORTING.md](PORTING.md) lists what has been ported from which file, and the rules for it.
[CONTRIBUTING.md](CONTRIBUTING.md) says how to help.

## How it was made

Most of the code and of the text was written with [Claude Code](https://claude.com/claude-code), an
AI tool by Anthropic. The author set the goals and made the decisions. The results do not have to be
taken on trust: the tests compare them with the original's code and with JPL's numbers, and every
output in the books comes from a program that you can run.

## Credits and license

Orbiter was created by **Martin Schweiger**, who published its source code under the MIT license in
2021, and is developed further by its community at
[orbitersim/orbiter](https://github.com/orbitersim/orbiter). Whatever is right about the physics
here is owed to them. This port is an independent project, not affiliated with or endorsed by them.

- Code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Parts of it are
  translated from Orbiter, whose copyright notice and license are in
  [LICENSE-ORBITER](LICENSE-ORBITER).
- Text and figures of the books: [CC BY-NC-SA 4.0](LICENSE-CC-BY-NC-SA).
