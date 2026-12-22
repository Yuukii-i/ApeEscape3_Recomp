Task T204

Implemented `// PROBE-T204` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:

- Added file-scope `static std::atomic<uint32_t> s_t204DispFbp{0x70u}, s_t204DispDraws{0u}, s_t204DispFromFb0{0u};`.
- At the top of `GS::queueDraw()`, checked `ctx = batch.state.context`: when `ctx.frame.fbp == s_t204DispFbp`, incremented `s_t204DispDraws`, and when `batch.state.prim.tme && ctx.tex0.tbp0 == 0u`, incremented `s_t204DispFromFb0`.
- Inside `GS::latchHostPresentationFrame()` in the `PROBE-T202` block (`s_t202LatchLogOn`), exchanged `s_t204DispDraws` (`dd`) and `s_t204DispFromFb0` (`dcopy`) to `0u`, added `dd=%u dcopy=%u` to the `[latch]` log line and `bool dd` / `bool dcopy` (`dd > 0u`, `dcopy > 0u`) to `LatchLogKey` (including `operator==`), and stored `displayFbp` into `s_t204DispFbp` when `displayFbp != 0xFFFFFFFFu`.
- No headers or CMake files modified; no build, game run, or commit performed.

STATUS: DONE
