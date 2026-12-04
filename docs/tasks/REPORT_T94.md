Task T94
- Removed windows.h/psapi.h and Win32 calls from PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp.
- Created PS2Recomp/ps2xRuntime/src/lib/render/rd_memprobe.cpp with ps2xRdMemProbeLogProc/ps2xRdMemProbeLogVm (standard headers + windows.h/psapi.h + psapi.lib pragma, extern ps2xSafeLog, no raylib).
- Wired extern declarations in rd_texture.cpp while keeping [mem] tex/stage/vk logging intact.
- Added src/lib/render/rd_memprobe.cpp to explicit ps2_runtime sources in PS2Recomp/ps2xRuntime/CMakeLists.txt.
- Verified rd_gfx_vk.cpp and rd_scenery.cpp T93 edits (declaration order, function-like macros, #undef placement).
STATUS: DONE
