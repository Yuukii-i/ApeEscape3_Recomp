Task T191

## Summary
Implemented Hybrid Depth of Field (`// FIX-T191`) where the game's 2D DoF batches drive per-pixel blur weights on the GPU using the scene depth buffer, and the Enhanced DoF blur kernel (`rd_dof_vk.inc`) renders the blur.

## Changes Made
1. **Shaders** (`PS2Recomp/ps2xRuntime/shaders/`):
   - [dof_coc.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/dof_coc.frag), [dof_gather.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/dof_gather.frag), [dof_smooth.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/dof_smooth.frag), [dof_comp.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/dof_comp.frag):
     - Extended `DofUniforms` with `uExtra.z` (hybrid mode flag), `uHybridInfo` (`maskCount`, `compCount`, `hasComp44`, `zLessEqual`), `uHybridMasks[16]`, and `uHybridComps[16]`.
     - Added `hybridWeight(vec2 p)` in `dof_coc.frag` and `dof_comp.frag` (shared by both non-MSAA and `ENH_MSAA` variants) to evaluate the ordered mask ops (`ALWAYS` / `GEQUAL`) and z-tested `FIX` composites against `uDepth` (`w = 0`, mask ops in order, gated by `hasComp44`, then `max(w, fix/128)` for passing `FIX` composites).
     - In `dof_comp.frag` hybrid mode, preserves `sharp.a` so frame alpha is unchanged.

2. **Vulkan DoF Backend** (`PS2Recomp/ps2xRuntime/src/lib/render/`):
   - [rd_dof_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc):
     - Updated `DofUniforms` layout (`static_assert` updated) and added `hybridCopyImg`/`hybridCopyMem`/`hybridCopyView` to `RdDofVkState` so hybrid DoF works with Enhanced mode OFF (no `s_enh.copyImage`, no stage name, no camera matrices required) and with MSAA on/off.
     - Added `dofDrawHybrid(...)` with level-count-to-blur-% mapping (`kHybridBlurPct[3] = {1.0f, 2.0f, 3.2f}`), running CoC -> Gather -> Smooth -> Composite once onto `s_vk.colorImage` / `s_vk.resolveImage` and restoring depth/command-buffer state.
   - [rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp):
     - Forward-declared `dofDrawHybrid` in `rdgfx_vk` and exposed `rdgfx::drawHybridDof(...)` (with `#else` no-op fallback).

3. **2D Batch Collection & Dispatch** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`):
   - Added `rdGsZToDepth(...)` using the exact `rd.vert` `uMode2d == 2` depth mapping (`vpScaleZ`, `vpOffsetZ`, `flip[2]`).
   - Removed T181/T184 `execDofCopy` blit work from the active path.
   - When `PS2X_RD_DOF != 0` (`rdDofNative2dOn()`), pre-collects mask ops, distinct downsample level count (1..3), `0x44` composite presence, and z-tested `FIX` composites from `local2dBatches`; skips drawing/blitting `kDofMask`, `kDofCopy`, and `kDofComposite` in `draw2dUntil` and `deferred2d`, and runs `rdgfx::drawHybridDof(...)` once at the first `kDofComposite` so subsequent HUD/subtitles stay sharp.
   - Kept `PS2X_RD_DOF=0` T144 skip path intact.
   - Updated the 300-frame `[dof]` log to `frames_with_dof`, `masks`, `fixcomps`, `comps44`, `levels_hist`, `blur_runs`, `fail`.

## Verification
- Not built or run (per task instructions: DO NOT run the game, build, or commit).
STATUS: DONE
