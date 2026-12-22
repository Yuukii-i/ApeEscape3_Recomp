# Performance audit, 2026-12-19

Goal: 60 fps on Silent. Limiter: the GameThread (96% busy in seaside and western, about 18 ms per frame with the PGO exe;
60 fps needs under 16.7 ms with room to spare). Profile: logs/prof_ps2EntryRunner_pgo_1219_0021_hot.txt.
GameThread self time (seaside): translated game code 40%, call/checkpoint/address bookkeeping ~15-16%, VU0 programs
and their call setup ~6-8% [estimate from named entries], IOP sound processor ~2%, rest spread thin. Gains below are estimates
unless marked measured.

## Package A: runtime .cpp only, same behaviour (task OPT1, short build)
| # | What | Evidence |
|---|---|---|
| A1 | `genericConfigStubThunk` does an unordered_map lookup on every call of a replaced function; use a flat array indexed by address | 0.3% self + lookup cost |
| A2 | `dispatchGuestBranch`: replay/probe checks and the 0x120000 region logging run on every call; move them to one cold path | 2.1% self |
| A3 | `EeScheduler::checkpointDue`: cold cases (thread-cache miss, main-loop case, batch expiry) out of line, short hot path | 2.6% self |
| A4 | `executeVU0Microprogram`: clears and checks probe data on every call; move probe work to a cold function | 0.6% self |
| A5 | `Load128/Store128/Load32/Store32`: scratchpad fast path first, probes and try/catch in a cold function | ~2% self together |

## Package B: headers, full rebuild (task OPT2, overnight)
| # | What | Evidence |
|---|---|---|
| B1 | Two leftover debug checks on every guest store (`g_ps2wwLen` PROBE-WW1, `g_an1` PROBE-AN1) and one on every float op: compile out by default | ps2_runtime.h:246, ps2_runtime_macros.h:434-439, 599-611 |
| B2 | `isSpecialAddress` is called as a real function: put the `addr < 32 MB` test in the READ/WRITE macros, slow side in one out-of-line helper | 1.9% self, plus code size in all guest code |
| B3 | `ps2Dcall`: fewer checks per call (slow-mode flag, null ctx, table bounds) | 6.5% self |
| B4 | Inline countdown before calling `eeCheckpointDue` | 3.1% self with checkpointDue |
| B5 | Bug fix in the same rebuild: PS2 rules for float compares and square roots (docs/ISSUES.md batch) | issue 12 confirmed; 11 and 20 possible |

## Package C: shape of the translated code (DEMOTED after measuring, 2026-12-19)
- The first version of this section was WRONG: it said every instruction is an entry point. The sample only showed that every `case`
  is registered. Full count (23180 functions): 410638 cases for 1370068 instructions (30%). Only 1213 functions (5%) have a
  case on more than 90% of their instructions; 19313 have fewer than 30%.
- In the profile, such dense functions are about 1.0-1.1% of the thread out of the 8% covered by listed game functions (plus
  sub_003BF9A0, 88% dense, 1.5-2.4%). Expected gain from pruning is therefore small, likely 1-2% of the thread [estimate].
- tools/lean_hot.py (task OPT3) is written and dry-run only, NOT applied. Dry run: useful on 4 of the 12 listed functions (3bf9a0,
  52028c, 4dd1ec, 16ba50), no effect on 6, skipped 2.
- Register caching (phase 3 of CODEGEN_PLAN.md) stays untested; it would have to pay off in ordinary functions too.
## Later, separately
- IOP stepping in larger batches (timing change, can affect music: needs its own test).
- Memory in levels, 2.4-3.3 GB: breakdown with PS2X_MEM_LOG=1.
- TV studio slowdowns: not CPU-limited in the recording, look at GPU and frame pacing.
- PGO retraining: last (user decision).

## Rules
Order: measure A in game, then B (one overnight rebuild), measure, then PGO. C only if B is not enough.
Compare against ps2EntryRunner_pgo_base1218.exe. recomp_source has uncommitted local edits: snapshot before C.
