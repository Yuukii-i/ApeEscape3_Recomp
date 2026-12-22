Task T200

Implemented `FIX-T200` and `PROBE-T200` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`.cpp` only; no headers, no CMake, no build/run/commit).

1. **Admit letterbox copy even when batch is already kept (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:4684-4710`)**:
   - Removed `!keepBatch &&` from `isBarCopyCandidate` (`FIX-T200`) so batches already kept as `kept-main` or `kept-feedback` are still checked and marked with bit 57 when they match the letterbox copy criteria. Kept the rest of the `FIX-T199e` block intact (`PS2X_RD_BARS=0` still disables `s_rdBarsFeOn`).

2. **Frontend per-frame probe (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:4654-4728, 5000-5018`)**:
   - Added `s_barsFeLogOn` (`PS2X_BARS_LOG=1`) and per-frame counters in the `s_pubBatches` loop: `copyCand` (`(b.prim & 7ull) == 6ull && tex == 1` with bbox `x0 <= 1.0f && x1 >= 511.0f && (y0 >= 8.0f || y1 <= 440.0f)`, computing bbox via `needBbox` when needed), `keptBefore`, `isDisp`, `marked` (bit 57 set), and `subs` (`(b.prim & 0x3FFull) == 0x15Cull && ((b.tex0 >> 20) & 0x3Full) == 0x14ull`).
   - After the loop, prints `[barsfe] f=%u copyCand=%u keptBefore=%u isDisp=%u marked=%u subs=%u disp=%x filt=%x` only when the 5-tuple changes or every 60th frame (`PROBE-T200`).

3. **Renderer `drawLetterboxBarsIfCopy` probe (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:7843-7873, 8303-8336, 9123, 11267-11287`)**:
   - Added per-frame counters next to `barsSeenInRdLoopThisFrame`: `barsCallsThisFrame`, `barsROffThisFrame`, `barsRPrimThisFrame`, `barsRDispThisFrame`, `barsRTbpThisFrame`, `barsRBboxThisFrame`, `barsRFullThisFrame`, `barsRNeedThisFrame`.
   - Counted each call and each early `return` in `drawLetterboxBarsIfCopy` when `s_barsLogOn` is true (`PROBE-T200`).
   - Added `logBarsRdLoop(int loopIdx)` called right after the `draw2dUntil` `while` loop (`loop=1`) and right after the `deferred2d` `for` loop (`loop=2`), printing `[barsrd] loop=%d calls=%u r_off=%u r_prim=%u r_disp=%u r_tbp=%u r_bbox=%u r_full=%u r_need=%u drawn=%u` only when counts differ from the previous print for that loop or every 60 calls.
   - Added `[barsrd] noloop` print once per 60 frames when `s_barsLogOn && barsCallsThisFrame == 0u` after both loops.

STATUS: DONE
