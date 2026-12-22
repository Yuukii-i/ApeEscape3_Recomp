Task SKIN1c

Implemented VU0 code and data memory capture and restore (`// NATIVE-SKIN1C`):
1. `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (`writeCapFile`): updated magic to `"AE3CAP2\0"`, validated `rdram`/`ctx`/`runtime`/`getVU0Code()`/`getVU0Data()`, appended `PS2_VU0_CODE_SIZE` bytes of VU0 code and `PS2_VU0_DATA_SIZE` bytes of VU0 data after RAM, checked all `fwrite` return values, and removed the file on short write.
2. `PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`: added `initVu0Code` and `initVu0Data` to `CaptureData`, updated `loadCaptureFile` to accept both `"AE3CAP1\0"` (leaving VU0 vectors empty) and `"AE3CAP2\0"` (requiring full VU0 code and data reads).
3. `PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`: added `restoreVu0` and called it before every reference, native, copy, lean, and timed/undo restore run; copies `initVu0Data` when non-empty and only copies `initVu0Code` + calls `rt.memory().markVU0CodeModified()` when `memcmp` detects a difference.
4. `PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`: compared VU0 data memory after reference and native runs without failing the capture, printing ` vu0data=%u` on native result lines.
5. `PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`: skipped `0x003BA2A0` captures lacking VU0 memory with `[leanab] skipped cap=%u: no VU0 memory in file`, logged skip reasons for all uncompared captures, and logged `[leanab] files=%u compared=%u skipped=%u` at the end.

STATUS: DONE
