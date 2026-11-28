Task SA

Implemented the guest-memory scenery decoder, standalone test, scanning service, and runtime/CMake hooks (Steps 1-3, no rendering).

## Files
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.h` (22 lines, existing, kept as-is)
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp` (481 lines, new)
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.h` (11 lines, new)
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp` (164 lines, new)
- `tools/scenery_test.cpp` (61 lines, new)
- `tools/scenery_test.bat` (11 lines, new)
- `PS2Recomp/ps2xRuntime/CMakeLists.txt` (edited: added `rd_scenery_decode.cpp` and `rd_scenery.cpp` next to `rd_enhance_profile.cpp`, marked `# FEAT-SCN1`)
- `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` (edited: included `render/rd_scenery.h`, added `ps2xSceneryTick` next to `ps2xEnhanceProfileTick` and `ps2xSceneryShutdown` on normal exit, marked `// FEAT-SCN1`)

## Standalone Test Results
Compiled `scenery_test.cpp` and `rd_scenery_decode.cpp` with MSVC (`/std:c++20 /O2 /W3`) and `rd_scenery.cpp` (`/c /std:c++20 /W3`):
- `logs/level/castle_a_pcsx2_ram.bin`: `pieces=26 triangles=28260`
- `logs/level/beach2_pcsx2_ram.bin`: `pieces=45 triangles=24962`
- `--garbage`: `garbage ok`

## Notes / Spec Deviations
- `C:\ApeEscape3_Recomp\build\` is not writable from the sandbox (`Access is denied`), so the test binary was compiled to `%TEMP%\scenery_test.exe` for verification. `tools/scenery_test.bat` targets `/Febuild\scenery_test.exe /Fo%TEMP%\` for normal non-sandboxed execution.
