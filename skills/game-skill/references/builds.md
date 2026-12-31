# Builds: one game, many versions

Goal: one project, one command, every version, and proof of which is which.

## Three kinds of difference. Do not mix them

| Kind | Example | Decided | Tool |
|---|---|---|---|
| **Platform** | web, Windows, Android | at export | preset |
| **Edition** | demo, full, shop X | at export | custom feature in the preset |
| **Quality** | low, mid, high | at run time | one tier table, changed by the player |

Never keep a branch or a copy of the project per version. They drift apart within a week.

## Features instead of forks

A preset's *custom features* (`demo`, `lowmem`) appear in `OS.has_feature("demo")` **and** choose project settings by suffix:

```ini
[game]
limits/last_level=20
limits/last_level.demo=3
```

Read them with `ProjectSettings.get_setting_with_override("game/limits/last_level")`; plain `get_setting` returns 20 everywhere. Ask for features in one or two places, not all over the code. A demo leaves the full content **out of the package** with the export filter; a hidden button protects nothing.

## Quality tiers

One autoload, one table, see `examples/godot-builds/quality.gd`:

| | low | mid | high |
|---|---|---|---|
| fps cap | 30 | 60 | none |
| 3D scale | 0.7 | 0.85 | 1.0 |
| particles | 25% | 60% | 100% |
| background crowd | 40 | 120 | 300 |
| shadows, bloom | off | on, off | on |

- Guess from the platform, then let the player choose, and remember that.
- Drop a tier after about 3 s above budget. Never climb back by itself in the same scene: it flickers.
- Tiers change looks only, so the crowd above is scenery. Rules, hit boxes and timing stay equal, or saves, scores and multiplayer break.

## Asset variants

Keep one master, make the rest by command. For art drawn in code: `game-kit demo out 1`, `... 2`. For textures: `process/size_limit` at import, set per build in a **copy** of the project. Watch out: a smaller texture is also smaller in `Sprite2D` and moves atlas rectangles.

## One command

`tools/build.py` exports all versions listed in `builds.json`, each from its own copy, several at a time, and writes `manifest.json` with size, SHA-256, commit and engine:

```bash
GODOT=/path/to/godot python3 tools/build.py examples/godot-builds --jobs 3
```

It fails on errors in the log even when Godot exits with 0, on missing files and on builds over `max_mb`, and keeps the last good one. Five versions took 17 s on a laptop.

By hand: `godot --headless --path . --export-release "web" out/index.html`. Presets must exist, export templates must match the engine **exactly**, and the output folder must exist.

## Numbers and names

- `1.4.2`: 1 breaks saves or protocol, 4 adds, 2 repairs. Phones also need an integer that only ever rises.
- Show version and commit on the settings screen and in each bug report.
- A released file is never replaced. A new fix is a new number. After publishing set `"released": true` in the manifest; `build.py` then refuses to touch that version.
- Keep debug symbols of every release. A crash log is unreadable without them.

## Patches

`--export-patch <preset> <file.pck> --patches base.pck` packs only what changed; load it with `ProjectSettings.load_resource_pack`. Packs can contain **code**: load only from your own server over HTTPS and check a signature. Shops with their own updater do this better.

## Per platform

| | Remember |
|---|---|
| Android | AAB for the Play shop, APK for testing. `arm64-v8a`. Back up the signing key: losing it can end the app |
| iOS, macOS | needs a Mac, a paid account, signing and notarisation. Test the signed build |
| Windows | unsigned programs trigger a warning. Set icon and version |
| Linux, handhelds | build against old system libraries. Read the controller by position |
| Web | see [web](web.md) |

Keys and passwords live outside the repo, in the environment or a secret store.

## Prove it

Let each build say what it is, `game -- --info` prints version, tier and edition as JSON, then compare with what you meant to build. For another system's build run its data on your engine: `godot --headless --main-pack <file.pck or binary> -- --info` shows version, edition and limits (system, debug and tier are your own machine's). Give it a time limit: a wrong path can hang. Play the first minute of **every** version. They fail separately.

## Done when

A fresh checkout makes all versions with one command, each reports the right identity, and last month's release can be made again from its tag.
