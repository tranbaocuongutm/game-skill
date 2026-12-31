# 2 Sketch

Goal: find the fun and the look cheaply. Throwing work away here is the point.

## Grey box, for fun

- Rectangles, one font, no art. Real speeds, real sizes, real input.
- Build the core loop only. Add a restart key and one slider per important number.
- Play it, or have a bot play it. Not fun after three rounds of tuning: change the verb, not the colours.

## Thumbnails, for look

1. Draw **6 small frames** (240x135) of the same moment, in code or as SVG, in **3 greys only**. Vary camera height, how much sky, where the player stands and how big.
2. Put them on one contact sheet. Pick by reading at a glance: where does the eye land first?
3. Colour the best two with different palettes. Pick one. Stop.

## Lock the look before mass production

Write these down; every asset must obey them:

| Choice | Example |
|---|---|
| Camera | side, top, three-quarter 30°, perspective 40° |
| Scale | character is 84 units tall, door 110, tree 130 |
| Light | from upper left, always |
| Line | 2.2 units, dark plum, never pure black |
| Palette | 5 base colours, 1 accent, 1 danger |
| Shape | round is friendly, sharp is dangerous |
| Detail | most on what the player uses, least on the background |

## Value plan

- Background light and low contrast, playground middle, characters darkest or most saturated. Squint, or shrink to 64 px: the player character must still be found.
- Keep the accent colour for things that can be touched or matter now.

## Hero frame

Make **one** finished screenshot at final quality before drawing the other hundred assets. It sets the bar, and exposes scale and palette mistakes while they are cheap. It is also the first golden image for [verify](verify.md).

## Done when

The loop is fun in grey, the look table is filled, and the hero frame scores 7 or more in [review](review.md).
