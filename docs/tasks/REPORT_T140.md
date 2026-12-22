Task T140

Implemented PROBE-T140 diagnostic logging (gated on `PS2X_RD_TVLOG=1`, no behaviour changes):

1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - Added plain global `bool g_tvDiagActive = false;` at file scope.
   - In `ps2xRdPublish2D`, when `rdTvLogOn()` is enabled, sets `g_tvDiagActive = true` with a 120-publish countdown when `hasTvE00` is true, and clears `g_tvDiagActive = false` after 120 publishes without a TV composition.

2. `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
   - Declared `extern bool g_tvDiagActive;` and added `tvGsLogOn()` (`PS2X_RD_TVLOG=1`).
   - Added `TvGsKickMeta`, `s_tvGsBatchMeta` (kept in sync with `s_rd2dBatches` across all flush/split/reset paths), `s_tvGsPendingLines`, and a 4-publish ring buffer (`s_tvGsRing[4]`) with a 1500-line total cap (`s_tvGsLogLines`).
   - In `GS::queueDraw` and `GS::latchHostPresentationFrame`, logs every non-geom primitive kick (`published`, `rtSkipped`, `pointLine`, `other-prim`) with `[tvgs] pub=<seq> reason=... prim=... frame=(fbp,fbw,psm,fbmsk) tex0=(tbp0,tbw,psm,tw,th) zbuf=... test=... alpha=... clamp=... sc=(...) xyoff=(...) vc=... pos=(...) uv=(...)`.
   - In `GS::writeRegisterUnlocked` (`GS_REG_TRXDIR`), logs GS host->local (`H2L`, `trxdir=0`) and local->local (`L2L`, `trxdir=2`) transfers as `[tvgs] pub=<seq> xfer dir=... src=(bp,bw,psm) dst=(bp,bw,psm) rect=(...)`.
   - Dumps the 4-publish ring buffer on the transition when `g_tvDiagActive` becomes true, and logs subsequent publishes while `g_tvDiagActive` remains true, up to 1500 lines total.

Not built or run per task instructions.

STATUS: DONE
