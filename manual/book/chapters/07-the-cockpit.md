# Chapter 7 · The Cockpit

> [!NOTE]
> **Different from the original.** In the glass cockpit, a box with words does the work of the bars
> and buttons for the state of the ship and the autopilots. The drawings show the original's layout,
> which the port follows otherwise.

The cockpit is where you spend the flight. Its instruments tell you what your eyes cannot: how high,
how fast, in which direction, and what will become of it. This chapter is about finding your way in
it. Chapters 13 to 20 explain the instruments one by one.

## Three cockpits, one key

![The three cockpits and the key that changes between them.](../images/ch07-three-cockpits.svg)

`F8` goes from one to the next:

- **The glass cockpit** has no walls. Head-up display, two screens and a few bars float in front of
  the view. It looks the same in every ship, and every ship has it. Learn this one first.
- **The 2D panel** is a flat picture with all the switches and gauges of the ship. It is quick to
  read and hides a part of the view.
- **The virtual cockpit** is a room. You can turn your head, lean to the window and operate levers.
  It is the most beautiful one, and you need a little practice to hit a button while the ship turns.

Not every ship has all three. The Delta-glider and the Shuttle-A do. Atlantis has no 2D panel, and
its virtual cockpit has three places. All three show the same ship, so you can change at any time,
also in the middle of a landing.

You operate everything with the **left** mouse button. Buttons and switches want a click, and levers
are dragged. The **right** button turns your head, and the left one does it, too, where nothing is
under it.

## The glass cockpit

![A drawing of the glass cockpit, with the proportions of the original on a screen of 1280 by 800 pixels.](../images/ch07-glass.svg)

And this is what it looks like here:

![A screenshot of the glass cockpit in a low orbit: the head-up display shows the way ahead, the left screen the plan for a meeting with the station, and the right one how to turn the orbit into its plane.](../images/screens/ch07-cockpit.png)

The box above the right screen does the work of the bars and buttons: height and speed, the lowest
and the highest point of the orbit, the thrust of the main engines, the fuel, what the small
thrusters do, and which autopilots are working. Outside, you find it in the lower right corner.

**In the middle: the head-up display**, HUD. Its lines and numbers lie over the outside world,
because they belong to directions: the horizon, the way in which you fly, the way to the target.
Chapter 13 explains it.

**On the left and right: two multifunction displays**, MFDs, square screens with buttons. Each can
show any of a dozen pages, an orbit, a map, a docking port. `Shift` with a letter operates them, the
left `Shift` for the left screen and the right one for the right. Chapter 14 explains the buttons.

The drawing has two more parts. They are the original's, and you will not find them on your screen.

**Above on the left: the state of the ship.** From top to bottom:

1. **Fuel** of the main tank, as a bar and in kilograms.
2. **Main and retro engines.** The bar shows how far they are open, green for forward and in another
   color for retro thrust, with the thrust next to it.
3. **Hover engines**, the same way.
4. **Three buttons** for the small thrusters: rotation, translation, or off. The active one is lit.
5. **Trim**, the balance of the ship in air (Chapter 12).

**Below in the middle: seven buttons for autopilots.** A lit button is a working autopilot, and a
click switches it. From left to right they stop the rotation, level the ship with the horizon, point
it forward along the orbit, backward, to the two sides of the orbit's plane, and hold the altitude.
Here you find the seven in the window *Controls*, `Ctrl`+`Space`. Chapter 11 is about them.

## Panels

A panel is often larger than your screen, and a ship can have several.

![Two panels of a ship: the arrow keys move the visible part, and Ctrl with an arrow key goes to the next panel.](../images/ch07-panels.svg)

- **The arrow keys** move your view over the panel. `↑` shows more of the world outside, and `↓`
  shows the rest of the gauges.
- **`Ctrl` with an arrow key** goes to the neighboring panel in that direction, if there is one. The
  Delta-glider has its main panel and one above your head: `Ctrl`+`↑` goes up, and `Ctrl`+`↓` comes
  back.
- **`Ctrl` and the wheel** make the panel larger or smaller.

What the switches do depends on the ship. Many of them have a key as well. Those of the Delta-glider
and of the Shuttle-A are in Appendix A, and Chapter 26 describes the ships.

## The virtual cockpit

You sit in the ship's seat with your eyes where the pilot's are.

![A screenshot of the virtual cockpit of a Delta-glider on the runway. The green marks on the glass lie on the horizon behind it.](../images/screens/ch07-virtual.png)

![The seats of the Delta-glider seen from above, and the keys for looking, leaning and changing the seat.](../images/ch07-lean.svg)

**Looking:** the mouse, or `Alt` with the arrow keys. `Home` looks ahead. `Z` and `X` make the view
narrower and wider. A narrow view is good for small switches.

**Leaning:** `Ctrl`+`Alt` with `↑`, `←` or `→` moves your head forward or to a side, and it stays
there. In the Delta-glider, leaning to the side brings you to the window. `Ctrl`+`Alt`+`↓` sits you
upright.

**Changing the seat:** `Ctrl` with an arrow key. The Delta-glider has four passengers behind the
pilot, and their windows are good. The ship flies on while you are away from the controls, and keys
still work.

**Light:** at night, the panel above your head has two knobs and two switches for it. *Instr* lets
the labels of the switches shine. *Flood* is a lamp, white or red. Red light is weaker, and you
still see the stars.

The HUD hangs in front of the pilot's seat, projected on glass. When you look to the side, it is not
there. If you miss it, press `Home`. Its marks stay on the horizon, wherever you move your head, but
if you lean too far to the side, they leave the glass.

## Which cockpit for what

| Situation | A good choice |
|---|---|
| Learning the instruments | glass |
| Long burns, planning, rendezvous | glass or panel |
| Take-off and landing | panel with the arrow keys pressed until the runway is visible, or virtual |
| Docking | glass, or the outside camera on *target from* |
| Showing it to friends | virtual |

> [!TIP]
> The keys work in every cockpit and also in outside views. Many pilots land from outside, a little
> behind and above the ship, with `F2` on *target-relative*. The HUD and the screens are missing
> there, but the box in the lower right corner has the most important numbers.

## When something is missing

- **The head-up display is gone.** `Ctrl`+`H` switches it on and off. `Alt`+`H` changes its color,
  which helps in front of a bright planet.
- **A screen is black.** `Shift`+`Esc` switches an MFD on and off, or press its button `PWR`.
- **The instruments are half outside the picture.** In a panel, use the arrow keys. In the virtual
  cockpit, press `Home`.
- **No instruments at all.** You are outside. Press `F1`.
