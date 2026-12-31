# Balance and economy

Goal: choices stay interesting from the first hour to the last, shown by simulation, not by feeling.

## Draw the flow

`source -> pocket -> sink`. For each resource: where it comes from, what it is for, what stops it piling up. A resource with no sink becomes worthless; one with no source stops the game. Start with one or two; each further one must create a new decision.

## Curves

| Shape | Use for | Feels |
|---|---|---|
| linear `a + b*n` | early prices, health | steady |
| power `a * n^1.5` | most progress | slowing, fair |
| exponential `a * 1.15^n` | idle games, long tails | a wall unless income grows as well |
| S-curve | skills, difficulty | slow, quick, full |

Tune **time**, not prices: decide "the next upgrade every 2 minutes, later every 8", then price = income x time. Write the wished times in the data file beside the prices.

## Compare options

Give everything a cost in one unit, such as seconds of play. Value / cost should lie within about 20% between options, and each should be the best **somewhere**. Counters (A beats B beats C) are stronger than equal numbers.

## Chance

- Players feel 80% as "nearly always" and remember the misses. Show true odds.
- Limit bad luck: raise the chance after each miss, or draw from a shuffled bag.
- Random *before* the decision (which cards you hold) is interesting. Random *after* it (did the hit land) frustrates.

## Simulate

Run the core without graphics, with bots: **random**, **greedy**, **careful**. 1,000 games each, then look at:

| Measure | Alarm |
|---|---|
| time to each milestone, median and worst 5% | more than 2x the plan |
| share of wins per option | over 60%, or never chosen |
| resources in hand over time | grows without end, or zero for long |
| greedy against careful | no gap: skill does not matter |
| random bot wins often | decisions do not matter |

A bot finds broken numbers. Only people find boring ones.

## Change

One value at a time, by a factor of 2, then 1.5, then 1.2. Write down value, reason and result. After release prefer raising the weak to cutting the strong: people keep what they earned.

## Done when

The simulation table is in the repo and runs in CI, no option is always right, and the wished times are met within 25%.
