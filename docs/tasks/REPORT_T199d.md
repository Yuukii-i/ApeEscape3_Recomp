Task T199d

Implemented `FIX-T199d` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (no headers, no CMake, no build/run/commit; earlier `FIX-T199b` scissor-based bars code preserved):

1. **Per-frame state** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:7838-7839`):
   - Added `barsDrawnThisFrame`, `barsDrawnLastY0`, and `barsDrawnLastY1`.

2. **Letterbox copy detection & bar rendering** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:8272-8357`, invoked at `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:8733` inside `emit2dBatch`):
   - Added `drawLetterboxBarsIfCopy(const Rd2DBatch &b)` gated by `s_rdBarsOn` (`PS2X_RD_BARS`, default 1).
   - Recognises a letterbox copy batch: `SPRITE` (`(b.prim & 7ull) == 6ull`) with `TME` (`((b.prim >> 4) & 1ull) != 0ull`), drawn to the displayed framebuffer (`ps2xRdHasDisplayFbp() && ps2xRdIsDisplayFbp(dstFbp)`), sampling a texture at a different base than `dstFbp` (`(tbp0 >> 5) != dstFbp`), covering full frame width (`x0 <= 1.0f && x1 >= fbW - 1.0f`), and letterboxed (`y0 >= 8.0f || y1 <= fbH - 8.0f`).
   - Converts GS `y0`/`y1` to window `y` (`rTp`/`rBt`) using the same mapping as the 2D/scissor path, and draws opaque black rectangles spanning the full window width `[0, rw)` over GS rows `[0, y0)` (`setScissorRect(0, rTp, rw, rh - rTp)`) and `[y1, fbH)` (`setScissorRect(0, 0, rw, rBt)`), then restores `vao2d`, viewport, and scissor state. Leaves `emit2dBatch`'s existing handling of the copy batch itself unchanged.

3. **Logging (`PS2X_BARS_LOG=1`)** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:12023-12040`):
   - Counts frames where bars were drawn (`s_barsDrawFrames`) and logs every 300 frames (`(g_rdGpu.frames % 300u) == 0u`) as `[barsdraw] frames=%u last_y0=%.1f last_y1=%.1f`.

STATUS: DONE
