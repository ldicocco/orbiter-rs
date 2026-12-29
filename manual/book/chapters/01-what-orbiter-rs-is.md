# Chapter 1 · What Orbiter-rs Is

> [!NOTE]
> **Status.** Milestone M4 is reached. Today you can fly two ships, the Delta-glider and the
> ShuttlePB, with autopilots, a head-up display and all the standard instruments. You can take off
> from a runway, reach orbit, dock at the Space Station, go to the Moon and to Mars, and come back
> through the air to a landing. Around you is the solar system as it is on any date, with real
> mountains, clouds and city lights if you have the large maps (Chapter 2). The launchpad, saving,
> sound, joysticks and more ships are planned for M5. This chapter describes the whole plan.

Orbiter-rs is a space flight simulator for one person at a computer. It puts you into the seat of a
spacecraft somewhere in the solar system and leaves you there. What happens next is decided by the
laws of physics and by you.

There is no enemy, no score and no level to unlock. The Moon is 384,000 kilometers away, and the
question is whether you can get there and back. That turns out to be enough.

## What makes it different

In films, spaceships fly like aircraft or like boats. The engine roars all the time, and when it
stops, the ship stops too. Many games do the same, because it is easy to steer.

![The same thirty seconds of thrust: in films the ship stops when its engine does, but in space it keeps its speed until it has turned around and braked for just as long.](../images/ch01-no-brakes.svg)

In space nothing slows you down. Half a minute of thrust gives you a speed, and you keep it for an
hour, a day or a year, until you turn around and spend another half a minute on getting rid of it.
So a flight consists of short moments in which the engine runs, and of long quiet times in between.
Planning those moments is the art.

It has consequences that surprise everybody at first:

- If you want to catch up with a station ahead of you on the same orbit, you have to **brake**.
- If you point at the Moon and burn, you miss it.
- If you come home too steeply, the air destroys you, and if you come home too flat, you pass by.

All of this follows from a few rules, and none of it is programmed as a special case. Chapters 21 to
25 show how to use it.

## A place as large as it is

Everything in the simulator has its real size and its real distance, and the planets are where they
really are on the date that you choose.

![Distances in the solar system, on a scale where each step is a thousand times longer than the one before, and the time that a space station would need for them at its speed.](../images/ch01-distances.svg)

A ship in a low orbit needs less than a second for the length of a runway. For the way to the Moon
it needs days, and for the way to Mars most of a year. Nobody wants to wait that long, so time can
be made to run up to 100,000 times faster (Chapter 5).

## What will be in it

- The Sun, the planets and their large moons, with atmospheres where there are any, and real terrain
  on the Earth, the Moon and Mars.
- Ships: the Delta-glider, a comfortable spaceplane of the future on which most people learn; the
  Shuttle-A, a freighter; the small ShuttlePB; the Space Shuttle Atlantis; and stations to visit.
- Cockpits with head-up display, multifunction displays and switches that you operate with the
  mouse.
- Bases on the Earth, the Moon and Mars, with runways, landing pads and radio beacons.
- **Scenarios**: files that describe a situation. Those that come with Orbiter can be opened here.
- A recorder that plays back your flights.

Part VI describes the ships and the places in detail.

## What it is not

It is not a trainer for one real spacecraft with every switch in its place. The ships of Orbiter,
except for historical ones, are inventions with believable engines and generous tanks. The physics
around them is real.

It is not a game for several players, and it does not simulate the people on board. If you brake
with thirty times your weight, nobody complains.

It is not a construction kit. You fly ships; you do not build them from parts.

## Where it comes from

**Orbiter** was written by Martin Schweiger, a researcher at University College London, who wanted a
program about space that respected Newton. The first version appeared in late 2000, and it was free
from the start. Teachers used it in classrooms, and pilots all over the world built ships for it,
from Vostok to the Apollo missions. In July 2021 the source code was published under an open
license. The current version, Orbiter 2024, was released on the last day of that year.

Orbiter is made for Windows and written in C++. **Orbiter-rs** is a new program that does the same
things, written in the language Rust, which explains the two letters. It is developed on a Mac and
will also run on Linux and Windows. The physics follows the original so closely that the results of
both programs are compared with each other, digit by digit.

Orbiter-rs is an independent project. It is not made or endorsed by the people who make Orbiter. If
you use Windows and want to fly today, take the original. You find it, and a friendly crowd, at
these places:

| Where | What |
|---|---|
| `https://openorbiter.space` | the original Orbiter, for Windows |
| `https://www.orbiter-forum.com` | the community: questions, news, stories |
| `https://www.orbiterwiki.org` | explanations and tutorials |
| `https://orbiter-mods.com` | ships and bases made by users |

What you read in this manual about instruments, keys and maneuvers holds there too. Appendix F lists
the differences.

> [!IMPORTANT]
> Additional ships for Orbiter usually contain a program for Windows, a DLL. Orbiter-rs cannot use
> those, on any computer. Scenarios, simple ships and stations that consist only of text files,
> meshes and pictures are supposed to work.

## What you can do when

The program grows in five steps.

![The five milestones of the simulator, with what a pilot gets from each of them; the fourth one is reached.](../images/ch01-milestones.svg)

| Milestone | For you as a pilot | In this manual |
|---|---|---|
| M1 Ephemerides | little: the program learns where the planets are | |
| M2 Orrery | fly a camera through the solar system, at any date, at any speed of time | Chapters 5 and 6 |
| M3 First flight | fly in space with instruments and autopilots, dock, go to the Moon | Chapters 9 to 11, 13 to 15, 17 to 19, 22 to 24 |
| M4 Air and ground | take off, reach orbit, come back, land | Chapters 12, 16, 20, 21, 25 |
| M5 Version 1.0 | launchpad, cockpits with switches, recordings, sound, more ships, packages to download | Chapters 4, 7, 8 |

There are no dates. The note at the beginning of each chapter is the truth about it.

## What it costs

Nothing. The program is free and open; you may use it, pass it on and change it. This manual may be
shared and adapted as long as you name its source, share your version in the same way, and do not
sell it. Appendix G has the details, and the names of those who deserve the credit.
