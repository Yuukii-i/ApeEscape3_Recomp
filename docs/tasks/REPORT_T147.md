Task T147

## Summary of Changes (marked `// PROBE-T147`)

1. **Live switches (`PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`, `gs/gs_frontend.cpp`, `render/rd_view.cpp`)**:
   - **Insert** now toggles `g_ps2xCsSplitOff` (initialized from `PS2X_RD_SPLIT=0` and loaded via `g_ps2xCsSplitOff.load(std::memory_order_acquire)` on every publish in `gs/gs_frontend.cpp`, replacing static `s_rdSplitOn`).
   - **PageUp** now calls `ps2xRdOrderToggle()` (toggling `g_rdOrderMode` and setting `g_rdOrderResetPending`, which clears `g_rdOrderQueue` and `g_rdOrderPendingQueue` and resets `s_orderRepeatPresents` under `g_rdMutex` in `ps2xRdDraw`).
   - Removed the VIF1-sync (`g_ps2xCsVif1Sync`) and DoF-skip-off (`g_ps2xCsDofSkipOff`) key bindings from `ps2_sdl_platform.cpp` (their underlying code remains intact).
   - Updated the `[cs]` log line and window title to `[cs] split_off=%d classic=%d order_off=%d`.
   - Renamed CSV columns `sync_sw` -> `split_off` and `dofskip_off_sw` -> `order_off` in `csLogFrame` (`render/rd_view.cpp`).

2. **Additional `PS2X_CSLOG=1` CSV columns (`gs/gs_frontend.cpp`, `render/rd_view.cpp`)**:
   - Added `ps2xRdSetNext2dMeta(...)` (`.cpp`-only `extern` helper, no headers modified) called before `ps2xRdPublish2D`, storing `pub_in_flip`, `slice`, `cut_reason`, and `bounds` on `Rd2DFrame` and persisting the currently presented composition's `pub_in_flip`, `slice`, `cut_reason`, `bounds`, `slice_gmin`, `slice_gmax`, and `slice_2d` in `RdGpuState` across both new compositions and keep-prev/repeat presents.
   - Added `g_rdOrderDropped` in `render/rd_view.cpp` incremented on both order-queue drop paths in `ps2xRdDraw` (`g_rdOrderQueue.size() > 2u` and `!rdRingCoversRanges(...)`).
   - Appended `pub_in_flip,slice,cut_reason,bounds,slice_gmin,slice_gmax,slice_2d,order_dropped` to the end of `logs/cs_frames.csv`.

## Findings from Reading the Split Loop and Order Queue (no speculative `PS2X_RD_CUTFIX` applied)

- **`gs/gs_frontend.cpp` (split loop kick-record re-partition, lines ~3404 and ~3487-3494)**:
  If any entry in `s_qualBounds` is skipped by `if (endB <= startB || endV < startV || endV > totalVerts) continue;`, then `emitted < nQualBounds` and `s_pubFrames[bi]` is indexed by `bi` (the `s_qualBounds` index) rather than the emitted frame index, which would misassign `kickRecs` (and thus `mainRanges`).
- **`gs/gs_frontend.cpp` (boundary serial off-by-one, lines ~3448, ~3456, ~3459, ~3489, ~3604, ~6943)**:
  `bSerial` on a swap-copy boundary is `b2d.afterSerial & 0x3FFFFFFFu` (the last 3D serial before the copy), and both `gMax = sb - 1u` / `remGMin = sb` and `kr.serial < sb` exclude `serial == sb` from the ending frame and move it to the next frame.
- **`render/rd_view.cpp` (order queue drop/fallback paths, lines ~948, ~3633, ~3723-3735)**:
  `drainRdOrderPendingLocked()` drops from `g_rdOrderQueue` when `size() > 3u` without incrementing `order_dropped`; `ps2xRdDraw` drops at most one item on `size() > 2u` (`if`, not `while`); and `selfHeal` after `> 8u` repeat presents falls back to `pickOldMode()` (`g_rd2dFrames[0]`/`[1]`), bypassing `g_rdOrderQueue`.
- None of these is yet certain to explain the ~715 3D + 145 2D partial composition without the new T147 CSV columns, so no `PS2X_RD_CUTFIX` behavioural change was added.

STATUS: DONE
