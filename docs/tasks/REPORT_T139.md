Task T139

Implemented TV affine squash mapping and TV run release in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:

1. **Affine map `S` and copy-into-scratch scanning (`rdScanTvCopyAndUpdateMap`, `rdResetTvMap`)**:
   - Replaced the single-frame `s_tvMapValid`/`s_tvMapDst`/`s_tvMapSrc` state with per-axis scale+offset affine map `S` (`s_tvMapScaleX`, `s_tvMapScaleY`, `s_tvMapOffX`, `s_tvMapOffY`), initialized to identity (`1.0f, 1.0f, 0.0f, 0.0f`).
   - Before skipping, dropping, or adopting any composition during an active TV run (as well as the first TV composition and its paired skipped `N` in rule `a`), `rdScanTvCopyAndUpdateMap` scans `comp.batches` for `rdIsTvCopyToScratchBatch`, computes `dst` (scratch pixels) and `src` (display pixels from `uv * TEX0 size`), and updates `S`:
     `new S(p) = S_old(src.min + (p - dst.min) * src.size / dst.size)`.
   - Logs `[tvmap] seq=<seq> skipped=<0|1> copies=<n> dst=(...) src=(...) S=(...)` (capped at 60).
   - In `hasNew2d`, applies `S` to TV band UVs (`p = uv * TEX0 size`, `uv = S(p) / (fbW, fbH)`).

2. **TV run release and rule `b` gating (`rdReleaseTvRun`, `ps2xRdDraw`)**:
   - `isTvCompThisFrame` now requires `usedNewComposition` to be true, so every `ps2xRdDraw` call without a newly drawn TV composition (including skipped, kept, waited, and early-return `emptyDraw`) increments `s_tvSnapMissCount` toward the 10-miss release.
   - Rule `b` now applies only while `s_tvRunActive && s_tvSnapMissCount < 6u`.
   - On 10 misses (and GPU reset), `rdReleaseTvRun()` unfreezes the snapshot (`rdgfx_vk::setTvSnapFrozen(false)`, `rdgfx_vk::clearTvSnapValid()`), resets `S` to identity via `rdResetTvMap()`, and clears run state (`s_tvRunActive`, `s_tvSnapFilled`, `s_tvSnapMissCount`, `s_tvWaitCount`).

Not built or run per task instructions.
STATUS: DONE
