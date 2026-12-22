Task T194

Implemented FIX-T194 across `.cpp`/`.inc`/`.frag` only (no headers, no CMake, no build/run/commit):

1. **Exact cause / findings (`file:line`)**:
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:8038-8042`: `0x44` composites only set `bool hasComp44 = true` without recording the number of `0x44` passes `n` or their vertex alpha `rgba[3] / 128`.
   - `PS2Recomp/ps2xRuntime/shaders/dof_coc.frag:71-83` and `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag:72-84`: `0x44` composites did not apply `w * a/128` or combine `n` passes, and `0x64` FIX composites combined with `max(w, c.y)` instead of `1 - (1 - w) * (1 - c.y)`.
   - Mask evaluation (`rd_view.cpp:7998-8013`, `rd_view.cpp:8073`, `dof_coc.frag:61-70`, `dof_comp.frag:62-71`) was re-checked: it preserves mask op order, converts GS Z with `rdGsZToDepth` (same as `0x64` FIX composites), and evaluates `GEQUAL` (`spriteZ >= sceneZ`) as `m.x <= sceneDepth` when `vpScaleZ * flip[2] < 0` (`zLessEq`).

2. **Formula now used (`hybridWeight`)**:
   - Masks (`i = 0 .. maskCount - 1` in op order): `wMask = 0`; if `always` (`!zte || ztst == 1`) or `(zLessEq ? m.x <= sceneDepth : m.x >= sceneDepth)`, `wMask = m.y` (`min(rgba[3] / 128, 1)`).
   - `0x44` composites (`n = comp44Count`, `a = clamp(comp44Alpha, 0, 1)` where `comp44Alpha` is average `rgba[3] / 128` of non-`ZTST_NEVER` `0x44` composites): if `n > 0`, `w = 1 - (1 - clamp(wMask * a, 0, 1))^n`, else `w = 0`.
   - `0x64` FIX composites (`c.y = fix / 128`): for each pass where `always` or depth test passes, `w = 1 - (1 - w) * (1 - clamp(c.y, 0, 1))`, final result clamped to `[0, 1]`.

3. **Debug view (`PS2X_DOF_DEBUG=1`)**:
   - Added `dofDebugWeightOn()` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc` (sets `u.extra[3]` in both `dofDrawHybrid` and `dofDraw`).
   - In `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag`, when `uExtra.w > 0.5`, outputs grayscale `vec3(w)` (or `vec3(clamp(abs(coc), 0.0, 1.0))` in non-hybrid DoF) over the frame instead of the blurred image.

4. **Modified files**:
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`
   - `PS2Recomp/ps2xRuntime/shaders/dof_coc.frag`
   - `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag`

STATUS: DONE