Task T146b

Updated the two remaining call sites in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` to match the T146 signatures, marked with `// PROBE-T146`:

1. `csLogFrame` at `rd_view.cpp:4985-4988` (early-return `!g_rdGpu.shaderReady || (!hasDrawable3d && !hasDrawable2d)`):
   Added the 12 new arguments using the valid in-scope values at that point (`static_cast<uint32_t>(g_rdGpu.drawBatches.size())`, `static_cast<uint32_t>(g_rdGpu.local2dBatches.size())`, `g_rdGpu.lastMainSerialCount`, `g_rdGpu.activeGMin`, `g_rdGpu.last2dSeq`, `g_rdGpu.last3dSeq`, `chosen2dIdx`, `coverFail`, `csOrderQSize`, `csOrderPendSize`, `selfHeal ? 1 : 0`, `picWhy`).
2. `rdIsDofSkipBatch` at `rd_view.cpp:6973` (3D batch loop):
   Passed the batch's `alpha` and `test` values (`rdIsDofSkipBatch(prim, tex0, frame, alpha, test)`).

Checked all other occurrences in `rd_view.cpp` (both functions are `static` / `static inline` in `rd_view.cpp`, so no other `.cpp` files can call them):
- `csLogFrame` at `rd_view.cpp:9302-9305`: 19 arguments, matches definition at `rd_view.cpp:332-336`.
- `rdIsDofSkipBatch` at `rd_view.cpp:3074`, `6323`, `8244`: all pass 5 arguments `(prim, tex0, frame, alpha, test)`, matching definition at `rd_view.cpp:401`.

STATUS: DONE
