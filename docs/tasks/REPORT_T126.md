Task T126

## Implementation
- File modified: `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (only; no headers touched), marked `// PROBE-T126`.
- Added env-gated `s_tvLogOn` (`PS2X_RD_TVLOG=1`, off by default, zero cost when off) and `logTvBatch` inside `ps2xRdDraw`, independent of `PS2X_RD_2DREASON` or any flag file.
- Filters on textured (`prim` bit 4), valid bbox from `g_rdGpu.local2dScratch` with centre within 24 units of `(0.5*fbSize[0], 0.5*fbSize[1])` in both axes, `width >= 0.25*fbSize[0]`, and `height <= 0.9*fbSize[1]`.
- Logs via `ps2xSafeLog`: `[tvlog] f=... fate=... tbp0=0x... tbw=... psm=... tw=... th=... fbp=0x... alpha=0x... prim=0x... test=0x... scissor=0x... bbox=x0,y0-x1,y1 fbFeedback=0|1 verts=...`.
- Deduplicates against the last 16 logged entries on `(tbp0, fate, rounded bbox)` and stops after 800 lines.
- Wired at all 2D fate points: `skip-allow2dIdx`, `skip-abeFilter`, `skip-texFilter`, `skip-count0`, `swirl-mask`, `sun-alpha`, `skip-fbFeedback`, `skip-copybuf`, `skip-pauseBlur`, `skip-atstNever`, `skip-ztstNever`, `skip-scissor`, `deferred-late` / `deferred-late-dim`, `skip-deferred-allow2dIdx`, `skip-deferred-scissor`, `drawn` / `drawn-texUnresolved` / `merged` in `emit2dBatch`, and `skip-tailClearDrop` / `skip-2dDisabled` in the post-loop remainder check.

## Places Where 2D Batches Can Be Dropped Before Reaching Any Fate Point
1. `ps2xRdPublish2D` / `drainRdOrderPendingLocked`: `g_rdOrderPendingQueue` drops oldest beyond 6 entries, `g_rdOrderQueue` drops oldest beyond 3 entries, and `drainRdOrderPendingLocked` drops frames whose `mainRanges.front().first < pRingMin` or `seq <= g_rdOrderLastQueuedSeq`.
2. `ps2xRdDraw` early return when `!g_rdEverPublished && !g_rdGpu.everUploaded`.
3. `ps2xRdDraw` (`orderOn` queue consumption): drops `g_rdOrderQueue` entries with `seq <= s_drawn2dSeq`, >2 queued, or `!rdRingCoversRanges(...)`.
4. `ps2xRdDraw` early return (`!g_rdGpu.hasCompleteComposition` when `chosen2dIdx < 0`).
5. `ps2xRdDraw` (`wantKeepPrev` when `candDrawable3d == 0u && prevDrawn3dCount > 0u` or `rejectPartial`): newly published 2D frame is not copied into `local2dBatches`/`local2dScratch` (previous 2D frame is kept).
6. `ps2xRdDraw` early return (`!g_rdGpu.shaderReady || (!hasDrawable3d && !hasDrawable2d)`).
7. `ps2xRdDraw` whole-pass guard `if ((!g_rdGpu.drawBatches.empty() || g_rdGpu.gpu2dVertCount > 0) && g_rdGpu.shaderReady)` skips the entire pass if false.
8. `s_nfStartOn` (`PS2X_RD_NFSTART=1`): sets `startIdx = prevCopy`, skipping `0 .. startIdx - 1` before entering `draw2dUntil` (though `i2d` starts at `startIdx`, so those are not visited in the loop).
9. Pre-collection filtering outside `rd_view.cpp` before `ps2xRdPublish2D` (tracked by `rtSkipped` and `pointLineSkipped`).

## Rules That Could Discard a Draw Sampling Displayed FB or 0xE00 Scratch (<=8 lines)
- `skip-fbFeedback` (`draw2dUntil`): discards textured 2D draws where `ps2xRdIsFbFeedback(b0.texSerial)` is true and `isRdFbTexDisplayBatch(b0)` is false.
- `isRdFbTexDisplayBatch` returns false if `PS2X_RD_FBTEX != 1`, `PS2X_RD_FBTEX_SUBST == 0`, `s_prevTexId == 0`, `psm` is CT32/24/16/16S (`0/1/2/10`) without `PS2X_RD_FBTEX_CT=1`, `tex0` page is not in a `ps2xRdIsDisplayFbp` range (e.g. `0xE00` scratch), or `dstFbp == page`.
- `skip-copybuf` (`isRdCopyBufSkip`): discards `tw==9 && th==9` draws covering >=0.80 of viewport whose `tbp0 == destFbp*32` is in `copyBufFbps` and `findRdSnapTex` returns 0.
- `skip-pauseBlur`: discards `psm==0` draws sampling a copy target when `pauseFrame` is active.
- `skip-atstNever` (`atst==0 && afail==0`), `skip-ztstNever` (`zte && ztst==0`), and `skip-scissor` (`!applyScissor`).
- `skip-2dDisabled` (`PS2X_RD_2D=0` or `gpu2dVertCount==0`/`vao2d==0`) or `skip-tailClearDrop` (if `n2d` is truncated at an earlier full-screen clear).

STATUS: DONE