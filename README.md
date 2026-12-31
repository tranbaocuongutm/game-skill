<div align="center">

# game-skill

**Teach your AI agent to make video games that look good and run fast.**<br>
Godot 4.8 and Rust, from first idea to final check.

[![CI](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/licence-MIT-2a78d6)](LICENSE)
![Godot 4.8](https://img.shields.io/badge/Godot-4.8-478cbf)
![Rust](https://img.shields.io/badge/Rust-stable-b7410e)

English · [Tiếng Việt](README.vi.md)

![Three friends at a campfire at sunset, drawn and animated entirely by code](docs/hero.gif)

<sub>No image files, no generator. This scene is [Rust code](kit/examples/readme_art.rs).</sub>

</div>

## Start

```bash
git clone https://github.com/tranbaocuongutm/game-skill
```

```bash
mkdir -p ~/.claude/skills && cp -r game-skill/skills/game-skill ~/.claude/skills/
```

Then ask your agent, for example:

> Use game-skill. My 2D scene stutters with 3,000 sprites.

> Use game-skill. Give me three ideas for a small fishing game, then sketch the best one.

Other agents that read [Agent Skills](https://agentskills.io) work the same way with their own folder. For the rest, point them at [AGENTS.md](AGENTS.md).

## From sketch to finished

The skill makes an agent work in this order, because mistakes are cheapest at the top.

| | |
|---|---|
| ![Grey shapes](docs/stage-1.png) | **1. Values.** Greys only. Can you find the people at a glance? |
| ![Flat colour](docs/stage-2.png) | **2. Colour.** One small palette. The accent goes where it matters. |
| ![Shadow side](docs/stage-3.png) | **3. Form.** One light direction. Shadows lean blue, never grey. |
| ![Line and ground shadow](docs/stage-4.png) | **4. Line and ground.** Ink on near things, a shadow under each. |
| ![Finished](docs/stage-5.png) | **5. Light and air.** Glow, haze, and small things that move. |

## Fast, with numbers

![Bar chart: a texture each 26.4 ms, MultiMesh from GDScript 10.7, shared atlas 7.9, MultiMesh from Rust 4.4, moved in the shader 4.2](docs/speed.svg)

Sharing one atlas is most of the win. A MultiMesh filled from GDScript, which is often recommended, is **slower** than plain sprites. Run the [benchmark](examples/godot-one-draw/README.md) on your own machine.

## Ten stages, one page at a time

| Stage | The agent leaves with |
|---|---|
| [Idea](skills/game-skill/references/idea.md) | one sentence, one loop, one risk |
| [Sketch](skills/game-skill/references/sketch.md) | grey boxes that are already fun |
| [Draw](skills/game-skill/references/draw.md) | art made by code, the same every time |
| [Sort](skills/game-skill/references/assets.md) | names, atlases, load groups |
| [Render](skills/game-skill/references/render.md) | the frame inside its budget |
| [Move](skills/game-skill/references/motion.md) | nothing pops in or out |
| [Interface, sound](skills/game-skill/references/ui-audio.md) | readable on a small phone |
| [Review](skills/game-skill/references/review.md) | a scored picture, three fixes |
| [Verify](skills/game-skill/references/verify.md) | proof that it runs |
| [Learn](skills/game-skill/references/evolve.md) | a better skill than before |

Look up when needed: [Godot 4.8](skills/game-skill/references/godot-48.md) · [Rust in Godot](skills/game-skill/references/gdext.md) · [wgpu 31, Bevy 0.20](skills/game-skill/references/rust-engines.md) · [web export](skills/game-skill/references/web.md)

**Light on tokens.** The [router](skills/game-skill/SKILL.md) is about 1,000 tokens. Each page is under 1,800 and is opened only when its stage comes. A check in CI keeps it that way.

## The kit

One Rust command that lets an agent check pictures with numbers before it spends tokens on looking.

```bash
cd kit && cargo run --release -- demo /tmp/art
```

```bash
cargo run --release -- audit /tmp/art/contact.png
```

| Command | Does |
|---|---|
| `demo` | draws the sample art, atlas and contact sheet |
| `pack` | trims PNG files and packs them into an atlas |
| `sheet` | puts every PNG on one page |
| `audit` | contrast, palette and coverage as numbers |
| `diff` | fails when a picture changed too much |

## Contribute

One lesson per pull request, with evidence. Read [how the skill learns](skills/game-skill/references/evolve.md), then run:

```bash
python3 tools/test_check.py && python3 tools/check.py
```

[MIT](LICENSE) for code, text and art.
