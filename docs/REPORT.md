Task W4b

Excluded `noShadowCast` foam strips from the seabed and coast distance maps, upgraded the wave-gradient texture to 512x512 multi-octave tileable Perlin gradient noise with an anisotropic repeat sampler, and smoothed the far ocean (`FEAT-WATER4b`). Note: per task constraints, the project was not built or run.

## Changes

- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`
  - Skipped `pc.noShadowCast` pieces in `waterBuildSeabedCpu()` and in `waterEnsureGeometry()`'s coast segment collection so foam strips no longer pollute the seabed height map or coast distance map.
  - Upgraded `waterEnsureWaveTex()` to `512x512` (`10` mip levels) generated from 3 octaves (`P = 8, 16, 32`) of tileable Perlin gradient noise with quintic fade and exact analytic derivatives.
  - Added `anisoRepeatSampler` (using `anisotropyEnable` up to `8x` when supported by `s_vk.physicalDevice`, else trilinear repeat), destroyed it in `waterDestroy()`, and bound `uSparkleNet` and `uWaveGrad` with it.
- `PS2Recomp/ps2xRuntime/shaders/water_surf.frag`
  - Faded fine ripples out early by pixel footprint (`0.6..3.2`), leaving 3 non-harmonic rotated long swells (`19°`, `-43°`, `67°`) for the mid/far ocean.
  - Added large soft wind patches (`wavelength ~1000+`) modulating tint and a broad sun-glint path (`pow(..., 28.0)`), sparse small glints (`pow(..., 260.0) * fineFootFade`), and a smooth horizon gradient (`900..6500`).

STATUS: DONE
