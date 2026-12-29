# Chapter 11 · Autopilots

> [!NOTE]
> **Status.** All seven work today. The buttons for them are planned for M5. Until then the box with
> your ship names the programs that are working.

The autopilots of Orbiter are modest. None of them flies you to the Moon. They do one thing
each: they hold the ship in a direction, or at a height, better than your fingers can. The
decisions stay with you.

They are what makes flying in space pleasant. While one of them points the nose, you can look at
the instruments and wait for the right moment.

## The seven

| Key | Name | What it does |
|---|---|---|
| `Numpad 5` | kill rotation | stops all turning, then switches itself off |
| `[` | prograde | nose in the direction of flight |
| `]` | retrograde | nose against the direction of flight |
| `;` | normal | nose at right angles to the orbit, on the side called normal |
| `'` | antinormal | nose at right angles to the orbit, on the other side |
| `L` | level horizon | wings and nose level with the horizon |
| `A` | hold altitude | holds the height with the hover engines |

A second press of the same key switches an autopilot off. In the original, buttons in the cockpit do the same and show which one is active.

Only one of the first six can be active, because a nose can point to one place only. If you choose another, the
first one ends. There is one exception: `Numpad 5` does not switch *level horizon* off. *Hold altitude* is
independent of all of them, and works well together with *level horizon*.

## The four directions of an orbit

![The four directions, seen from outside, and the keys that turn the nose to them.](../images/ch11-directions.svg)

- **Prograde** is the way you are going. Burning in this direction makes you faster and raises the
  *other* side of the orbit.
- **Retrograde** is the way you came from. Burning there makes you slower and lowers the other side.
- **Normal** and **antinormal** are at right angles to the plane of the orbit. Burning there tilts the
  orbit and hardly changes its size.

If you are not sure which side is normal: stand in the ship, look forward along the path with the planet under
your feet. Then normal is on your **left**. In an orbit that goes east, that is roughly north.

Almost every maneuver in Part V uses one of the four. When you learn what each does to the orbit, you have learned most of
what there is to learn about flying in space. Chapter 22 takes them one at a time.

*Prograde* relates to the body that pulls you most. Near the Earth it is your motion around the
Earth, and near the Moon your motion around the Moon. On the way from one to the other it changes at some point,
and the autopilot then turns the ship to the new direction.

## Why you leave them on

![Without an autopilot the nose keeps pointing to the same star; with prograde it follows the path.](../images/ch11-around-the-orbit.svg)

A ship at rest does not turn, not even with the planet below it. It points to the same star the whole time. If
your nose was in the direction of flight here, it points at the sky a quarter of a revolution later, and backward after
half. That surprises people who come from aircraft, whose nose follows the horizon.

The autopilot does not only turn the ship to prograde, it keeps it there, by a slow turn of four degrees per
minute in a low orbit. That is why you should switch it on again shortly before a burn, or leave it on. Remember
two things when you do:

- It needs a little fuel all the time.
- At high time warp it can only act once per picture. In the original it starts to swing. In orbiter-rs it stays calm, but it needs time to find its direction again. Switch it off for long waits, and on again when you are back at `10x` or less.

## How they turn

The four orbital autopilots turn the ship at no more than five degrees per second and use at most 40 percent
of the thrusters. A half turn takes about forty seconds. So **start early**. If you press `]` ten seconds
before a burn, the engines fire in the wrong direction. A minute is enough for a small ship, and a
heavy one, or one with a station attached, needs several.

They also choose which way is up. In prograde and retrograde the roof of the ship points along the normal, so you fly lying on
your side: with prograde the planet is at your left, with retrograde at your right. There is nothing wrong when
the Earth stands upright in your window. If you want to see it differently, switch the autopilot off and roll, but do it before
the burn and not during it.

## Kill rotation

`Numpad 5` finds the turning, fires against it, and goes out when the ship is at rest. Its uses:

- after every turn by hand,
- after undocking, because you keep whatever turning the station had,
- before time warp,
- whenever you have lost the overview.

In air it does not do much good. There the ship wants to turn with its path, and the autopilot fights the wings.

## Level horizon

![Level horizon levels the wings and the nose; the heading stays as it is.](../images/ch11-level.svg)

`L` rolls the ship until the horizon is level, and puts the nose on it. The direction on the compass stays as
it is. Use it near the ground of the Moon, for hovering, and in orbit when you want the planet to be
*down* again.

When the nose is level and the ship moves around the planet, the ship must turn slowly to stay level. This works the same way as with
prograde.

## Hold altitude

![Hold altitude keeps the distance to the planet's center, and does not see mountains.](../images/ch11-hold-altitude.svg)

`A` controls the hover engines so that the height stays what it was when you pressed the key. It is made for
flights over the surface of the Moon or Mars.

- It works with hover engines only. Ships without them do not have it.
- It holds the height above the **mean radius** of the planet, on Earth above sea level, and not above the ground. It
  does not see mountains. You must do that.
- If you are climbing or falling when you press it, it first brings you to rest, and then back to the
  height.
- The engines push along the ship's vertical. When the ship leans, part of their force goes sideways. Therefore use it with
  `L`. A slight lean on purpose, with `L` off, is how you travel: nose down to go forward, nose up to
  brake.
- It cannot do more than the engines can. A full Delta-glider is too heavy for its hover engines at sea level on
  Earth.

> [!TIP]
> Learn this on the Moon, with the scenario *Delta-glider: Brighton Beach*. Open the hover engines with `Numpad 0` until
> the ship rises, press `L` and then `A` at a height of a hundred meters or so. The ship hangs there, and you can try the translation mode (Chapter 9) in peace.

## Autopilot against pilot

The autopilots do not notice that you take the stick. If *prograde* is on and you press `Numpad 2`, the ship moves its nose up
a little, and as soon as you let go, the autopilot brings it back. You both spend fuel, and nobody
wins. **Switch the autopilot off first**, by pressing its own key once more.

The reverse is just as confusing. The autopilots use the thrusters even if you have switched the RCS to
`LIN` or to `OFF` for yourself. If the ship turns although you have switched off everything, look at the
autopilot buttons.

## What is not here

Orbiter has no autopilot that computes maneuvers, matches planes, docks, or lands. Its instruments tell you when to
burn and for how long, and you do it. Some ships bring their own: the Atlantis has one for the launch. In the original, scripts
and plugins add more, and orbiter-rs plans both for milestone M5.

If you want to know how an autopilot finds the way to a direction without swinging past it, Volume 2, Chapter 8 builds
them all.

## In short

- `Numpad 5` stops, `[` forward, `]` backward, `;` and `'` across, `L` level, `A` height.
- Press them a minute before you need them.
- Off before you take over, and off before high time warp.
- `A` does not see mountains.
