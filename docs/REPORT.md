Task GR1b

Fixed use-before-declaration build error (`C3861: 'enhBuildMatrices': identifier not found`) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc` (`// FEAT-GRASS`):
- Kept `GrassPush`, `GrassFrameBuf`, `GrassState s_grass`, and `enhDestroyGrass()` above `enhanceDestroyTargets()`.
- Moved `enhEnsureGrassPipeline()` and `enhDrawGrass(const RdEnhanceFrame &frame)` to directly before `enhStage()` (after `enhBuildMatrices()` and all `rd_enhance_vk.inc` / `rd_gfx_vk.cpp` helpers).

Identifier declaration order verification:
- `enhDestroyGrass()`: `s_vk.device` (`rd_gfx_vk.cpp`), `s_grass`, `GrassFrameBuf` (`rd_enhance_vk.inc` above `enhDestroyGrass`).
- `enhEnsureGrassPipeline()`: `s_grass`, `GrassPush` (`rd_enhance_vk.inc` above), `s_vk` (`rd_gfx_vk.cpp`), `getExeDir()`, `createShaderModuleFromFile()` (`rd_gfx_vk.cpp`), `RdGrassBlade` (`rd_grass.h`).
- `enhDrawGrass()`: `RdEnhanceFrame`, `RdEnhanceSettings`, `ps2xEnhanceSettings()`, `ps2xPerfHudSetGrassBlades()`, `ps2xRdSunLastDir()` (`rd_enhance.h`); `RdLampSnapshot`, `ps2xLampsSnapshot()` (`rd_lamps.h`); `RdScenery`, `ps2xSceneryCurrent()` (`rd_scenery.h`); `RdGrassField`, `RdGrassBatch`, `RdGrassBlade`, `ps2xGrassBuildIfNeeded()` (`rd_grass.h`); `enhBuildMatrices()` (`rd_enhance_vk.inc` above `enhDrawGrass`); `enhEnsureGrassPipeline()` (directly above `enhDrawGrass`); `s_vk`, `createHostBuffer()`, `ensureRenderPass()`, `invalidateCommandBufferState()` (`rd_gfx_vk.cpp`).
- `enhStage()`: directly below `enhDrawGrass()`, calls `enhDrawGrass(frame)`.

Files touched:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`

STATUS: DONE
