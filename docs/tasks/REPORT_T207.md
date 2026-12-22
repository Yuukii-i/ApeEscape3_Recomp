Task T207

Implemented `// PROBE-T207` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:

- Added static `s_big2dLog` reading `PS2X_RD_BIG2D=1` once (after `ps2xLoadConfig()`), per-frame counter `s_big2dCall`, 1-second rate-limit state `s_big2dSecStart` / `s_big2dLinesSec`, and per-frame line counter `big2dFrameLines` right after `i2d = startIdx`.
- At the top of `log2dReason(size_t idx, const Rd2DBatch &b, const char *fate)` (before existing early returns), when `s_big2dLog` is enabled:
  - Computes the batch bbox over `g_rdGpu.local2dScratch[b.first .. min(b.first + b.count, size))`, clamps it to `fbSize`, and checks `clampedArea >= 0.5f * fbSize[0] * fbSize[1]`.
  - Under a 200 lines/sec cap (`s_big2dLinesSec < 200u`), logs:
    `[big2d] call=%u i=%zu n=%u tex=%d abe=%d prim=%u col=%08x tbp=%x alpha=%llx fbp=%x bbox=%d,%d-%d,%d fate=%s`
- Updated the `emit2dBatch` `logReason` guard to also trigger when `s_big2dLog` is true so `drawn`, `drawn-texUnresolved`, and `merged` fates are logged.
- At the end of the 2D pass (after `deferred2d` and before the `[barsrd]` check), logs `[big2d-end] call=%u lines=%u` once per frame when `s_big2dLog && big2dFrameLines > 0u`.
- No headers or CMake files touched; no build, game run, or commit performed.

STATUS: DONE
