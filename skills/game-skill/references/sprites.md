# Sprites

Goal: a character or thing that has every side, state and costume it needs, from one source.

![Skeleton, simple forms, finished character; five directions; six states of a plant; one body with four looks](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/sprites.png)

## Build a character

1. **Proportion** in heads. 2 to 3: cute and readable when small. 4 to 5: adventure. 7: realistic. Small on screen means big head and big hands.
2. **Joints** as dots: hip, chest, neck, shoulders, elbows, hands, knees, feet.
3. **Simple forms** around them: a bean for the body, a ball for the head, tubes for limbs.
4. **Outline test**: arms and tool must show in the silhouette. Move them away from the body.
5. **Look**: hair, clothes, one item that nobody else has. That item is how players recognise it.

## Directions

Bake five and mirror three: back, back-diagonal, side, front-diagonal, front. Side only for side-scrollers.

- Pose the body **in 3D** and turn it, then draw in 2D. One pose gives all directions, and nothing drifts between them. `kit/src/rig.rs` does this: `draw(pen, x, y, act, t, yaw, look)`.
- Sort the parts by depth **after** turning: the far arm goes behind the body, and in back views the face disappears by itself.
- Put eyes and cheeks on a ball and turn the ball.
- Mirrored characters swap hands. If the sword must stay in the right hand, bake all eight.
- Far limbs about 20% darker, otherwise the legs melt into one.

## States

Write the list first: each state the rules know has its own picture, and each neighbour pair looks different in **outline**, not only in colour. Example above: seed, sprout, young, bud, bloom, withered. Large changes get a moment between, see [motion](motion.md).

## Sheets

| Rule | Why |
|---|---|
| Name `who_action_side_frame`: `hero_walk_side_03` | code finds it by name |
| Anchor at the feet, the **same** point in all frames | otherwise the figure trembles |
| Trim borders, keep the offset, 2 px gap | small sheet, no bleeding |
| One wobble seed for all frames of a character | otherwise lines boil |
| Loop: do not store the first frame twice | otherwise it stutters |

One character, 13 actions, 5 sides: 700 frames in one 2048 x 2000 sheet, 22 MB with mipmaps. For many costumes do not bake each: bake parts, or draw layers (body, clothes, hair) with the same frames.

```bash
cd kit && cargo run --release -- actions /tmp/hero
```

## Frames per action

Idle 6 to 8, walk 8 to 12, run 6 to 8, strike 6 to 12. More frames do not repair a weak pose, see [action](action.md).

## Play in Godot

`AnimatedSprite2D` for few, a shader that picks the frame from `INSTANCE_CUSTOM` for crowds, see [render](render.md). Pick the direction from the velocity, and change it only past about 5 degrees beyond the border, or it flickers.

## Done when

All sides stand on one contact sheet and look like one person, playing any action does not shift the feet, and each state is recognisable in black.
