Task T135

Implemented T135 in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:

1. Verified `Rd2DFrame` already stores `guestFlip` and `hasTv` per queued entry in `ps2xRdPublish2D` (lines 2694, 2704), and left the T133 queue caps in `drainRdOrderPendingLocked` and `ps2xRdPublish2D` untouched.
2. In `ps2xRdDraw` (order-queue consumption), when `rdTvFxOn()` and `g_rdGpu.hasCompleteComposition` are true and the front queued composition `N` has `!N.hasTv`:
   - Rule `a`: skips `N` if `g_rdOrderQueue.size() >= 2u` and `g_rdOrderQueue[1].hasTv && g_rdOrderQueue[1].guestFlip == N.guestFlip`.
   - Rule `b`: skips `N` if `s_tvRunActive` is true, `N` has at least one 3D batch in `g_rd3dRing` / `g_rdGpu.slots` matching `N.mainRanges`, and `N` contains a copy-to-scratch batch (`rdIsTvCopyToScratchBatch`).
   - On skip, pops `N` from `g_rdOrderQueue` and leaves `chosen2dIdx = -1` so the previously presented image is kept without touching `s_consecKeptPrev`, `s_consecPartial`, or `s_orderRepeatPresents`.
3. Added `[tvskip] seq=%llu rule=%c` logging gated by `rdTvLogOn()` (`PS2X_RD_TVLOG=1`), capped at 60 lines.

Not built or run (per task constraints).

STATUS: DONE
