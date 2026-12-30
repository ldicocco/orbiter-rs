# Chapter 2 · Installing

> [!NOTE]
> **Before you begin.** Packages for the three systems are made with version 1.0. If the page
> `https://github.com/ldicocco/orbiter-rs/releases` is still empty, nobody has published them yet:
> go to *Building it yourself* below. The Mac with Apple's own processor is the computer on which
> the program is developed. On Linux it has been tried on Ubuntu 26.04. On Windows only machines
> without a person have run it so far, and we are glad to hear how it goes for you.

There are two ways to the window. A **package** has the finished program: you download it, and it
runs. Or your own computer **builds** the program from the text that programmers write. This takes
some minutes and some gigabytes, and you always have the newest version.

![Two ways to the window: a package with the finished program, or the source code, which your computer translates. Both need the files of Orbiter.](../images/ch02-ways.svg)

## What you need

| | Needed |
|---|---|
| Computer | a Mac with Apple silicon (M1 or later); or a PC with 64-bit Linux, or with Windows 10 or 11 |
| Graphics | not older than about ten years; on Linux a driver that supports Vulkan |
| Memory | 8 GB; building is the hungriest part |
| Disk | about 150 MB for the program and some gigabytes for the original's files; if you build it, several gigabytes more |
| Internet | for the installation only |

A mouse with a wheel is more comfortable than a trackpad. Later, a keyboard with a numeric keypad
will be worth having, and a joystick is pleasant in the air (Chapter 10).

## With a package

Go to `https://github.com/ldicocco/orbiter-rs/releases` and take the file for your system.

**On a Mac:** open the `.dmg` file and drag the app onto *Applications*. At the first start, macOS
says that it could not check the app, and refuses to open it. It says this about every app whose
makers have not paid Apple for a signature. If you trust us, open *System Settings*, *Privacy &
Security*, scroll down and click *Open Anyway*. The next time it simply starts.

**On Windows:** start the file that ends with `setup.exe`. Windows may warn that it does not know
this program. Click *More info*, then *Run anyway*. The installer needs no administrator, and puts
the program into the start menu. If you do not like installers, unpack the `.zip` file and start
`orbiter-rs.exe`.

**On Debian, Ubuntu and their relatives:** take the `.deb` file for your processor. That is `amd64`
in most computers. Then type in a terminal, in the folder of the file:

```sh
sudo apt install ./orbiter-rs_1.0.0_amd64.deb
```

**On other Linux systems:** unpack the `.tar.gz` file and start `bin/orbiter`.

## The original's files

Orbiter comes with a treasure of files: descriptions of planets and bases, shapes of ships, pictures
of surfaces, and more than a hundred scenarios. Orbiter-rs uses them, and it does not contain them.
When it starts for the first time, its launchpad asks where they are.

- **You have an installation of Orbiter 2016 or later**, on this computer or on a disk from another.
  Drop its folder onto the window. The program remembers it, reads it and never changes anything in
  it.
- **You have none.** Get the file `Orbiter-x64.zip` from
  `https://github.com/orbitersim/orbiter/releases` and unpack it. This works on a Mac and on Linux,
  too, because nothing in it has to run. Then drop the folder onto the window. The version 2024 has
  about 400 MB.

Until then there is only the Earth with its air, the Moon and the Sun. The button *Show the Earth
and the Moon* starts with these.

How fine the ground is depends on the installation. The original's website has maps with much more
detail as an extra. They take up to 80 GB, and Orbiter-rs reads them, too, when they are part of the
installation.

## Building it yourself

### Step 1: the tools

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

### Step 2: the program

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
window opens, and the program asks for the files of Orbiter. With the button *Show the Earth and the
Moon* you can see that everything works. One step is left, and it brings the rest of the solar
system.

![What can happen at the first start, and what to do about it.](../images/ch02-first-build.svg)

If it stops with the word `error`, the last lines say why. The figure shows the three most common
reasons, and Appendix D the others.

### Step 3: the original's files

You can use an installation, as described above. Or a small script fetches what the program needs,
about 400 MB:

```sh
python3 tools/upstream.py fetch
python3 tools/upstream.py data
```

The next time you start the program, it finds them and shows a list of flights: this is the
launchpad (Chapter 4). Without them there is only the Earth with its air, the Moon and the Sun.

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

One more line gets the recordings for the sound: engines, doors, the voice of the computer, people
on the radio, and music. These are 461 files with 210 MB.

```sh
python3 tools/upstream.py sounds
```

Without them you hear simple sounds that the program makes itself, and nobody speaks.

And if you want to know where the planets really are, take them from NASA. Without this line, they
follow theories from the 1980s. These are good for the large bodies, but the moons of Uranus and
some others are in the wrong places. The script fetches 273 MB for the years 2000 to 2050 and makes
an add-on of them (Chapter 4):

```sh
python3 tools/kernels.py
cargo run --release -- --add-on data/Add-ons/SPICE
```

With it there are also Pluto, Ceres and six more moons. `--from 1960 --to 1980` gets other years,
and `--without Proteus Phobos Deimos` makes it much smaller. Outside of these years the theories
come back, and the words `No kernel` stand below the time.

## Starting it again

A package starts like every other program. If you have built it, open a terminal, go into the folder
with `cd orbiter-rs`, and type `cargo run --release`. This time it takes a few seconds, because
everything is built already.

To close the program, press *Quit* on the launchpad, or close its window.

The program has options for special cases (Appendix C). On a Mac they work with
`/Applications/orbiter-rs.app/Contents/MacOS/orbiter`, on Windows with `orbiter.exe` in the folder
of the installation, and on Linux with `orbiter`.

## Getting a new version

Install the new package over the old one. Your settings and saved flights are somewhere else
(Appendix C) and stay. If you have built it, two lines are enough:

```sh
git pull
cargo run --release
```

The first line fetches what has changed, and the second builds only that. Now and then a new version
of Rust or of the graphics engine is among it, and then the build takes as long as the first one.

## Removing it

On a Mac, drag the app into the trash. On Windows, use *Apps* in the settings. On Debian and its
relatives, type `sudo apt remove orbiter-rs`. Your settings and saved flights stay until you delete
their folder (Appendix C).

If you have built it, delete the folder `orbiter-rs`. Everything that the program built or fetched
is inside, apart from a common store of Rust's libraries in the folder `.cargo` of your home folder.
If you do not need Rust for anything else, `rustup self uninstall` removes both.
