Task T154

## Summary of Changes
1. **`PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc`** (`// PROBE-T154`):
   - `rdSerialsCanMerge(uint32_t s0, uint32_t s1)`:
     - Added static one-time `PS2X_RD_MERGE_LOOSE=1` check (`s_loose`, default `false` = strict).
     - Strict mode (default): returns `false` and increments `g_rdMergeUnk` (relaxed atomic) if either `ps2xRdLookupState(s0, ...)` or `ps2xRdLookupState(s1, ...)` fails. When both succeed, compares `prim & ((1ull << 6) | (1ull << 4))` (`ABE|TME`), `alpha`, `test`, `frame`, `zbuf`, `tex0`, `tex1`, `clamp`, `texa`, and `fba`; any difference increments `g_rdMergeDiff` and returns `false`.
     - Loose mode (`PS2X_RD_MERGE_LOOSE=1`): restores the previous behaviour (returns `true` if either `ps2xRdLookupState` fails, and omits `tex0` and `texa` from the state comparison).
   - `scene::onFlush()` (non-lean path) and `scene::pushLeanBatch()` (lean path):
     - Both cross-serial merge sites already increment `g_rdMergedSpan`; added `::g_rdMergeOk.fetch_add(1u, std::memory_order_relaxed)` alongside `g_rdMergedSpan` so cumulative `merge_ok` is preserved independently of `g_rdMergedSpan.exchange(0u)` in the 5-second `[rd]` log.
   - Added `extern` declarations for `g_rdMergeUnk`, `g_rdMergeDiff`, `g_rdMergeOk`.

2. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`** (`// PROBE-T154`):
   - Defined `std::atomic<uint64_t> g_rdMergeUnk{0}`, `g_rdMergeDiff{0}`, `g_rdMergeOk{0}`.
   - `csLogFrame(...)` (gated by `PS2X_CSLOG=1`):
     - Added `merge_unk,merge_diff,merge_ok` as the last three columns of `logs/cs_frames.csv` (header and row output, cumulative values).
     - Printed `[rdmerge] unk=%llu diff=%llu ok=%llu\n` to `stderr` once per second in the existing `s_lastFlush` 1-second block.

## Functions Touched
- `rdSerialsCanMerge` (`vu/vu1_func.inc`)
- `scene::onFlush` (`vu/vu1_func.inc`)
- `scene::pushLeanBatch` (`vu/vu1_func.inc`)
- `csLogFrame` (`render/rd_view.cpp`)

## Other Batch-Merge Sites Checked
- **Lean path (`scene::pushLeanBatch` in `vu/vu1_func.inc`)**: Merges consecutive `f.rdBatches` across `kickSerial`s using `rdSerialsCanMerge(last.kickSerial, kickSerial)` (alongside parsed `alpha`, `test`, `frame`, `zbuf`, `prim`, `tex0`, `clamp`, `tex1`, `texa`, `fogcol`, `caster`, `vpS`, `vpO`, `camHash`). Covered by the `rdSerialsCanMerge` fix and `g_rdMergeOk` counter.
- **Non-lean path (`scene::onFlush` in `vu/vu1_func.inc`)**: Merges `t_rdBatches` across `kickSerial`s using `rdSerialsCanMerge(last.kickSerial, g.kickSerial)`. Covered by the `rdSerialsCanMerge` fix and `g_rdMergeOk` counter.
- **3D state-cache merge (`pending3d` in `render/rd_view.cpp`, gated by `PS2X_RD_STATECACHE=1`)**: Merges consecutive `drawBatches` into `pending3d` *after* `ps2xRdLookupState(batch.kickSerial, ...)` has resolved all GS registers and texture/scissor/viewport/fog/blend/depth/colorMask states, and only when all resolved GPU states match; it does not merge on unknown/unmatched GS state.
- **2D batch merge (`draw2dUntil` in `render/rd_view.cpp`)**: Merges `local2dBatches` only when all parsed GS registers (`prim`, `tex0`, `texa`, `clamp`, `tex1`, `alpha`, `test`, `frame`, `zbuf`, `scissor`) and resolved `texId0` match.

STATUS: DONE
