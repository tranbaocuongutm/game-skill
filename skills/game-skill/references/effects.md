# Attack, skill and dialogue effects

Goal: the player feels the hit, still sees the fight, and knows who speaks.

![Sixteen attacks: slash, thrust, smash, punch, volley, bomb, fire, ice, lightning, wind, beam, water, poison, gravity, shield, heal](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/attacks.gif)

## Every effect has five moments

| Moment | Time | What is seen |
|---|---|---|
| **Warning** | 0.2 to 0.6 s, enemy longer | body winds up, light gathers, ground is marked |
| **Release** | 1 to 2 frames | the brightest shape, close to the hand |
| **Travel** | 0 to 0.3 s | a head that is bright, a tail that is dark |
| **Hit** | 2 to 4 frames | white flash on the victim, star, freeze of 0.05 to 0.12 s |
| **After** | 0.3 to 0.8 s | sparks, smoke, crack: smaller, darker, slower |

Damage counts on the first frame of **Hit**, never later. The victim answers: leans away, slides, flashes.

## Drawing

- **Three layers:** dark colour outside, pure colour, near-white core. The core is smallest and goes first.
- **Shrink, do not fade.** Thin out and break apart. Half-transparent mist looks cheap in flat art.
- **Shape names the element:** fire licks up, ice is straight and pointed, lightning bends sharply and flickers, water is round and falls, poison bubbles, wind turns, gravity pulls inward. It must read in grey.
- **A blade trail is a sickle:** thick at the head, the tail catches up. It follows the path of the tip, not a circle around the body.
- **Friend and enemy** differ in colour family in the whole game. Danger on the ground is never covered by anything pretty.
- **Size is importance:** normal hit under 1 body, skill 2, final skill the screen, for at most 1 second.

## Casting a skill

![A skill from button to smoke: circle, name band with face, dash, hit, falling health bar](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/skill.gif)

1. **Button** jumps at once, before anything else. Cooldown wipes clockwise with a number; when ready, one ring.
2. **Gather:** circle under the feet, particles move **inward**, world darkens to 40%. The world, not the interface.
3. **Cut-in** (rare skills only): band with face, name, speed lines, 0.6 to 0.9 s. Can be skipped, and is short the second time.
4. **Strike:** 1 white frame, then 2 to 3 trails from different angles, not all at once.
5. **Numbers** jump above their size and settle; the largest is last. Critical: other colour **and** size.
6. **Health bar** drops at once; a pale part follows after 0.4 s.
7. **Return:** the light comes back, the body walks or jumps back. Nobody teleports.

Whatever can be interrupted must show it: circle breaks, particles fall.

## Dialogue

![Speech bubble, letters one by one, feeling, choice, answer](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/talk.gif)

- The bubble grows **out of the speaker**, 5 to 10% too far, and settles: 0.15 to 0.25 s. Closing takes half as long.
- 30 to 45 letters a second, a pause of 0.1 to 0.2 s after comma and full stop. First press shows all, second goes on. Never the reverse.
- Break the lines **before** typing, or words jump. Size the box for the longest language.
- Speaker nods lightly while letters arrive, the listener is still. A feeling (!, heart, drop) comes 0.2 s **before** the answer.
- Arrow moves only when waiting for the player. Choices come one after another, 0.05 s apart; the chosen one blinks, the rest leave.

```gdscript
label.text = tr(line)
label.visible_ratio = 0.0
var tw := create_tween()
tw.tween_property(label, "visible_ratio", 1.0, label.get_total_character_count() / 38.0)
```

## Rewards

![Damage numbers, level up, item, coins that fly to the counter](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/popups.gif)

Coins burst, wait 0.2 s, fly to the counter in an arc; the counter jumps for **each** and counts then, not before. The true amount is saved at once.

## Build and budget

| Way | For |
|---|---|
| Baked frames in the atlas | trails, stars, explosions: 8 to 16 frames, no surprise in cost |
| `GPUParticles2D`, or `CPUParticles2D` on weak web | sparks, smoke, dust: 8 to 40 each |
| Shader on one quad | beam, shield, circle, cooldown |
| Tween | boxes, numbers, bars |

- Pool them, and show each once behind the loading screen, or the first one stutters.
- Large transparent quads cost more than many small ones. Cap the number alive; drop the oldest sparks first, warnings never.
- Shake: under 1% of the screen height, gone in 0.3 s, can be switched off. No more than 3 flashes a second, see [access](access.md).
- A pure function `draw(name, from, to, ground, t)` gives the same picture for the same `t`: it can be tested, baked and scrubbed. All sixteen are in `kit/src/fx.rs`.

```bash
cd kit && cargo run --release --example effects -- /tmp/fx
```

## Done when

Paused at any moment you can point at attacker, victim and danger. With sound off a stranger names each element. Twenty effects at once stay inside the frame budget on the weakest target.
