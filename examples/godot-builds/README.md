# One project, many versions

| File | Shows |
|---|---|
| `builds.json` | the list of versions, read by `tools/build.py` |
| `export_presets.cfg` | custom features `demo` and `lowmem` |
| `project.godot` | `limits/last_level.demo=3` overrides one number in the demo |
| `quality.gd` | three tiers in one table; drops by itself after 3 slow seconds, unless the player chose |
| `main.gd` | `--info` says what a build is, `--soak` finds leaks |

```bash
godot --headless --path . -- --info
```

```bash
godot --headless --path . -- --soak=40
```

Add `--leak` or `--leak-despawn` to see the soak test fail with exit code 1, and `--tier=low` to force a tier. To export everything, from the root of the repo:

```bash
GODOT=/path/to/godot python3 tools/build.py examples/godot-builds --jobs 3
```

Needs Godot 4.8 with its export templates. The macOS build is signed ad hoc, for your own machine only.
