# Chapter 2 · Installing

> [!NOTE]
> **Status.** There is no package to download yet. Today you build the program from its source code,
> which sounds worse than it is: two installations, one command, and some minutes of patience. The
> Mac with Apple's own processor is the computer on which it is developed. On Linux the tests pass
> and the window has been tried on Ubuntu 26.04. Windows has not been tried yet; it may work, and we
> are glad to hear how it went. Ready-made packages are planned for version 1.0 (milestone M5).

To *build* a program means that your computer translates the text that programmers write into
something it can execute. Commercial programs come translated. This one does not, for the time
being, so you need the translator, which is called Rust.

![Two ways to the window: today your computer builds the program itself; for version 1.0 a package to download is planned.](../images/ch02-ways.svg)

## What you need

| | Needed |
|---|---|
| Computer | a Mac with Apple silicon (M1 or later); or a PC with 64-bit Linux or Windows 11 |
| Graphics | not older than about ten years; on Linux a driver that supports Vulkan |
| Memory | 8 GB; building is the hungriest part |
| Disk | several gigabytes for the build; about 400 MB more for the original's files later |
| Internet | for the installation only |

A mouse with a wheel is more comfortable than a trackpad. Later, a keyboard with a numeric keypad
will be worth having, and a joystick is pleasant in the air (Chapter 10).

## Step 1: the tools

You do this once. Everything happens in a **terminal**, a window in which you type commands. On a
Mac it is the program *Terminal* in *Applications*, *Utilities*. On Windows it is *Terminal* or *PowerShell*
in the start menu.

**On a Mac:**

1. Type `xcode-select --install`, press `Enter` and accept the installation. This brings Apple's
   command line tools. If the answer is that they are already installed, all the better.
2. Open `https://rustup.rs` in a browser and follow the one instruction there. Accept what the
   installer proposes.
3. Close the terminal and open a new one, so that it notices the new commands.

**On Linux** (Debian, Ubuntu and their relatives):

1. Install a C compiler and a few libraries with

```sh
sudo apt-get install git g++ pkg-config libx11-dev libasound2-dev libudev-dev \
    libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev
```

2. Install Rust from `https://rustup.rs`, and open a new terminal.

**On Windows:**

1. Install *Git* from `https://git-scm.com`.
2. Install the *Visual Studio Build Tools*, and in their installer choose *Desktop development with
   C++*.
3. Install Rust from `https://rustup.rs`, and open a new terminal.

## Step 2: the program

Choose a folder where the program may live, then type these three lines, one after the other:

```sh
git clone https://github.com/ldicocco/orbiter-rs
cd orbiter-rs
cargo run --release
```

The first line downloads the source code, the second goes into its folder, and the third builds the
program and starts it. You need no account and no password for it.

The words `--release` matter. They ask for a fast program. Without them the build is a little
shorter, and the simulator is much slower.

The first build takes several minutes, because the graphics engine is built too. The terminal counts
what it does: `Compiling`, a name, and so on for a few hundred names. The fan may start. Then a
window opens with the Earth in it. One step is left, and it brings the rest of the solar system.

![What can happen at the first start, and what to do about it.](../images/ch02-first-build.svg)

If it stops with the word `error`, the last lines say why. The figure shows the three most common
reasons, and Appendix D the others.

## Step 3: the original's files

Orbiter comes with a treasure of files: descriptions of planets and bases, shapes of ships, pictures
of surfaces, and more than a hundred scenarios. Orbiter-rs uses them, and it does not contain them.
A small script fetches them, about 400 MB:

```sh
python3 tools/upstream.py fetch
python3 tools/upstream.py data
```

The next time you start the program, it finds them and shows the planets, their moons and the stars.
Without them you see only the Earth with its air, the Moon and the Sun.

The script needs Python 3.11 or later. The files stay in the folder `data` inside the program's
folder. With them the Earth, the Moon and Mars are simple globes, painted with coarse maps.

The real maps, with mountains, coasts, clouds and the lights of cities, are too large for the
original's repository. They come with an installation of Orbiter 2016 or later. If you have one, on
this computer or on a disk from another, tell the script where it is:

```sh
python3 tools/upstream.py tiles /path/to/Orbiter
```

The script copies nothing, it only makes links to the folders. So the installation must stay where
it is. Everything in this manual works without these maps, too, but runways then lie on a smooth
ball, and most of the pictures in this book were taken with them.

## Starting it again

Open a terminal, go into the folder with `cd orbiter-rs`, and type `cargo run --release`. This time
it takes a few seconds, because everything is built already.

To close the program, close its window.

## Getting a new version

```sh
git pull
cargo run --release
```

The first line fetches what has changed, and the second builds only that. Now and then a new version
of Rust or of the graphics engine is among it, and then the build takes as long as the first one.

## The plan for version 1.0

- **macOS:** an application, signed, that you drag into the folder *Applications*.
- **Windows:** an installer.
- **Linux:** a package.

All three will contain the files that they need. The sections above will then move to the end of
this chapter, for those who like to build things themselves.

## Removing it

Delete the folder `orbiter-rs`. Everything that the program built or fetched is inside, apart from a
common store of Rust's libraries in the folder `.cargo` of your home folder. If you do not need Rust
for anything else, `rustup self uninstall` removes both.
