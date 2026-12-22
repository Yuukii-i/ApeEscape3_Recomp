Task T127

## Summary of Changes

All edits were made exclusively in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (no headers modified, no build or game run performed):

1. **FIX-T127 (`PS2X_RD_TVFX`, default on, `0` = old)**:
   - Added `rdTvFxOn()` reading `PS2X_RD_TVFX` (default enabled unless `PS2X_RD_TVFX=0`).
   - In the `FEAT-RD36` tail-clear loop (`ps2xRdDraw`), before truncating `n2d = k`, scans batches `m = k + 1 .. n2d - 1` for any textured batch (`(prim >> 4) & 1`) with `tbp0 == 0xE00` and `psm == 0` whose clamped bbox has width `< 0.98 * vpW` or height `< 0.98 * vpH`. When such a batch exists after clear `k`, truncation at `k` is skipped (`continue`), preserving the non-full-screen `0xE00` quads while keeping existing behaviour for full-screen `0xE00` blends.

2. **Texture Sampling Check for Kept `0xE00` Batches (Answer to #2)**:
   - Nothing in the default configuration fills `tbp0 == 0xE00` (`psm == 0`) with our rendered screen.
   - No texture substitution was added because existing mechanisms cannot supply the last presented image for these quads with a small change in `rd_view.cpp` alone. What is missing:
     1. `rdFbTexOn()` (`PS2X_RD_FBTEX`) and `rdFbTexCtOn()` (`PS2X_RD_FBTEX_CT`) are both off by default (`0`), so `s_prevTexId` is never populated and `psm == 0` is rejected by `isRdFbTexDisplayBatch`.
     2. `findRdSnapTex` requires `rdSnapOn()` (which depends on `PS2X_RD_FBTEX=1`) and relies on `ps2xRdNoteSnapshot(0x70, w, h)` being called from outside `rd_view.cpp`; additionally, `s_snapSlots` only captures when `drawn3dThisFrame > 0u && !palDrawnThisFrame`.
     3. `isRdFbTexDisplayBatch` requires `ps2xRdIsFbFeedback(b.texSerial)` and `page` (`0x70`) to be in `ps2xRdFbPageRanges` with `ps2xRdIsDisplayFbp` true.
     4. `isRdCopyBufSkip` only matches full-screen (`>= 0.80 * vpW * vpH`) quads.
     5. `s_prevTexId` is overwritten at the end of every frame (unless frozen, e.g., via `palDrawnThisFrame`), so without freezing when the TV power-off shrink begins, subsequent shrink frames would sample the already-shrunk black frame instead of the original scene.
     6. Without `PS2X_RD_FBTEX=1` (or an external snapshot trigger), `ps2xRdGetTextureForBatch` falls back to GS VRAM at `0xE00`, which does not hold the host-rendered image because the `screen -> 0xE00` copy batch was skipped as `skip-fbFeedback` and GS VRAM does not contain the host backbuffer.

3. **PROBE-T127 (`PS2X_RD_TVLOG=1`, capped at 600 lines) & `logFbCandidate` Fix**:
   - Hoisted `rdTvLogOn()` and shared `rdFindNonFullE00Batch` + `s_tv127Lines` (600-line cap across `[tvpub]` and `[tvdraw]`).
   - **(a)** In `ps2xRdPublish2D` (before `g_rdOrderPendingQueue` / `drainRdOrderPendingLocked`), if the published composition contains a textured `tbp0 == 0xE00` batch with non-full-screen bbox, logs `[tvpub] seq=... batches=... bbox=x0,y0-x1,y1` and records `g_tvLastPubHasE00`.
   - **(b)** In `ps2xRdDraw`, for each such drawn/published seq or while the last published composition was such (plus 5 calls after), logs `[tvdraw] drawnSeq=... pubSeq=... keptPrev=0/1 why=... path=direct/classic n2d=before->after exit=...` across all exit paths.
   - Fixed `logFbCandidate` bbox bug: `by1` now uses `y1` instead of `y0`.

## Paths by Which a Published Composition Is Never Drawn

1. **`ps2xRdPublish2D` overwrite / queue overflow**:
   - In non-order mode (`PS2X_RD_ORDER=0`), `g_rd2dFrames[1]` is overwritten by `g_rd2dFrames[0]` on every publish; if multiple 2D compositions are published before `ps2xRdDraw` runs, intermediate ones are overwritten.
   - `g_rdOrderPendingQueue` caps at 6 entries (`while (g_rdOrderPendingQueue.size() > 6u) g_rdOrderPendingQueue.pop_front()`), dropping the oldest pending composition if 3D serials lag.
2. **`drainRdOrderPendingLocked` eviction / queue cap**:
   - Entries with `front.seq <= g_rdOrderLastQueuedSeq` are discarded.
   - Entries whose `mainRanges.front().first < pRingMin` (needed 3D serials already evicted from `g_rd3dRing`) are permanently popped and dropped.
   - `g_rdOrderQueue` caps at 3 entries (`while (g_rdOrderQueue.size() > 3u) g_rdOrderQueue.pop_front()`), dropping the oldest covered composition if `ps2xRdDraw` does not consume fast enough.
3. **`ps2xRdDraw` strict-order queue consumption**:
   - Stale entries (`seq <= s_drawn2dSeq`) are popped.
   - If `g_rdOrderQueue.size() > 2u`, the oldest entry is popped to catch up.
   - Any entry failing `rdRingCoversRanges(ringMin, ringMax, front.mainRanges)` at draw time is popped and discarded (`coverFail = 1`).
   - On self-heal (`s_orderRepeatPresents > 8u`), `pickOldMode()` jumps `s_drawn2dSeq` to `g_rd2dFrames[0/1]`, causing any intermediate queued compositions with `seq <= s_drawn2dSeq` to be dropped on the next call.
4. **`ps2xRdDraw` keep-previous / partial-reject (`wantKeepPrev`)**:
   - `rejectPartial` (non-order mode, `candSerials < 0.6 * s_avgMainSerials` for `< 4` consecutive frames) keeps the previous composition instead of adopting the new one.
   - `candDrawable3d == 0u && g_rdGpu.prevDrawn3dCount > 0u` triggers `wantKeepPrev` for up to 3 consecutive presents (`s_consecKeptPrev < 3u`). In `orderOn` mode, `g_rdOrderQueue.pop_front()` has already removed the composition from the queue into `g_rdGpu.frames2d[0]`, and `wantKeepPrev` discards it without drawing or advancing `s_drawn2dSeq`—directly dropping pure-2D transition frames (such as TV power-off shrink frames) after a 3D frame.
5. **GPU reset / empty draw**:
   - `g_rdNeedGpuReset` clears `g_rdOrderQueue` and `g_rdOrderPendingQueue`.
   - `!g_rdGpu.shaderReady || (!hasDrawable3d && !hasDrawable2d)` returns early without drawing.

STATUS: DONE
