Task T146

## A. Black screen (fix)

### Changes made (`// PROBE-T146`)
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - Extended `rdIsDofSkipBatch` (lines 497-531) to take `alpha` and `test`. When untextured (`((prim >> 4) & 1ull) == 0ull`), it now returns `true` when ALL of the following match:
    - ABE on: `((prim >> 6) & 1ull) != 0ull`
    - `ALPHA` `A=Cs(0), B=Cd(1), C=FIX(2), D=Cd(1)` with `FIX=0`: `(alpha & 0xFFull) == 0x64ull && ((alpha >> 32) & 0xFFull) == 0ull`
    - `TEST` `ATE=1, ATST=NEVER(0), AFAIL=FB_ONLY(1)`: `(test & 0x300Full) == 0x1001ull` (matches both `0x31001` and `0x51001`)
  - Updated the call site in `GS::queueDraw` (line 6663) to pass `ctx.alpha, ctx.test`. Because `isDofBatch` is counted into `g_ps2xCsDofMatchedTotal` (and dropped when `rdDofSkipOn()` is true, incrementing `g_rdDofSkippedCount`), these batches are counted as DoF matches and tied to `rdDofSkipOn()`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - Extended `rdIsDofSkipBatch` (lines 394-420) with `alpha` and `test` and the same untextured mask predicate.
  - Updated all three call sites in `rd_view.cpp`:
    - `isRd3dBatchDrawable` (line 3070)
    - `draw2dUntil` (line 6312, also increments `g_rdDofSkippedCount` and `cs2dDroppedThisFrame`)
    - `deferred2d` loop (line 8233, also increments `g_rdDofSkippedCount` and `cs2dDroppedThisFrame`)

### How the renderer would have drawn this batch (and whether it shows black)
In `emit2dBatch` (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`):
1. `atst == 0 && afail == 1` (`ATE=1, ATST=NEVER, AFAIL=FB_ONLY`) bypasses the early skip at line 6338 (`if (atst == 0u && afail == 0)`).
2. `alphaOnlyFix0` (line 5903) only matches `(b0.alpha & 0xFFull) == 0x68ull`, so it does not trigger for `0x64`.
3. `computeRdBlend` (line 1270, 1298) decodes `A=Cs, B=Cd, C=FIX, D=Cd` with `FIX=0` as `sfk = 2` (`SrcAlpha`), `dfk = 3` (`OneMinusSrcAlpha`), `eqk = 0` (`Add`), and `fixAlpha = 0.0f`.
4. `applyRdBlend` (line 1605) sets `setBlend(true, SrcAlpha, OneMinusSrcAlpha, One, Zero, Add, Add)`.
5. `atstVal` is forced to `1` (`ALWAYS`, line 5934) and `uFixAlpha` is set to `0.0f`.
6. Because `afail != 0` and `atst == 0`, line 6106 calls `rdApplyAfailWrites(1 /*FB_ONLY*/, ...)` (lines 1574-1580), enabling all RGBA channels (`fbmsk == 0`) and disabling depth writes, then draws the quad.
7. With `uFixAlpha = 0.0f` (line 5277), `finalColor.a = 0.0`, so RGB blending computes `0.0 * Cs + 1.0 * Cd = Cd` (RGB is unchanged) while alpha blending computes `1.0 * 0.0 + 0.0 * Ad = 0.0` (clearing destination alpha to 0).
- **Conclusion:** By itself, drawing this batch would **not** turn RGB black; it leaves RGB at `Cd` and zeroes destination alpha. It could only contribute to a black screen indirectly if a subsequent pass blends using `DstAlpha` (or `OneMinusDstAlpha` / `DATE`).

## B. Split frames (investigation + CSV instrumentation)

No `PS2X_RD_CUTFIX` change was made because static inspection alone does not prove which candidate causes the 365-437 3D / 104-120 2D split frames.

### Candidates (with file and line numbers)
1. **Unfiltered `wantClearCheck` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (lines 6775-6778, 6842, 6984-7090):**
   `wantClearCheck` does not check `ctx.frame.fbp` (e.g. whether it targets a display FBP vs an offscreen RT such as `0x150`). Any untextured full-screen draw with `!isFadeQuad`, `!(isDimOverlay && s_rdDimNoClear)`, `(!abe || alpha==0x44)`, `fbmsk` RGB=0, and `!noColour` sets `isFullScreenClear = true` and can record a mid-scene boundary.
2. **Multi-boundary split in `latchHostPresentationFrame` (`gs_frontend.cpp`, lines 3381-3539):**
   When `s_rdSplitOn && nQualBounds >= 2u`, a single host flip is split into multiple `ps2xRdPublish2D` calls (`boundary-cut-split`). If a mid-frame clear/copy creates an extra boundary, one published frame gets the first slice (e.g. 365-437 3D) and the next gets the remainder + 2D tail.
3. **No-cut hold flush (`nocut-flush`) in `gs_frontend.cpp` (lines 3347-3380):**
   When `nQualBounds == 0u` for 4 consecutive flips (`s_rdCutHoldStreak >= 4u`), it flushes whatever partial batches are in `s_rd2dBatches` and clears `s_rdBoundaries`.
4. **Display-FBP tracking & `rdNoteDispFbp` 4-slot ring (`gs_frontend.cpp`, lines 235-261, 401-431, 6789-6802):**
   `rdNoteDispFbp` retains up to 4 distinct FBPs seen on `DISPFB1`/`DISPFB2` writes; `wantCopyCheck` / `wantSwapArmCheck` rely on `s_censusDisplayFbp` or `ps2xRdIsDisplayFbp` to recognize swap copies into the display buffer and arm `s_rdCopyArmed` or emit `isCopyBoundary`.
5. **`orderOn` queue & disabled `rejectPartial` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (lines 3623-3739, 4306-4313):**
   In `orderOn` mode, `g_rdOrderQueue.size() > 2u` drops the oldest frame (line 3627), `!rdRingCoversRanges(...)` drops frames missing from the 24-slot 3D ring (lines 3629-3634), and `rejectPartial` (`< 0.6 * s_avgMainSerials`, line 4306) is explicitly disabled (`!orderOn`), so any partial `Rd2DFrame` published by `gs_frontend.cpp` is accepted as a full composition.
6. **Classic fallback (`gs_frontend.cpp`, lines 2943, 2995-3001):**
   When `useClassic` triggers, `rdResetBoundariesLocked()` resets all boundary and EMA state.

### Extra `PS2X_CSLOG` columns added (`render/rd_view.cpp`, lines 332-386, 9291-9294)
Added 12 per-frame columns to `csLogFrame` (`logs/cs_frames.csv`):
- `cand3d`: `g_rdGpu.drawBatches.size()` (3D batches in chosen composition before `isRd3dBatchDrawable` filtering)
- `n2d_total`: `g_rdGpu.local2dBatches.size()` (total 2D batches in chosen composition)
- `main_serials`: `g_rdGpu.lastMainSerialCount`
- `g_min`: `g_rdGpu.activeGMin`
- `seq2d`: `g_rdGpu.last2dSeq`
- `seq3d`: `g_rdGpu.last3dSeq`
- `chosen2d`: `chosen2dIdx`
- `cover_fail`: `coverFail`
- `order_q`: `g_rdOrderQueue.size()` (snapshotted under `g_rdMutex`)
- `pend_q`: `g_rdOrderPendingQueue.size()` (snapshotted under `g_rdMutex`)
- `self_heal`: `selfHeal ? 1 : 0`
- `pic_why`: `picWhy` (`0`=new, `1`=prev, `2`=partial, `3`=keep, `4`=empty)

STATUS: DONE