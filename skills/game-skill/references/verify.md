# 9 Verify

Goal: proof, not belief. Run from cheap to costly and stop at the first failure.

| # | Check | How |
|---|---|---|
| 1 | Rules are right | `cargo test` on the simulation crate, no engine |
| 2 | Project loads | `godot --headless --path . --import`, then `--quit`; fail on `SCRIPT ERROR` or `ERROR` |
| 3 | Same picture | fixed-seed screenshot, `game-kit diff golden.png now.png 0.5` |
| 4 | Fast enough | benchmark scene, 150+ frames after a 30-frame warm-up, 3 runs, median |
| 5 | Survives | 10 minutes of a bot playing; memory and node count level off |
| 6 | Saves | old save opens in the new build; a killed write does not lose it |
| 7 | Real build | export, install, play the first minute on the weakest device |

## Traps

- **Godot can exit with 0 after a script error.** Search the output; do not trust the exit code.
- `--headless` draws nothing. Screenshots need a window: `--resolution 960x540 --audio-driver Dummy`.
- Wait for `RenderingServer.frame_post_draw` before reading the viewport.
- Turn vsync off when measuring, or every result is 16.6 ms.
- Compare A and B alternately, A B A B. A busy machine changes more than your patch does.
- Software renderers in CI (llvmpipe, SwiftShader) are fine for pictures and useless for speed.
- A golden image from another GPU differs slightly: allow 0.5%, and keep one per platform.
- Test the exported build. Missing files, case-sensitive names and stripped classes show up only there.

## Golden images

Update one only after looking at the new picture and saying why it changed. A golden updated to make a test pass is no test.

## Saves

Version number in the file, write to a temporary file then rename, keep the previous as `.bak`. Never delete a save that cannot be read; rename it.

## After release

Collect crash logs, frame time by device and load time, with consent and no personal data. Watch the first hour. Know the command that rolls back **before** you release.

## Report

```
Checked: 1 2 3 4 on <machine>, <engine version>
Numbers: frame 26.4 -> 7.9 ms, draw calls 8773 -> 1, picture diff 0.00%
Not checked: phone, 10-minute run
Risk: <one line>
```
