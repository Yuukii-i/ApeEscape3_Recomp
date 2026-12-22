Task T133

## Summary of Changes

1. Removed T128 queue-cap protections and `tvskip` in [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp):
   - Restored `drainRdOrderPendingLocked()` to pop `g_rdOrderQueue` unconditionally while `g_rdOrderQueue.size() > 3u`.
   - Restored `ps2xRdPublish2D()` to pop `g_rdOrderPendingQueue` unconditionally while `g_rdOrderPendingQueue.size() > 6u`.
   - Removed the `tvskip` loop in `ps2xRdDraw()` and restored the `g_rdOrderQueue.size() > 2u` catch-up `pop_front()`.
   - Kept the `isTvComp` bypass for `rejectPartial` and `wantKeepPrev` in `ps2xRdDraw()`.

2. Added `[tvcopy]` diagnostic logging in [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp) and capture failure reason tracking in [rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp):
   - Added `s_lastCaptureReason` and `rdgfx_vk::capturePrevFrameLastReason()` in `rd_gfx_vk.cpp`, with a forward declaration in `rd_view.cpp` under `PS2X_HAS_SDL3`.
   - In `ps2xRdDraw()`, when `PS2X_RD_TVLOG=1` and `usedNewComposition` is true, for any textured batch with `frame & 0x1FF == 0x70` (capped at 40 lines), logs `[tvcopy]` with `seq`, batch index `bi`, `frame`, `tex0`, `bbox`, `fbFb` (`ps2xRdIsFbFeedback(b.texSerial)`), `hasDisp` (`ps2xRdHasDisplayFbp()`), `isDisp` (`ps2xRdIsDisplayFbp(srcPage)`), each sub-check of `rdIsTvCopyToScratchBatch` (`chk=cntTex,fbp,fbmsk,twth,src,bbox`), `cap` (`capturePrevFrameLastReason()` or `notCalled`/`vkInactive`/`noSdl3`), `usedNew`, and `tvRun` (`s_tvRunActive`).
   - Could not determine from static inspection alone which specific sub-check in `rdIsTvCopyToScratchBatch` or guard in `capturePrevFrameToTexture` rejected the copy; `[tvcopy]` will capture the exact failing predicate/reason on the next run.

STATUS: DONE
