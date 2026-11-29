Task LP1

## Files Touched (`// FEAT-LAMP`)
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h` (new)
   - Defines `kRdMaxLamps = 32u`, `RdLamp` (default color `{1.0f, 0.75f, 0.45f}`, intensity `1.5f`, radius `250.0f`), `RdLampSnapshot`, and thread-safe API (`ps2xLampsTick`, `ps2xLampsSnapshot`, `ps2xLampsAddAt`, `ps2xLampsSelect`, `ps2xLampsUpdate`, `ps2xLampsDelete`, `ps2xLampsSave`).
2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp` (new)
   - Loads `<settings dir>/<stage>.lights.ini` on stage change and on file mtime change (~1/s), skipping malformed lines; saves all lamps (`lamp=x,y,z,r,g,b,intensity,radius`), logging `[lamp] loaded n= file=`, `[lamp] saved n= file=`, and `[lamp] add n=`.
3. `PS2Recomp/ps2xRuntime/CMakeLists.txt`
   - Added `src/lib/render/rd_lamps.cpp` to `ps2_runtime`.
4. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`
   - Included `"rd_lamps.h"` and called `ps2xLampsTick(g_stageName)` on stage change and ~1/s mtime check.
5. `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`
   - Included `"../render/rd_lamps.h"`; pressing `L` (`SDL_SCANCODE_L`, non-repeat, `!ps2xSdlImGuiWantsKeyboard()`, `ps2xFreeCamActive()`) adds a lamp at `ps2xFreeCamGetInfo().pos` and selects it.
6. `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`
   - Included `"render/rd_lamps.h"` and added `"Lamps"` section in `drawEnhanceProfileControls()`: `"Add at camera"`, selectable `"Lamp N (x, y, z)"` list, colour edit, `"Intensity"` (`0..8`), `"Radius"` (`20..3000`, logarithmic), `"Move to camera"`, `"Delete"`, `"Save lamps"`, and `"unsaved"` indicator.
7. `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`
   - Included `"rd_lamps.h"` and `"../dev/free_cam.h"`.
8. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`
   - Appended `lampInfo[4]`, `lampPosRadius[32][4]`, `lampColor[32][4]` at the end of `EnhFxUniforms` (updated `static_assert` to `(6 * 16 + 92 * 4) * sizeof(float)`).
   - Updated `enhApplyEffects()` to run even when all other effects are off if `!lampSnap.lamps.empty()`, and populated `u.lampInfo` / `u.lampPosRadius` / `u.lampColor` (with `u.lampInfo[1] = ps2xFreeCamActive() ? 1.0f : 0.0f`).
9. `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`
   - Appended `uLampInfo`, `uLampPosRadius[32]`, `uLampColor[32]` at the end of `Settings` (`std140`).
   - Before haze on `!s.sky` pixels (computing `normalAt(s, p)` if not yet computed): accumulates `source.rgb * lampColor.rgb * intensity * (1 - (d/r)^2)^2 * (max(dot(n, v/d), 0) * 0.8 + 0.2)`.
   - After grading and shoulder (when `uLampInfo.y > 0.5`): projects each lamp with `uClipFromWorld` and draws a 6 px dot with dark rim (10 px with white rim for the selected lamp).

## Lamp File Location
- `<settings dir>/<stage>.lights.ini`, where `<settings dir>` is `PS2X_ENH_DIR` if set and non-empty, otherwise `enhanced/levels` (matching `rd_enhance_profile.cpp:276-282`).

## Verification
- Re-read `shaders/fx_effects.frag`, `rd_enhance_vk.inc`, `rd_lamps.h`, and `rd_lamps.cpp`; verified `EnhFxUniforms`/`Settings` `std140` layout match (464 floats), `#include`s, declaration order, and no edits to existing headers.

STATUS: DONE
