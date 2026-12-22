Task T199e

Implemented `FIX-T199e` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`.cpp` only; no headers, no CMake, no build/run/commit).

1. **Where the letterbox copy batch was being dropped**:
   - **Frontend flip-time 2D filter (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:4661-4683, 4945-4958`)**: When `frameHasGeom` is true and `frameGeomFbp != 0`, `filterFbp` (`gs_frontend.cpp:4435`) is `frameGeomFbp`, so the letterbox copy (`bFbp == 0 == displayFbp`) fails `kept-main`, lacks bit 56 (`kept-bar`), is not in `kept-feedback`, and exceeds `kMaxSmallArea` (`kept-small`), leaving `keepBatch == false`.
   - **Renderer 2D loops (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:8811-8960, 11190-11220`)**: `drawLetterboxBarsIfCopy` was only called at `rd_view.cpp:8742` inside `emit2dBatch`, after early `continue`s in `draw2dUntil` (notably `skip-fbFeedback` at `8912-8921`, DOF skips at `8922-8957`, etc.) and `deferred2d` (`11190-11220`).

2. **Frontend keep + tag (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:4684-4705`)**:
   - When `!keepBatch` and `PS2X_RD_BARS` is enabled (`s_rdBarsFeOn`, default on), batches matching the letterbox-copy test (`SPRITE` + `TME`, `bFbp` matches `displayFbp`/`dispfb1`/`dispfb2`, `(tbp0 >> 5) != bFbp`, `x0 <= 1.0f && x1 >= 511.0f && (y0 >= 8.0f || y1 <= 440.0f)`) are now kept (`keepBatch = true`, `rd78Why = "kept-bar-copy"`) and tagged with `b.prim |= (1ull << 57)`.

3. **Renderer detection before skips (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:8742, 8791-8800, 11189-11196`)**:
   - Removed `drawLetterboxBarsIfCopy(b0)` from `emit2dBatch` (`8742`).
   - Added `drawLetterboxBarsIfCopy(b0)` at the top of both `draw2dUntil` and `deferred2d` loops before any `continue`/skip.
   - If bit 57 (`(b0.prim >> 57) & 1ull`) is set, the loop immediately `continue`s after `drawLetterboxBarsIfCopy(b0)` so the copy itself is not drawn.

4. **Logging (`PS2X_BARS_LOG=1`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:7838-7842, 8272-8370, 12040-12065`)**:
   - Extended `[barsdraw]` with `kept_by_filter=%u seen_in_rd_loop=%u drawn=%u`.

STATUS: DONE