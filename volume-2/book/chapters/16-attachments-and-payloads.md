# Chapter 16 · Attachments and Payloads

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 14 and 15. *Orbiter:* `Src/Orbiter/Vessel.cpp` (`AttachChild`,
> `DetachChild`), `Src/Vessel/Atlantis` (the robot arm). *Programs:* `ch16_payload`.

The Hubble telescope lies in the payload bay of Atlantis. An arm fifteen meters long takes
hold of it, lifts it out, and lets go. None of this is docking. The telescope does not fly while it
is held, it has no thrusters that could fight the arm, and it goes wherever the arm goes. The
original has a second, simpler kind of connection for this: a parent and its child.

**In this chapter you will learn:**

- how an attachment differs from a docking port
- how to compute where the child is
- what the child gets along when it is released
- why a satellite that is pushed out gently may come back
- how a robot arm is only an animation with a hook at its end

## Parent and child

![A satellite on an attachment point. The parent's point and two directions determine its place and attitude.](../images/ch16-frames.svg)

An attachment point has the same three vectors as a docking port. The matrix $R_c$ from the
child's frame to the parent's turns the child's directions into the parent's, one of them
reversed, and the place follows:

$$
\mathbf{r}_c = \mathbf{a}_p - R_c\thinspace \mathbf{a}_c,
$$

with the attachment points $\mathbf{a}_p$ and $\mathbf{a}_c$ in the frames of their ships. A
point can also be *loose*. Then the child keeps the attitude in which it was caught, as at the end of a
robot arm.

| | Docked | Attached |
|---|---|---|
| connection | equal partners | parent and child |
| motion | one rigid body, all forces count | the child follows, its forces are ignored |
| mass and inertia | added | not added |
| started by | coming close | a command of the parent's module |

The third line surprises most people. The simulator does not make the parent heavier when it
takes a load. The module must do it: that of Atlantis adds the empty mass of the child to its own
when the arm takes hold, and subtracts it again at the end.

## Letting go

![A child is released from a ship that turns. Outside it flies along a straight line, and from the ship it seems to curve away.](../images/ch16-release.svg)

At the moment of release the child gets the velocity of the point where it was, and a push along
the direction of the attachment. In the convention of the original,

$$
\mathbf{v}_\text{child} = \mathbf{v}_\text{ship} + R\left(\mathbf{r}_c\times\mathbf{w}\right) + v_\text{push}\thinspace \mathbf{d}.
$$

So one stops the turn first. Atlantis uses a push of 0.1 meters per second. And the direction
matters: from Chapter 13 we know that something pushed away from the Earth, or toward it, goes
around a small ellipse and returns after one revolution. After a release in such a direction the
ship itself must leave.

## The arm

The arm of Atlantis is an animation with joints for shoulder, elbow and wrist. The attachment
point sits at the end of the animated chain and is moved along with it in each step. Moving the
arm moves the child, with its mass, without any reaction on the ship. That is a simplification,
and it makes the arm usable.

## In Orbiter

`AttachChild` and `DetachChild` do the work. The child stores a pointer to its parent, and the
parent moves its children after its own step, recursively. In a scenario the child has a line
`ATTACHED 0:0,STS-101` with the two indices and the name of the parent. Every point also has a
short text as a mark, by which a module finds out whether it fits. Atlantis uses `X` for its
payload bay and `G` for the arm.

## At work

`ch16_payload` releases a satellite from a slowly turning ship in four directions and prints
after one revolution where it is.

## Open questions

- Should mass and inertia be added by the simulator? It would be right for new ships and
  wrong for the old modules that already do it themselves.
- Bevy's `ChildOf` moves children too, but in `f32` and in the frame of the picture. The
  simulation needs its own relation.
