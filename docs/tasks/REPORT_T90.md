Task T90

## Summary
Fixed strict order mode (`orderOn`, FIX-T88) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`ps2xRdDraw`) so both strict mode and old mode share the same 3D/2D ingest and composition path when `chosen2dIdx >= 0`, while keeping repeat presents safe from 3D slot overwrites and adding self-heal against freezes.

## Changes (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, marked `// FIX-T90`)
1. **Unified selection & ingest (`ps2xRdDraw`, lines 3325-3736):**
   - Extracted `ringMin`/`ringMax` calculation and `pickOldMode` lambda so both modes enter the same `if (chosen2dIdx >= 0)` ingest block (lines 3463-3721) and share the `!g_rdGpu.hasCompleteComposition` early-return path (lines 3722-3735).
   - Old mode enters only when `g_rd3dSeq != g_rdGpu.last3dSeq || g_rd2dSeq != g_rdGpu.last2dSeq` and runs `pickOldMode()` unchanged.
   - Strict mode (`orderOn`) pops stale (`seq <= s_drawn2dSeq`) and excess (`size() > 2u`) entries, then drops any queue front whose `mainRanges` are not covered by `rdRingCoversRanges(ringMin, ringMax, ...)`. If a covered entry remains, it moves it to `g_rdGpu.frames2d[0]`, sets `chosen2dIdx = 0`, `v3nNew2d = true`, and resets `s_orderRepeatPresents = 0u`.
2. **3D upload in strict mode:**
   - When `chosen2dIdx >= 0` and `g_rd3dSeq != g_rdGpu.last3dSeq`, lines 3465-3709 compute `activeOrder` and `ring3dCount`, swap `g_rd3dRing[idx]` into `g_rdGpu.pendingVerts[idx]`/`pendingIndices[idx]`/`slots[idx]`, mark `pendingUpload[idx] = true`, run FG3 interpolation prep if enabled, and update `g_rdGpu.last3dSeq = g_rd3dSeq`.
   - Lines 3779-3784 execute `uploadRdSlot(...)` for every slot with `pendingUpload[idx]`.
   - Lines 3710-3719 update `g_rdGpu.last2dSeq = g_rd2dSeq` while preserving `if (!orderOn || selfHeal)` so `frames2d[0]` from the queue is not overwritten by `g_rd2dFrames[0]`.
   - `needRealign = true` (line 3720) enables the composition block (lines 3867-4166), updating `drawBatches`, `local2dScratch`/`local2dBatches`, `s_drawn2dSeq`, `s_drawn3dSeq`, `g_rdGpu.hasCompleteComposition = true`, and `g_rdPinnedSlots`.
3. **Repeat present behavior in strict mode:**
   - When no covered entry is available in `g_rdOrderQueue` (and self-heal does not trigger), `chosen2dIdx` remains `-1`.
   - `g_rdGpu.frames2d[0]` is not modified, the `if (chosen2dIdx >= 0)` 3D/2D ingest block is skipped (preventing `g_rdGpu.slots` overwrites even if `keepCapped` unpinned slots), `needRealign` remains `false`, and the existing `drawBatches`/`local2dBatches` are re-drawn with `picWhy = kPicWhyKeep`, `pic3dSeq = s_drawn3dSeq`, `pic2dSeq = s_drawn2dSeq`.
4. **Self-heal (`s_orderRepeatPresents`, lines 3231, 3287, 3301, 3439-3455, 3712, 3834, 4076):**
   - When strict mode repeats while `g_rd2dSeq != g_rdGpu.last2dSeq`, `s_orderRepeatPresents` increments. Once `s_orderRepeatPresents > 8u`, `pickOldMode()` is invoked; if it selects a frame (`chosen2dIdx >= 0`), `selfHeal = true` allows `g_rd2dFrames` copy at line 3712 and records `picWhy = kPicWhyKeep` at line 4076.
   - `s_orderRepeatPresents` is reset on `g_rdOrderResetPending`, `g_rdNeedGpuReset`, `!orderOn`, `g_rd2dSeq == g_rdGpu.last2dSeq`, or when a frame is consumed/self-healed.

## Verification
- Re-read `ps2xRdDraw` around all edited regions in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: braces balanced, no variable used before declaration, no duplicate declarations, and all early-return paths call `recordPicOrder`.
- No build or runtime commands were executed per instructions.

STATUS: DONE
