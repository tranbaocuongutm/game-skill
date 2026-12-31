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

Pictures need a window, so not `--headless`, and absolute paths. Made for Compatibility; Forward+ keeps the colours but needs stronger lamps.
