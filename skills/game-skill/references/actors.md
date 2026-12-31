# Characters that seem to think

Goal: behaviour that is readable, fair and cheap. Not clever: *believable*.

## Choose the simplest

| Method | For | Turns bad when |
|---|---|---|
| State machine | up to about 7 states: guard, animal | transitions multiply |
| Behaviour tree | sequences with fallbacks: soldier, worker | long memory is needed |
| Utility: score every action, take the best | daily life, many needs | nobody can explain a choice: log the scores |
| Planner | puzzles made of actions | expensive, surprising |
| Flow field | hundreds walking to one goal | many different goals |

A language model at run time is slow, costs money and is unpredictable. Use one to write lines and variants beforehand.

## Sense, decide, act

- **Senses are limited**: a view cone, hearing by distance, memory that fades. No reading of the player's true position.
- **Decide rarely**: 2 to 5 times a second, spread over the *simulation* steps: `id % n == step % n`, with n = steps per second / 3. Counting drawn frames would give each machine a different game.
- **Act each frame**, smoothly.
- Add 0.2 to 0.4 s of reaction time. Perfect reactions feel like cheating.

## Fair and readable

- Each attack announces itself: pose, sound, then hit. The bigger the hit, the longer the warning.
- Only one or two attack at once; the others circle, threaten, wait. Hand out attack tokens.
- The first shot after appearing misses.
- They *say* what they do ("Behind the crates!"). Players then believe in teamwork that is barely there.
- Losing sight: go to the last seen place, look around, return. Never teleport, never forget at once.

## Everyday life

Needs (hunger, sleep, work, company) rise and fall; places offer to fill them; the score is need x offer / distance. Give each person slightly different weights. **Reserve** the bench before walking there, or two will sit on it. Every task can be interrupted and leaves the world tidy: what is carried gets put down.

React as a crowd: one notices, turns, then the neighbours. By nature some help, some flee, most stare.

## Moving

- One path search, then follow it with steering. Do not search every frame.
- Limit searches per frame and queue the rest.
- Avoid others by side steps, and set who gives way. Stuck for 1 s: search again; for 5 s: choose another goal.

## Test

Run 100 actors for a simulated day without graphics. Fail on: stuck for long, two in one place, through walls, starved beside food, more than 2 ms per step. Draw goal, path and top three scores above the head in debug builds.

## Done when

A tester describes what a character wanted, and is right.
