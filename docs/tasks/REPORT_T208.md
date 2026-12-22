Task T208

Implemented `// PROBE-T208` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:

- Verified no existing `<windows.h>` include or `GetTickCount64` declaration at the top of `gs_frontend.cpp`, and added `#ifdef _WIN32` / `extern "C" __declspec(dllimport) unsigned long long __stdcall GetTickCount64(void);` at file scope after `#include <thread>`.
- Updated the `PROBE-T202` `[latch]` block in `GS::latchHostPresentationFrame()`:
  - Replaced `s_t202LatchLogOn` with `s_t202LatchLogMode` (`0` = off, `1` = `PS2X_LATCH_LOG=1`, `2` = `PS2X_LATCH_LOG=2`), emitting no output unless `PS2X_LATCH_LOG` is `1` or `2`.
  - Added `abs=%llu` populated from `GetTickCount64()` (under `#ifdef _WIN32`, `0ull` otherwise) to the `[latch]` log line.
  - When `s_t202LatchLogMode == 2`, logs every latch without change-key compression, capped at `3000u` lines total (`s_t208Lines < 3000u`); `PS2X_LATCH_LOG=1` preserves change-key compression and `s_t202Same` counting.
- Kept all T202-T206 fields and behaviour intact; no headers or CMake files touched; no build, game run, or commit performed.

STATUS: DONE
