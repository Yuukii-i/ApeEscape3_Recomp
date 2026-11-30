Task VF4

## Changes (`// FEAT-BEAMRAYS`)
1. **Settings & UI (`src/lib/render/rd_enhance.h`, `src/lib/render/rd_enhance_profile.cpp`, `src/lib/ps2_debug_panel.cpp`)**:
   - Added `RdEnhanceSettings::Beams` (`beams.rays = 0.85f`, `beams.count = 11.0f`, `beams.softness = 0.5f`, `beams.shimmer = 0.4f`).
   - Registered `SETTING_FIELD` entries for `beams.rays`, `beams.count`, `beams.softness`, and `beams.shimmer`.
   - Added `"Beam look"` group in the F1 panel with unique ImGui IDs (`##beamLookRays`, `##beamLookCount`, `##beamLookSoft`, `##beamLookShim`), placed above `if (changed) ps2xEnhanceSetSettings(s);`.
2. **Uniforms & CPU Shimmer (`src/lib/render/rd_enhance_vk.inc`)**:
   - Added `beamLook[4]` (`rays`, `count`, `softness`, `shimmerPhase`) at the end of `EnhFxUniforms` and updated `static_assert` to `(6 * 16 + 529 * 4) * sizeof(float)`.
   - Accumulated `s_beamShimmerPhase` on the CPU in `enhBuildFxUniforms` from frame delta time and `s.beams.shimmer` (so changing shimmer never jumps).
3. **Ray Streak Shader (`shaders/fx_effects.frag`)**:
   - Added `vec4 uBeamLook;` at the end of the UBO block.
   - Kept `across * along` unchanged when `beams.rays == 0` (`mix(across * along, rayTerm, rayAmt)`).
   - Computed signed lateral coordinate `uLat = dot(pRay - pSeg, side) / w` (`side = normalize(cross(bDir, viewDir))`), per-beam seed `float(i) * 17.31`, 2-octave 1D noise streaks with contrast shaping and mean normalisation, per-streak start/end length variation, slow along-beam brightness travel, and a soft zero-edge envelope.
   - When `denom` is small (looking down the beam axis), smoothly blended (`smoothstep(0.04, 0.25, denom)`) to periodic angular 1D noise around `bDir` with no seam or division by zero.
   - Draft preview uses the same shader path, so it automatically displays the new look.

## Verification
- Code review only (no build or game run per task instructions). Checked `EnhFxUniforms` / `fx_effects.frag` UBO alignment (`static_assert`), GLSL syntax, and C++ signatures.

STATUS: DONE
