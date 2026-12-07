Task T8

## Files and changes
- [rd_enhance.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h): Added `fogv.preset` (default `0`), `fogv.res` (default `1` = third, `160x90`), `fogv.steps` (default `64`), and `RdPerfHudData::gpuFogMs`.
- [rd_enhance_profile.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp): Added `SETTING_FIELD` entries for `fog.preset`, `fog.res`, `fog.steps` (height-based density `fogv.base`/`fogv.falloff` and `fog.height`/`fog.falloff` already existed).
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added `Preset` combo + button row (`Clear beach`, `Bay mist`, `Halloween`, `Mountain cloud sea`), `Resolution` combo (`Half`, `Third`, `Quarter`, `Full`), and `Steps` slider (`8..64`) in `group("Volumetric fog")`, plus `fog %.2f` in the perf HUD.
- [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc), [rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp): Expanded fog atlas to `2560x1440` max to support all 4 resolutions without reallocation, added `fogvRes` to `EnhFxUniforms` (`6 * 16 + 605 * 4` floats) and `EnhVolFogUniforms` (`4 * 16 + 369 * 4` floats), and added `kPerfTsFog0`/`kPerfTsFog1` GPU timing.
- [fog_light.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/fog_light.frag), [fog_integrate.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/PS2Recomp/ps2xRuntime/shaders/fog_integrate.frag), [fx_effects.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/fx_effects.frag): Updated froxel coordinates, slice count, and temporal reprojection to use `uFogvRes` (`froxW`, `froxH`, `steps`) alongside existing temporal jitter and height density.

## How to test in game
1. Open F1 -> Graphics -> Volumetric fog and click each preset (`Clear beach`, `Bay mist`, `Halloween`, `Mountain cloud sea`) or select via `Preset` combo.
2. Tweak parameters (including `Layer top`/`Falloff`) and verify changes can be saved.
3. Change `Resolution` (`Half`/`Third`/`Quarter`/`Full`) and `Steps` (`8..64`) and verify smooth visuals without banding.
4. Enable the perf HUD and verify `fog` GPU ms updates when volumetric fog is on.

## Settings names
- `fog.preset`, `fog.res`, `fog.steps`

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
