---
name: game-skill
description: A complete game studio for AI agents, using Godot 4.8 and Rust. Covers design thinking, strategy and scope, concept, sketch, 2D and 3D drawing, sprites, backgrounds, action poses, skill effects, animation, levels, balance, story, controls, AI characters, architecture, memory, fast 2D/3D rendering, UI, audio, multiplayer, accessibility, review, testing, exporting many versions, launch and live updates. Use when planning, designing, drawing, building, optimising, exporting, reviewing or releasing a game, or when a game is dull, looks flat, stutters, leaks memory or loads slowly.
license: MIT
---

# Game skill

A studio in small pages. Find your row, open **only** that page (each under 1,800 tokens), do the work, check its "Done when".

**New game:** think, strategy, idea, sketch, then a playable slice, then the rest. **Existing game:** go straight to the row that hurts.

| Desk | Page: what it settles |
|---|---|
| **Direct** | [think](references/think.md): why a game works or is dull · [strategy](references/strategy.md): which game, how big, gates, when to stop · [idea](references/idea.md): one sentence, one loop, one risk · [studio](references/studio.md): roles, notes, several agents at once |
| **Design** | [levels](references/levels.md): teaching, pacing, generation · [balance](references/balance.md): economy, curves, simulation · [story](references/story.md): world, dialogue · [feel](references/feel.md): controls, forgiveness |
| **Build** | [code](references/code.md): layers, state, saves · [memory](references/memory.md): budgets, lifetimes, leaks · [actors](references/actors.md): AI characters, crowds · [network](references/network.md): multiplayer, servers |
| **Art** | [styles](references/styles.md): 18 game looks · [sketch](references/sketch.md): grey box, look · [draw](references/draw.md): art by code · [draw2d](references/draw2d.md): form, light, materials · [sprites](references/sprites.md): characters, sides, states · [scenes](references/scenes.md): backgrounds, mood · [draw3d](references/draw3d.md): 3D by code · [models3d](references/models3d.md): 3D assets · [action](references/action.md): key poses · [effects](references/effects.md): attacks, skills, dialogue boxes · [animate](references/animate.md): timing, weight · [assets](references/assets.md): names, atlases · [render](references/render.md): fast, then beautiful · [motion](references/motion.md): nothing pops |
| **Interface** | [ui-audio](references/ui-audio.md): screens, sound · [access](references/access.md): everyone, every language |
| **Ship** | [review](references/review.md): score the picture · [verify](references/verify.md): prove it runs · [builds](references/builds.md): many versions, one command · [launch](references/launch.md): page, rollout · [live](references/live.md): after release |
| **Learn** | [evolve](references/evolve.md): improve this skill |
| **Look up** | [Godot 4.8](references/godot-48.md) · [Rust in Godot](references/gdext.md) · [wgpu, Bevy](references/rust-engines.md) · [web](references/web.md) |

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
- Search logs for `ERROR|WARN`; read only the part of a file you need.
- Keep tunable values in one data file, so a balance change is one line and not a code read.
- Write each decision once, in the project's notes.

## Tools in this repo

`kit/` is a Rust command, `cargo run --release --` followed by:

| Command | Does |
|---|---|
| `demo <out>` | draws the sample art, atlas and contact sheet |
| `actions <out> [scale]` | one character: 13 actions from 5 sides |
| `style <in.png> <out>` | one drawing in 18 surfaces |
| `pack <png dir> <out>` | trims and packs PNG files |
| `sheet <png dir> <out.png>` | every PNG on one page |
| `audit <png>...` | contrast, palette, coverage as numbers |
| `look <in> <out>` | colour, grey, black and tiny side by side |
| `diff <a> <b> [max %] [map.png]` | exit 1 when the picture changed too much |
| `mem <dir> [limit MB]` | texture memory of a folder; exit 1 above the limit |

`tools/build.py` exports every version of a game. `examples/godot-one-draw/` draws one scene five ways with the cost of each. `examples/godot-3d-scene/` builds 3D places in code, in seven styles. `examples/godot-builds/` has quality tiers, a demo edition and a leak test to copy.

If only this skill folder was installed, the tools are at https://github.com/tranbaocuongutm/game-skill
