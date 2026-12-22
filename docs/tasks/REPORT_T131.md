Task T131

## Summary
Implemented TV power-off snapshot capture at the guest screen-to-scratch copy event and skipped presenting non-TV scene halves when a TV composition of the same `guestFlip` is already queued in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`.

## Changes
1. **Snapshot at screen-to-scratch copy (`rd_view.cpp`)**:
   - Added `rdIsTvCopyToScratchBatch` (declared before use) to match full-screen textured 2D batches targeting `fbp == 0x70` (`0xE00` in TBP0 units) with colour mask `0xFF000000`, `tw == 9`, `th == 9`, and display-framebuffer source (`ps2xRdIsDisplayFbp` / display FB page range or `ps2xRdIsFbFeedback`).
   - In `draw2dUntil`, before the `skip-fbFeedback` skip, when `rdTvFxOn()` is enabled and no TV run is active (`!s_tvRunActive || !s_tvSnapFilled`), flushed the batch and copied the current backbuffer (`vw x vh` at `vx, vy`) into `s_tvSnapTexId` via `rdgfx::beginBackbufferCopy` / `rdgfx::copyBackbufferToTexture` / `rdgfx::endBackbufferCopy`, invalidating the texture in `g_rdc`.
   - Removed the old capture-at-first-TV-composition path. `s_tvRunActive` tracks whether a TV composition was drawn within the last 10 draws (`s_tvSnapMissCount < 10u`), preventing snapshot updates while a TV run is active. On release (10 draws without a TV composition), `[tvsnap] release` is logged and `s_tvRunActive` / `s_tvSnapFilled` are cleared while keeping `s_tvSnapTexId` allocated for reuse (freed only on `g_rdNeedGpuReset`).
   - Kept `[tvsnap] capture ... reason=copy`, `[tvsnap] release`, `PS2X_RD_TVFX`, `PS2X_RD_TVLOG`, and TV/post/snap shots intact.

2. **Skip non-TV scene half before queued TV half (`rd_view.cpp`)**:
   - Added `guestFlip` and `hasTv` fields to `Rd2DFrame` and populated them in `ps2xRdPublish2D` from `g_ps2xGuestFlipSeq` and `rdFindNonFullE00Batch`.
   - In `ps2xRdDraw` (`orderOn` queue consumption), when `rdTvFxOn()` is enabled and `g_rdOrderQueue` has at least 2 entries where the front `N` has `!N.hasTv` and the next `M` has `M.hasTv && M.guestFlip == N.guestFlip`, `N` is popped/skipped and `[tvskip] seq=<seq> guestFlip=<guestFlip>` is logged. When `M` is not yet queued, behaviour is unchanged.

## Validity & Per-Frame Cost
- **Copy validity**: `rdgfx_vk::copyBackbufferToTexture` ends the active Vulkan render pass (`vkCmdEndRendering`), invalidates command-buffer state, transitions the resolved/color image from `COLOR_ATTACHMENT_OPTIMAL` to `TRANSFER_SRC_OPTIMAL`, blits the `vw x vh` region to `s_tvSnapTexId`, and restores `COLOR_ATTACHMENT_OPTIMAL` on the backbuffer and `SHADER_READ_ONLY_OPTIMAL` on `s_tvSnapTexId`. Subsequent 2D draws resume the render pass with `VK_ATTACHMENT_LOAD_OP_LOAD` (no clear).
- **Per-frame cost**: Zero per-frame CPU or GPU texture allocation once `s_tvSnapTexId` is created for the current `vw x vh`. During normal frames with a screen-to-scratch copy, the cost is one mid-pass render-pass break (`vkCmdEndRendering` + 3 pipeline image barriers + 1 GPU `vkCmdBlitImage` of `vw x vh` RGBA8 + render-pass resume with `LOAD_OP_LOAD`). During an active TV run, the copy is skipped completely (0 cost).

## Verification
- Not built or run (per task constraints). Verified by code inspection of `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`.

STATUS: DONE
