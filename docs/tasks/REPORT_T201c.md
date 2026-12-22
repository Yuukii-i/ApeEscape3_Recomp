Task T201c

Implemented the T201c fixes:

1. `recomp_source/sub_005E8A30_0x5e8a30.cpp` (line 22):
   - Guarded the `ps2xNoteDemoObj(rdram, GPR_U32(ctx, 4))` call with `if (ctx->pc == 0x5e8a30u)` on a single line (`// FIX-T201c`), so mid-function re-entries via `switch (ctx->pc)` (`0x5e8a58u`, `0x5e8a64u`, `0x5e8a68u`, `0x5e8a90u`) no longer record garbage `a0` pointers.

2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`// FIX-T201c`):
   - Moved `s_barsLogOn` and `s_rdBarsOn` to function scope before the compose block.
   - Removed `drawLetterboxBarsFromSignal()` and its three call sites: after `logBarsRdLoop(1)`, after `logBarsRdLoop(2)`, and at the `noloop` fallback site.
   - Moved the `lbSeq` / `demoActive` / `lbSigActive` evaluation, `[demo]` / `[barsig]` probe logs, and letterbox bar draw to the end of the rd frame—immediately after the `if (rdFbTexOn() && vw > 0 && vh > 0)` block (which runs after all 3D batches, 2D batches, `swirlMask2d`, `ps2xEnhanceApply`, trailing `draw2dUntil(0u, true)`, and `rdFbTexOn()` texture overlays/copies) and just before `++g_rdGpu.frames;` and `return true;` (prior to present/swap).
   - At that site, when `lbSigActive && g_rdGpu.shaderReady && rw > 0 && rh > 0 && vh > 0`, it binds the 2D shader (`rdgfx::enableShader()`), sets `FbSize` (`fbW x 448`), `Mode2d=1`, `Tex=0`, `Atst=1`, `FixAlpha=-1`, fog=0, full-window viewport `(0, 0, rw, rh)`, `setScissorTest(false)`, `setDepthTest(false)`, `setDepthMask(false)`, `setBlend(false)`, `setColorMask(true, true, true, true)`, and `setBackfaceCulling(false)`, and draws the top and bottom black bar quads across the full window width with rows mapped from the 448-line frame (`rTp`, `rBt`), then restores VAO/shader/depthMask/blend/culling state.
   - `PS2X_RD_BARS=0` sets `s_rdBarsOn = false`, disabling `lbSigActive` and skipping the draw.

No headers or CMake files were modified, and no build, run, or commit commands were executed.

STATUS: DONE