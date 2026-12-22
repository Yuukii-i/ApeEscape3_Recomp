Task T132

## Changes
1. **Removed T131 mid-pass capture** in `draw2dUntil` ([rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp)):
   - Deleted the mid-pass `beginBackbufferCopy` / `copyBackbufferToTexture` block that broke the active render pass and captured the current frame instead of the previous one.
2. **Added pre-clear previous-frame capture** ([rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp#L5711-L5795), [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp#L5034-L5066)):
   - Declared and implemented `rdgfx_vk::capturePrevFrameToTexture(uint32_t &texId, int &texW, int &texH, int vx, int vy, int vw, int vh)`.
   - At the start of `ps2xRdDraw` (before `clearScreenBuffers` or any draw/render pass of the new frame), when `rdTvFxOn()` is enabled, `usedNewComposition` is true, `!s_tvRunActive`, and the composition contains a batch matching `rdIsTvCopyToScratchBatch`, it blits `srcImage` (`s_vk.resolveImage` when MSAA is active, otherwise `s_vk.colorImage`) from the previous finished frame into `s_tvSnapTexId`.
   - Verified `beginFrame`, `ensureTargets`, and T128 handling: `endFrame` leaves `srcImage` in `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL`; `beginFrame` does not clear `srcImage`, and `ensureTargets` preserves `srcImage` when `targetW`/`targetH` are unchanged (otherwise it recreates targets with `VK_IMAGE_LAYOUT_UNDEFINED`, causing `capturePrevFrameToTexture` to skip). If there is no previous frame (`srcImage == VK_NULL_HANDLE` or `srcLayout == VK_IMAGE_LAYOUT_UNDEFINED`), it skips.
   - No render pass is open at the capture point and no CPU wait is performed; `s_tvSnapTexId` is allocated/recreated only when `texId == 0` or `(texW, texH) != (vw, vh)`.
3. **Updated `tvskip`** ([rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp#L3690-L3720)):
   - Prevented `tvskip` from dropping a non-TV composition (`!nFrame.hasTv`) when `!s_tvRunActive` and `nFrame` contains a batch matching `rdIsTvCopyToScratchBatch`.
4. **Probes**:
   - Kept all `PS2X_RD_TVLOG` logging and shot triggers (shots remain gated on `rdTvLogOn()`).
   - Added `[tvsnap] capture seq=%llu size=%dx%d texId=%u\n` capped at 50 lines.

## Per-frame Cost
- **Normal gameplay (copy frames, outside a TV run)**: No render-pass break and no CPU wait. One `vkCmdBlitImage` (plus layout barriers) from the previous frame's `srcImage` into the persistent `s_tvSnapTexId` before the frame's render pass begins (plus one-time `s_tvSnapTexId` allocation on first capture or viewport resize).
- **When no copy batch exists (or during an active TV run / non-new composition)**: ~0 (a fast integer scan over `local2dBatches` checking `frame` fbp/fbmsk and `tex0` `tw`/`th` when `usedNewComposition && !s_tvRunActive`, with 0 GPU commands, 0 barriers, and 0 render-pass breaks).

## Verification
- Not built or run (per task instructions).

STATUS: DONE