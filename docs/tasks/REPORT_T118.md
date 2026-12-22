Task T118

Summary:
- Updated `PS2Recomp/ps2xRuntime/CMakeLists.txt` inside the `if(PS2X_ENABLE_DEBUG_UI AND NOT PS2X_IS_VITA AND NOT PS2X_IS_ANDROID)` block (lines 1054-1056) to add `PS2X_HAS_SDL3=1` as a per-source `COMPILE_DEFINITIONS` property on `src/lib/ps2_debug_panel.cpp` when `PS2X_ENABLE_SDL3 AND NOT PS2X_IS_ANDROID AND NOT PS2X_IS_VITA`, marked `# FIX-T118`.
- Did not modify `target_compile_definitions` on `ps2EntryRunner` or any other target flags.
- Verified `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp` across the entire file: the only `#if defined(PS2X_HAS_SDL3)` block is at lines 102-123, which declares `ps2xSdlGetGamepads` and `ps2xSdlRefreshActivePad` instead of the empty inline stubs. No `.cpp` or header files were modified.
- Build and runtime execution were not run (no shell/terminal commands permitted).

STATUS: DONE
