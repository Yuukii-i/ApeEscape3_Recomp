Task VF2

## Changes (`// FEAT-VOLFOG2`)
1. **Painted Volumes in the Fog Grid (`shaders/fog_light.frag`, `shaders/fog_integrate.frag`, `src/lib/render/rd_enhance_vk.inc`)**:
   - Extended `EnhVolFogUniforms` (updated `static_assert` to `(4 * 16 + 368 * 4) * sizeof(float)`) with frustum-culled puffs (`mistInfo`, `mistDrift`, `mistDrift2`, `mistPosR[128]`, `mistColH[128]`, `mistDens[32]`) and lamps (`lampInfo`, `lampPosRadius[32]`, `lampColor[32]`).
   - In `enhRunVolFog`, when `settings.mist.on`, culls puffs by bounding-sphere distance (`dist - max(radius, height) <= fogv.range`) and the 6 view-frustum planes from `u.clipFromWorld` (max 128), and accumulates CPU-driven second-octave wisp drift offsets (`fogMist2OffX/Y/Z`, never `speed * time`).
   - In `fog_light.frag`, rejects puffs early by bounding-sphere distance before any noise, evaluates ellipsoid falloff `(1 - r^2)^2`, breath, 2-octave drifting wisp noise, and `extinction = density * falloff * wisp / 120`, blends puff colour tint by density share, lights puffs with sun/shadows/HG phase/ambient plus the same lamp falloff tint (`uLampPosRadius`/`uLampColor`).
   - In `fx_effects.frag`, skips the old puff march and lamp tint when `fogv.on`, except when `"Highlight fog"` (`uBrushShape.w > 0.5`) is active so painted volumes still highlight in glaring magenta; brush preview is unchanged. When `fogv.off`, behaviour is unchanged.
2. **Sky Amount (`fogv.sky`) (`src/lib/render/rd_enhance.h`, `src/lib/render/rd_enhance_profile.cpp`, `src/lib/ps2_debug_panel.cpp`, `shaders/fog_light.frag`, `shaders/fog_integrate.frag`, `shaders/fx_effects.frag`, `src/lib/render/rd_enhance_vk.inc`)**:
   - Added `fogv.sky` (`0..1`, default `1.0f`) to `RdEnhanceSettings::VolFog`, `SETTING_FIELD("fogv.sky", ...)`, and the F1 `"Volumetric fog"` group (kept above `if (changed)`).
   - Added a second `RGBA16F` output (`oLightNonHaze` -> `oVolNonHaze` -> binding 16 `uFogVolNonHaze`) carrying layer + painted puffs without haze.
   - In `fx_effects.frag`, for sky pixels (`s.sky`), blends between `colNoHaze` and `colFull` by `clamp(uFogvInfo.z, 0.0, 1.0)` so `fogv.sky` scales only the haze while cloud layer and painted volumes remain at full coverage.

## Verification
- Code review only (no build or game run per task instructions). Checked all uniform block layouts (`static_assert`), descriptor bindings, and C++ signatures.

STATUS: DONE
