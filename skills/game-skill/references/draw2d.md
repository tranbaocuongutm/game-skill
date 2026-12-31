# Draw in 2D

Goal: a form that reads at a glance and seems to have weight. Order of drawing an asset: [draw](draw.md).

![A ball in six steps from silhouette to contact shadow, then the same ball as clay, metal, glass, wood, moss and water](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/draw2d.png)

## Six steps, on anything

1. **Silhouette.** One dark colour. If it cannot be named now, detail will not help.
2. **Flat colour.** Middle brightness: leave room above for light and below for shadow.
3. **Two tones.** One edge between light and dark, placed by the light's direction. Often this is enough for a game.
4. **Turn.** The edge is soft on round things, hard on corners. Darkest just past the turn, not at the rim.
5. **Bounced light.** The shadow side gets a little sky blue or ground colour from below, always darker than the lit side.
6. **Highlight and contact shadow.** Small and bright, large and dark. The contact shadow is darkest where it touches.

Light from **one** direction for the whole game. Here: upper left.

## Build from simple forms

Ball, cylinder, cone, box. Name the form of each part before shading it: an arm is a cylinder, a roof is two planes. Shade the form, then add the thing's detail on top, following its curve.

| Form | Edge between light and dark |
|---|---|
| Box | hard, each plane one tone |
| Cylinder | straight, along its length |
| Cone | a wedge toward the tip |
| Ball | a curve like a crescent |

## Materials are how light behaves, not colour

| Material | Tells |
|---|---|
| Clay, skin, cloth | wide soft turn, faint wide highlight or none |
| Metal | shows its surroundings: sky above, ground below, a **hard** line between, a tiny white spot |
| Glass | edge darkest, middle clear, light gathers on the side **away** from the lamp |
| Wood | grain follows the form, dull highlight |
| Leaves, fur, moss | broken outline, spots of light and dark, bright rim |
| Water | deep colour below, light bands, sharp glints |

## Colour

- Choose value first, in grey. Then hue. A picture with right values survives any palette.
- Warm light, cool shadow, or the reverse. Shift hue by 10 to 30 degrees between them.
- One saturated colour per picture, on what matters. The rest is quieter than you think.
- Neighbours change a colour: judge it in place, never in the swatch.

## Line

Thick outside, thin inside, thicker on the shadow side and where things touch. Break it where light hits. Dark version of the hue instead of black. Far things have no line.

## Curves

Straight against curve is lively; two parallel curves are a sausage. Limbs taper. Bulges on both sides never sit at the same height.

## Pixel art

Fix the pixel size and never mix sizes or rotate by free angles. 3 to 4 tones per colour. Steps in a curve change evenly (4, 2, 1, 1). Smooth by hand only inside, not against the background. Scale by whole numbers, filter off.

## In code

`kit/src/pen.rs`: `shape` (fill, shaded side, line), `limb` (bent, no seams), `glow` (soft light or shadow). Painting per pixel from the surface normal: `ball` in `kit/examples/art_guide.rs`.

## Done when

In grey and tiny (`game-kit look in.png out.png`) it is still recognisable, the light comes from one side everywhere, and a stranger names the material.
