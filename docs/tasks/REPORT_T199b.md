Task T199b

Implemented `PROBE-T199b` and `FIX-T199b` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` only (no headers, no CMake, no build/run/commit):

1. **Which 3D path(s) lose the scissor**:
   - Not yet observed at runtime (no build/run per task rules). All four 3D draw paths in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` are now instrumented by `PS2X_BARS_LOG=1`:
     - `fg10` (`fg10Replay`): `rd_view.cpp:9243` (`applyScissor(rec.scRaw, rec.scOk)`)
     - `sc_merged` (`stateCacheOn` merged `canMerge`): `rd_view.cpp:9785` (`sc, scOk` reused from `pending3d`)
     - `sc_unmerged` (`stateCacheOn` unmerged): `rd_view.cpp:9890` (`applyScissor(sc, scOk)`)
     - `no_sc` (`!stateCacheOn`): `rd_view.cpp:10197` (`applyScissor(sc, scOk)`)

2. **What was changed in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`**:
   - **`PROBE-T199b` (`PS2X_BARS_LOG=1`)**: Added per-path scissor `(have, x0, x1, y0, y1)` batch counting across all four 3D draw paths (`fg10`, `sc_merged`, `sc_unmerged`, `no_sc`). On frames with 3D draws, every 60th 3D frame (capped at 60 lines) logs `[scis3d]` with the top 4 scissor combos per active path.
   - **`FIX-T199b` (`PS2X_RD_BARS`, default `1`, `0` = off)**: Added `record3dBarScissor` across all four 3D draw paths to track the frame's letterbox band `[min(y0), max(y1)]` from any 3D batch with a nearly full-width (`x0 <= 8`, `x1 >= fbW - 9`) letterboxing (`y0 >= 8` or `y1 <= fbH - 9`) scissor. After all 3D of the frame (and `FEAT-RD36` tail trim) and before the first 2D batch following 3D, converts `barsY0`/`barsY1` to window coordinates using the same formula as `applyScissor` and draws opaque black rectangles spanning the full window width `[0, rw]` over rows above `y0` (`[rTp, rh]`) and below `y1` (`[0, rBt]`), then restores viewport, scissor, `Mode2d`, VAO, and blend state.

STATUS: DONE
