Task T212b

Updated `PROBE-T212` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` inside `GS::queueDraw(const GSPrimitiveBatch &batch)` (marked with `// PROBE-T212b` while preserving `// PROBE-T212`):
- Added `s_t212FromMs` reading `PS2X_CUTIN_FROM_MS` once (integer, default `0ull`).
- Recorded `s_t212FirstMs` from `GetTickCount64()` (via `getAbsMs()`) on the first `queueDraw` call reaching the probe, and ignored triggers while `(nowMs - s_t212FirstMs) < s_t212FromMs`.
- Replaced the 240-csv-frame window (`s_t212FramesLeft`, `s_t212LastFrame`, `s_t212HasFrame`) with a 4000 ms time window (`s_t212Armed`, `s_t212UntilMs = nowMs + 4000ull`, re-armed on every accepted trigger and disarmed when `nowMs > s_t212UntilMs`).
- Raised the `s_t212Lines` cap from `8000u` to `30000u` while keeping both `[t212]` log line formats unchanged.
- No headers or CMake files were modified; no build, run, or commit was performed.

STATUS: DONE
