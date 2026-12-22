Task T201d

## Changes Implemented
1. `recomp_source/sub_005E8A30_0x5e8a30.cpp`: Removed the `FIX-T201c` `ps2xNoteDemoObj` hook line so the generated file is back to its original generated content.
2. `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`: Added `const uint8_t *ps2xEeRdram() { return s_activeRuntime ? s_activeRuntime->memory().getRDRAM() : nullptr; } // FIX-T201d` at file scope after `s_activeRuntime`.
3. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - Removed `kT201MaxDemoObjs`, `T201DemoObjEntry`, `g_t201DemoObjs`, `g_t201DemoObjCount`, `ps2xNoteDemoObj`, and all `[demo]` / `demoActive` tracking.
   - Declared `extern const uint8_t *ps2xEeRdram();` and read the cutscene signal once per `ps2xRdRender` frame via volatile loads: `(obj = u32[0x635530] & 0x1FFFFFFF) != 0 && (obj & 3) == 0 && obj + 8 < 32 MiB && u32[obj] == 0x006ADE10 && u8[obj + 4] != 0`.
   - Added `[cutsig] active=%d obj=%x` change-only logging when `PS2X_BARS_LOG=1` (capped at 200 lines).
   - Updated the T201c last-in-frame bar drawing to activate on `s_rdBarsOn && cutsceneActive` with rows `33`/`417` of `448`, and gated the legacy T199b/T199e/T200c/T200d bar draw paths on `cutsceneActive` so they never draw bars when the cutscene signal is off.
4. No headers or CMake files were modified; no build, game run, or commit was performed.

STATUS: DONE
