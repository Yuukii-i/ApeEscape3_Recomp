Task T203

Implemented `// FIX-T203` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` inside `GS::latchHostPresentationFrame()`:

Summary of changes:
- Read `extern std::atomic<uint64_t> g_gsFrameKicks;` (function-local extern), compared `t203Kicks != s_t203LastKicks` into `guestDrew`, and updated `s_t203LastKicks`.
- Added `s_t203IdleFixOn` reading `PS2X_RD_IDLE_FIX` once (default enabled; `PS2X_RD_IDLE_FIX=0` restores the previous always-increment behaviour).
- Updated `s_rdEmptyLatches` so that when `!frameHasGeom`, it increments only when `!s_t203IdleFixOn || guestDrew` (keeping `useRepeat` active during idle latches with no new guest frame).
- Kept the `PROBE-T202` `[latch]` log and added `idle=%d` (`!guestDrew`) to both `LatchLogKey` (including `operator==`) and the `ps2xSafeLog` output.
- No headers or CMake files modified; no build, game run, or commit performed.

STATUS: DONE
