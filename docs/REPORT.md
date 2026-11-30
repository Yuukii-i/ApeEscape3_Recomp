Task COL1

## Summary
Implemented grass colour tools (`// FEAT-COLOR`): `Alt+click` 3x3 colour pick, `Match ground` (8x8 ground sampling, key `C`, strength `0..1`), and `Skip other ground` (chroma + 0.3 x brightness distance filter, tolerance `0..1`).

## How Readback Avoids Stalls
- One request runs in flight at a time (`s_colorReadback.inFlight`), with additional patch/area requests queued in FIFO order (`s_colorReadback.queue`) so drags queue cleanly.
- On the sampling frame in `enhStage`, `enhDrawGrass(frame)` is skipped so grass blades do not contaminate the ground colour, and after `vkCmdCopyImage` copies the pre-effects scene into `s_enh.copyImage`, `vkCmdCopyImageToBuffer` copies **only** the tight bounding rectangle `[rectX, rectY, rectW, rectH]` of the sample pixels from `srcImage` (`VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL`) into a `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT` buffer (falling back to `HOST_COHERENT` if needed).
- `enhanceColorCollect(frameIdx)` is invoked from `enhanceVerifyCollect(frameIdx)` (called in `rd_gfx_vk.cpp` only after that frame slot's fence has already signalled on a later frame), so the CPU never calls `vkWaitForFences` or `vkQueueWaitIdle`.
- If the buffer memory is not `HOST_COHERENT`, `vkInvalidateMappedMemoryRanges` is called before reading, and **only** the 3x3 pick pixels or the valid `8x8` sample cell pixels are indexed directly (never looping over the whole buffer).

## Line Format
When `hasColorGrid` is true, the following suffix is appended to `grass=` and `garea=` lines:
`,cg,matchStrength,skip,refR,refG,refB,tol,<64 x RRGGBB>`
where `cg` is `matchGround` (`0`/`1`), `skip` is `skipOtherGround` (`0`/`1`), `refR,refG,refB` is the reference colour, `tol` is `skipTolerance`, and `<64 x RRGGBB>` is 384 hex characters encoding the 8x8 ground RGB grid. Old lines without this suffix continue loading with `hasColorGrid = false`.

## Files Touched
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h`: Added `Match ground`, `Skip other ground`, `pickedColor`, and 8x8 `colorGrid` fields to `RdGrassStroke` and `RdGrassBrush`, inline `rdColorGroundDist` and `rdColorSampleGrid` helpers, and declarations for `ps2xMistSetAlt`, `ps2xMistAltDown`, `ps2xGrassToggleMatchGround`, `ps2xGrassPickColor`, `ps2xGrassPrepareStroke`, `ps2xGrassPrepareArea`, and `ps2xGrassCommitSampledStroke`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp`: Added `parseColorGridSuffix` / `writeColorGridSuffix` for `grass=` and `garea=` load/save, and implemented `ps2xMistSetAlt`, `ps2xMistAltDown`, `ps2xGrassToggleMatchGround`, `ps2xGrassPickColor`, `ps2xGrassPrepareStroke`, `ps2xGrassPrepareArea`, and `ps2xGrassCommitSampledStroke`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_grass.cpp`: Applied `rdColorSampleGrid` + `rdColorGroundDist` filtering for `skipOtherGround` and `matchGround` colour mixing (preserving per-blade variation).
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Implemented `ColorReadbackState`, `createColorReadbackBuffer`, `enhDestroyColorReadback`, `enhanceColorCollect`, `enhQueueGridColorSample`, `Alt+click` pick, queued 8x8 sampling for grass patches and areas (downward scenery raycast + camera occlusion raycast), and `enhStage` grass-skip + rectangle copy.
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`: Added `C` key (`ps2xGrassToggleMatchGround()`) and `ps2xMistSetAlt(alt)`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added picked colour swatch, `Match ground (C)` + `Match strength`, `Skip other ground` + `Skip tolerance` in `"Grass"`, and updated `##BrushHint` with `Alt+LMB pick` and `C match`.
- `docs/REPORT.md`: This report.

## Verification
Static inspection of `HOST_VISIBLE | HOST_CACHED` readback, fence-gated collection, declaration-before-use, includes (`<cstring>`, `<algorithm>`), and line format parsing completed. Build and runtime were not executed per task instructions.

STATUS: DONE
