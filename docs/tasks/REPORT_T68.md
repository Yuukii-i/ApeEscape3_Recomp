Task T68

## Summary of Changes

1. **Per-stage Water GPU Timestamps (`rd_gfx_vk.cpp`, `rd_water_vk.inc`)**
   - Extended `PerfTsSlot` in `rd_gfx_vk.cpp` from `kPerfTsCount = 14` to `26`, adding 6 stage pairs (`FEAT-T68`):
     - `kPerfTsWaterSetup0/1`: pending map uploads, scene colour copy, scene depth copy (`dcopyPipeline`), foam mask (`foamPipeline` or clear), ocean/obstacle uploads.
     - `kPerfTsWaterRipple0/1`: 2x `ripplePipeline` sub-steps (or one-time idle clear).
     - `kPerfTsWaterFoam0/1`: `foamSimPipeline` pass + periodic 5 s `foamReadImg` blit & staging copy.
     - `kPerfTsWaterSeeThrough0/1`: offscreen `seeThroughImg` + `seeThroughDepthImg` clear and `seeThroughDraws`/`additiveDraws` replay.
     - `kPerfTsWaterSurf0/1`: clipmap water mesh draw (`surfPipeline`).
     - `kPerfTsWaterSplash0/1`: instanced splash droplet billboards (`splashPipeline`).
   - All stage timestamps are emitted outside `vkCmdBeginRendering`/`vkCmdEndRendering`. Unwritten stage slots leave availability=0 and `pairMs` returns `ok=false` (0.0 ms) without affecting `waterOk`, `frameOk`, or other stages.

2. **Interval Averaging, `[waterperf]` Log & F1 Cost UI (`rd_gfx_vk.cpp`, `ps2_debug_panel.cpp`)**
   - `perfHudBeginFrame` accumulates per-stage water ms over each `[perfhud]` 5 s interval.
   - `perfHudEndFrame` logs `[waterperf] total=... setup=... ripple=... foam=... seethru=... surf=... splash=... other=... idle=% verts=... tris=... res=...x...` alongside `[perfhud]` and resets the interval accumulators.
   - Exposed `rdgfx_vk::waterGetPerfStats` (no header changes) and added a `"Cost"` section at the top of the F1 Water group in `ps2_debug_panel.cpp` displaying the same metrics.

3. **Idle Ripple Simulation Skip (`rd_water_vk.inc`)**
   - Tracks `hasRippleSource = (inWaterCount > 0u) || anySplashBurst || (rainAmt > 0.001f) || !s_water.splashPool.empty()` and `lastRippleSourceTp`.
   - When no source is active and `>= 5.0` s have elapsed since the last source (or `reactAmt <= 0.001f && rainAmt <= 0.001f`), both `ripplePipeline` sub-steps are skipped.
   - On entering idle, `clearRippleIdleOnce()` clears both `rippleImg[0]` and `rippleImg[1]` to zero once and leaves them in `VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL`.
   - CPU actor tracking and `rippleOriginX`/`rippleOriginZ` updates continue so window origin/shift, ping-pong index (`rippleWriteIdx`), and image layouts remain valid on resume. Skipped frames are counted in `idle=%`.

---

## Water Passes: Resolution, Dispatch Size, and Per-Pixel Work

| Pass | Shader(s) | Resolution / Draw | Per-Pixel Work (Texture Fetches & Loops) |
| :--- | :--- | :--- | :--- |
| **1. Scene Colour Copy** | `vkCmdCopyImage` | `targetW x targetH` (full render target) | Hardware image copy (`srcImage` -> `s_enh.copyImage`). |
| **2. Scene Depth Copy** (`dcopyPipeline`) | `fx_full.vert`, `water_depth_copy.frag` / `_ms.frag` | `targetW x targetH` fullscreen triangle (3 verts) | 1 `texelFetch(uDepth)` per pixel. |
| **3. Foam Mask** (`foamPipeline`) | `water.vert`, `water_foam.frag` | `enh3dViewport` (`foamVertexCount` verts) | 1 `texelFetch(uSceneDepth)` per fragment of original nami foam strips. |
| **4. Ripple Sim** (`ripplePipeline`, 2 sub-steps) | `fx_full.vert`, `water_ripple.frag` | `1024 x 1024` fullscreen triangle x 2 | **Per pixel**: 1 `uShoreDist` fetch for early land discard; if water: 4 `uShoreDist` + 5 `uPrevRipple` fetches (center + 4-neighbor Laplacian). **Sub-step 0 only**: loop over up to 16 `uActors` (with 2-4 `vnoise2` calls + 6-iteration `k` lobe loop on `splashBurst > 0`). **Skipped when idle >= 5 s**. |
| **5. Foam Sim** (`foamSimPipeline`) | `fx_full.vert`, `water_foamsim.frag` | `1024 x 1024` fullscreen triangle x 1 (+ 128x128 blit/copy every 5 s) | **Per pixel**: 7 map fetches (`uSeabed`, `uWaterHeight`, `uShoreDist`, `uArrivalMap`, `uReflectMap`, `uObstEnergy`, plus `uRippleTex` when `react > 0.001`), 5 `uFoamPrev` fetches (advected center + 4 neighbors), and up to 3 `vnoise` (2-octave simplex) calls. |
| **6. See-Through Offscreen** | Replayed `seeThroughDraws` & `additiveDraws` | `targetW x targetH` (`seeThroughImg` + `seeThroughDepthImg`) | Clear colour+depth + replay of blended/non-depth-writing 3D draws (depends on scene draw count). |
| **7. Water Surface Mesh** (`surfPipeline`) | `water_mesh.vert`, `water_surf.frag` | `targetW x targetH`, nested clipmap (9 levels):<br>- Low (`H=32`): 38,025 verts<br>- Med (`H=40`): 59,049 verts<br>- High (`H=48`): 84,681 verts | **Vertex (`water_mesh.vert`)**: `uWaterHeight`, `uShoreDist`, `uCoastTravel`, `uObstEnergy`, `uArrivalMap`, `uReflectMap`, `uRippleTex` fetches + 4-band envelope loop + 16-wave Gerstner loop (`evalStylisedWavesVert`).<br>**Fragment (`water_surf.frag`)**:<br>- Always: `uFoamMask` (1), `worldAtUv` (`uSceneDepth`, 1), `sampleWaterLevel` (4 `texelFetch` bilinear R32), `sampleSeabedY` (4 `texelFetch` R32), `sampleShoreDist` (4 `texelFetch` R32).<br>- If land (`!isWater`): up to 2 `uShoreDist`/`uWaterHeight`/`uObstEnergy`/`uArrivalMap`/`uFoamSim`/`uFoamTex` fetches + `discard`.<br>- If water: `uWaveGrad` x 5 (`fineGrad` 3 + `scrollGrad` 2), `sampleCoastTravel` (4 `texelFetch`), `uObstEnergy` (1), `sampleDetailLayers` (**4-iteration loop**, 4 `textureGrad(uDetailNorm)`), `uArrivalMap` (1), `uReflectMap` (1, plus 4 more for reflected gradient), `evalStylisedWaves` (**4-band + 16-wave loop**), `uRippleTex` x 5 + `uSparkleNet` x 1, refraction (`uSceneDepth` + `uSeeThroughCov` + `uSceneColor` + `sampleSeabedY` 4 `texelFetch` + `uSparkleNet` x 2 caustics), mid-depth `uSparkleNet` x 2, **SSR `traceReflection` (loop up to 4/8/12 steps by quality + 4 binary-search steps, each doing `worldAtUv` `uSceneDepth` + `uSeeThroughCov` + `sampleRealSky` up to 3 `uSceneDepth`)**, `uSparkleNet` x 2 glitter, `uFoamSim` (1) + `uFoamTex` x 2, `uSceneColor` (1), `uSeeThroughCov`/`uSeeThroughDepth`/`uSceneColor` composite. |
| **8. Splash Droplets** (`splashPipeline`) | `water_splash.vert`, `water_splash.frag` | `targetW x targetH`, instanced quads (`6 * splashCount`, up to 512) | 0 texture fetches (analytic sphere rim + specular). Only runs when `splashPool` is non-empty. |

---

## Ranked Optimization Candidates (Visually Identical)

1. **Replace manual 4-`texelFetch` `sampleBilinearR32` with hardware `VK_FILTER_LINEAR` (`texture()`) on `uSeabed`, `uShoreDist`, `uWaterHeight`, `uCoastTravel`**
   - *Why*: `R32_SFLOAT` supports linear filtering on desktop Vulkan GPUs (or `R16_SFLOAT` if needed). Currently `water_surf.frag` does 4 `texelFetch` calls + manual `mix` per lookup (~20 `texelFetch` calls per water pixel across `sampleWaterLevel`, `sampleSeabedY`, `sampleShoreDist`, `sampleCoastTravel`, and `refrWorld` seabed check). Switching to `texture()` cuts ~20 fetches down to ~5 with identical bilinear interpolation.

2. **Skip `foamSimPipeline` (and its 1024x1024 pass) when `foam` is effectively off or in still-water mode with idle ripples**
   - *Why*: `foamSimPipeline` runs every frame at `1024 x 1024` (~1.05M pixels, 12 texture fetches + 3 `vnoise` per pixel). When `settings.water.mode == 1` (still water) and ripples are idle (no actor/rain/droplet source), foam only decays exponentially to 0; once decayed, skipping the pass and clearing once to 0 is visually identical.

3. **Early-out / skip `seeThroughImg` + `seeThroughDepthImg` pass when `settings.water.seethrough` is false or both `seeThroughDraws` and `additiveDraws` are empty**
   - *Why*: Currently `seeThroughImg` (`targetW x targetH` RGBA) and `seeThroughDepthImg` (`targetW x targetH` D32) are cleared every frame even when `seethrough` is disabled or no see-through draws exist. Clearing a 1x1 dummy or skipping the clear+composite when empty saves full-screen bandwidth.

4. **Hoist/skip `evalStylisedWaves` (16-wave trig loop) and `sampleDetailLayers` (4-tap loop) in `water_surf.frag` when `farMix == 0` / `farHScale == 0` / `stillMode` / `detailAmt == 0`, and share `arrUv` / `mapEdgeBlend` computations**
   - *Why*: `evalStylisedWaves` already early-returns if `hScale <= 0.001`, and `detailAmt` early-returns if `<= 0.001`, but in normal sea mode `evalStylisedWaves` computes 16 `sin`/`cos`/`sqrt` waves per pixel *on top of* the vertex shader's 16-wave loop, and `sampleDetailLayers` computes 4 `cos`/`sin` rotation matrices per pixel that are constant across the entire frame (could be precomputed in `WaterSurfUniforms` or constants).

5. **Use `vkCmdCopyImage` or half-res depth copy / direct `VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL` sampling without `dcopyPipeline` when MSAA is off**
   - *Why*: When `useMsaa == false`, `s_vk.depthImage` is already single-sample; `dcopyPipeline` runs a full-screen pass just to copy depth into `sceneDepthImg`. (Note: if `waterDepthView` is separate, `s_vk.depthImage` isn't written by `surfPipeline`, so `s_vk.depthView` could be sampled directly without copying when MSAA is off.)

6. **Skip `surfPipeline` wet-sand/water shading on sky/land pixels early**
   - *Why*: In `water_surf.frag`, `worldAtUv` + `sampleWaterLevel` + `sampleSeabedY` + `sampleShoreDist` run before `if (!isWater)` and `discard`. Ordering the cheap `waterDist < sceneDist - 0.05` check before `sampleWaterLevel`/`isOverWater` when `hasScene` is true avoids 8-12 `texelFetch` calls on occluded underwater-mesh pixels.

STATUS: DONE
