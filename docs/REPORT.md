Task W2c

Replaced shader-side `hash21`/`noiseGrad` wave noise with a CPU-generated tileable 256x256 `RG8` mipmapped wave-gradient texture (`FEAT-WATER2c`), fixed ray direction precision, and scaled sparkle net distortion by `waves`. Note: per task constraints, the project was not built or run.

## Changes

- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`
  - Added `waterEnsureWaveTex()` to generate once on the CPU a tileable 256x256 `VK_FORMAT_R8G8_UNORM` texture (`9` mip levels) from periodic 16x16 value-noise analytic gradients, uploaded with all mip levels and bound at `binding = 6` with `SamplerKey{MipLinear, Linear, Repeat, Repeat}`.
  - Updated `surfB` (`7` bindings), `poolSizes[1]` (`8u * s_vk.framesInFlight`), `sw[7]` in `waterDraw`, and cleanup in `waterDestroy()`.
- `PS2Recomp/ps2xRuntime/shaders/water_surf.frag`
  - Removed `hash21` and `noiseGrad`, added `uWaveGrad` (`binding = 6`) and `sampleWaveGrad()`, and computed `waveGrad` from 3 scrolling, rotated/scaled texture lookups preserving the existing wave strength and speed.
  - Computed `rd` from `uCamPos.xyz` and one far unprojected point (`ndc.z = 0.9`).
  - Scaled sparkle net wave distortion by `uWaterParam.z` (`waves = 0` produces an undistorted net).

STATUS: DONE
