Task T212d

Edited `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (only file modified; no headers or CMake files touched, no build/run/commit performed):
- Added `s_t212Filter` (`PS2X_CUTIN_FILTER=1`, read once) in the `// PROBE-T212` block of `GS::queueDraw` (lines 8808-8811, marked `// PROBE-T212d`).
- Added `passFilter` gating on per-batch `[t212] f=...` logging so that when `PS2X_CUTIN_FILTER=1`, lines are only logged (and counted toward `s_t212Cap`) when `isGeomKick` is true, `bandFate` is not `"admitted"`, or `ctx.frame.fbp != 0u` (lines 8848-8849, marked `// PROBE-T212d`).
- Trigger lines, line formats, and `PS2X_CUTIN_LOG=1` gating are unchanged.

STATUS: DONE
