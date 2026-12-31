# One scene, five ways

The same picture drawn five ways, to see what each costs.

Import once, then run:

```bash
godot --headless --path . --import
```

```bash
godot --path . -- --mode=nodes --count=10000 --bench=150
```

| Mode | How |
|---|---|
| `loose` | `Sprite2D`, a texture each |
| `nodes` | `Sprite2D`, shared atlas |
| `swarm` | `MultiMesh` filled by GDScript |
| `shader` | `MultiMesh` filled once, moved by its shader |
| `rust` | `MultiMesh` filled by Rust |

For `rust`, build the extension first, then import again:

```bash
cd rust && cargo build --release && cp ../swarm.gdextension.txt ../swarm.gdextension
```

`--shot=out.png` saves a fixed moment. All shared-atlas modes give identical pixels, which `game-kit diff` confirms. Results and what they mean are in [render.md](../../skills/game-skill/references/render.md).

Redraw the art with `cargo run --release -- demo ../examples/godot-one-draw/art` in `kit/`.
