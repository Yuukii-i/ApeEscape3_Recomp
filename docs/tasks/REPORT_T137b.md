Task T137b

Removed the leftover `rdgfx_vk::requestTvSnap(s_drawn2dSeq)` call and its surrounding `#if defined(PS2X_HAS_SDL3)` copy-batch request block from `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (formerly lines 9384-9396).

Checked all of `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` for any remaining references to `requestTvSnap`, `tvSnapRequested`, or `tvSnapReqSeq`; none remain.

No headers or other files were modified, and no build, run, or commit was performed.

STATUS: DONE
