# 5 Render: fast, then beautiful

## Budget first

60 fps is 16.6 ms; plan for 12 on the weakest device. Find out **who** is late before changing anything:

- Halve the resolution. Much faster: pixels are the problem (fill, overdraw, shaders).
- Hide half the objects. Much faster: draw calls or scripts are.
- Neither: simulation, physics or loading.

## 2D: what 10,000 moving sprites cost

Measured with `examples/godot-one-draw`: Godot 4.8, Compatibility, Apple M-series laptop under other load, 960x540, vsync off, median of 3. Compare the rows; do not quote the values for your device.

| Way | Draw calls | Frame | Script |
|---|---|---|---|
| `Sprite2D`, a texture each | 8,773 | 26.4 ms | 3.4 ms |
| `Sprite2D`, shared atlas | 1 | 7.9 ms | 3.4 ms |
| `MultiMesh` filled by **GDScript** | 1 | 10.7 ms | 6.1 ms |
| `MultiMesh` filled by **Rust** | 1 | 4.4 ms | 0.2 ms |
| `MultiMesh` filled once, moved in the shader | 1 | 4.2 ms | 0.0 ms |

What follows:

1. **Share an atlas first.** It is most of the win, and Godot batches plain `Sprite2D` by itself.
2. A MultiMesh filled from GDScript is **slower** than nodes. Use it only with Rust or a shader.
3. Below about 1,000 sprites use nodes and stop.
4. Swaying grass, water, crowds, bobbing: put the motion in the vertex shader.

A batch breaks when the texture, material, blend mode or clip changes **between neighbours in draw order**. So: one atlas, one shared material, variation through `modulate` or instance data, not a new material per object.

## 3D

| Cost | Remedy |
|---|---|
| Many equal meshes | `MultiMesh`, one per area so culling still works |
| Many different meshes | merge static ones per area, share materials, automatic LOD on import |
| Hidden rooms | occlusion culling; `visibility_range_*` for small props |
| Shadows | one directional light, short distance, few casters |
| Static light | bake a `LightmapGI`; realtime GI is for desktop |
| Too many pixels | `scaling_3d` 0.7 to 0.8 with FSR on Forward+ |
| VRAM | VRAM compression, then mip streaming, see [godot-48](godot-48.md) |

## Shaders

- Transparent layers over the whole screen are the usual phone killer. Count them: aim for 3 or fewer.
- Work in the vertex stage when the result is smooth. Avoid `discard` on phones.
- Reading the screen (`hint_screen_texture`) forces a copy. Do it once per frame.
- Compile before play: show each effect once behind the loading screen, or the first explosion stutters.

## Beautiful, for little

In order of value for cost:

1. **Values and palette.** Free. Fix these before any effect.
2. **Contact shadows**: a soft dark ellipse per object, in the atlas.
3. **One colour for the time of day**: multiply the world by it, not the UI.
4. **Light pools**: a small light texture sampled in the sprite shader, instead of real 2D lights.
5. **Depth haze**: far layers move toward the sky colour.
6. **Small life**: leaves, dust, birds, one moving thing in every part of the screen.
7. **Bloom, grain, vignette**: last, and hardly noticeable.

In 3D: tonemap with AgX or ACES, one warm key light against a cool sky, fog in the sky's colour, and roughness that varies. Uniform roughness is what looks like plastic.

## Settings that bite

- Frame-rate independent smoothing: `x = lerp(x, goal, 1.0 - exp(-k * delta))`, never `lerp(x, goal, 0.1)`.
- Phones: cap at 60, offer 30, and drop to it when nothing moves. Heat halves the speed after ten minutes.
- `MultiMesh` in 2D: set a huge custom rect once, or it vanishes when its origin leaves the screen.

## Done when

Frame time and draw calls are written down for the busiest scene on the weakest device, before and after.
