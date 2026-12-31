# Draw actions

Goal: one frozen frame says what is happening. Timing and flow: [animate](animate.md). What flies off the blade: [effects](effects.md).

![Key poses of run, jump, chop and throw. The telling pose is lit, with its line of action](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/actions.png)

## The telling pose first

1. **Say it with a verb and a weight**: "chops, heavy axe, tired".
2. **Line of action**: one curve from the back foot through the body to the head, and further into the tool. Bent back before the action, bent forward after it.
3. **Hips and shoulders turn against each other**, and tilt against each other.
4. **Weight**: the body's centre is above the feet when standing, outside them when moving. A figure that is balanced in the middle of a run looks frozen.
5. **Silhouette**: fill it black. Is the tool visible, are both arms? Turn the camera or the body until they are.
6. **Exaggerate by a third.** Small characters need more.

## Then four around it

| Pose | Job | Common mistake |
|---|---|---|
| **Ready** | where it starts and ends | stiff, symmetrical |
| **Wind-up** | opposite direction, gathers force | too small |
| **Contact** | the telling pose; the result happens **now** | shown too late |
| **Follow-through** | force runs out; hair and cloth arrive late | cut off at contact |

Then back to ready. Tests for each: reads alone, differs clearly from its neighbours.

## Recipes

| Action | What must be seen |
|---|---|
| Walk | contact with straight front leg, down, passing leg, up. Arms opposite to legs. Body lowest just after contact |
| Run | leans, both feet off the ground once per step, elbows at 90°, back foot kicks up |
| Jump | crouch, stretched take-off, tucked top, legs reach down, crouch on landing |
| Chop, strike | weight back and tool behind the head, hips lead, then arms, then tool. Weight ends on the front foot |
| Punch | guard up, shoulder goes back, hips turn, fist arrives with a straight arm, other hand stays at the chin |
| Cast | sinks, both hands gather at the hip, then push out from the back foot and hold |
| Throw | step, chest turned away, elbow before hand, release **in front of** the face, body falls into the step |
| Lift | looks at it, bends the **knees**, hands close, strains, then leans back against the load |
| Carry | leans back, short steps, no arm swing |
| Hurt | head and hips fly in opposite ways, one step catches the fall |
| Give, take | eyes first, hand, both hold it for a moment, one lets go |
| Sweep, row, dig | the tip leads, both hands stay on the shaft, weight moves from back foot to front, lift on the way back |
| Sit | looks back, hips go behind the feet, body leans forward, then settles |

The object matters as much: in the hand from contact, at the moment of release at the same place and speed as the hand.

## As data

```rust
vec![(0., ready, Smooth), (0.36, up, Smooth), (0.46, up, In), (0.58, hit, Out), (0.72, stuck, Smooth), (1., ready, Smooth)]
```

A pose is about 20 numbers: hip, lean, twist, head, feet, hands, tool. Elbows and knees are solved. `Smooth` stops at a key; to pass through at speed arrive with `In`, leave with `Out`. A loop ends on its first pose.

To add an action in `kit/src/rig.rs`: name in `Act` and `ALL`, one line in `row` (seconds, frames, loop, stride), its poses in `keys`, what it holds in `item`. About 10 lines, and it exists for all sides and costumes. A **new tool** costs about 30 more: an `Item` and its drawing. For two hands on one shaft give the position of the tip and solve the hands, as `on_broom` does; then the tool never bends or slips.

## Done when

`game-kit look in.png out.png` shows it in black and at 64 px. A stranger names each action from the lit pose alone, in black, at the size of the game.
