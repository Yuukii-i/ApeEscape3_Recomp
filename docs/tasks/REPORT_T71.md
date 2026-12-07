Task T71

## Summary of Changes

1. **Hardware linear filtering for R32 maps** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`, `shaders/water_surf.frag`, `shaders/water_mesh.vert`):
   - Queried `vkGetPhysicalDeviceFormatProperties(s_vk.physicalDevice, VK_FORMAT_R32_SFLOAT, &fp)` for `VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT` (cached in `s_water.r32LinearSupported`) and passed `uWaterMisc.z` (`1.0` / `0.0`) in `WaterSurfUniforms`.
   - Bound `linear` (`VK_FILTER_LINEAR`, `VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE`) for `uSeabed`, `uShoreDist`, `uWaterHeight`, and `uCoastTravel` **only** in `surfSets` when supported, leaving `nearest` and all other passes (`foamSimSets`, `rippleSets`, `waterGetCausticsInfo`) untouched.
   - Updated `sampleBilinearR32` (`water_surf.frag`) and `sampleBilinearR32Lod` (`water_mesh.vert`) to use hardware `texture`/`textureLod` on `clamp(uv, 0.0, 1.0)` when `uWaterMisc.z > 0.5`, falling back to the 4x `texelFetch` path otherwise.

2. **CPU precomputation of per-frame constants** (`rd_water_vk.inc`, `water_surf.frag`, `water_mesh.vert`):
   - Extended `WaterSurfUniforms` (`std140`, `2 * 16 + 64 * 4` floats) with `uWaterMisc`, `uDetailLayer[4]`, `uBandEnvPre[4]`, `uWaveDirK[16]`, and `uWaveParam[16]`.
   - Moved `cos`/`sin` of `windRad`, `bendT`, `sampleDetailLayers` per-layer rotation `cos`/`sin` + time offsets + `1.0 / scales[i]`, `evalStylisedWaves` 4-band `sqrt`/trig/advection, and 16-wave `wl`, `k`, `omega * time`, `dir`, and `bendT`-scaled factors to CPU (`waterDraw`) and compile-time constants.

3. **Value reuse & zero-contribution early skips** (`water_surf.frag`, `water_mesh.vert`):
   - Reused `mapUv`, `inMapBounds`, `edgeBlend`, `arrUv`, `sbY`, `shoreD`, and `refrCol` (when refraction falls back to `baseUv`) across lookups in the same invocation.
   - Moved `if (waterDepth <= 0.001) discard;` immediately after `waterDepth` computation.
   - Added early skips for zero-weight work: `sampleDetailLayers` per-layer `lFade <= 0.0001`, `evalStylisedWaves` band `vnoise` when `groups <= 0.001`, guided bay waves when `slopeFadeG <= 0.0001` or `farHScale * farMix <= 0.001`, shore breaker `vnoise` when `shoreD <= 2.0 || shoreD >= 125.0 || shelter <= 0.001`, `enNearGrad` when `fineFootFade <= 0.0001` and shallow caustics are inactive, `enScrollN` when unused, ripple `uSparkleNet` fetch when `rC.b <= 0.08`, shallow caustics `sampleSeabedY` + `uSparkleNet` when faded out, `traceReflection`/`sampleRealSky` when `ssrFade <= 0.001` or `fresnel <= 0.0001`, `enGlitter` sparkle fetches when `foot >= 32.0`, and open-sea whitecap `vnoise` when `seaMul <= 0.001`.
   - Removed redundant `normalize(uSunDir.xyz)` calls (already normalized on CPU).

## Fetches & Trig Removed Per Water Pixel

- **Texture fetches removed**:
  - **15 `texelFetch` calls** replaced by **5 single hardware `texture` fetches** for R32 maps (`uWaterHeight`, `uSeabed`, `uShoreDist`, `uCoastTravel`, plus shallow-caustic `uSeabed` when active) when `VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT` is supported: **-10 fetches** (and **-3** more from deduplicating `uSeabed` and `uShoreDist` in `isOverWater` vs `waterDepth`/`shoreD`, so **-12 to -18** R32 fetches depending on path).
  - **-1 `uSceneColor` fetch** when refraction falls back to `baseUv`.
  - **-0 to -4 `uDetailNorm` fetches** for distant pixels (`lFade <= 0.0001`).
  - **-0 to -3 `uWaveGrad` fetches** (`enNearGrad`) and **-0 to -2 `uWaveGrad` fetches** (`enScrollN`) when faded out / unused.
  - **-0 to -4 `uReflectMap` fetches** when `slopeFadeG <= 0.0001`.
  - **-0 to -1 `uSparkleNet` fetch** in ripple foam when `rC.b <= 0.08`.
  - **-0 to -3 `uSparkleNet` + `uSeabed` fetches** in shallow caustics when faded out.
  - **-0 to -2 `uSparkleNet` fetches** in glitter when `foot >= 32.0`.
  - **-0 to -4 `texelFetch`/`texture` calls** in `sampleRealSky` when `ssrFade <= 0.001`.
- **Trig / transcendental calls removed per water pixel**:
  - **-4 `cos`, -4 `sin`** in `sampleDetailLayers`.
  - **-20 `cos`, -20 `sin`, -20 `sqrt`, -20 divisions** in `evalStylisedWaves` (4 band envelopes + 16 wave components).
  - **-3 `cos`, -3 `sin`** for `windRad` in `main()` (`wDir`, `arr`, `gDir`).
  - **-3 `normalize` (`rsqrt`)** on `uSunDir.xyz`.
  - **Total unconditionally removed trig/sqrt/div per shaded sea pixel**: **27 `cos` + 27 `sin` + 20 `sqrt` + 20 divisions + 3 `normalize`** (plus conditional `vnoise` `cos`/`sin` skipped in bands, breakers, and whitecaps).

## Verification

- Static verification only (headless mode forbids shell/compiler commands): checked `WaterSurfUniforms` `std140` layout and `static_assert` across `rd_water_vk.inc`, `water_mesh.vert`, and `water_surf.frag`, sampler bindings in `surfSets` vs `foamSimSets`/`rippleSets`, and variable scoping.

STATUS: DONE