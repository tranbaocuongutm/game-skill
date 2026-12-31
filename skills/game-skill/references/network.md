# Multiplayer and servers

First ask whether you need it. It roughly doubles the work, and an empty lobby is a dead game. Cheaper ways to be together: daily seeds, ghosts, shared scores, gifts, turns by message.

## Choose

| Game | Model | Note |
|---|---|---|
| Turns, cards, board | server keeps the state, clients send moves | easiest, allows long gaps |
| Slow shared world | server state, clients smooth it | 5 to 10 updates a second |
| Action, few players | server authority with prediction | 20 to 60 a second, the hardest |
| Fighting, 2 players | rollback | needs a deterministic core |
| Strategy, many units | lockstep: send only commands | deterministic on all machines |
| Co-op with friends | one player hosts | needs a relay; the host can cheat |

## Rules

1. **The client asks, the server decides.** "I want to buy 3", never "I now have 300".
2. Check every message: size, type, range, rate, ownership, order. Assume it was written by an attacker.
3. Secrets stay on the server. Do not send hidden cards or players behind walls.
4. Each action carries an id, and doing it twice has the effect of once. Networks repeat things.
5. Time is the server's. Clients' clocks lie.
6. Protocol version in the first message, with a kind answer for old clients: "please update".

## Smooth in spite of delay

- Others: draw them about two updates in the past (100 ms at 20 a second, 300 ms at 7), between two known states.
- Yourself: move at once, keep unconfirmed inputs, and when the server answers, start from its state and apply them again. Blend small errors, cut large ones.
- Hide delay with a wind-up animation or a sound, not with a spinner.

## Bandwidth

Send changes, only what is near, positions as 16-bit integers. Aim below 10 KB/s per player. JSON is fine for turns and wasteful for action.

## When it breaks

- Reconnect by itself: 1, 2, 4, 8 s with some randomness. The seat is kept for a minute or more.
- A bot takes over for who left. A server restart loses at most seconds.
- Test with 200 ms delay, 5% loss and a cable pulled out in the middle of a purchase.

## Server

Use a monotonic tick, one owner per room, state in memory and events in a database. Log who, what, when, without private content. Rehearse restoring the backup. Work out the monthly cost for 100 and for 10,000 players **before** building.

## People

Chat needs block, mute, report, a word filter and a person who reads reports. For children: ready-made phrases only. Names are chat too.

## Done when

Two real devices on different networks finish a session, one is unplugged and returns, and a modified client gains nothing.
