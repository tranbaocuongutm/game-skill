# Bring it to life

Goal: things move as if they had weight and will. What may appear and vanish: [motion](motion.md). Poses: [action](action.md).

![Walk, run, jump, chop, throw, lift, carry, hurt, sweep, all from key poses](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/actions.gif)

## Spacing is weight

![The same trip four times: constant, eased, with wind-up and overshoot, and with squash and stretch. Dots mark equal times](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/spacing.gif)

Dots close together are slow, far apart are fast. All four take the same time.

| Curve | Use |
|---|---|
| Constant | machines, conveyor belts, scrolling. Nothing alive |
| Slow, fast, slow | calm moves from rest to rest, camera |
| Fast then slow | arriving, menus opening, thrown dust |
| Slow then fast | falling, the strike itself |
| Back, then past, then settle | alive, cartoon, buttons |

## Timing

| Thing | Time |
|---|---|
| Answer to a press | begins within 1 to 2 frames |
| Wind-up of the player | 60 to 120 ms. Longer feels slow in the hand |
| Wind-up of an enemy | 300 to 800 ms. The player must be able to read it |
| Strike | 1 to 3 frames |
| Recovery | 150 to 400 ms, longer for heavy things |
| Walk, one cycle | 0.8 to 1.1 s |
| Run, one cycle | 0.5 to 0.65 s |
| Menu | 120 to 250 ms |

Heavy: long wind-up, long recovery. Light: short everything. Only the times change, not the poses.

## What sells it

- **Order.** Eyes, head, hips, shoulders, arm, hand, tool. Everything at once is a robot. 30 to 60 ms between.
- **Arcs.** Hands and heads travel on curves. Draw the path to check it.
- **Late parts.** Hair, scarf, bag: place them where their root was 50 to 150 ms ago, limit their length. No physics needed.
- **Squash and stretch** along the direction of travel, same volume. Stiff things (metal, wood) do not; they shake.
- **Hold.** A pose needs 80 ms or more to be seen. Freeze two or three frames at contact.
- **Never still.** Breath, blink every 2 to 6 s, shift of weight. Small and slow.

## Feet

While a foot is down, it moves back exactly as fast as the ground. Drive the cycle by **distance**: `t = travelled / stride`. The stride of walking and running is a number in the data (`Act::stride`), and a test checks that feet never slide.

## Joining actions

- Blend over 80 to 150 ms from the *current* pose, not from the start of the old clip.
- Actions that follow one another share a pose: lifting ends where carrying begins.
- Let the player break off recovery, not the strike.
- Between walk and run keep the phase, so the same foot stays in front.

## Stage it

One thing at a time. Before the important action everything else becomes calm. The camera arrives first. If two things matter, let the second wait 200 ms.

## Things without a body

A door overshoots and settles. A sign swings and dies away: `angle * exp(-3t) * cos(9t)`. Leaves use two sines of different speed. Fire is three shapes, each with its own beat. Water: see `examples/godot-3d-scene/water.gdshader`.

## In Godot

`Tween` for interface and single things, `AnimationPlayer` for authored scenes with sound and calls, `AnimationTree` for blending 3D characters, a shader for hundreds. Never two of them on one property.

## Check

Capture frames at fixed steps onto one sheet: read the outline, draw the arc of one hand, look for equal gaps. Then watch at quarter speed, and at last at full speed on the device.

## Done when

With sound off a viewer says how heavy it is and what the figure feels, and no loop shows where it begins.
