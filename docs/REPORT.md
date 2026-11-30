Task BL1

## Summary of Changes

1. **Background Bounce Light Baker (`PS2Recomp/ps2xRuntime/src/lib/render/rd_bounce.h`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_bounce.cpp`, `PS2Recomp/ps2xRuntime/CMakeLists.txt`, `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`, marked `// FEAT-BOUNCE`)**
   - Added `rd_bounce.{h,cpp}` and registered `src/lib/render/rd_bounce.cpp` in `CMakeLists.txt` next to `rd_grass.cpp`.
   - Implemented an asynchronous background worker thread that builds a median-split BVH over `RdScenery` triangles (skipping `noShadowCast` pieces), trims 1% outliers (0.5% per end) on each axis, and allocates a 40-unit probe grid enlarged as needed to stay within 64k (`65536`) probes.
   - Traces 128 evenly spread Fibonacci-sphere rays per probe (double-sided Möller-Trumbore). On hit: samples bilinear texture albedo (or grey `0.5` if untextured) converted to linear, computes `sunColor * max(0, dot(nSide, sunDir)) * visibility + skyTerm` (`{0.15, 0.20, 0.28}`), and accumulates cosine-weighted radiance and sky fraction into the 6 axis directions (`+X, -X, +Y, -Y, +Z, -Z`).
   - Kept the bake as 1 bounce: a second bounce was omitted to avoid either storing millions of hit records (~256 MB) or doubling the ray-tracing pass.
   - Restarts automatically when scenery `layoutHash` changes or sun direction turns > 2 degrees, keeps showing the previous bake until the new one completes, drops results on stage change, logs `[bounce] probes=%zu tris=%zu rays=%zu ms=%.0f`, and joins cleanly via `ps2xBounceShutdown()` in `ps2_runtime.cpp` (and `~BounceState()`).

2. **Settings, Debug View, & UI (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`, `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`, `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`, marked `// FEAT-BOUNCE`)**
   - Added `RdEnhanceSettings::Bounce { bool on = false; } bounce;` and `bounce.on` profile serialization.
   - Added `"Bounce light"` (value `7`) to the F1 Enhanced debug view combo and `PS2X_ENH_DEBUG=bounce` in `ps2x_config.cpp`.
   - Added the `"Bake bounce light##bounceOn"` checkbox in `drawEnhanceProfileControls()` above the `if (changed)` write-back.

3. **Vulkan SSBO Upload & Debug Shader (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`, `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`, marked `// FEAT-BOUNCE`)**
   - Added `bounceOriginCell` and `bounceCounts` to `EnhFxUniforms` (updated `static_assert` to `(6 * 16 + 531 * 4) * sizeof(float)`) and binding `17` (`VK_DESCRIPTOR_TYPE_STORAGE_BUFFER`) to `fx.setLayout`, `fx.descPool`, and `fx.sets`.
   - Uploads each finished bake once to a storage buffer and retires previous buffers after `s_vk.framesInFlight` frames.
   - In `fx_effects.frag`, `sampleBounceLight` offsets `s.world` by `0.5 * cell` along `normalAt`, performs trilinear interpolation over the 8 surrounding probes weighted down (`0.02`) when `dot(n, toProbe) <= 0`, and blends the 6 ambient-cube directions by `n`.
   - Debug view `7` outputs `b.rgb * 2.0 + vec3(0.25 * b.a)` (and black for sky or while no bake is ready); normal rendering is completely unchanged.

## Verification
- Verified struct sizes (`static_assert` updated for +2 `vec4`s), descriptor bindings, and symbol signatures across headers and callers. Build and game execution were not run per task constraints.

STATUS: DONE
