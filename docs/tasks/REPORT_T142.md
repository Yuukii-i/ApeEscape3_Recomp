Task T142

Implemented progressive TV-poweroff snapshot resampling and direct texel UV mapping in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` (no headers modified, no build or game run performed):

1. Unfroze the end-of-frame snapshot during TV runs:
   - Removed `rdgfx_vk::setTvSnapFrozen(...)` calls from `rdReleaseTvRun()` and `ps2xRdDraw()` in `rd_view.cpp`, and removed the `!s_tvRunActive` guard when latching `rdgfx_vk::getTvSnapTex(...)` so each frame latches the snapshot captured at the end of the previous presented frame.
   - Kept `rdgfx_vk::setTvSnapFrozen(bool)` in `rd_gfx_vk.cpp`, and replaced `!s_vk.tvSnapFrozen` in `endFrame()` with `s_vk.tvSnapCapture`.

2. Restored direct T128 band UV mapping:
   - Removed the accumulated affine map `s_tvMapScaleX`/`s_tvMapScaleY`/`s_tvMapOffX`/`s_tvMapOffY` and `rdResetTvMap()` (plus its reset calls in `rdReleaseTvRun()` and `g_rdNeedGpuReset`).
   - Replaced the `hasNew2d` UV update for non-full `0xE00` batches with `vt.uv[0] = (vt.uv[0] * texW) / fbW` and `vt.uv[1] = (vt.uv[1] * texH) / fbH` using `TEX0` dimensions.

3. Enforced linear filtering for the TV band draw:
   - In `emit2dBatch()` in `rd_view.cpp`, when `tvSnapSub` is true, `rdBindTex` is called with `(1u | 2u | 4u | 8u)` (clamp S/T, linear mag/min) so `b0.tex1` cannot override the snapshot sampler to nearest filtering.

4. Gated snapshot capture on newly presented compositions:
   - Added `tvSnapCapture` to `RdVkState` (reset to `false` in `beginFrame()`), declared `void setTvSnapCapture(bool capture);` in `rd_view.cpp`, and called `rdgfx_vk::setTvSnapCapture(usedNewComposition)` in `ps2xRdDraw()` so kept/held presents (`tvSkip`, `tvWait`, `wantKeepPrev`, `noNewPublish`) do not trigger an extra `endFrame()` snapshot capture.

STATUS: DONE
