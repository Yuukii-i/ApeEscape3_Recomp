Task T143

Cleanup of the `wip/tv-poweroff` branch before merge with no behaviour change. All kept TV power-off squash and progressive blur logic is marked with `// FIX-TV`.

## Changes by File

### `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
- Removed all `PROBE-T140` diagnostic code (`g_tvDiagActive`, `tvGsLogOn`, `TvGsKickMeta`, `s_tvGsBatchMeta`, `s_tvGsPendingLines`, `s_tvGsRing`, `s_tvGsRingHead`, `s_tvGsRingCount`, `s_tvGsPubSeq`, `s_tvGsLogLines`, `tvGsComputeKickMeta`, `tvGsFormatKickBody`, `tvGsFlushPublish`, `tvMeta`/`s_pubTvMeta` plumbing, and `[tvgs]` logging).
- Nothing in `gs_frontend.cpp` is needed by the TV power-off fix.

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`
- Removed unused `tvSnapFrozen` state and `setTvSnapFrozen()`.
- Kept `rdTvFxOn()` (`PS2X_RD_TVFX`), `tvSnapTexId`/`tvSnapW`/`tvSnapH`/`tvSnapValid`/`tvSnapCapture`, `beginFrame` reset, `endFrame` snapshot resize and blit, `setTvSnapCapture()`, `getTvSnapTex()`, `clearTvSnapValid()`, and `resetTvSnap()`, marked `// FIX-TV`.

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
- Removed all TV diagnostic logging, counters, and state (`PROBE-T126`, `PROBE-T127`, `PROBE-T129`, `PROBE-T136`, `PROBE-T140`, `rdTvLogOn`, `g_tvDiagActive`, `g_tvLastPubHasE00`, `g_tvLastPubSeq`, `s_tv127Lines`, `s_tvDrawTailCalls`, `tvPubHasE00`, `tvPubSeq`, `tvKeptPrev`, `tvKeepWhy`, `tvN2dBeforeTail`, `tvN2dAfterTail`, `tvCleared`, `tvDrawn2d`, `logTvDraw`, `s_tvSkipLogs`, `s_tvWaitLogs`, `s_tvUvLogs`, and `[tvpub]`/`[tvdraw]`/`[tvskip]`/`[tvwait]`/`[tvsnap]`/`[tvuv]` log blocks).
- Removed dead/unused TV declarations and variables (`setTvSnapFrozen`, `s_tvSnapFbo`, `tvSkipped`).
- Kept all TV power-off squash and progressive blur behaviour (`rdTvFxOn`, `rdIsNonFullE00Batch`, `rdFindNonFullE00Batch`, `rdReleaseTvRun`, `guestFlip`/`hasTv` order-queue tagging, catch-up guard, `tvSkipRule` `'a'`/`'b'`, `tvWait`, `isTvComp` `rejectPartial`/`wantKeepPrev` bypass, UV remapping, widescreen scissor handling, end-of-frame snapshot latch and active-run tracking, `shouldDefer2d` bypass, `tvSnapSub` texture/sampler/TCC binding, `fbFeedback` bypass, `resolve2dTexId` override, and 2D tail-clear preservation), marked `// FIX-TV`.

## Verification
- Verified by inspection of all edited sections; no build, game run, or commit was performed per task constraints.

STATUS: DONE
