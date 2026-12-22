Task T129

## Summary of Changes

1. **Tightened `rdIsNonFullE00Batch` and unified predicate (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)**:
   - Added checks requiring `tw == 9` and `th == 9`, `(b.frame & 0x1FFull) != 0x70ull`, bbox width `(x1 - x0) >= 8.0f`, and bbox centre within `24.0f` units of screen centre `(0.5f * w, 0.5f * h)` on both axes, in addition to `tbp0 == 0xE00`, `psm == 0` (when `requirePsm0` is true), and bbox not full screen.
   - Replaced the inline `0xE00` check in `FEAT-RD36` tail-clear dropping and updated `ps2xRdPublish2D` / `logTvDraw` to use `rdIsNonFullE00Batch` with `requirePsm0 = true` so the exact same predicate is used everywhere.

2. **Added `PROBE-T129` image capture (`rd_view.cpp`, `rd_gfx_vk.cpp`)**:
   - In `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`, added `RdVkState::PendingShot`, `pendingShots`, `writeBmp24`, `flushPendingShots` (flushed in `beginFrame()` after the frame fence wait and in `ensureTargets()` after `vkDeviceWaitIdle`), `recordImageShot`, `rdgfx_vk::saveTextureShot`, and `rdgfx_vk::saveBackbufferShot` (reusing `createHostBuffer` and `WriteBmp24`-style 24-bit BMP output).
   - In `rd_view.cpp`, gated on `rdTvLogOn()` (`PS2X_RD_TVLOG=1`), up to 3 snapshot runs (`s_tvShotRun < 3u`):
     - Saves `logs/tvshot/r<run>_snap_seq<drawnSeq>.bmp` right after `s_tvSnapTexId` capture.
     - Saves `logs/tvshot/r<run>_tv<00..09>_seq<drawnSeq>.bmp` after drawing for the first 10 TV compositions.
     - Saves `logs/tvshot/r<run>_post<00..09>_seq<drawnSeq>.bmp` after drawing for the 10 draws after the run ends.

3. **Added `[tvall]` and extended `[tvdraw]` (`rd_view.cpp`)**:
   - Added `g_tvRunActiveForPub` so `ps2xRdPublish2D` logs `[tvall] seq=... n2d=... n3dSerials=... hasTv=...` for every published composition while a run is active (+10 draws) when `PS2X_RD_TVLOG=1`.
   - Extended `[tvdraw]` with `cleared=%d` (set when `clearScreenBuffers` runs at line 5045) and `drawn2d=%llu` (`draws2dThisFrame`), and extended the tail window to 10 draws.

4. **Findings on why the TV quad could come out black (by reading)**:
   - **Alpha / TCC / Blend & Vertex colour**: `emit2dBatch` forces `tccVal = 0` when `tvSnapSub` is true, so `rd.frag` takes alpha from vertex colour `vc_a` (`a_ps2 = vc_a`) and for `uTfx == 0` (MODULATE) computes `rgb = t.rgb * vc_rgb / 128.0`. If guest vertex colour has `vc_rgb == 0` or `vc_a == 0`, the quad will render black or transparent over the cleared black backbuffer.
   - **UV scaling on reused scratch buffer**: Clean. `g_rdGpu.local2dScratch` is freshly copied from `chosen2d.verts` when `hasNew2d` is true, and UV scaling only runs inside `if (hasNew2d)`, so it is not applied twice when `local2dScratch` is reused.
   - **Image layout in `copyBackbufferToTexture`**: Clean. `createTexture2DInternal` leaves `tex->image` in `SHADER_READ_ONLY_OPTIMAL`; `copyBackbufferToTexture` transitions it to `TRANSFER_DST_OPTIMAL`, blits from `srcImage` (`TRANSFER_SRC_OPTIMAL`), and transitions `tex->image` back to `SHADER_READ_ONLY_OPTIMAL` and `srcImage` back to `COLOR_ATTACHMENT_OPTIMAL`.
   - **Copying from an already-cleared image**: `s_tvSnapTexId` capture runs before `clearScreenBuffers(0,0,0,0)` in `ps2xRdDraw`. However, `clearScreenBuffers` at line 5045 runs with `inRenderPass == false`, so `rd_gfx_vk::clearScreenBuffers` calls `ensureRenderPass(true, 0,0,0,0)` which uses `VK_ATTACHMENT_LOAD_OP_CLEAR` (ignoring `setColorMask(false,false,false,true)`) and clears the entire RGBA backbuffer to black every `ps2xRdDraw`. If the previous frame did not draw (or `srcLayout == UNDEFINED`, causing `copyBackbufferToTexture` to clear `srcImage` to black), the captured snapshot is black. Additionally, the mid-level `8x8` `tw=7,th=7,fbp=0x70` batch previously triggered capture prematurely (fixed in item 1).
   - No speculative code changes were made to `copyBackbufferToTexture` or UV scaling.

## Unverified by Reading

- Not built or run in the game (per task rules).

STATUS: DONE
