Task GL4b

## Fix
- `PS2Recomp/ps2xRuntime/shaders/grass.vert`: Used `textureSize(uGrassDepth)` (no `lod` argument) under `#ifdef ENH_MSAA` (`sampler2DMS`) and `textureSize(uGrassDepth, 0)` otherwise (`// FEAT-GRASSSOFT`).

## MSAA Path Verification (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`)
- **`grassDepthImage` sample count**: `enhCreateResources()` creates `s_enh.grassDepthImage` with `s_vk.msaaSamples` (`createImageAndView(s_vk.targetW, s_vk.targetH, VK_FORMAT_D32_SFLOAT, s_vk.msaaSamples, ...)`), matching `s_vk.depthImage` for both `VK_SAMPLE_COUNT_1_BIT` and MSAA (`> VK_SAMPLE_COUNT_1_BIT`). Therefore `vkCmdCopyImage(s_vk.cmd, s_vk.depthImage, ..., s_enh.grassDepthImage, ...)` always copies between equal sample counts, and `s_enh.grassDepthImage` is destroyed/recreated in `enhDestroyPostTargets()`/`enhCreateResources()`.
- **Shader variant selection**:
  - `enhEnsureGrassPipeline()`: `useMsaa = (s_vk.msaaSamples > VK_SAMPLE_COUNT_1_BIT)` loads `grass_ms.vert.spv` when `useMsaa` is true (`> 1` sample, `sampler2DMS`) and `grass.vert.spv` when `useMsaa` is false (`1` sample, `sampler2D`).
  - `enhEnsureGrassMaskPipeline()`: `useMsaa = (s_vk.msaaSamples > VK_SAMPLE_COUNT_1_BIT)` loads `grass_ms.vert.spv` + `grass_mask_ms.frag.spv` when `useMsaa` is true and `grass.vert.spv` + `grass_mask.frag.spv` when `useMsaa` is false.
- **Mask pipeline linking & bindings**:
  - `s_grass.maskPipeLayout` uses `{s_grass.descSetLayout, s_grass.maskDescSetLayout}`. `s_grass.descSetLayout` (`set 0`) declares bindings `0` (`GrassUniforms`), `1` (`uGrassGround`), and `2` (`uGrassDepth`), matching `grass.vert` / `grass_ms.vert`.
  - During `enhDrawGrassMask`, `fb.descSet` is bound at `set 0`; it was just updated in `enhDrawGrass` with `fb.ubo`, `s_enh.grassGroundView`, and `s_enh.grassDepthView`, both of which were transitioned to `VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL` in `enhDrawGrass` right before `enhDrawGrassMask` runs (and `enhDrawGrassMask` only runs when `s_grass.lastDrewGrass` is true, meaning `enhDrawGrass` ran and prepared those images).

## Files Touched
- `PS2Recomp/ps2xRuntime/shaders/grass.vert`: Fixed `textureSize(uGrassDepth)` under `#ifdef ENH_MSAA`.
- `docs/REPORT.md`: This report.

## Verification
Static inspection of `shaders/grass.vert` and the MSAA/non-MSAA paths in `rd_enhance_vk.inc` completed. No headers were edited. Build and runtime were not executed per task instructions.

STATUS: DONE
