# 8 Review

Goal: judge the picture as a stranger would, and leave with at most three fixes.

## Capture

Fixed seed, fixed time, 960x540. Take: the busiest moment, the emptiest, the middle of an action, a dialog on the smallest screen. Combine them into one sheet.

## Numbers first

`game-kit audit shot.png`: weak contrast, nearly one colour, or too many colours are cheap to detect. Fix those before spending tokens on looking.

## Then score, 0 to 10 each

| | 3 | 7 | 10 |
|---|---|---|---|
| **Reads** | must search for the player | found in a second | found at 64 px |
| **Values** | all mid-grey | three clear layers | light leads the eye |
| **Colour** | many unrelated | one palette | accent only where it matters |
| **One hand** | mixed line, light, scale | small slips | could be one artist |
| **Depth** | flat, things float | shadows, overlap | air between layers |
| **Life** | frozen | main things move | every region breathes |
| **Truth** | things pop, float, clip | rare slips | each thing has a reason |

Rules for honest scoring:

- Describe what **is** in the image before judging it. If you cannot say where the light comes from, neither can the player.
- Each score names a place in the picture. "Nice colours" is not evidence.
- Score against the hero frame, not against the last attempt.
- Any 4 or lower blocks release, whatever the average.
- The author is a poor judge. Where possible use a fresh agent that sees only the picture and this page.

## Fix

Take the **lowest** score, make one change, capture again, compare. Stop when all are 7 or more, or when three rounds bring no gain. Then the idea is the problem, so return to [sketch](sketch.md).

| Looks | Usually |
|---|---|
| Flat | values too close; darken the characters, lighten the back |
| Cheap | mixed line widths or scales; one light direction |
| Dirty | grey shadows; shift them to blue |
| Busy | detail everywhere; remove half from the background |
| Floating | no contact shadow, or anchor not at the feet |
| Blurry | scaled up, or half-pixel positions |
| Shimmering | scaled down without mipmaps |
| Dark rims | transparent pixels are black; fix the alpha border |

## Report

`Reads 8 · Values 5 (house and sky same grey) · ... -> fix 1, fix 2, fix 3`. One line, then the image.
