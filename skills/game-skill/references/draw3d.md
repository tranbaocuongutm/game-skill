# Draw in 3D with code

Goal: a small 3D place an agent can build, light and check without a modelling program. Models from outside and budgets: [models3d](models3d.md).

![Blocks, shapes, colour, light, air, and the same place at night](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/draw3d.png)

![The finished place, turning](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/draw3d.gif)

```bash
godot --path examples/godot-3d-scene -- --stage=5 --shot=/tmp/a.png
```

3,006 triangles without the sea, no files from outside. Pictures need a window (`--headless` draws nothing) and an absolute path. `--night` changes only light. `shape.gd` makes the meshes, `main.gd` places and lights them.

## Five stages. Judge each before the next

1. **Blocks** at true size, from the game camera. Is the place readable? Move things now.
2. **Shapes** in one clay colour. Only outline and proportion count.
3. **Colour**, flat light, one palette. Still no shadow to hide behind.
4. **Light**: one warm key, cool fill from the sky, shadows on.
5. **Air**: haze, glowing windows, water, smoke. Small amounts.

## Four tools are enough

| Tool | Makes |
|---|---|
| `lathe(profile, sides)`: rings stacked from the bottom up | trunk, pot, tower, tier of a pine, rock, island |
| `box(size, color, bevel)` | walls, planks, roof rows, furniture |
| `ball(radius)`: a lathe with rough rings | leaves, stones, clouds |
| `tri`, `quad` | gables, grass, flags |

- **Cut the edges.** A 2 to 4 cm bevel, a bit lighter, catches light. Nothing real has a perfect edge.
- **Rough by seed**: each ring 5 to 15% off, faces 5% different in brightness. The name is the seed.
- One lathe looks like a cake. Build cliffs and large rocks from several that overlap.
- 6 to 9 sides look drawn, 32 look like plastic.
- Make parts overlap and stick out: roof beyond the wall, frame before the wall, sill before the frame. Their shadows are the detail.
- One mesh and one material per group, colour in the vertices: one draw call, no textures, no UV. Each shadow and each lamp draws it again, so count in the running game.
- For hundreds of the same thing: `MultiMesh`.

## Traps, all of them met here

| You see | Cause |
|---|---|
| You look **into** boxes | corners in the wrong order. Godot's front is **clockwise** seen from outside |
| Black or strangely lit faces | normal points inward: `(c - a).cross(b - a)` for clockwise corners |
| Pale, bleached colours in Forward+ only | vertex colours must be made linear there, and not in Compatibility: `OUTPUT_IS_SRGB ? c : to_linear(c)` in the shader. Measured: 7fb552 came out as bbdb9a |
| Brighter in one renderer than in the other | they add light differently: tune lamps in the one you ship |
| A lamp makes a flat white patch | the steps were applied to the falloff too: step the **angle**, then multiply by `ATTENUATION` |
| Smooth where it should be faceted | vertices are shared; give each triangle its own |
| Stripes of shadow on flat faces | raise `shadow_bias` or `shadow_normal_bias` a little |

## Light

- Key from the side and behind the camera's shoulder, 25 to 40° high. Straight from the camera flattens everything.
- Shadows are a **colour**: ambient light in blue or violet, 0.6 to 0.8.
- Steps instead of a smooth fade look drawn. Two soft steps keep the form, one hard step loses it. See `light()` in `toon.gdshader`.
- Thin light rim on edges facing away, 15%, to separate things.
- **Night**: turn it round. A weak cool key (moon), blue fill, and warm lamps small and near people; they decide where we look. Rim light turns blue.
- Haze in the colour of the horizon hides where the world ends.

## Camera

A long lens (25 to 35°) from further away looks like a model; 60 to 75° puts you inside. The horizon stays level; make a sea or plain round, the edge of a square one slants. The player never stands behind something for long: fade or cut what is in the way.

## Outlines

Cheap: a second pass, front faces hidden, pushed out along the normal. Works badly on faceted meshes, because the corners tear: use smooth normals for that pass. Often colour and shadow separate enough without it.

## 2D from 3D

Render the model from 5 to 8 sides with an orthographic camera and transparent background, pack as sprites. Good for vehicles and buildings in 2D games. Draw at 2x, then shrink.

## Done when

The clay stage is already recognisable, the turntable has no bad side, and one command makes the same picture again.
