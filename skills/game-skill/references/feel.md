# Controls and feel

Goal: the player forgets the controls. This is worth more than any effect.

## Response

- Something visible within **100 ms** of each press, and for action games within 50 ms.
- Read input as late as possible, act in the same frame.
- Animation follows the control, never the other way round. The start of an attack may be cancelled by a dodge.

## Forgiveness

The game should do what was *meant*:

| Trick | Typical |
|---|---|
| Jump still works after leaving an edge | 80 to 120 ms |
| Press remembered before landing | 100 to 150 ms |
| Short press, low jump | cut upward speed by half on release |
| Corner correction | slide up to 4 px around an edge |
| Hit boxes | the player's smaller than the picture, pick-ups larger |
| Aim help on gamepad and touch | slow down near targets |
| Drag threshold on touch | 8 to 10 pt before a tap becomes a drag |

## Movement

Design in the units you feel, then calculate:

```
gravity = 2 * height / time_to_top^2
jump_speed = 2 * height / time_to_top
```

Fall 1.5 to 2 times faster than you rise. Reach top speed in 60 to 120 ms, stop in 40 to 80 ms. Slower feels like ice, instant feels like a cursor.

## Devices

- Actions have names (`jump`), devices are mapped to them. All can be remapped.
- Switch prompts to the device used **last**, at once.
- Stick: radial dead zone about 0.15, and a curve for fine aiming.
- Touch: the thumb hides what is under it. Controls at the lower edges, the stick appears where the thumb lands, nothing needs two fingers of one hand.
- Each action needs **one** main input. Holding, double tapping and combinations are extras.
- Vibration: short, for contact, with a switch.

## Impact

See the table in [motion](motion.md). Add effects one at a time and stop when the action becomes hard to read. Feel comes from **contrast**: if everything shakes, nothing hits.

## Tune

Put every value on a slider that works while the game runs. Record one input sequence and replay it against each version, so you compare the tuning and not your hands. Then give it to someone with no explanation.

## Done when

With every effect off and grey boxes only, moving around is still pleasant for a minute.
