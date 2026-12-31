# Preface

At the end of Volume 1 the solar system runs. The planets are where they should be, moons throw
their shadows, time can be made to hurry, and nobody is there. A camera is not a traveler. This
volume adds the travelers.

It begins with a body that can turn, gives it an engine and a pilot, and ends with a ship that
leaves a low orbit, finds a space station and docks. On the way it answers the questions that
everybody has who flies for the first time. Why does the ship not go where I point it? Why does
braking make it faster? Why can I not simply fly over to that station, which is right there?

## What you bring along

From Volume 1 we use the two-body problem and the elements of an orbit (Volume 1, Chapters 5 to 7),
the integrators (Volume 1, Chapters 8 and 9), and the simulated world as an ECS with its update
order (Volume 1, Chapters 16 and 17). If you know orbital mechanics and Bevy, you can start here and
look things up when a chapter refers to them.

The mathematics stays at the same level: vectors, sines and cosines, derivatives. New are rotations
in three dimensions, which are stranger than they look, and one equation with a logarithm.

## The four parts

1. **A Body with an Engine.** Rotation, torque, thrust and fuel, keys and thrusters, meshes. At the
   end you fly the ShuttlePB, the smallest ship of the original.
2. **Instruments.** The autopilots, the head-up display, a canvas for the displays, the Orbit MFD,
   and the art of changing an orbit on purpose.
3. **Meeting Others.** Rendezvous, docking, ships that fly as one body, cargo.
4. **Far Away.** The Moon, the planets, and a last flight that uses everything.

Appendix A collects the formulas, Appendix B says what each journey costs. Appendix C lists every
instrument with the file that computes it, and Appendix D every key. The appendices are for
programmers. A pilot finds the same instruments in the User Manual, Chapters 13 to 20, explained
from the seat.

## The state of this volume

All nineteen chapters are written, and their programs run. The figures are computed, too. If a curve
shows how a ship tumbles or how an autopilot turns it, a program has integrated the motion with the
numbers of the original's ships.

At the end of the volume the simulator has reached milestone M3, the first flight. You can start it
at any point of your reading and fly what the chapter is about. Most chapters come with a scenario.
The pictures show the program of that milestone. Later volumes add air, ground and better light, so
today's window looks richer.

## What is not here

Everything flies in empty space. Air, wings, runways and re-entry are the subject of Volume 3, and
so is the launch from the ground. Real cockpits with panels and switches come in Volume 4. Until
then the ships start in orbit, where flying is easier than on the ground and understanding it is
harder.

## How this volume was made

Most of the code and of the text was written with [Claude Code](https://claude.com/claude-code), an
AI tool by Anthropic. The author set the goals and made the decisions. You do not have to take the
results on trust: the tests compare them with the original's code and with JPL's numbers, and every
output comes from a program that you can run.
