---
name: game-skill
description: Make video games with Godot 4.8 and Rust, from idea to verified release. Covers concept, sketch, code-drawn art, asset sorting and atlases, fast and beautiful 2D/3D rendering, motion, UI, audio, web export, visual review and post-checks. Use when designing, drawing, building, optimising, reviewing or porting a game, or when a game looks flat, stutters, or loads slowly.
license: MIT
---

# Game skill

Work through the stages in order. Open **only** the reference for the stage you are in; each is under 1,800 tokens.

| Stage | You leave with | Read |
|---|---|---|
| 1 Idea | one sentence, one loop, one risk | [idea](references/idea.md) |
| 2 Sketch | grey boxes that are already fun, a picked look | [sketch](references/sketch.md) |
| 3 Draw | assets made by code, repeatable | [draw](references/draw.md) |
| 4 Sort | names, atlases, load groups | [assets](references/assets.md) |
| 5 Render | the frame inside its budget | [render](references/render.md) |
| 6 Move | nothing pops in or out | [motion](references/motion.md) |
| 7 Interface, sound | readable at 320 px, one audio owner | [ui-audio](references/ui-audio.md) |
| 8 Review | a scored picture, three fixes | [review](references/review.md) |
| 9 Verify | proof that it runs | [verify](references/verify.md) |
| 10 Learn | the skill is better than before | [evolve](references/evolve.md) |

Look up when needed: [Godot 4.8 changes](references/godot-48.md) · [Rust inside Godot](references/gdext.md) · [wgpu, Bevy](references/rust-engines.md) · [web export](references/web.md)

A small request enters at its own stage: "it stutters" is 5 then 9, "it looks flat" is 8 then 3.

## Defaults

- **Engine:** Godot 4.8 for screens, input, audio and export. Rust for simulation, art baking and hot loops. GDScript for glue.
- **Renderer:** 2D or web: Compatibility. 3D on phones: Mobile. 3D on desktop: Forward+.
- **Split:** simulation is a plain Rust crate that does not know Godot exists. It is tested with `cargo test`; the engine draws a view of it.
- **Check versions first:** `godot --version`, `cargo tree -i godot`. Your memory is older than the engine. When an API is not in these files, read its page in the docs before you write it.

## Rules that always hold

1. **Measure, then change.** Write the number before and after. No number, no claim.
2. **Look at the picture.** Code that compiles is not a frame that looks right. Take a screenshot and view it before you say done.
3. **Same input, same output.** Seed all randomness, fix time in screenshots. Otherwise nothing can be compared.
4. **One source of truth.** Generated art, atlases and tables are rebuilt by a command, never edited by hand.
5. **Everything on screen came from somewhere and leaves to somewhere.**
6. **Test on the weakest target early,** not at the end.
7. **Report honestly.** Say what was not tested, and on which device it was.

## Spend few tokens

- Run numbers before eyes: `game-kit audit`, `game-kit diff`. Open an image only when a number is odd or taste is the question.
- Review many assets as **one** contact sheet, not one image each. 960x540 is enough for composition.
- Search logs for `ERROR|WARN`; do not read them whole. Read the part of a file you need.
- Keep tunable values in one data file, so a balance change is one line and not a code read.
- Write a decision once, in the project's own notes, so that it is not worked out again.

## Tools in this repo

`kit/` is a Rust command, `cargo run --release --` followed by:

| Command | Does |
|---|---|
| `demo <out>` | draws the sample art, atlas and contact sheet |
| `pack <png dir> <out>` | trims and packs PNG files |
| `sheet <png dir> <out.png>` | every PNG on one page |
| `audit <png>...` | contrast, palette, coverage as numbers |
| `diff <a> <b> [max %] [map.png]` | exit 1 when the picture changed too much |

`examples/godot-one-draw/` draws one scene five ways and prints the cost of each. Copy `swarm.gd` from it.

If only this skill folder was installed, the tools are at https://github.com/tranbaocuongutm/game-skill
