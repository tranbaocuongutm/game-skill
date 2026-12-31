# Backgrounds and places

Goal: a place with depth and mood that never hides the play.

![Six layers alone, then the whole scene by day, at dusk and at night](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/scenes.png)

## Layers, far to near

| Layer | Holds | Speed against camera | Haze | Detail |
|---|---|---|---|---|
| 0 Sky | gradient, sun or moon, clouds | 0 to 0.06 | | none |
| 1 Far | mountains, skyline | 0.12 | 60% | outline only |
| 2 Middle | woods, hills | 0.25 | 40% | shape only |
| 3 Near | houses, trees | 0.5 | 10 to 15% | shadow, line |
| 4 **Play** | ground, everything you touch | 1 | 0 | full |
| 5 Front | grass, branches at the edge | 1.6 | dark | silhouette |

![Walking past the layers at dusk](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/parallax.gif)

Haze: mix each colour toward the air colour by distance. This one step gives most of the depth. In Rust: `View` and `Light` in `kit/src/scene.rs` (`c` for haze and tint, `repeat` for endless rows, `ridge` for hills). In Godot: a `Parallax2D` per layer with `scroll_scale` and `repeat_size`.

## Compose

1. Decide where the eye goes, usually where the player goes. Put the strongest contrast **there**.
2. Three sizes: one large mass, a few medium, small accents. Empty space is part of it.
3. Horizon not in the middle. Low makes things grand; high shows the ground and suits play.
4. Lead with lines: path, fence, light, birds.
5. Frame the edge with the dark front layer, at most 15% of the height.
6. Groups of uneven number and spacing. A row of equal trees looks like a fence.

## Perspective

| View | Rule |
|---|---|
| Side | no vanishing point; depth only from layers and overlap |
| Three-quarter top | everything the same size; lower on screen is nearer; you see tops and fronts |
| Isometric | tiles 2:1, no shrinking |
| One vanishing point | corridors, streets, menus: all depth lines meet at the horizon |

Do not mix. A door drawn from the front in a top view is the usual mistake.

## Light is mood

Draw once, light many times. One small table per time: sky top, sky bottom, air colour, tint and its strength, sun, lamps on. **Every** layer reads it.

- Day: tint 5%, haze pale blue. Dusk: tint 25%, warm air, cool shadows. Night: tint 60% blue, never black. Tint **people** only a third as much and let them stand in lamp light, or they vanish.
- Night becomes beautiful through lamps: warm windows, a pool of light **on the ground**, a soft glow around.
- Weather is layers as well: rain in two depths, wet ground reflecting lights, clouds slowing the light.

## Make it live

Three slow things at different speeds are enough: clouds, leaves, smoke. Give each a phase by position. Someone lives here: laundry, a bicycle, a worn path.

## Reuse

Build from 10 to 20 pieces with variation by seed (colour, size, mirror). Repeating layers need a width well above the screen, and no striking object in them.

## Done when

In grey (`game-kit look`) the player is found in half a second, you can tell the time of day from a thumbnail, and scrolling shows no seam.
