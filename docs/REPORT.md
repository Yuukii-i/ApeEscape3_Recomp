Task SC

Implemented Parts A, B, and C: excluded skinned models (`0x31`) and deduplicated GPU upload logs; fixed `+Y` up-axis in `fx_effects.frag` and both `default.ini` files; implemented the 4096x4096 orthographic sun shadow map, 1x1 fallback, binding 7 (`sampler2DShadow`), and 5x5 tent `sceneryShadow` (`// FEAT-SCN4`).

## Files
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp` (487 lines, edited): reject models whose tree contains any node of type `0x31`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_vk.inc` (846 lines, edited): log `[scenery] gpu` only when vertex/line counts change; build `triIndexBuffer`; added `sceneryEnsureSunResources`, `sceneryEnsureSunPipeline`, `sceneryUpdateSunMap`, `scenerySunUniforms`, `scenerySunView`, `scenerySunSampler`, and cleanup in `sceneryDestroy`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc` (1705 lines, edited): extended `EnhFxUniforms` (`sunFromWorld`, `scenery`), added binding 7 to `enhCreateEffects`, updated sun map and descriptor binding 7 in `enhApplyEffects`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` (4140 lines, edited): forward-declared new `scenery*` functions inside `namespace { ... }`.
- `PS2Recomp/ps2xRuntime/shaders/scenery_sun.vert` (11 lines, new): sun depth map vertex shader.
- `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag` (403 lines, edited): `+Y` up-axis comment and height fog (`s.world.y - uFogRange.z`), `uSunFromWorld`/`uScenery`, binding 7 `uSunMap`, 5x5 tent `sceneryShadow`, and call-site selection.
- `PS2Recomp/ps2xRuntime/CMakeLists.txt` (edited): added `scenery_sun.vert` compilation and copy.
- `enhanced/levels/default.ini` (51 lines, edited) and `logs/enh_try/default.ini` (51 lines, edited): updated up-axis comment to `+Y` and `sun.dir=0.35,0.8,0.5`.

## Checks
- `scenery_test.exe` (compiled into `%TEMP%\scenery_test.exe` since `build/` is not writable from the sandbox):
  - `logs/level/castle_a_pcsx2_ram.bin` -> `pieces=21 triangles=24634`
  - `logs/level/beach2_pcsx2_ram.bin` -> `pieces=36 triangles=19384`
  - `--garbage` -> `garbage ok`
- `cl /nologo /c /std:c++20 /EHsc /W3` on `rd_scenery_decode.cpp`: exited 0, no warnings/errors.
- `C:\VulkanSDK\1.4.363.0\Bin\glslc.exe -O --target-env=vulkan1.2` on `scenery_sun.vert`, `fx_effects.frag`, and `fx_effects.frag -DENH_MSAA`: `ALL SHADERS OK`.
- Verified `rd_gfx_vk.cpp` declarations match `rd_scenery_vk.inc` inside `rdgfx_vk::<anonymous namespace>` and `EnhFxUniforms` matches `Settings` (`std140`).

STATUS: DONE
