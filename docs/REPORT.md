Task T65

## Summary of Changes
Implemented alpha-test cutout depth rejection for blended depth-writing 3D draws (such as monkey nets) while water see-through is active, restricted `seeThroughDraws` capture to `depthMask == false`, and added the runtime-only F1 Water slider.

### Modified Files
1. [rd_gfx_vk.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp) (`// FEAT-T65`)
   - **Per-frame state & runtime threshold**: Added `rdgfx_vk::s_cutoutDepthThresh` (default `8`, range `0..96`) with global accessors `ps2xWaterCutoutDepthThreshold()` and `ps2xWaterSetCutoutDepthThreshold(int)` (no runtime header changes). In `beginFrame()`, cached `s_vk.enhCutoutThresh = s_vk.enhRecordSeeThrough ? std::clamp(thresh, 0, 96) : 0`.
   - **Main scene pass override (`prepareDraw()`, `drawArrays()`, `drawIndexed()`)**:
     - Where applied: in `prepareDraw()`, when `s_vk.enhCutoutThresh > 0` (so `settings.water.seethrough` is active) and `uMode2d == 0`, `uTex != 0`, `uTcc == 1`, `uFixAlpha < 0.0f`, `uVpB[3] > 0.5f`, `blendEnable`, `eqRgb == Add`, `srcRgb == SrcAlpha`, `dstRgb == OneMinusSrcAlpha`, `depthTest`, `depthMask`, and `uAtst == 1`. Draws that already alpha test (`uAtst != 1`, including `atInvert` split pairs) are untouched.
     - Why it cannot leak: `prepareDraw()` builds a local `PushConstants effectivePc = s_vk.pc` and sets `uAtst = 5` (GEQUAL), `uAref = s_vk.enhCutoutThresh`, `uAtInvert = 0` on `effectivePc` only—never mutating `s_vk.pc` (saved GS state) or `s_vk.curAtInvert`. `s_vk.lastPc` tracks `effectivePc` as pushed to the command buffer, and `s_vk.lastPcHadCutoutOverride` forces the push-constant diff check on the next non-overridden draw even when `s_vk.dirtyPushConstants` is `false`, restoring `s_vk.pc`'s original `uAtst`/`uAref`/`uAtInvert`. `invalidateCommandBufferState()` resets `s_vk.lastPcHadCutoutOverride = false`. In `drawArrays()` and `drawIndexed()`, `firstInst` is forced to `0u` when `s_vk.curDrawCutoutOverride` is true so `vAtInvert` cannot invert the overridden test.
   - **See-through mask capture (`recordSeeThroughDraw()`, `probeHandle3dDraw()`)**:
     - Extracted `recordSeeThroughDraw()` shared by `drawArrays()` and `drawIndexed()`. Draws with `depthMask == true` (non-screen, non-additive, non-lowalpha) are skipped from `seeThroughDraws` and counted in `s_vk.stStatZWrite` (and classified as `"zwrite"` in `probeHandle3dDraw()`). Additive capture (`additiveDraws`) and T62 classes remain unchanged.
   - **Draw order dump (`endFrame()`, `probeHandle3dDraw()`)**:
     - Added `cutoutThresh` to `DrawOrderEntry`, `sameState`, and `logs/draw_order.txt` (`cutout=<N>`).

2. [rd_water_vk.inc](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc) (`// FEAT-T65`)
   - Updated the per-stage `[water] seethrough` log line to include `zwrite=%u` (`s_vk.stStatZWrite`).

3. [ps2_debug_panel.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp) (`// FEAT-T65`)
   - Added global `extern` declarations for `ps2xWaterCutoutDepthThreshold()` and `ps2xWaterSetCutoutDepthThreshold(int)` and added the runtime-only `Cutout depth threshold` (`0..96`) slider in the F1 Water section.

## Expected Cost
- **CPU**: One cached integer/boolean check in `prepareDraw()`. Consecutive overridden draws share `effectivePc` and emit zero extra `vkCmdPushConstants` calls; transitions into/out of an overridden run push only the 12-byte `uAtst`/`uAref`/`uAtInvert` span. Skipping `depthMask == true` draws in `seeThroughDraws` eliminates ~600 replayed draws and pipeline/descriptor/push-constant bindings per frame in the offscreen see-through pass.
- **GPU**: Main pass adds a single integer alpha-threshold `discard` on matching blended depth-writing draws (only while `water.seethrough` is active and threshold > 0), while saving ~600 redundant full-world draws from the see-through mask pass.

## Verification
- Code review of all edited regions in `rd_gfx_vk.cpp`, `rd_water_vk.inc`, and `ps2_debug_panel.cpp` confirmed symbol names, declaration order, push-constant cache/dirty-flag handling, `firstInst` / `curAtInvert` handling, and ImGui ID balance.
- No shell commands, builds, game runs, or commits were performed per instructions.

STATUS: DONE
