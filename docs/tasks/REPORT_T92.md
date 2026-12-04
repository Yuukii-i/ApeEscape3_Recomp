Task T92

## Fix
- In `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (line 3838, `g_rdNeedGpuReset` reset path inside `ps2xRdDraw`), replaced stale `g_rdOrderPending = Rd2DFrame{};` with `g_rdOrderPendingQueue.clear(); // FIX-T91`.

## Verification Across T91 Files
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - `<deque>` included at line 25.
  - `rdRingCoversRanges` forward-declared at line 673 and defined at line 2481 with matching signature.
  - `g_rdOrderPendingQueue` declared at line 712; all uses (`drainRdOrderPendingLocked`, `ps2xRdPublish2D`, `g_rdOrderResetPending` reset at line 3297, and `g_rdNeedGpuReset` reset at line 3838) use queue operations; no other `g_rdOrderPending` references remain.
  - `extern "C" void ps2xRdPace2Take(int64_t *out6)` (line 86) and `extern void ps2xCadenceRecordPic(...)` (line 30) match their counterparts in `ps2_runtime.cpp`.
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - `s_rdSplitOn`, `s_rdCutFlipsB0`, `s_rdCutFlipsB1`, `s_rdCutFlipsB2p`, `s_rdCutSplitPubs` declared at lines 1548-1552 before use at lines 3144-3146, 3313, 3394, and 4386-4389.
  - `RdPubFrameData`, `s_pubFrames`, `s_qualBounds`, `pubFrameCount`, and `pushSinglePubFrame` declared before use in `latchHostPresentationFrame` with balanced braces.
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`:
  - `sdlPaceLogEnabled`, `sdlLateQpcNow`, `SdlLateTicksState`, `s_sdlLateTicks`, and `SdlLateScope` declared at lines 265-306 before use in `pollSdlEventsNow`, `ps2xSdlLateProbeTake`, `ps2xSdlVkBeginRdFrame`, and `ps2xSdlVkEndRdFrame`.
  - `extern "C" void ps2xSdlLateProbeTake(int64_t *out5)` (line 3617) matches `ps2_runtime.cpp` (line 649).
- `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`:
  - `s_sdlLateReqWaitTicks`, `s_sdlLateActWaitTicks`, `s_lateGameFrames` declared at lines 307-309 before use in `paceBeforeSwapSdl`, `lateProbeOnSdlSwap`, `cadOnGameFrame`, and the Raylib pacer.
  - `lateProbeOnSdlSwap` defined inside `#if defined(PS2X_HAS_SDL3)` (line 656) and only called inside `#if defined(PS2X_HAS_SDL3)` blocks (lines 10184, 10346, 10461, 10496).
  - `s_lateIdleTicks`, `s_lateLatchTicks`, `s_lateUiTicks` declared at lines 9545-9547 before `if (shouldPresent)` / `else`.
- No shell or terminal commands were run; only `.cpp` files (and `docs/REPORT.md`) were edited.

STATUS: DONE
