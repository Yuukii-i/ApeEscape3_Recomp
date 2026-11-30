Task GL11

## Removed
1. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`**:
   - `RdGroundReplayState` / `s_groundReplay` (including `Combo`, `comboCount`, `stateCacheOn` from `FEAT-GROUNDPIC` / `FEAT-GROUNDPIC3`).
   - `rdReplayGroundBatches()` and `ps2xRdGroundHasReplayDraws()`.
   - `Pending3dDraw::caster` field, `canMerge` `caster` check, `pending3d.caster` assignment, and all `s_groundReplay` clearing/recording/combo-counting in `flushPending3d`.
   - `ps2xEnhanceSetGroundReplayFn(&rdReplayGroundBatches)` registration call.
2. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`**:
   - Forward declaration `bool ps2xRdGroundHasReplayDraws();`.
   - Definition of `ps2xEnhanceSetGroundReplayFn(void (*fn)())`.
3. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`**:
   - Declaration `void ps2xEnhanceSetGroundReplayFn(void (*fn)());`.
4. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`**:
   - `groundRawImage`/`groundRawMem`/`groundRawView`/`groundRawLayout`, `groundRawResolveImage`/..., `groundRawDepthImage`/... and their creation/destruction/reset.
   - `grassGroundImage`/`grassGroundMem`/`grassGroundView`/`grassGroundLayout`/`grassGroundW`/`grassGroundH` and `grassDepthImage`/`grassDepthMem`/`grassDepthView`/`grassDepthLayout` and their creation/destruction/reset (confirmed nothing else reads them: only `enhEnsureGroundDebugSet` and `grass.vert` bindings 1-2, which `grass.vert` no longer uses).
   - `GrassState` members `groundDebugPool`, `groundDebugSet`, `groundAlphaPipeLayout`, `groundAlphaPipeline`, `groundAlphaSamples`, `groundRenderedThisFrame`, plus `s_groundReplayFn`, `enhanceSetGroundReplayFn`, and cleanup in `enhDestroyGrass`.
   - `enhEnsureGroundDebugSet()`, `enhEnsureGroundAlphaPipeline()`, and `enhRenderGroundPicture()` (including the blits/copies/barriers into `grassGroundImage` and `grassDepthImage`).
   - `ColorSampleReq::fromGroundPic`, `readAlpha`, and `cellValid` filtering in `enhanceColorCollect` (colour pick and colour grid readback from the scene image remain intact).
   - `enhEnsureGrassPipeline` and `enhDrawGrass`: reduced grass descriptor set layout and pool to binding 0 (`GrassUniforms` UBO) only, removed `grassGroundView`/`grassDepthView` checks and descriptor writes.
   - `enhApply`: removed `s_grass.groundRenderedThisFrame = false`, `view == 7` `enhRenderGroundPicture(useMsaa)` call, `req.fromGroundPic = false`, and `view == 7` debug draw branch.
5. **`PS2Recomp/ps2xRuntime/shaders/grass.vert`**:
   - Removed unused `uGrassGround` (binding 1) and `uGrassDepth` (binding 2) sampler declarations; `sampleRootGround` continues returning `inGroundCol.rgb`.
6. **`PS2Recomp/ps2xRuntime/shaders/fx_debug.frag`**, **`PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`**, **`PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`**:
   - Removed debug view 7 (`pc.uMode.x == 7` in `fx_debug.frag`, `"Ground picture\0"` combo entry in `ps2_debug_panel.cpp`, `"ground"` env var check and `view <= 7` -> `view <= 6` in `ps2x_config.cpp`).
7. **`PS2Recomp/ps2xRuntime/shaders/grass_ground_alpha.vert`**, **`PS2Recomp/ps2xRuntime/shaders/grass_ground_alpha.frag`**, **`PS2Recomp/ps2xRuntime/CMakeLists.txt`**:
   - Deleted both `grass_ground_alpha.*` shader files and removed their `PS2X_GRASS_GROUND_ALPHA_*` custom commands and `ps2x_rd_shaders` / `POST_BUILD` copy entries in `CMakeLists.txt`.

## Kept
- **`PS2Recomp/ps2xRuntime/src/lib/render/rd_grass.cpp`** (`FEAT-GROUNDPIC2`): kept moving-object piece exclusion (`PieceMotionMem`, `s_pieceMoving`, etc.) as instructed.
- **Colour pick & colour grid readback** in `rd_enhance_vk.inc`: kept reading from the scene image (`srcImage`) as before.

## Verification
- `Select-String` across all files in `PS2Recomp\ps2xRuntime` for `FEAT-GROUNDPIC|grassGround|grassDepth|uGrassGround|uGrassDepth|grass_ground_alpha|enhRenderGroundPicture|rdReplayGroundBatches|ps2xRdGroundHasReplayDraws|ps2xEnhanceSetGroundReplayFn|enhanceSetGroundReplayFn|groundRaw|groundDebug|groundAlpha|fromGroundPic|s_groundReplay|RdGroundReplayState|groundRenderedThisFrame|enhEnsureGroundDebugSet|enhEnsureGroundAlphaPipeline`:
  - Only matches remaining are the intentionally kept `FEAT-GROUNDPIC2` lines in `PS2Recomp\ps2xRuntime\src\lib\render\rd_grass.cpp` (lines 80, 86, 95, 102, 172, 176-180, 182, 250, 260, 482, 844).
  - Zero remaining references in any other file.

STATUS: DONE
