# Before You Fly

A spacecraft without its engine does not stop. It does not slow down, it does not turn where its
nose points, and it does not fall out of the sky. It keeps moving, and after an hour and a half it
is back where it was. People need a while to believe that with their hands. A simulator is a good
place to learn it, because there you can be wrong as often as you like.

This is the manual of **orbiter-rs**, a space flight simulator in the tradition of Orbiter, which
Martin Schweiger wrote at University College London and released in 2000. You will sit in a ship,
start its engines, reach an orbit, meet a space station, fly to the Moon and land on a runway.
Nothing is scripted. The ship obeys gravity, its engines and the air, and nothing else.

> [!NOTE]
> **Status.** The simulator is still being built, and this manual is a little ahead of it. It
> describes the program as it will be. Every chapter begins with a note like this one that says what
> works today. Right now you can take off, fly in space and in air with two ships, visit the space
> stations and the Moon, and land. You start from the terminal with one of Orbiter's scenarios. The
> launchpad, the dialogs, saving and the other ships are still missing.

You may ask what a manual for an unfinished program is good for. It tells you what is coming and
lets you prepare. Everything in it follows Orbiter, down to the keys, so whatever you learn here
works in Orbiter too, and the other way round. And it holds us to a promise: when a chapter's note
says that something works, it works as written.

## Who this manual is for

For anybody who wants to fly. You need no mathematics and no programming, and you need not have
flown anything before. Where a maneuver depends on physics, the manual explains it in a sentence or
two, and that is enough to do it.

If you want to know more, there are four other books. *Falling Around the World* builds this
simulator step by step and derives everything that happens in it. This manual refers to its volumes
now and then: "Volume 2, Chapter 5" is a place where you find the reason, never something that you
must read first.

## How it is arranged

![The six parts of this manual build on each other; the green ones are for looking things up.](../images/ch00-parts.svg)

**Part I** brings the program to your screen. **Part II** is about everything around the flying:
choosing a situation, controlling time, moving the camera, finding your way in the cockpit. **Part
III** is about the ship: engines, thrusters, keys, autopilots, wings. **Part IV** explains each
instrument, screen by screen. **Part V** puts it all together in five missions, from a runway in
Florida to the Moon and back. **Part VI** describes the ships and the places.

If you are impatient, read Chapters 3, 9 and 11, then start with Chapter 21, and look up the rest
when you need it.

The appendices are made for a second screen, or for the printer:

- Appendix A has all keys, with two keyboards to print.
- Appendix B explains scenario files, so that you can make your own situations.
- Appendix C lists the settings.
- Appendix D helps when something goes wrong, on the computer or in the air.
- Appendix E explains words, Appendix F is for pilots of the original Orbiter, and Appendix G names
  the people and sources behind all this.

## How keys are written

A key looks like this: `F1`. Keys that you hold down together are joined: `Ctrl`+`P` means that you
hold `Ctrl` and press `P`. When two keys follow each other, the text says so.

Much of the flying happens on the **numeric keypad**, the block of digits at the right end of a
large keyboard. Its keys are called `Numpad 5` or `Numpad +`, and in the figures `Num 5` and
`Num +`, because there is less room. They are not the same as the digits above the letters. If your
keyboard has no such block, read Chapter 10: there is a plan for you.

On a Mac, `Alt` is the key with the word *option*, and `Ctrl` is *control*, not *command*. Function
keys may need `Fn`. Appendix A has the details.

Letters are named after an American keyboard and stand for the **place** of the key. Where an
American keyboard has a semicolon, a German one has an Ö. The simulator reacts to the place.

## How numbers are written

Instruments have little room, so they shorten numbers with a letter:

| Letter | Means | Example |
|---|---|---|
| `k` | thousand | `Alt 285.4k` is 285,400 meters, or 285.4 kilometers |
| `M` | million | `Rad 6.656M` is 6,656 kilometers |
| `G` | billion | `149.6G` is the distance to the Sun in meters |
| `m` | thousandth | `12.0m` is 0.012 |

This also happens to seconds, which looks strange at first: `T 5.55k` is 5,550 seconds, or 92
minutes and a half.

Distances are in meters, speeds in meters per second, masses in kilograms, forces in newtons. Angles
are in degrees. Between planets the instruments use the **astronomical unit**, `AU`, the mean
distance between the Earth and the Sun. If you think in kilometers per hour, multiply meters per
second by 3.6. If you think in knots, double them, which is almost right.

Now go and look at the planets.
