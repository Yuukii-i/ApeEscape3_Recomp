Task RL1b

## Summary of Changes

1. **Link Errors (`PS2Recomp/ps2xRuntime/src/lib/render/rd_relief_vk.inc`, marked `// FEAT-RELIEF`)**
   - Moved `} // namespace` from before `reliefView()` to the end of `rd_relief_vk.inc` (after `reliefDraw(...)`) so `reliefView()`, `reliefDestroy()`, and `reliefDraw(...)` are defined inside `rdgfx_vk::(anonymous namespace)` matching their forward declarations in `rd_gfx_vk.cpp`.
   - Checked `rd_gfx_vk.cpp` and `rd_relief_vk.inc` for any other declaration/definition namespace mismatches; none remain.

2. **Two-Sided Depth Test (`PS2Recomp/ps2xRuntime/shaders/relief.frag`, marked `// FEAT-RELIEF`)**
   - Updated the depth test tolerance to `tol = max(2e-5, 1.5e-4 * (1.0 - sceneDepth))` and replaced `gl_FragCoord.z > sceneDepth + tol` with `abs(gl_FragCoord.z - sceneDepth) > tol` while keeping the `sceneDepth >= 0.999999` sky check, so triangles in front of the game depth (such as see-through gaps or undrawn pieces) are discarded.

## Verification
- Verified namespace nesting and forward-declaration signatures between `rd_gfx_vk.cpp` and `rd_relief_vk.inc`, and verified `relief.frag` depth comparison logic. Build and game execution were not run per task constraints.

STATUS: DONE
