Task BL2

## Summary of Changes

1. **No Grain (`PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`, marked `// FEAT-BOUNCE2`)**
   - Updated `sampleBounceLight` and debug view 7 to use `smoothNormal(s, p, n)` (with depth-edge silhouette rejection) and the grass-mask normal on grass pixels, eliminating per-pixel depth-quantization grain on flat walls and characters.
   - Replaced the hard `dot(n, toProbe) <= 0.0` step in `sampleBounceLight` with a continuous smooth wrap weight `mix(0.02, 1.0, smoothstep(-0.25, 0.35, nd))`.

2. **Composite & Smooth Transitions (`PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`, marked `// FEAT-BOUNCE2`)**
   - Added `bounceParams` (`strength`, `sat`, `sky`, `fade`) to `EnhFxUniforms` (`static_assert` updated to `(6 * 16 + 532 * 4) * sizeof(float)`) and `uBounceParams` to `fx_effects.frag`.
   - Added a ~1 s CPU fade (`bounceFade`) in `rd_enhance_vk.inc` when a new bake arrives or `bounce.on` toggles, and kept `enhApplyEffects` active while `bounce.on` or `bounceFade > 0.0f`.
   - Added bounce compositing in `fx_effects.frag` after sun shadows/lamps and before fog/beams/bloom/grading:
     - Saturation-scaled `indirect` using luminance-preserving `mix(vec3(lum), b.rgb, uBounceParams.y)`.
     - `color += color * indirect * (uBounceParams.x * bWeight * (1.0 - 0.6 * sunlit))` using the sun visibility term `sunlit`.
     - Sky fill `color *= max(0.0, 1.0 + (uBounceParams.z * bWeight) * (b.a - 0.5) * 0.5)`.
     - Leaves sky/no-geometry pixels unchanged, uses grass-mask normals for grass pixels, and fades smoothly to zero over 2 cells outside the probe grid (`gridFade`).

3. **Settings, UI, & Bake Log (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`, `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_bounce.cpp`, marked `// FEAT-BOUNCE2`)**
   - Added `strength = 1.2f`, `sat = 1.0f`, `sky = 0.4f` to `RdEnhanceSettings::Bounce` and `SETTING_FIELD` entries in `rd_enhance_profile.cpp`.
   - Renamed the F1 checkbox to `"Bounce light on##bounceOn"` and added sliders for Strength (`0..4`), Saturation (`0..2`), and Sky fill (`0..1`) above `if (changed)` in `ps2_debug_panel.cpp`.
   - Added `reason=first|layout|sun` to the `[bounce]` log line in `rd_bounce.cpp`.

## Verification
- Verified `EnhFxUniforms` `static_assert` and `fx_effects.frag` std140 layout, `sampleBounceLight` call sites, and header/source consistency. Build and game execution were not run per task constraints.

STATUS: DONE
