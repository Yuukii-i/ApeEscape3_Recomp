Task T200d

Implemented submission-side letterbox copy detection and signal-driven bar drawing in both `.cpp` files (marked `// FIX-T200d` / `// PROBE-T200d`):
1. `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
   - Added file-scope `std::atomic<uint32_t> g_ps2xLetterboxSeq{0};` and `std::atomic<uint32_t> g_ps2xLetterboxRows{0};`.
   - At the `[band]` site (outside `if (s_barsLogOn)`), gated by `PS2X_RD_BARS!=0`, added cheap checks (`batch.vertexCount > 0u`, `prim.type == GS_PRIM_SPRITE`, `prim.tme`, `ctx.tex0.psm == 0u`, `(tbp0 >> 5) != ctx.frame.fbp`), then computed the `m_vtxQueue` minus `xyoffset` bbox and required `bx0 <= 1.0f`, `bx1 >= 511.0f`, `8.0f <= by0 <= 96.0f`, `352.0f <= by1 <= 440.0f` before storing `lround(by0) | (lround(by1) << 16)` to `g_ps2xLetterboxRows` and incrementing `g_ps2xLetterboxSeq`.
2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - Declared `extern std::atomic<uint32_t> g_ps2xLetterboxSeq, g_ps2xLetterboxRows;`.
   - Tracked `s_lbLastSeq` and `s_lbFramesSinceChange` once per rd frame (`lbSigActive` when `s_rdBarsOn`, `lbSeq != 0u`, and `s_lbFramesSinceChange <= 3u`).
   - Extracted shared `drawLetterboxRects` (using the same `s_rdBars2dVao`/`s_rdBars2dVbo` and row-to-window mapping) and added `drawLetterboxBarsFromSignal` (`fbH = 448.0f`) next to `drawLetterboxBarsIfCopy`.
   - Called `drawLetterboxBarsFromSignal()` right after `logBarsRdLoop(1)`, right after `logBarsRdLoop(2)`, and at the `[barsrd] noloop` site when `!lbSigDrawnThisFrame && lbSigActive` (restoring `mode2d = 0` and `curVao = 0u`).
   - Added `[barsig] seq=%u active=%d y0=%u y1=%u drawnFrames=%u` logging every 60 rd frames when `PS2X_BARS_LOG=1`.

No headers or CMake files were modified. No build, game run, or commit was performed.
STATUS: DONE
