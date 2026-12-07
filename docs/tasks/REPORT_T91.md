Task T91

## Part A Verification (Publisher Reading)
The reading in Part A **held** in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
- During `GS::queueDraw`, qualifying frame boundaries are pushed onto `s_rdBoundaries` at lines 6627-6631 (`isCopyBoundary` with `s_rdPauseFixOn`) and lines 6755-6762 (`isFullScreenClear` with `acceptBoundary`).
- At flip time, `noCut` (originally lines 3096-3097) is `s_rdBoundaries.empty() || (s_rdBoundaries.back().first == 0u && s_rdBoundaries.size() == 1u)` because the previous boundary-cut publish pushes `{0u, sb}` onto `s_rdBoundaries` (originally line 3333) for the kept tail.
- When `noCut` was false, the publisher previously read only `s_rdBoundaries.back()` (originally lines 3266-3267). Whenever two or more qualifying boundaries landed in one flip interval, all earlier boundaries were ignored and those game frames were merged into a single publish, while the neighbouring 0-boundary flip hit `noCut` and incremented `s_rdCutHold` / `s_rdHoldNoClear` (originally lines 3232-3233).
- Additionally, in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, `g_rdOrderPending` was a single `Rd2DFrame` slot (originally line 711, used in `ps2xRdPublishLean` at lines 2387-2412 and `ps2xRdPublish2D` at lines 2526-2549). Back-to-back publishes where the first publish was not yet covered by `g_rd3dRing` would silently overwrite `g_rdOrderPending` on the second publish.

## Changes

### 1. `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (`// FIX-T91`, `// PROBE-T91`)
- Added per-second counters (`s_rdCutFlipsB0`, `s_rdCutFlipsB1`, `s_rdCutFlipsB2p`, `s_rdCutSplitPubs`) reset on each `[cut]` print window and appended `b0=%.1f/s b1=%.1f/s b2p=%.1f/s splitPub=%.1f/s` to the `[cut]` log line.
- Added `PS2X_RD_SPLIT` (default ON; `PS2X_RD_SPLIT=0` restores old behaviour).
- When `nQualBounds >= 2u` and `s_rdSplitOn` is true, each qualifying frame `[startB, endB)` is split into its own `RdPubFrameData` in order (slicing `verts`, `batches` with adjusted `.first`, `fba`, `cutSeqRecs`, `kickRecs` partitioned by `[prevSb, sb)`, `rtSk`/`plSk`, and `gMin`/`gMax`), keeping the tail `[lastEndB, totalBatches)` with `{0u, lastSb}` in `s_rdBoundaries`. Each emitted frame then runs through the same main-pass, 2D-filter, and `ps2xRdPublish2D` path in order. Zero-boundary flips keep existing hold/`nocut-flush` behaviour, and empty/invalid batch slices are skipped.

### 2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`// FIX-T91`)
- Replaced single-slot `g_rdOrderPending` with `std::deque<Rd2DFrame> g_rdOrderPendingQueue` (bounded to 6 entries) and `drainRdOrderPendingLocked()`.
- `ps2xRdPublish2D` pushes into `g_rdOrderPendingQueue` and drains covered entries in order into `g_rdOrderQueue` (max 3), and `ps2xRdPublishLean` also calls `drainRdOrderPendingLocked()`. If the front entry's earliest 3D serial was already evicted (`< pRingMin`), it is popped so newer pending frames are not blocked.
- `g_rd2dFrames[0]`/`[1]` for old mode (`PS2X_RD_ORDER=0`) remain unchanged so old mode still shows the newest publish. `g_rdOrderPendingQueue` is cleared on `g_rdOrderResetPending`.

### 3. `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp` & `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` (`// PROBE-T91`)
- Added `[late]` probe on the SDL present path, always active when `PS2X_PACE_LOG=1` (zero QPC overhead when off), logging at most 10 lines/s when swap-to-swap interval is `> 22 ms` and `< 150 ms`:
  `[late] t=%.3f interval=%.2f gf=%u | idle=%.2f poll=%.2f latch=%.2f fence=%.2f acq=%.2f draw=%.2f(B=%.2f/%.2f/%.2f/%.2f/%.2f/%.2f) ui=%.2f pace=%.2f(req=%.2f) sub=%.2f pres=%.2f other=%.2f`
- Contiguous segments summing to `interval`:
  1. `idle`: idle sleep/yield waiting for the next frame in the main loop `else` branch.
  2. `poll`: SDL event pump (`pollSdlEventsNow()` via `ps2xSdlForcePoll()` and `ps2xSdlShouldClose()`).
  3. `latch`: waiting on mutex / frame latch (`gs().latchHostPresentationFrame()`).
  4. `fence`: Vulkan `vkWaitForFences` in `ps2xSdlVkBeginRdFrame`.
  5. `acq`: Vulkan swapchain acquire (`AcquireSwapImage`) in `ps2xSdlVkBeginRdFrame`.
  6. `draw`: `ps2xRdDraw` total with `B=B1/B2/B3/B4/B5/B6` split from `ps2xRdPace2Take`.
  7. `ui`: UI/debug overlay (`m_debugUiDrawCallback`).
  8. `pace` (with `req`): pacer wait actual vs requested in `paceBeforeSwapSdl`.
  9. `sub`: Vulkan command buffer end + `vkQueueSubmit2` in `ps2xSdlVkEndRdFrame`.
  10. `pres`: Vulkan `PresentSwapImage` in `ps2xSdlVkEndRdFrame`.
  11. `other`: `interval - (idle + poll + latch + fence + acq + draw + ui + pace + sub + pres)`.
  - `gf`: game frames completed in that interval (`s_lateGameFrames` delta from `cadOnGameFrame`).

## Verification
- Re-read all edited regions in `gs_frontend.cpp`, `rd_view.cpp`, `ps2_sdl_platform.cpp`, and `ps2_runtime.cpp`: braces balanced, declarations before use (`rdRingCoversRanges` forward-declared, `ps2xSdlLateProbeTake` `extern "C"` signature matching), no duplicate members, `.cpp` files only.
- No build or game commands executed per instructions.

STATUS: DONE
