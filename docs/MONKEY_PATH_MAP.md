# Per-character path map (2026-12-19, in progress)
Sources: uProf recordings logs/uprof/1219_1827 (4 / 23 / 28-chased live monkeys), call recording logs/callrec/user_1219_1702_2 (free-play load + some play).
Counts marked * come from a recording that includes loading: use them per call, not per frame.

## Cost on the game thread, ms per frame [CONFIRMED uProf; family grouping by address INFERRED]
| Family | 4 | 23 | 28 chased | growth 4->23 |
|---|---|---|---|---|
| Other game code (0x10-0x6x) | 3.21 | 4.52 | 5.52 | +1.31 |
| Model draw setup (0x3AD-0x3BD) | 1.48 | 2.48 | 2.91 | +1.00 |
| VU0 programs | 0.60 | 1.53 | 2.04 | +0.93 |
| Matrices (441F40/441F70/23D694, 3BD538/3BD690) | 0.36 | 0.75 | 0.83 | +0.39 |
| Animation sampling (0x3AA-0x3AC) | 0.14 | 0.53 | 0.65 | +0.39 |
| Collision library (0x3BE-0x3C2, 3BD3B0) | 0.18 | 0.52 | 0.74 | +0.34 |
| Call/runtime overhead (all families) | 2.15 | 3.54 | 4.60 | +1.39 |
Whole thread: 12.8 / 20.1 / 24.5.

## Chains
1. Animation: 3AAE70 loops over channels -> 3ABF68 -> 3ABE60 -> 3ABDB8 -> 3ABBD0 (keyframe pair) -> 3AB950/3AB930 (unpack); 3ABA20 -> 3BDDE0 or 3AC370 (slerp). About 8-11 guest calls per channel*.
2. Bone matrices: 23CE90 -> 23D694: 441F40 + 441F70 once per bone (about 20 per call*).
3. Draw: 269800 -> 2692DC (one model) -> 3AEF08/3AEEA8, 3B45E8 -> 3B4E80, 3B4818, 3B4A60 -> 3B5508 -> 3BBB50/3BB8E8/3B57C0/3B5890. VU0 skin programs are started by 3BA2A0 (8 places), 3BA898 (4), 3B4A60, 3BD690, 3BE100.
4. Level collision (NOT animation; earlier note was wrong): 2446AC/2450AC/244E9C -> 243610/243878/243B6C -> 3BFE60/3BFED8/3BFDE8 -> 3BFBF8 -> 3BF9A0 (recursive box-tree walk, box test through a callback: 3C1E70 segment-box, 3C1D18 box-box; leaf 3BE940 -> 3BE658). 3BF9A0 is the single fastest-growing guest function (0.13 -> 0.41 -> 0.58).

## Not a monkey cost
435E80/1DD010 (+630 calls per frame in the load recording) = loading code polling the disc transfer.

## Why the slow spot is slow [CONFIRMED logs/callrec/play_1219_2019_2..4, seaside free play]
Calls per frame, standing still:
| | wall, 6 live | slow spot, 6 live | slow spot, caught |
|---|---|---|---|
| All calls | 44047 | 74643 | 55271 |
| Character models drawn (2692DC, includes the player) | 1 | 6 | 1 |
| Animation channels sampled (3ABF68) | 60 | 390 | 92 |
| Animation sampling calls | 1254 | 6688 | 1900 |
| Matrix calls | 3626 | 6974 | 4783 |
| Model draw setup calls | 9565 | 24258 | 20047 |
| Collision calls | 2576 | 3246 | 2555 |
| Everything else | 27025 | 33477 | 25986 |
- Monkeys out of view are updated (571834 runs 6 times per frame) but not drawn, and almost no animation is sampled. In view: about 60 channels and 3900 calls each per frame.
- After catching: monkey updates 0. The counter still said 1 live (ape_sea_10), so that counter can include a dead object.
- The slow spot's scenery is heavy by itself: 3B45E8 runs 67 times per frame without monkeys (66 from 26831C scenery, 1 character).

## Rewrite targets
| Target | Calls per frame at slow spot | Size |
|---|---|---|
| A. 3AAE70, sample one whole pose (18 functions) | 6021 (1607 caught) | 1223 instructions |
| B. 3B45E8, set up one model for drawing (80 functions) | 16472 (13547 caught) | 5393 instructions |
Together 30% of all calls at the slow spot. A first (small, self-contained), then B (bigger gain, also helps scenery and wide views).
Acceptance: output memory identical to the original in a compare mode; then uProf at the slow spot in free play and with about 20 spawned monkeys. Replacements go through registerFunction in runtime .cpp files: no full rebuild.
## Draw setup blocks, inclusive estimate (2026-12-20)
Self times: uProf logs/uprof/1219_2356/2 (17 monkeys, native pose and skin on). Split over callers by call share from logs/callrec/play_1219_2019_3 (other scene, 6 monkeys), plus a share of the call overhead. [INFERRED: estimate, not a direct measurement]
| Block | ms/frame |
|---|---|
| 3B45E8 whole tree | 2.3 |
| 3B4818 / 3B4A60 (mesh groups, overlap with the rows below) | 1.1 / 1.0 |
| 3B5048 / 3B5508 (batch loops) | 0.9 / 0.5 |
| 3BBB50 (material and pass setup) | 0.9 |
| 3BEE20 (level collision, not drawing) | 0.7 |
| 3B9310 (texture/packet lists) | 0.4 |
Order: 3BBB50, then the batch loops around it; collision is a separate small candidate.
