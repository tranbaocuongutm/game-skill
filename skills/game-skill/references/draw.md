# 3 Draw

Goal: finished art that can be rebuilt by one command. How to make it good: [draw2d](draw2d.md), [sprites](sprites.md), [scenes](scenes.md), [draw3d](draw3d.md).

## Draw in code when you can

A drawing function costs an agent a few hundred tokens, never drifts in style, recolours for free and renders at any size. Use `tiny-skia` in Rust: pure CPU, same pixels on each run. See `kit/src/pen.rs` (pen) and `kit/src/demo.rs` (assets).

| Need | Use |
|---|---|
| Flat, cartoon, icons, UI, props | code, baked to PNG |
| Thousands of outfit or colour combinations | code: bake parts, combine at run time |
| Painterly or photo textures | a painter, licensed packs, or a generator you may legally use |
| 3D props | Blender script or CSG to glTF; the same look table applies |

Bake ahead of time. Drawing vectors every frame costs CPU and gives worse edges.

## Order for each asset

1. **Silhouette** in one colour. Must be recognisable at 48 px.
2. **Big planes**: 3 to 5 flat colours from the palette.
3. **One shadow side**, always the same side.
4. **Line**, thicker outside than inside.
5. **Two or three details** where the eye should land. Stop.

## What makes it look good

- Shadows shift hue toward blue or purple, lights toward yellow. Grey shadows look dirty.
- Seed the hand wobble from the **asset name**, so an asset looks the same in every build while no two are identical.
- Overlap parts instead of lining them up. Avoid equal sizes and equal gaps: small, medium, large.
- Break symmetry in anything alive.
- A contact shadow under everything that stands on the ground. Without it things float.
- Draw at 2x the size shown, with mipmaps when it will be scaled below about 0.7.

## Characters

- Build from parts: head, body, upper and lower arm, thigh, shin. Around 14 pieces cover all poses. Joints overlap by about half the limb width.
- Store the **anchor at the feet**. Depth sorting and placement then need no special cases.
- Faces, hair, clothes and held items are separate layers with fixed draw order.
- Side view alone looks stiff. Add three-quarter and back views for anything that walks toward or away.

## Every state has a picture

List states before drawing: seed, small, grown, ripe, withered; empty, building, done, damaged, ruined; full, half, out. A state without its own picture is a bug the player will report as "nothing happened".

## Done when

One command rebuilds all art, a second run gives identical bytes, and the contact sheet reads as one hand.
