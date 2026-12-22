Task T134

## Summary of Changes

1. **End-of-frame TV snapshot capture**
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`:
     - Added `tvSnapTexId`, `tvSnapW`, `tvSnapH`, `tvSnapValid`, `tvSnapRequested`, and `tvSnapReqSeq` to `RdVkState`.
     - Added `rdgfx_vk::requestTvSnap(uint64_t seq)`, `rdgfx_vk::getTvSnapTex(uint32_t &outTexId, int &outW, int &outH)`, `rdgfx_vk::clearTvSnapValid()`, and `rdgfx_vk::resetTvSnap()`.
     - In `rdgfx_vk::endFrame()`, when `s_vk.tvSnapRequested` is set:
       - Allocates or resizes `s_vk.tvSnapTexId` to `(s_vk.targetW, s_vk.targetH)` before `frameUploadCmd` submission (created once, recreated only on size change, no per-frame allocation, no CPU wait).
       - After the last render pass ends and `srcImage` is in `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL` (right before the swapchain blit), blits `srcImage` into `s_vk.tvSnapTexId`, transitions it back to `VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL`, and marks `s_vk.tvSnapValid = true`.
     - Removed `capturePrevFrameToTexture`, `capturePrevFrameLastReason`, and `s_lastCaptureReason`.
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
     - Replaced `rdgfx_vk` shot/capture declarations with `requestTvSnap`, `getTvSnapTex`, `clearTvSnapValid`, and `resetTvSnap`.
     - Removed the start-of-draw `capturePrevFrameToTexture` block.
     - Latches `rdgfx_vk::getTvSnapTex` before 2D/3D drawing when `tvFxOn && !s_tvRunActive`, clears `tvSnapValid` on TV run release (`s_tvSnapMissCount >= 10u`) and on `g_rdNeedGpuReset`, and calls `rdgfx_vk::requestTvSnap(s_drawn2dSeq)` at the end of `ps2xRdDraw` when `tvFxOn && usedNewComposition && !s_tvRunActive` and `g_rdGpu.local2dBatches` contains a `rdIsTvCopyToScratchBatch` batch.

2. **Removed all BMP shot code**
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`: removed `PendingShot`, `pendingShots`, `deferredLateShots`, `writeBmp24`, `flushPendingShots`, `recordImageShot`, `saveTextureShot`, `saveBackbufferShot`, and `saveBackbufferShotLate`, along with their call sites in `init`, `beginFrame`, `endFrame`, `ensureTargets`, and `copyBackbufferToTexture`.
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: removed `s_tvShotRun`, `s_tvShotRunActive`, `s_tvShotTvIdx`, `s_tvShotPostIdx`, `g_tvRunActiveForPub`, and all `tv`/`post`/`ref`/`snap` BMP shot blocks.

3. **TV logging cleanup (`PS2X_RD_TVLOG=1` only)**
   - Kept `[tvpub]`, `[tvdraw]`, and `[tvsnap]` (gated on `PS2X_RD_TVLOG=1`, with `[tvsnap] capture` capped at 20 lines in `rdgfx_vk::endFrame()`).
   - Removed `[tvall]`, `[tvcopy]`, and `[tvlog]` per-batch logging (`logTvBatch` and all its call sites).

## Verification
- Not built or run (per task instructions).

STATUS: DONE
