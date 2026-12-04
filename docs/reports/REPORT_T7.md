Task T7

## Files and changes
- [rd_enhance.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h): Added `water.caustout` (0..2, default `0.0f`), `water.cauheight` (default `90.0f`), `water.caureach` (default `400.0f`), `water.causcale` (default `1.0f`).
- [rd_enhance_profile.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp): Added `SETTING_FIELD` entries for `water.caustout`, `water.cauheight`, `water.caureach`, `water.causcale`.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added F1 sliders `Wall caustics`, `Cau height`, `Cau reach`, `Cau scale` in `group("Water")`.
- [rd_water_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc), [rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp): Added `waterGetCausticsInfo` to expose the water surface height map, shore distance map, sparkle net, wave gradient, and bounds to `fx_effects`.
- [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc): Extended `EnhFxUniforms` with `waterCauBounds`, `waterCauParam`, `waterCauExtra` (`static_assert` updated to `6 * 16 + 604 * 4` floats), expanded `fx_effects` bindings to 24 (`bindings[kImages + 18]`), and bound the water maps at bindings 20..23 when `water.on && water.caustout > 0`.
- [fx_effects.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/fx_effects.frag): Added above-water caustics pass using reconstructed `s.world`, `uWaterHeight`, `uWaterShore`, `uWaterWaveGrad`, `uWaterSparkle`, height/reach/orientation fades, and `vShadow` (submerged geometry keeps its existing behaviour in `water_surf.frag`).

## How to test in game
1. Enter a zone with `water.on = 1`, open F1 -> Graphics -> Water, and raise `Wall caustics` (`water.caustout`) above 0.
2. Verify animated wavy caustic light appears on shore walls, rocks, and cave ceilings above the water, fading with height (`water.cauheight`) and distance from water (`water.caureach`), and respecting sun shadows.
3. Verify submerged geometry seen through water is unaffected and `water.caustout = 0` or `water.on = 0` disables the effect.

## Settings names
- `water.caustout`, `water.cauheight`, `water.caureach`, `water.causcale`

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
