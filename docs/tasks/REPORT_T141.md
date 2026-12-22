Task T141

Implemented the affine band-based TV map in [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp):
- Removed copy-batch scanning: deleted `rdIsTvCopyToScratchBatch`, `rdScanTvCopyAndUpdateMap`, `tvScannedAdopted`, and all copy-batch scan calls from the `g_rdOrderQueue` pop/adopt paths.
- Kept the per-run affine transform `S` (`s_tvMapScaleX`, `s_tvMapScaleY`, `s_tvMapOffX`, `s_tvMapOffY`), initialized to identity and reset by `rdResetTvMap()` / `rdReleaseTvRun()`.
- In `ps2xRdDraw` under `if (hasNew2d)` (once per adopted composition, before the widescreen/layout remap), for the first non-full `0xE00` band batch (`rdIsNonFullE00Batch`), computed guest position rect `P` and texel UV rect `U` (`uv * (1 << tw, 1 << th)`), updated `S_new(p) = S_old(U.min + (p - P.min) * U.size / P.size)`, logged `[tvmap]` with `seq`, `P`, `U`, and `S` (capped at 60 lines, gated on `rdTvLogOn()`), and remapped every band batch vertex's `uv` to `S_new(vt.pos) / (fbW, fbH)`.
- Preserved the T140 probe (`g_tvDiagActive` and `ps2xRdPublish2D` `rdTvLogOn()` block) without modifying headers or building/running the game.

STATUS: DONE
