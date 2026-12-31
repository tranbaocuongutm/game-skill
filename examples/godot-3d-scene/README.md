# A 3D place, drawn in code

| Stage | `--stage=` |
|---|---|
| Blocks at true size | 1 |
| Shapes in clay | 2 |
| Colour | 3 |
| Light and shadow | 4 |
| Air: haze, windows, water, smoke | 5, and `--night` |

```bash
godot --path .
```

```bash
godot --path . -- --stage=5 --shot=/tmp/a.png
```

```bash
mkdir -p /tmp/turn && godot --path . -- --turn=/tmp/turn --frames=48
```

## Six kinds of 3D game

```bash
godot --path . --resolution 960x540 looks.tscn -- --look=cel --shot=/tmp/cel.png
```

`voxel`, `retro`, `hd2d`, `cel`, `realistic`, `kart`. Start `hd2d` and `realistic` with `--rendering-method forward_plus`: they need depth of field, reflections and fog.

Pictures need a window, so not `--headless`, and absolute paths. Made for Compatibility; Forward+ keeps the colours but needs stronger lamps.
