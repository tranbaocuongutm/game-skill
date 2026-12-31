<div align="center">

[![Teach your AI to make games. Research by ceestudio.app](docs/covers/main.jpg)](https://ceestudio.app)

# game-skill

**Teach your AI agent to make video games that look good and run fast.**<br>
A complete game studio in small pages: Godot 4.8 and Rust, from first idea to life after release.

[![CI](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/licence-MIT-2a78d6)](LICENSE)
![Godot 4.8](https://img.shields.io/badge/Godot-4.8-478cbf)
![Rust](https://img.shields.io/badge/Rust-stable-b7410e)

English · [Tiếng Việt](README.vi.md) · Research by [ceestudio.app](https://ceestudio.app)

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

## 18 game art styles

Camera, resolution, palette, line, light and interface, chosen together. [This page](skills/game-skill/references/styles.md) says when to pick which and what it costs. Each screen is drawn by code in this repo: twelve in Rust, six in Godot 3D.

| | | |
|---|---|---|
| ![Pixel platformer](docs/styles/platformer.png)<br>**Pixel platformer** | ![Top-down pixel RPG](docs/styles/rpg.png)<br>**Top-down pixel RPG** | ![Old handheld, 4 shades](docs/styles/handheld.png)<br>**Old handheld, 4 shades** |
| ![Isometric city](docs/styles/isometric.png)<br>**Isometric city** | ![Cosy outlined 2D](docs/styles/cosy.png)<br>**Cosy outlined 2D** | ![Glossy puzzle](docs/styles/puzzle.png)<br>**Glossy puzzle** |
| ![Silhouette](docs/styles/silhouette.png)<br>**Silhouette** | ![Neon vector](docs/styles/neon.png)<br>**Neon vector** | ![Versus fighter](docs/styles/fighter.png)<br>**Versus fighter** |
| ![Text tiles](docs/styles/roguelike.png)<br>**Text tiles** | ![Road by lines](docs/styles/racer.png)<br>**Road by lines** | ![Early 3D maze](docs/styles/raycast.png)<br>**Early 3D maze** |
| ![Voxel world](docs/styles/voxel.png)<br>**Voxel world** | ![Low-res 3D horror](docs/styles/retro.png)<br>**Low-res 3D horror** | ![Pixel people, 3D world](docs/styles/hd2d.png)<br>**Pixel people, 3D world** |
| ![Cel shading](docs/styles/cel.png)<br>**Cel shading** | ![Realistic](docs/styles/realistic.png)<br>**Realistic** | ![Toy 3D](docs/styles/kart.png)<br>**Toy 3D** |

## Attacks, skills, dialogue

| | |
|---|---|
| ![Sixteen attacks](docs/fx/attacks.gif) | **[Sixteen attacks](skills/game-skill/references/effects.md).** Warning, release, travel, hit, after. The shape names the element, even without colour. |
| ![Casting a skill](docs/fx/skill.gif) | **[Casting a skill](skills/game-skill/references/effects.md).** Button, magic circle, cut-in, strike, numbers, then the health bar catches up. |
| ![Dialogue](docs/fx/talk.gif) | **[Dialogue](skills/game-skill/references/effects.md).** The bubble grows out of the speaker, letters pause at commas, choices arrive one by one. |
| ![Rewards](docs/fx/popups.gif) | **[Rewards](skills/game-skill/references/effects.md).** Damage, level up, item found, coins that fly to the counter. |

## It teaches drawing

Every picture here comes from code in this repo.

| | |
|---|---|
| ![Actions](docs/actions.gif) | **[Actions](skills/game-skill/references/action.md).** Thirteen actions, about twenty numbers per pose. One pose gives every side and every costume. |
| ![Motion](docs/spacing.gif) | **[Motion](skills/game-skill/references/animate.md).** The same trip four times. Spacing alone makes it stiff, calm, lively or heavy. |
| ![Sprites](docs/sprites.png) | **[Sprites](skills/game-skill/references/sprites.md).** From joints to a finished character, five directions, the states of a plant, four looks from one body. |
| ![Places](docs/parallax.gif) | **[Places](skills/game-skill/references/scenes.md).** Six layers at six speeds, and haze that grows with distance. |
| ![Mood](docs/scenes.png) | **[Mood](skills/game-skill/references/scenes.md).** Each layer alone, then one scene by day, at dusk and at night. |
| ![Form and material](docs/draw2d.png) | **[Form and material](skills/game-skill/references/draw2d.md).** Six steps from silhouette to weight. Then clay, metal, glass, wood, moss, water. |
| ![3D](docs/draw3d.gif) | **[3D](skills/game-skill/references/draw3d.md).** A place of 3,006 triangles, sea not counted, built and lit by code in Godot. |
| ![3D, step by step](docs/draw3d.png) | **[3D, step by step](skills/game-skill/references/draw3d.md).** Blocks, shapes, colour, light, air. Then the same place at night, by changing only the light. |

## Fast, with numbers

![Bar chart: a texture each 26.4 ms, MultiMesh from GDScript 10.7, shared atlas 7.9, MultiMesh from Rust 4.4, moved in the shader 4.2](docs/speed.svg)

Sharing one atlas is most of the win. A MultiMesh filled from GDScript, which is often recommended, is **slower** than plain sprites. Run the [benchmark](examples/godot-one-draw/README.md) on your own machine.

## A whole studio

![Six desks with their pages, and a loop from release back to the start](docs/studio.svg)

| Desk | Pages | You leave with |
|---|---|---|
| **Direct** | [why games work](skills/game-skill/references/think.md) · [strategy](skills/game-skill/references/strategy.md) · [idea](skills/game-skill/references/idea.md) · [running the studio](skills/game-skill/references/studio.md) | a page that says which game, how big, and when to stop |
| **Design** | [levels](skills/game-skill/references/levels.md) · [balance](skills/game-skill/references/balance.md) · [story](skills/game-skill/references/story.md) · [controls](skills/game-skill/references/feel.md) | choices that stay interesting, shown by simulation |
| **Build** | [architecture](skills/game-skill/references/code.md) · [memory](skills/game-skill/references/memory.md) · [AI characters](skills/game-skill/references/actors.md) · [multiplayer](skills/game-skill/references/network.md) | rules you can test, memory that comes back |
| **Art** | [18 styles](skills/game-skill/references/styles.md) · [sketch](skills/game-skill/references/sketch.md) · [art by code](skills/game-skill/references/draw.md) · [2D](skills/game-skill/references/draw2d.md) · [sprites](skills/game-skill/references/sprites.md) · [backgrounds](skills/game-skill/references/scenes.md) · [3D](skills/game-skill/references/draw3d.md) · [3D models](skills/game-skill/references/models3d.md) · [action poses](skills/game-skill/references/action.md) · [skill effects](skills/game-skill/references/effects.md) · [animation](skills/game-skill/references/animate.md) · [arrivals, exits](skills/game-skill/references/motion.md) · [sort](skills/game-skill/references/assets.md) · [render](skills/game-skill/references/render.md) | one look, inside the frame budget |
| **Interface** | [screens, sound](skills/game-skill/references/ui-audio.md) · [access, languages](skills/game-skill/references/access.md) | a game everyone can read and play |
| **Ship** | [review](skills/game-skill/references/review.md) · [verify](skills/game-skill/references/verify.md) · [many versions](skills/game-skill/references/builds.md) · [launch](skills/game-skill/references/launch.md) · [after release](skills/game-skill/references/live.md) | proof, releases, and a way back |
| **Learn** | [evolve](skills/game-skill/references/evolve.md) | a better skill than before |

Look up when needed: [Godot 4.8](skills/game-skill/references/godot-48.md) · [Rust in Godot](skills/game-skill/references/gdext.md) · [wgpu 31, Bevy 0.20](skills/game-skill/references/rust-engines.md) · [web export](skills/game-skill/references/web.md)

**Light on tokens.** The [router](skills/game-skill/SKILL.md) is under 1,500 tokens. Each page is under 1,800 and is opened only when its stage comes. A check in CI keeps it that way.

## One game, many versions

```bash
GODOT=/path/to/godot python3 tools/build.py examples/godot-builds --jobs 3
```

Web, Linux, handheld, Windows and a Mac demo from one project, in 17 seconds on a laptop. Each comes with its size, checksum and commit. The [example](examples/godot-builds/README.md) also has quality tiers and a leak test to copy.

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
| `actions` | bakes one character: 13 actions from 5 sides |
| `look` | one picture in colour, grey, black and tiny |
| `style` | one drawing in 18 surfaces, from ink to stained glass |
| `pack` | trims PNG files and packs them into an atlas |
| `sheet` | puts every PNG on one page |
| `audit` | contrast, palette and coverage as numbers |
| `mem` | texture memory of a folder, with a limit |
| `diff` | fails when a picture changed too much |

## Covers

Wide, square and tall, in English and Vietnamese, in [docs/covers](docs/covers). They are laid out by [one script](tools/covers.py) from the pictures above.

| | | |
|---|---|---|
| ![18 game art styles](docs/covers/looks.jpg) | ![3D games from code](docs/covers/3d.jpg) | ![Skills that hit](docs/covers/effects.jpg) |
| ![Dialogue that lives](docs/covers/talk.jpg) | ![Motion with weight](docs/covers/motion.jpg) | ![Drawn in code](docs/covers/art.jpg) |

## Contribute

One lesson per pull request, with evidence. Read [how the skill learns](skills/game-skill/references/evolve.md), then run:

```bash
python3 tools/test_check.py && python3 tools/test_build.py && python3 tools/check.py
```

[MIT](LICENSE) for code, text and art. The ceestudio.app name and logo are not part of the licence.
