# Choose a game art style

Goal: one style, chosen for this game and this team, written down as numbers before anything is drawn.

![Eighteen game screens, each in another style, numbered](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/styles/all.jpg)

A style is not a filter over a finished picture. It is **camera + resolution + palette + line + light + interface**, decided together.

## Choose

| Style | Gives | Costs | Engine settings that make it |
|---|---|---|---|
| 1 Pixel platformer | clear jumps, small team | every frame by hand or by code | 320x180, integer scale, nearest |
| 2 Top-down pixel RPG | large worlds from few tiles | many tiles and edges | tiles 16 px, y-sort, characters 16x16 to 16x24 |
| 3 Old handheld | charm, tiny files | colour cannot carry meaning | 160x144, 4 shades, 8 px grid |
| 4 Isometric | cities, tactics, overview | sorting, hidden places | 2:1 tiles, sort by x + y, no perspective |
| 5 Cosy outlined 2D | warmth, people | drawing and animation | one line width, one light side, atlas |
| 6 Glossy puzzle | pleasure in every touch | effects and polish | form **and** colour differ per piece, highlight, shadow |
| 7 Silhouette | mood with little detail | reading the danger | 4 to 6 fog layers, black front layer |
| 8 Neon vector | speed, hundreds of enemies | little character | black ground, additive lines, glow |
| 9 Versus fighter | strong poses | animation above all | large figures, side view, low horizon |
| 10 Text tiles | depth of rules | art sells it less | one font, 3 colours, colour = meaning |
| 11 Road by lines | speed, nostalgia | only roads | one strip per screen row, scaled sprites |
| 12 Early 3D maze | fast corridors | flat levels | one ray per column, sprites face the camera |
| 13 Voxel | players build | geometry | only faces that touch air, chunks of 16 |
| 14 Low-res 3D | fear, dream | comfort on long play | a third of the resolution, corners snap, dither, near fog |
| 15 Pixel people, 3D world | depth with sprite charm | two pipelines | nearest sprites, blur before and behind, warm lamps, cold night |
| 16 Cel shading | looks good for many years | outlines, clean forms | two tones, hard edge, dark back-face shell |
| 17 Realistic | immersion | the most money, ages fastest | PBR, reflections, few lamps, fog, tone mapping |
| 18 Toy 3D | friendly for all ages | roundness everywhere | big bevels, low roughness, saturated, rim light |

Ask in this order, and stop at the first "no":

1. Does the player see what they must decide on, at real size? Camera first.
2. Can this team make **all** of it? Make one enemy with all its states, time it, multiply.
3. Does it hold on the weakest target? See [render](render.md).
4. Next to ten games of the genre, is it recognised at a glance?

Mixing is allowed on purpose (15), never by accident: a smooth icon in a pixel game is the most common mistake.

## Write it down

One page, `style.md`, in the project:

| | Example: 1 |
|---|---|
| Camera | side, no zoom |
| Canvas | 320x180, x3 to x12 |
| Tile, hero | 16 px, 12x16 px |
| Palette | 24 colours, named by job: ground, danger, reward |
| Line | dark edge on what moves, none on background |
| Light | from upper left, 3 tones |
| Motion | 12 fps, hold poses |
| Interface | same font and pixel size as the world |
| Never | blur, rotation of sprites, half pixels |

Then draw **one full screen with interface** and one object of each class. Everybody, person or agent, compares against that screen.

## Settings in Godot

- **Pixel:** window stretch `viewport`, scale mode `integer`, default texture filter Nearest, snap 2D transforms to pixel.
- **Low-res 3D:** `scaling_3d_mode` nearest with `scaling_3d_scale` 0.33. The interface stays sharp. Corners: round clip-space xy in the vertex shader.
- **Cel:** `light()` with `smoothstep` over a narrow range; the line is `next_pass` with `cull_front`, pushed out in clip space, so it is equally wide near and far. It needs **smooth** normals, or it tears at hard edges: store them in `CUSTOM0`.
- **Pixel people in 3D:** `Sprite3D`, fixed-Y billboard, alpha cut `discard` so that depth and shadow work. Depth of field needs Forward+ or Mobile.
- **Realistic:** needs Forward+ for SSR, SSAO and volumetric fog. Roughness that **varies** does more than any colour texture.

## See them run

```bash
cd kit && cargo run --release --example game_looks -- /tmp/looks
```

```bash
cd examples/godot-3d-scene && godot --path . --resolution 960x540 looks.tscn -- --look=cel
```

`--look=` voxel, retro, hd2d, cel, realistic, kart. Start `hd2d` and `realistic` with `--rendering-method forward_plus`.

To try 18 **surface** treatments (ink, paper, woodblock, chalk) on one drawing: `game-kit style in.png out/`. That is for icons, cards and cut-scenes. It does not replace the choice above.

## Done when

`style.md` has a number on every line, one real screen with interface exists, and somebody who has not seen it names the genre in three seconds.
