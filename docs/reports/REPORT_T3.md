Task T3

## Files and changes
- [rd_enhance.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h): Added `Glow` (`on`, `threshold`, `knee`, `strength`, `tint`, `softness`) and `Rim` (`on`, `strength`, `width`, `color`, `sky`) structs to `RdEnhanceSettings`, both defaulting OFF.
- [rd_enhance_profile.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp): Added `SETTING_FIELD` entries for `glow.*` and `rim.*`.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added F1 groups `"Glow"` and `"Rim light"` above `if (changed) ps2xEnhanceSetSettings(s);`.
- [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc): Extended `EnhFxUniforms` with `glowTint[4]`, `rimColor[4]`, `rimParam[4]` (updated `static_assert` to `6 * 16 + 601 * 4` floats), updated `enhAnyEffect`, routed `s.glow` through the existing 5-mip `enhRunBloom` chain when `glow.on` is true (leaving `s.bloom` unchanged when `glow.on = 0`), and uploaded `rim` uniforms (using `water.sky` when `rim.sky` is true).
- [fx_effects.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/fx_effects.frag): Added `uGlowTint`, `uRimColor`, `uRimParam`; applied `uGlowTint` to `bloomColor(p)` before tone mapping; added character edge light (`rim`) derived from `uCharMap`/`uCharFarMap` depth-bracket mask + silhouette depth jump + grazing Fresnel, lit toward `uSunDir` and faded by distance.

## How to test in game
1. Open F1 -> Graphics -> Glow, enable `On`, and adjust `Threshold`, `Knee`, `Strength`, `Tint`, and `Softness`.
2. Turn `Glow` off and enable `Bloom` to verify old bloom behaviour is unchanged.
3. Open F1 -> Graphics -> Rim light (with character shadows active so `uCharMap` is populated), enable `On`, and adjust `Strength`, `Width`, `Color`, and `Use sky color`.
4. Verify rim light highlights character silhouette edges toward the sun side and fades with distance.

## Settings names
- `glow.on`, `glow.threshold`, `glow.knee`, `glow.strength`, `glow.tint`, `glow.softness`
- `rim.on`, `rim.strength`, `rim.width`, `rim.color`, `rim.sky`

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
