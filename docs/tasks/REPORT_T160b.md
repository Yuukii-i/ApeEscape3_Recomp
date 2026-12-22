Task T160b

Fixed all declaration-order and missing-declaration compile errors reported in `logs/build_all_errors.txt` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (with `// PROBE-T160` markers; no headers, `rd_view.cpp`, or `rd_gfx_vk.cpp` needed changes as only `gs_frontend.cpp` had errors in `logs/build_all_errors.txt`):

1. Added `std::atomic<uint64_t> g_gqBuild{0}, g_gqSubmit{0}, g_gqDraws{0}; // PROBE-T160` directly above `ps2_gs_front_stats` (which also resolves the `g_gqBuild` / `g_gqSubmit` / `g_gqDraws` errors in `GS::vertexKick` and `GS::flushPendingDraws`).
2. Moved `rdCompareEnabled()`, `struct T160GsFrame`, `kT160GsRingCap`, `s_t160GsMtx`, `s_t160GsRing`, `s_t160GsWriteIdx`, and `ps2xGsGetCompareFrame()` above `GS::latchHostPresentationFrame()` so they are declared before their uses in `GS::latchHostPresentationFrame()`.
3. Added `extern std::atomic<bool> g_ps2xOracleActive; // PROBE-T160` above `GS::latchHostPresentationFrame()` so `g_ps2xOracleActive` is declared before use while keeping its definition at the `PROBE-T153c` section.

Not built or run per task instructions (`DO NOT run the game, build or commit`).

STATUS: DONE
