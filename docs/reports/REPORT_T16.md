Task T16

Summary:
Fixed all 12 unresolved external link errors by exposing global-scope definitions in `rd_gfx_vk.cpp` for the functions previously defined only inside `namespace rdgfx_vk` (via `#include "rd_enhance_vk.inc"`).

Root Cause & Fix:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` includes `rd_enhance_vk.inc` inside `namespace rdgfx_vk { ... }`, so the 12 functions defined in `rd_enhance_vk.inc` were placed in `rdgfx_vk::` rather than global scope `::` as declared in `rd_enhance.h`.
- Added global-scope forwarding definitions in `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` (after `} // namespace rdgfx_vk`, inside `#if defined(PS2X_HAS_SDL3)` alongside `ps2xEnhanceApply` and `ps2xPerfHud*`) with exact matching signatures:
  - `void ps2xTodOnStageChanged(const char *stage)`
  - `float ps2xTodCurrentHour()`
  - `void ps2xTodSetCurrentHour(float hour)`
  - `void ps2xWeatherOnStageChanged(const char *stage)`
  - `int ps2xWeatherEffectiveType(bool zoneAllow)`
  - `float ps2xWeatherEffectiveIntensity(bool zoneAllow)`
  - `RdGlossBrush ps2xGlossBrushGet()`
  - `void ps2xGlossBrushSet(const RdGlossBrush &b)`
  - `void ps2xGlossFill(uint8_t value)`
  - `void ps2xGlossPresetWetShore()`
  - `bool ps2xGlossSave()`
  - `bool ps2xGlossUnsaved()`

Audit:
- Verified all T1-T14 declarations in `rd_enhance.h`, `rd_lamps.h`, and `ps2_debug_panel.cpp` (`ps2xTod*`, `ps2xWeather*`, `ps2xGloss*`, `ps2xScenerySkyPieces`, `ps2xSceneryNamedObjects`, `ps2xAttachedLamps*`, `ps2xClones*`) have matching global-scope definitions in `ps2x_config.cpp`, `rd_gfx_vk.cpp`, `rd_scenery.cpp`, or `rd_lamps.cpp`.

STATUS: DONE
