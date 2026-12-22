Task T130

## 1. Where Frame Draws vs. Shots Are Recorded & What Image Shots Read

### Draw Recording vs. Shot Recording Timeline
1. **Frame begin**: `rdgfx_vk::beginFrame()` (`rd_gfx_vk.cpp`) acquires the swapchain frame via `ps2xSdlVkBeginRdFrame`, flushes completed `pendingShots[frameIdx]` from the previous use of that frame slot (`writeBmp24`), clears `deferredLateShots`, and sets `targetW x targetH` via `ensureTargets(targetW, targetH)` using `getRenderScalePercent()`.
2. **Scene & 2D draw recording**: `ps2xRdDraw()` (`rd_view.cpp`) records:
   - `r%u_snap_seq%llu.bmp` (`rdgfx_vk::saveTextureShot(s_tvSnapTexId, ...)`) near the start of the TV-effect block (`rd_view.cpp`), right after `copyBackbufferToTexture` copies the **previous** frame's backbuffer into `s_tvSnapTexId` and **before** `clearScreenBuffers` / 3D / 2D draws of the current frame.
   - All 3D draws, 2D batches (`draw2dUntil(0u, true)`), `ps2xEnhanceApply`, and `rdFbTexOn()` backbuffer copies into `s_vk.cmd` (creating/continuing the dynamic rendering pass via `ensureRenderPass` into `s_vk.colorImage` with MSAA resolve to `s_vk.resolveImage` when `s_vk.msaaSamples > VK_SAMPLE_COUNT_1_BIT`).
   - Previously, `r%u_tv%02u_seq%llu.bmp` and `r%u_post%02u_seq%llu.bmp` were recorded at the end of `ps2xRdDraw()` via `rdgfx_vk::saveBackbufferShot()`. While `recordImageShot()` did call `vkCmdEndRendering(s_vk.cmd)` if `s_vk.inRenderPass` was true, this still ran **before** `rdgfx_vk::endFrame()` (where `holdOverlayAlpha` `drawTextureOverlay` can still draw on top of the render-scale target).
3. **Frame end & blit to swapchain**: `rdgfx_vk::endFrame()` (`rd_gfx_vk.cpp`) optionally draws the `holdOverlayAlpha` overlay (`drawTextureOverlay`), ends any active render pass (`vkCmdEndRendering(s_vk.cmd)`), transitions `srcImage` to `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL`, records any `s_vk.deferredLateShots` copies right before `vkCmdBlitImage`, blits `srcImage` (`targetW x targetH`) to `s_vk.swapImage` (`swapW x swapH`), and finally records ImGui (`ps2xSdlImGuiRecord`).

### What Image the Shots Read
- `saveBackbufferShot()` and `saveBackbufferShotLate()` both read `srcImage` at dimensions `s_vk.targetW x s_vk.targetH` (the **render-scale target**, NOT `s_vk.swapImage` / swapchain):
  - When `s_vk.msaaSamples > VK_SAMPLE_COUNT_1_BIT && s_vk.resolveImage != VK_NULL_HANDLE`, `srcImage` is `s_vk.resolveImage` (the **MSAA resolve** image).
  - Otherwise, `srcImage` is `s_vk.colorImage` (the **colour** target).
- `saveTextureShot(s_tvSnapTexId, ...)` reads `tex->image` for `s_tvSnapTexId` (the frozen snapshot texture captured from `srcImage` before the TV frame clears/draws).

### Changes Made for Readback Validation (`PS2X_RD_TVLOG=1` only)
- **`rd_gfx_vk.cpp`**: Added `s_vk.deferredLateShots`, cleared in `beginFrame()`, populated by `rdgfx_vk::saveBackbufferShotLate(const char *path)`, and recorded via `vkCmdCopyImageToBuffer` into `s_vk.pendingShots[s_vk.curFrame]` in `endFrame()` right after `srcImage` transitions to `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL` and immediately before `vkCmdBlitImage` to `s_vk.swapImage`.
- **`rd_view.cpp`**:
  - Moved `r%u_tv%02u_seq%llu.bmp` and `r%u_post%02u_seq%llu.bmp` from `saveBackbufferShot()` to `saveBackbufferShotLate()` so they are recorded after all passes (including `holdOverlayAlpha`) and `vkCmdEndRendering`, right before present/blit.
  - Added reference shot capture (`[tvref]`) at the end of `ps2xRdDraw()`: on the first draw with `!tvCompActiveThisFrame && g_rdGpu.lastMainSerialCount > 0u && draws2dThisFrame > 3u`, and again 300 draws later, records both `logs/tvshot/ref_<seq>.bmp` (via `saveBackbufferShot` at the end of `ps2xRdDraw`) and `logs/tvshot/ref_late_<seq>.bmp` (via `saveBackbufferShotLate` in `endFrame()` right before blit).

## 2. Extended `[tvall]` Logging & Alternating Compositions Analysis

### Extended `[tvall]` Fields (`rd_view.cpp`, `ps2xRdPublish2D`)
- `guestFlip`: `g_ps2xGuestFlipSeq`
- `lastFbp`: `batches.back().frame & 0x1FF` (or `0xffffffff` if empty)
- `lastIsDisp`: `1` if `ps2xRdHasDisplayFbp() && ps2xRdIsDisplayFbp(lastFbp)` else `0`
- `present`: `g_rdPresentW x g_rdPresentH`
- `dispRegs=untracked`, `interlace=untracked`: `rd_view.cpp` does not receive raw `DISPFB1`/`DISPFB2`/`DISPLAY1`/`DISPLAY2` or `SMODE2` registers from `gs_frontend.cpp`; only `ps2xRdIsDisplayFbp()`, `ps2xRdFbPageRanges()`, and `g_rdPresentW`/`g_rdPresentH` are tracked on the renderer side.

### Why the Two Compositions Alternate & Whether the 3D Composition Should Be Presented
- In `gs_frontend.cpp`, `latchHostPresentationFrame()` splits a single guest flip at qualifying `s_rdBoundaries` (`rdFrameCutOn()`) and pushes each split piece via `ps2xRdPublish2D()` into `g_rdOrderPendingQueue` -> `g_rdOrderQueue` (`rd_view.cpp`) as consecutive `seq` entries.
- During the TV power-off effect, the guest renders the 3D scene (`n3dSerials=619`), triggers a copy/clear boundary (copying the rendered scene to scratch/offscreen `fbp 0x70`), and then draws the TV power-off 2D composition (`hasTv=1`, `n3dSerials=0`, `n2d=4`, `drawn2d=2`) in the same flip. Because `s_qualBounds` cuts at that boundary, both halves are published sequentially as alternating `seq` entries (even = 3D scene, odd = TV power-off effect).
- The 3D (`n3dSerials=619`) half is **not** meant to be presented directly on screen during the TV power-off transition: it is rendered as the source image that gets copied to scratch `fbp 0x70` (which the TV power-off 2D composition then samples/composites onto the display). Presenting it between TV power-off compositions is an artifact of splitting that single guest flip into two independent `g_rdOrderQueue` presentations.

STATUS: DONE
