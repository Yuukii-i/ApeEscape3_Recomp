Task T213

Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (only file modified; no headers or CMake files touched, no build/run/commit performed):
- Added `s_t213FatesOn` (`PS2X_RD_FATES=1`, read once into a static), a 24-entry static fate tally `{const char *fate, uint32_t count}`, and `// PROBE-T213` state right above `log2dReason`.
- At the top of `log2dReason` (before any early return), when `s_t213FatesOn` is true, tallied `fate` via `std::strcmp` into the 24-entry array (ignoring extras beyond 24).
- Right before `csLogFrame(g_rdGpu.frames, drawn3dThisFrame, ...)`, when `s_t213FatesOn` is true, formatted `[t213] abs=%llu frame=%u in2d=%u drawn3d=%u draws2d=%u newComp=%d heldComp=%d fates: <fate>=<n> ...` (using the existing `_WIN32` `GetTickCount64()` dllimport declaration, `0` elsewhere; appending `unlogged=<n>` if `in2d` exceeds the tallied fate sum), printed via `ps2xSafeLog` only when the post-`frame=%u` tail differs from the previous printed frame or `in2d >= 100` (capped at 4000 lines per run), and cleared the tally each frame.

STATUS: DONE
