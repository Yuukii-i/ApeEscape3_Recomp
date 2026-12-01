Task RL2d

## Summary of Changes

1. **Thin-Gap Height Map (`PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.h`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp`, marked `// FEAT-RELIEF2d`)**
   - Added `std::vector<uint8_t> gapMap;` to `RdSceneryTexture`.
   - After computing the smoothed high-pass field `hp`, evaluated wrapping Hessian ridge responses for both polarities (`+hp` dark gaps, `-hp` light mortar) across `sigma = 1.8` and `2.8` (`xx`, `yy`, `xy / 4`, eigenvalues `l1 >= l2`, `resp = max(l1, 0) * (1 - clamp(max(l2, 0) / max(l1, 1e-9), 0, 1)) * sigma^2`), taking per-texel max over the two sigmas.
   - Selected light polarity when `percentile93(R_light) > 1.4 * percentile93(R_dark)`, otherwise dark; normalized between `a = percentile60(R)` and `b = percentile95(R)`, blurred with wrapping Gaussian `sigma = 1.5`, inverted `z = 1 - line`, and encoded as `clamp(128 + 115 * amp * (z - 0.8), 0, 255)` into `gapMap` (keeping flat `128` for zero-variation textures).

2. **R8G8 Height Array & Dual-Height Blending (`PS2Recomp/ps2xRuntime/src/lib/render/rd_relief_vk.inc`, `PS2Recomp/ps2xRuntime/shaders/relief.frag`, `PS2Recomp/ps2xRuntime/shaders/relief.vert`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`, `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`, marked `// FEAT-RELIEF2d`)**
   - Switched `reliefCreateHeightArray`, dummy height array, staging buffer, 9-level CPU mip generator, and `vkCmdCopyBufferToImage` offsets to `VK_FORMAT_R8G8_UNORM` (`r = heightMap`, `g = gapMap`).
   - Added `relief.flat` (`0..1`, default `1.0f`) to `RdEnhanceSettings::Relief`, `SETTING_FIELD`, `ReliefUniforms::reliefParam[3]` (`w = flat`), and `"Only gaps (no dents)##reliefFlat"` slider in `"Surface relief"` above `if (changed)` (live-updated).
   - Updated `sampleHeightBSplineLod` and `sampleHeightBSpline` in `relief.frag` to return `vec2` (`.rg`) and used `mix(r, g, flat)` for both the slope samples and the groove height output.

## Verification
- Verified `ReliefUniforms` C++/GLSL std140 layout, `R8G8_UNORM` staging/upload byte sizes across all 9 mip levels, and `reliefDraw` declaration/definition/call-site signatures. Build and game execution were not run per task constraints.

STATUS: DONE
