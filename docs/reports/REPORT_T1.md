Task T1

## Files and changes
- [rd_lamps.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h): Added `RdLampType` (`kLampPoint`, `kLampCone`, `kLampDirectional`, `kLampRect`) and per-lamp fields `type`, `yaw`, `pitch`, `coneAngle`, `softness`, `width`, `height`, and `showBeam` (defaulting to point light with `showBeam = false`).
- [rd_lamps.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp): Updated `lampEqual`, `*.lights.ini` loader (old 8- and 11-value `lamp=` lines load as `kLampPoint`), and `ps2xLampsSave` to persist the new fields.
- [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc): Extended `EnhFxUniforms` with `lampDir[32][4]` and `lampShape[32][4]` (updated `static_assert` to `6 * 16 + 598 * 4` floats), uploaded direction/shape parameters per lamp, and emitted optional `FEAT-BEAM` beams for cone lamps with `showBeam` enabled.
- [fx_effects.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/fx_effects.frag): Added `uLampDir[32]` and `uLampShape[32]`, implemented cone/spot, directional patch, and rectangle area light shading, and added 3D wire gizmos (`DRAW_LAMP_SEG`) for the selected non-point lamp.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added Type combo, Yaw/Pitch sliders, Cone angle, Edge softness, Width/Height, and Show beam checkbox to the F1 Lamps panel.

## How to test in game
1. Open F1 -> Graphics -> Lamps, click "Add at camera" (in free-cam) or select an existing lamp.
2. Switch Type between Point, Cone / Spot, Directional, and Rectangle; verify the wire gizmo and direction line appear on the selected lamp.
3. Adjust Yaw, Pitch, Cone angle, Edge softness, Width/Height, and toggle Show beam on a Cone lamp.
4. Click "Save lamps" and reload the level; verify `*.lights.ini` reloads the new lamp types and old `*.lights.ini` files still load as point lights.

## Settings names
- Per-lamp fields in `*.lights.ini` (`lamp=`): `type`, `yaw`, `pitch`, `coneAngle`, `softness`, `width`, `height`, `showBeam` (no new `SETTING_FIELD` globals).

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
