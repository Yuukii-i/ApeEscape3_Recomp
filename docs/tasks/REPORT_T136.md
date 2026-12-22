Task T136

## Summary
Implemented the B fix (TV non-tv front-composition wait) and `[tvuv]` diagnostic logging in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, and audited the TV snapshot / shader / UV path.

## Why rule b never matched
In `ps2xRdDraw` (`rd_view.cpp`), rule `b` checks `rdIsTvCopyToScratchBatch(b2, frontN.verts, tvVpW, tvVpH)` on the non-TV front composition `frontN`. `rdIsTvCopyToScratchBatch` requires `fbp == 0x70` and `fbmsk == 0xFF000000` (the copy-to-scratch draw). That copy-to-scratch draw is emitted in the second composition `M` (which also has `hasTv == true`), not in the first scene half `frontN` (`n2d=5`). Therefore `rdIsTvCopyToScratchBatch` returned `false` for all batches in `frontN`.

## Changes made (`rd_view.cpp`)
1. **B fix (`s_tvWaitCount`, `[tvwait]`)**:
   - Added `static uint32_t s_tvWaitCount = 0u;` (reset on GPU reset, when `tvSkipRule != 0`, or when `frontN` is consumed).
   - During an active TV run (`s_tvRunActive`), when `g_rdGpu.hasCompleteComposition` is true, `!frontN.hasTv`, `tvSkipRule == 0`, `g_rdOrderQueue.size() == 1u`, and `s_tvWaitCount < 2u`, `frontN` is not popped from `g_rdOrderQueue`. Instead, `tvSkipped = true` and `tvKeepWhy = "tvWait"` keeps the previously presented image (same mechanism as T135 skip), and `[tvwait] seq=<seq>` is logged under `PS2X_RD_TVLOG=1` (capped at 40 lines).
   - After 2 consecutive waits (`s_tvWaitCount >= 2u`), `frontN` is consumed normally so the effect never freezes at the end. If `M` arrives while waiting, `g_rdOrderQueue.size() >= 2u` triggers rule `a` and resets `s_tvWaitCount`.

2. **A path audit & `[tvuv]` log**:
   - Audited `rd.vert`, `rd.frag`, `rd_gfx_vk.cpp`, and `rd_view.cpp`:
     - `rd.vert` passes `vUv = aUv` directly; `rd.frag` samples `texture(uSampler, vUv)` directly with no texture-size uniform and no CLAMP region-mode logic.
     - `rd_view.cpp` applies T128 UV scaling (`uScale = texW / fbW`, `vScale = texH / fbH`) when `hasNew2d` is true, and `rdBindTex` sets `TextureWrap::Clamp` when `wms != 0` / `wmt != 0`.
     - `rd_gfx_vk.cpp` captures `tvSnapTexId` via `vkCmdBlitImage` from `srcImage` `(0,0)-(targetW,targetH)` to `snapTex->image` `(0,0)-(tvSnapW,tvSnapH)` without y-flip, matching `uMode2d != 0` NDC orientation in `rd.vert`.
   - Added `[tvuv]` logging in `emit2dBatch` when `tvSnapSub` is true and `PS2X_RD_TVLOG=1` (capped at 20 lines), printing post-scaling `uv` min/max, `fbSize`, `clamp` register, `wms`/`wmt`, and `s_tvSnapW x s_tvSnapH`.
   - Note: `gs_frontend.cpp` vertex UV/ST/Q packing into `s_rd2dVerts` was not reached within the 12-call limit; running once with `PS2X_RD_TVLOG=1` will show from `[tvuv]` whether `local2dScratch` UVs are in texel vs normalized coords or out of `[0,1]`.

STATUS: DONE
