# Appendix A · Setup

You need Rust, a graphics card that is not older than about ten years, and a few gigabytes of disk
space for the compiled engine. Orbiter itself is not needed.

## macOS

This is the main platform of the book.

1. Install Apple's command line tools: `xcode-select --install`. They contain the linker and Git.
2. Install Rust with the instructions at `https://rustup.rs`.
3. Get the repository and run the first example:

```sh
git clone https://github.com/ldicocco/orbiter-rs
cd orbiter-rs
cargo run -p volume-1 --example ch01_orbit
```

The file `rust-toolchain.toml` names the version of Rust that the book was tested with, and `rustup`
installs it on the first call.

## Linux

Bevy needs the headers of a few system libraries. On Debian and Ubuntu:

```sh
sudo apt-get install g++ pkg-config libx11-dev libasound2-dev libudev-dev \
    libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev
```

`libasound2-dev` is for sound. The simulator is still silent, and only the tool that takes
screenshots needs it already.

For other distributions see `docs/linux_dependencies.md` in Bevy's repository. The graphics driver
must support Vulkan.

The crates without a window (`orbiter-core`, `orbiter-sim`) and the examples of this volume are
tested on Linux with every change. The window has been tried on Ubuntu 26.04 and is tested regularly
from Volume 2 on.

A virtual machine without access to a graphics card draws everything with the processor. That works,
at a few frames per second: enough to see that a program starts, not enough to fly.

## Windows

Install the Visual Studio Build Tools with the workload *Desktop development with C++*, then Rust
from `https://rustup.rs`. As on Linux, the crates without a window are tested, and the simulator
builds. Nobody has looked at its window on Windows yet.

## What to run

| Command | What it does |
|---|---|
| `cargo run --release` | starts the simulator with its list of flights |
| `cargo run --release -- --look-at Earth` | starts it with the planets as they are now |
| `cargo run -p volume-1 --example ch01_orbit` | runs an example of this volume |
| `cargo test -p orbiter-core` | tests the formulas, with the golden vectors |
| `cargo test -p orbiter-sim` | tests the simulated world, without a window |
| `cargo doc -p orbiter-core --open` | shows the documentation of the code |

The first build of the simulator compiles Bevy, which takes a few minutes. After that, only our own
code is compiled again. Avoid `cargo build --workspace`: it compiles the renderer also for the
crates that do without one.

## The original's files

Parts I and II need nothing but this repository. From Chapter 10 on, the programs read Orbiter's own
files. A script fetches them, at exactly the version that the port follows:

```sh
python3 tools/upstream.py fetch    # sources and data, about 400 MB, into upstream/
python3 tools/upstream.py data     # merges the data into data/, like an installation
```

Both folders are ignored by Git. If you have an installation of Orbiter, its high-resolution
textures can be used too; Volume 3 says how.

## Building the book

The chapters on GitHub and the PDFs are generated. To build them yourself you need Python 3.11 or
later, pandoc, Typst and Graphviz (`brew install pandoc typst graphviz` on a Mac), and then

```sh
python3 tools/build_book.py all --volume 1
python3 tools/run_examples.py --volume 1
```

The second command compares the output of every example with the output printed in the book. If the
Python package Pillow is installed, the PDFs contain compressed copies of the screenshots and become
much smaller.

## If something goes wrong

- **`linker 'cc' not found`:** the C tools are missing (step 1 on macOS, `g++` on Linux, the Build
  Tools on Windows).
- **`alsa-sys` or `libudev-sys` does not build** on Linux: the packages above are missing.
- **The window stays black:** update the graphics driver. On Linux, `vulkaninfo` must show your
  card.
- **It is slow:** use `--release`. Bevy's renderer is optimized also in debug builds, our own code
  only a little.
- **A test of the golden vectors fails in the last digits:** please report it with your processor
  and compiler version. Chapter 4 explains why this is interesting.
