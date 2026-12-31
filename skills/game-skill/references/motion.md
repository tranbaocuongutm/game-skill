# 6 Move

## Nothing appears, nothing vanishes

For each thing on screen answer: who does it and why, where it came from, what the pose and held tool are, what changes, where it goes. An empty answer means it is not finished.

| Thing | Arrives | Leaves |
|---|---|---|
| Person, animal | walks in from the edge or a door | walks out, goes indoors |
| Goods | carried or driven in, put down | picked up, eaten, driven off |
| Money | handed over | carried away, then counted |
| Building | foundation, frame, walls, roof | damaged, ruined, cleared |
| Plant | planted, grows by stages | cut, leaves a stump |

- The result comes **after** the action: the coin counts when the hand lets go, not on the click.
- Allowed to fade: interface marks attached to a person or thing. Also anything off screen.
- Slow device: fewer things, never missing steps.

To find gaps, search the code for every `push`, `spawn`, `remove`, `queue_free`, `visible =` and check each one against the table.

## Poses, not frames

How to draw them: [action](action.md). How to time them: [animate](animate.md).

Store a few key poses as data: time 0 to 1, hand and foot targets, lean, hip height. Solve elbows and knees with two-bone IK and ease between poses. One file of poses serves every outfit and body.

- Walk and run follow **distance travelled**, not time. Feet then never slide.
- Anticipate, act, follow through. A hit is about 80 ms of wind-up, 40 ms of contact, 200 ms of recovery.
- Offset each character's phase, so crowds do not march.
- Turning goes through a three-quarter view, not a mirror flip.

## Weight and impact

| Effect | Amount |
|---|---|
| Squash and stretch | 5 to 15%, volume kept |
| Hit stop | 40 to 90 ms |
| Screen shake | 2 to 8 px, dies in 0.25 s, can be switched off |
| Particles | from the contact point, along the force |
| Sound | on the contact frame, not the start |

## Depth

Sort by the **feet**, in one place, for everything: people, props, buildings. Something people walk *into* (a stall, a pen) is two pieces, back and front, with people between. Exceptions scattered through the code are where overlap bugs live.

## Camera

- One owner. Everything else sends requests.
- Look ahead in the direction of travel, up to about 12% of the screen width.
- Smooth independently of frame rate. Cut on teleport, never slide across the map.
- Move the camera in whole pixels for pixel art.

## Done when

You captured the **middle** of each action, not only its end, and a test steps the simulation and fails if anything appears or vanishes in view without a door, a vehicle or a hand near it.
