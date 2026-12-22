Task T183

Implemented `FIX-T183` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` only (no header changes, no build/run/commit):

- In the widescreen (`g_rdAspectK > 1.0f`) 2D HUD/layout loop over `g_rdGpu.local2dBatches`, added an early `continue` when `ps2xRdHasDisplayFbp() && !ps2xRdIsDisplayFbp(static_cast<uint32_t>(b.frame & 0x1FFull))`.
- Off-screen render-target 2D batches (such as DoF `fbp == 0x150`) now skip the 2D `pos[0]` squeeze and scissor remapping and remain in raw GS pixel coordinates, while display-FBP batches are unchanged.
- `execDofCopy` and the `PROBE-T182` logger (`logT182DofBatch` and `execDofCopy` blit rows) remain intact and now read/log the raw GS destination coordinates.

STATUS: DONE
