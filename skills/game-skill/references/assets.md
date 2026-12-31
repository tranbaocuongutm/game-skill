# 4 Sort

Goal: each asset has a name, a home and a moment when it loads.

## Name

`kind_subject_variant_state`, lowercase: `tree_oak_2`, `crate_wood_broken`, `ui_button_pressed`. The code builds names from data, so a missing one must fail loudly at build time, not show nothing at run time.

## Classes

| Class | Atlas | Filter, mipmaps | Compression |
|---|---|---|---|
| Characters, props, effects | one per scene | linear + mipmaps when scaled down | lossless or lossy WebP |
| Pixel art | separate | nearest, no mipmaps, whole scales | lossless |
| UI, icons | own atlas | linear, no mipmaps | lossless |
| Backgrounds, large and opaque | none | linear | lossy |
| 3D albedo | none | mipmaps, anisotropic | VRAM compressed |
| 3D normal | none | mipmaps, marked as normal map | VRAM compressed |
| Masks: roughness, metal, AO | channel packed | mipmaps, **not** sRGB | VRAM compressed |

PNG size on disk says nothing about memory: an uncompressed texture takes width x height x 4 bytes, plus a third for mipmaps. A 4096 atlas is 64 MB, or 85 MB with mipmaps.

## Atlas rules

- Sprites drawn **interleaved by depth** must share an atlas. That is what makes them one draw call; see [render](render.md).
- Keep to 4096x4096 for phones. Split by **scene**, not by type.
- Trim empty borders and store the anchor. Leave a 2 px gap, more when small mip levels are used.
- Deduplicate identical images; many body parts are.
- Place sprites on even pixels if their rectangles travel in MultiMesh custom data. Half floats hold each integer only up to 2048 and each even one up to 4096. The symptom is a one-pixel shimmer on the far side of the atlas.
- Straight-alpha PNGs need their transparent pixels tinted, or a dark rim appears. Godot's importer does this (`process/fix_alpha_border`); at run time call `Image.fix_alpha_edges()`.

## Load groups

1. **Boot**: code, font, first screen, click sound. As small as possible.
2. **Scene**: loaded behind a transition.
3. **Late**: rare or large. The game must behave when it has not arrived yet.

Start the next group while the player is busy. Never load on the frame that needs it.

## Rights

Keep `CREDITS.md`: file, author, source, licence. No licence means do not ship it. Fonts and sounds count too.

## Done when

No file is unused, no name is missing, every texture has a class, and memory per scene is written down.
