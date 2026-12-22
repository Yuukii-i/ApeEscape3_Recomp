Task T137

## Summary of Changes

1. **Snapshot = last presented frame** ([rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp), [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp))
   - Removed `requestTvSnap`, `tvSnapRequested`, and `tvSnapReqSeq`; replaced with `rdgfx_vk::setTvSnapFrozen(bool)` and `RdVkState::tvSnapFrozen`.
   - Added `rdTvFxOn()` and `extern void ps2xRdGetPresentSize(uint32_t &w, uint32_t &h);` in `rd_gfx_vk.cpp`.
   - In `endFrame()`, whenever `PS2X_RD_TVFX` is enabled and `!s_vk.tvSnapFrozen`:
     - Before `frameUploadCmd` submission, creates/resizes `tvSnapTexId` at fixed size `fbW*2 x fbH*2` (`1024x896` for `512x448`) with linear sampler.
     - After `srcImage` is transitioned to `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL` (no extra render-pass break), blits `srcImage` (`targetW x targetH`) to `tvSnapTexId` (`tvSnapW x tvSnapH`) with `VK_FILTER_LINEAR` and sets `tvSnapValid = true`.
   - Freeze/unfreeze: `rd_view.cpp` calls `rdgfx_vk::setTvSnapFrozen(true)` on the first frame of a TV run (`isTvCompThisFrame && !s_tvRunActive`) and `rdgfx_vk::setTvSnapFrozen(false)` when the TV run ends (`s_tvSnapMissCount >= 10`), so `endFrame()` does not capture while a TV composition or TV run is active.
   - **GPU cost**:
     - VRAM: one `1024x896` `VK_FORMAT_R8G8B8A8_UNORM` image (`3,670,016` bytes / ~3.50 MiB).
     - Per-frame (when not frozen): 2 `vkCmdPipelineBarrier2` calls on `tvSnapTexId` (`SHADER_READ_ONLY_OPTIMAL <-> TRANSFER_DST_OPTIMAL`) and 1 `vkCmdBlitImage` (`VK_FILTER_LINEAR`) writing `1024x896` (~0.92M pixels). `srcImage` is already in `TRANSFER_SRC_OPTIMAL` for the swapchain blit, and no render-pass break is added.
     - During a TV run (`tvSnapFrozen == true`): 0 GPU cost (skipped).

2. **Rule a skip & order queue catch-up** ([rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp))
   - On `tvSkipRule == 'a'`, pops `N` from `g_rdOrderQueue` and immediately adopts and draws `M` (`g_rdOrderQueue.front()`) in the same `ps2xRdDraw` call instead of keeping the previous image.
   - Guarded the order queue catch-up pop (`g_rdOrderQueue.size() > 2u`) with `!(rdTvFxOn() && g_rdOrderQueue.front().hasTv)` so a TV composition `M` at the front of the queue is never dropped.

3. **Wait rule (`[tvwait]`)** ([rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp))
   - Why `[tvwait]` never fired in T136: because rule `'a'` kept the previous image without adopting `M` and the order queue catch-up pop dropped `M` on subsequent calls, `M` was never drawn, so `s_tvRunActive` never stayed true (or turned false after 10 draws), preventing the `s_tvRunActive` wait condition from triggering.
   - With `M` now adopted on rule `'a'` and protected from catch-up drops, `s_tvRunActive` remains active across the TV run, allowing `tvWait` to hold at most 2 calls (`s_tvWaitCount < 2u`) when `N` arrives alone (`g_rdOrderQueue.size() == 1u`) before continuing.

4. **Logging** ([rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp), [rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp))
   - Kept `[tvskip]`, `[tvwait]`, and `[tvdraw]` logs.
   - Removed per-capture `[tvsnap] capture ...` log from `endFrame()`; `[tvsnap]` now logs only `freeze` and `unfreeze` events.

STATUS: DONE
