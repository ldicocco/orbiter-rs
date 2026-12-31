# Appendix D · Troubleshooting

Find your problem in the bold lines. If it is not here, the last section says how to ask for help.

## Installing and starting

### On every system

**`cargo` or `git`: command not found.** The terminal was open while you installed the tools, and
does not know them yet. Close it and open a new one. If that does not help, the installation did not
finish; repeat it (Chapter 2).

**`git clone` says that the repository was not found, or asks for a password.** There is a typing
mistake in the address. GitHub answers like this when it does not know a repository. Copy the line
from Chapter 2; it needs no account and no password.

**`could not find Cargo.toml`.** You are in the wrong folder. Type `cd orbiter-rs` first.

**The build takes forever.** The first one takes several minutes, on an old computer much longer. As
long as new lines with `Compiling` appear, all is well. The following ones take seconds.

**The build stops with `No space left on device`.** It needs several gigabytes. Make room, then type
the same command again; it goes on where it stopped. `cargo clean` removes everything that has been
built.

**The build stops with `killed` or `signal: 9`.** The memory was not enough. Close other programs,
and build with less at a time: `cargo run --release -j 2`.

**`package ... requires rustc ...`.** You have a Rust that was not installed with `rustup`, for
example from a package manager. Only `rustup` fetches the version that this program needs. Remove
the other one and install Rust as in Chapter 2.

**The program is slow and jerky.** Did you type `--release`? Without it, everything is calculated
without optimization.

**A window opens, but it is black.** Wait a few seconds. If it stays black, the graphics driver is
the usual reason. Update it. Then look at the terminal: a line with `wgpu` or `adapter` tells you
what the program has found.

**The list of flights is empty, and the program asks for files.** It has not found those of the
original. Fetch them as in Chapter 2, and start the program in its own folder. If you have them
somewhere else, drop this folder onto the window, or tell the program with `--data` where they are.

**A red line above the button says that something is wrong with `settings.toml`.** Somebody has
changed the file and made a mistake. The line says where. Until it is right, the program works with
its normal settings and does not write into this file.

**The Earth looks like a drawing.** The original's repository contains only coarse maps of the
Earth, the Moon and Mars. The real ones come with an installation of Orbiter. Chapter 2 says how to
connect it.

**`there is no ... in this world`.** The scenario or the command line names a ship or a body that
does not exist. Some of the original's scenarios do this. The camera takes the first ship instead.

**I see the names of ships, but no ships.** They are far away: a ship of twenty meters is a point
from ten kilometers. Come closer with `PgDn`. If a ship stays invisible, its shape is not among the
original's files; the terminal says which file is missing.

**No key does anything.** Click into the window first. If you are typing in a window of the
simulator, such as the search field, the keys belong to this window.

**I cannot find the Moon.** It is very small at its true distance. Click its name in the list, and
the camera goes there.

### On a Mac

**`linker 'cc' not found`, or `xcrun: error: invalid active developer path`.** The command line
tools are missing, or an update of macOS has removed them. Type `xcode-select --install`.

**My Mac is an older one with an Intel processor.** There is no package for it, but you can build
the program yourself (Chapter 2). It is not one of the computers on which we test, so we are glad to
hear whether it works.

### On Linux

**`linker 'cc' not found`.** Install `g++`.

**An error message with `alsa` or `libudev`.** The packages with these libraries are missing:
`libasound2-dev` and `libudev-dev`. Other distributions call them `alsa-lib-devel` and
`systemd-devel`, or similar.

**`Unable to find a GPU`, or a black window.** The program needs Vulkan. Install `vulkan-tools` and
type `vulkaninfo --summary`. If it lists no device, or only one called `llvmpipe`, the driver of
your graphics card is missing. With `llvmpipe` the processor does all the drawing, which works,
slowly.

**In a virtual machine** the picture is usually slow for the same reason: in our test, about four
pictures per second. The 3D acceleration in the settings of a virtual machine often helps only
programs that use OpenGL, and this one needs Vulkan. You can see that everything works, but for
flying you need the real computer.

### On Windows

**`link.exe not found`.** The Visual Studio Build Tools are missing, or they were installed without *Desktop
development with C++*. Start their installer again and choose it.

**The build is extremely slow.** The virus scanner looks at each of the thousands of files. You can
exclude the folder `orbiter-rs\target` from its search.

## Flying: the ship

**My ship will not stop turning.** In space nothing stops it by itself (Chapter 9). The figure shows
what to check.

![What to do when a ship does not stop turning.](../images/appd-spinning.svg)

**The keys for turning do nothing.** Look at the line `Thrusters` in the box with your ship, or at
the RCS dial of the panel:

1. `off`, or `OFF`: press `Ctrl`+`Numpad /`.
2. `move`, or `LIN`: the thrusters move the ship instead of turning it. Press `Numpad /`.
3. `turn`, or `ROT`: is the tank of the thrusters empty? Is the simulation paused?
4. Are you flying the ship that you see? `F1` shows you the one that you control.

**The ship turns although I touch nothing.** An autopilot is on: look at its buttons, and press its
key again. Or the stick of your joystick does not rest in the middle: make the dead zone larger
(Chapter 10).

**The ship trembles.** An autopilot at high time warp. Go back to `1x`, or switch it off (Chapter
11).

**The engine does not start.** Is there fuel in the main tank? Is the simulation paused? With a
joystick: move its throttle once.

**The engine does not stop.** The thrust was set with `Ctrl`, and stays. `Numpad *` stops main and
retro engines, `Numpad .` lowers the hover engines.

**I burn forward, but I do not go there.** You are still moving with your old speed, and the new one
is only added to it (Chapter 9). Look at the *direction of flight* in the head-up display, and not
at the nose.

**The hover engines do not lift the ship.** It is too heavy. On Earth, a Delta-glider with full
tanks cannot hover. Use the runway, or fly with less fuel.

**I cannot undock.** `Ctrl`+`D` works for the ship that you control. If you control the station,
press `F3` and choose your ship.

## Flying: the orbit

**I wanted to catch up with the ship in front, burned forward, and now I fall behind.** That is
right, and it is the most famous surprise in space flight. Burning forward raises your orbit, and
higher orbits are slower. Chapter 23 shows how to do it.

**My orbit gets lower by itself.** Its lowest point touches the air. Look at the lowest altitude in
the Orbit MFD. Below 200 kilometers over the Earth, raise it.

**My orbit changes a little although no engine runs.** The Sun and the Moon pull on it, and the
Earth is not a perfect ball, if you have switched that on. This is real.

**After high time warp, the ship is somewhere else, or gone.** Something happened during the long
steps: it touched the air, or the ground, or an engine was on. Load your last quick save, and use
less warp (Chapter 5).

**I missed the burn.** Do not hurry after it. The same point comes again after one revolution. In
the meantime, look at the instruments and see whether the plan still holds.

**The MFD says `No intersection`, or shows no numbers.** The two orbits do not touch, or no target
is chosen. Chapters 18 and 19 help.

## Flying: air and ground

**The nose does not come up.** You are too slow (Chapter 12). Or the control surfaces are off: press
`Alt`+`Numpad /`. Or the air is too thin at that height: use the thrusters.

**The nose keeps going up or down.** The trim is not in the middle; the box with your ship shows it.
`Insert` and `Delete` move it.

**I pull, and the ship sinks.** A stall. Push the nose down, and give thrust.

**The ship begins to tumble during the reentry.** The air is still too thin for the surfaces, and
the thrusters were off. Switch them on, and hold the nose with small corrections. Chapter 25 has the
right angles.

**On the runway the ship drifts to one side.** One wheel brake is pressed longer than the other. Or
the rudder: use `Numpad 1` and `Numpad 3` gently.

**The ship jumps or explodes when the flight begins.** Two ships stand on the same pad, or the
scenario puts it into the ground (Appendix B).

## The program in flight

**Time warp is refused.** `T` and `R` do nothing

- in a pause: press `Ctrl`+`P` first;
- during a playback that runs at the speed of the recording: switch that off in the recorder
  (Chapter 8);
- at the ends of the range, 0.1 and 100,000.

Otherwise the simulator lets you do it, even when it is unwise. It will not protect you from warping
into the atmosphere.

**Everything is tiny, or huge.** The field of view has changed. `Ctrl`+`X` or `Ctrl`+`Z` until the
box in the corner shows `50°` (Chapter 6).

**I have lost my ship.** `F1`.

**I hear and see nothing, and the ship does not react.** It may be a pause: look at the upper right
corner. Or a dialog has the keyboard: click into the picture.

**The instruments have disappeared.** `F8` shows the next kind of cockpit. `Ctrl`+`H` shows the
head-up display. `Shift`+`Esc` switches a screen on.

**The menu has disappeared.** It hides by itself. Move the mouse to the upper edge, or press `F4`.

**On a Mac, `Ctrl` with an arrow key switches the desktop, and `Ctrl`+`F2` jumps to the menu bar.**
macOS takes these keys first. Appendix A says how to get them back.

**I have no numeric keypad.** Chapter 10.

**A quick save has disappeared.** In the original, the next session begins to count at `0001` again
and writes over it. Orbiter-rs does not do this. But the button *Delete quicksaves* on the launchpad
deletes all of them (Chapter 4).

**The picture stutters.** First make the window smaller. If this helps, the graphics processor has
too much to do: switch off *Shadows of ships and buildings* and *Smooth edges* in the settings
(`F6`), or stay with the smaller window. If it does not help, open the performance meter (Chapter
8), and close the cockpit displays and windows that you do not need. The first seconds of a flight
always stutter a little, while the ground is loaded.

## Asking for help

If something does not work, tell us. A good report has five parts:

1. What did you want to do, and what did you do, step by step?
2. What did you expect, and what happened instead?
3. Your system: for example, *macOS 15, M2* or *Ubuntu 24.04, NVIDIA driver 550*.
4. The version: the option `--version` prints it (Appendix C). If you have built the program
   yourself, `git rev-parse --short HEAD` says it more exactly, in the folder of the program.
5. The last twenty lines from the terminal, and, if a flight went wrong, the scenario file.

Read the lines from the terminal before you send them. They can contain the name of your user
account, as a part of the names of folders.

Send it to the page *Issues* of the repository. If it is a question about flying, and not a fault of
the program, the community of Orbiter at `https://www.orbiter-forum.com` has probably answered it
before.
