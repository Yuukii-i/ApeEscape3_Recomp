Task FC1b

## Changes (`// FEAT-FREECAM`)
- `PS2Recomp/ps2xRuntime/src/lib/dev/free_cam.cpp`:
  - Added `#include "ps2_runtime_macros.h"` after `#include "ps2_runtime.h"` so `GPR_U32` is defined.
  - Set `st.upSign = 1.0f;` unconditionally in `initAnglesFromVec()` (world up is `+Y`), with `(void)upY;`.

## Verification
- Re-read the entire `PS2Recomp/ps2xRuntime/src/lib/dev/free_cam.cpp` (lines 1-305):
  - All standard headers (`<algorithm>`, `<atomic>`, `<chrono>`, `<cmath>`, `<cstdlib>`, `<cstring>`, `<mutex>`) are included.
  - `PS2_RAM_SIZE` is visible from `include/ps2_runtime.h` / `include/ps2_runtime_macros.h`.
  - `extern void ps2xSafeLog(const char *fmt, ...);` matches the definition in `ps2_runtime.cpp:956`.
  - `GPR_U32` is defined in `include/ps2_runtime_macros.h`.

STATUS: DONE
