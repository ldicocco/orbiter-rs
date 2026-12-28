# Chapter 22 · Looking Around

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 2 and 20. *Orbiter:* `Src/Orbiter/Camera.cpp`, `Camera.h`.
> *Programs:* `ch22_camera`.

Where is the camera in a solar system? Next to a ship, usually, but *next to* means different
things. It may keep its place relative to the ship and roll with it. It may stay fixed among the
stars while the ship turns. It may stand on the ground like a spectator, or sit on the ship and
look at the Moon. Orbiter has a mode for each, and every one has its use.

**In this chapter you will learn:**

- the two basic views of the original: from the cockpit and from outside
- the tracking modes, as choices of a reference frame
- how to turn a camera smoothly without gimbal lock
- how to zoom, and why the field of view is not a distance
- how to write input so that a mouse, a trackpad and a keyboard all work

## Angles and a distance

![An external camera has two angles and a distance around its target.](../images/ch22-camera.svg)

The camera's place is `target + R * offset`, where $R$ is the frame it is tied to. All tracking
modes are the same code with a different $R$:

| Mode | Tied to |
|---|---|
| Target relative | the ship: it seems to stand still |
| Absolute direction | the ship's place, the stars' directions |
| Global frame | the stars |
| Target to object, target from object | the line between two bodies |
| Ground | a place on a planet |

## Eye and head

In the cockpit the camera is in the frame of the ship, at an *eye point* given by the ship's
class, and it can turn and lean.

## Field of view

A telescope and a step forward both make things larger, but they differ: zooming keeps the
perspective. Orbiter limits the field of view to a sensible range (check the numbers in
`Camera::SetAperture`).

## In Rust

An `enum TrackMode` holds what each mode needs, and one system computes the `Eye` and the
rotation from it. Input goes through *actions* (`CameraRotateLeft`), never through keys, because
keys can be changed (Volume 2, Chapter 5).

## Smooth

When the target changes, the original lets the camera glide for a second or so. We interpolate the
place in the frame of the *new* target and the rotation with `slerp`.

## At work

`ch22_camera` prints the camera's place in all modes for one moment, as a table.

## Open questions

- Trackpads: two fingers to turn, pinch to approach? The manual must describe one way.
