Task T212c

Edited `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (`GS::queueDraw`, `// PROBE-T212c` block):
1. Added `s_t212Cap` (`uint32_t`, read once from `PS2X_CUTIN_CAP`, defaulting to `30000u` when unset/invalid/`<= 0`, clamped to `UINT32_MAX`) and replaced the hardcoded `30000u` line cap checks for both the trigger line and draw log lines.
2. Added `s_t212Always` (`bool`, read once from `PS2X_CUTIN_ALWAYS == "1"`). When set, logging is armed whenever `nowMs - s_t212FirstMs >= s_t212FromMs` without needing the trigger batch; the trigger check and `[t212] trigger` log line remain unchanged when it fires.
3. No headers or CMake files were touched; no build or game run was performed.

STATUS: DONE
