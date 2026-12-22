Task T202

Added the `// PROBE-T202` latch diagnostic logging block in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` inside `GS::latchHostPresentationFrame()` immediately after `g_rdFrameIsFx.store(...)`.

Summary of changes:
- Gated on `PS2X_LATCH_LOG=1` (read once via `static const bool`).
- Built `LatchLogKey` from `(frameHasGeom, useRepeat, useClassic, displayFbp, frameGeomFbp, request.dispfb1 & 0x1FF, request.dispfb2 & 0x1FF, request.pmode & 3, latchPrims >= 64 ? 1 : 0)`.
- Logs via `ps2xSafeLog` only when the key differs from the previous latch, tracking `same` (identical latches skipped) and elapsed milliseconds from the first logged latch using `std::chrono::steady_clock` (`t=0` on first latch).
- No headers or CMake files modified; no build or runtime execution performed.

STATUS: DONE
