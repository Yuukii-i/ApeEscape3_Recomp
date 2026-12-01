Task DOF1b

## Summary of Changes

1. **Fixed DOF Shader Uniform Blocks (`PS2Recomp/ps2xRuntime/shaders/dof_focus.frag`, `dof_coc.frag`, `dof_gather.frag`, `dof_smooth.frag`, `dof_comp.frag`, marked `// FEAT-DOF1`)**
   - Removed the `uDof` instance name from `uniform DofUniforms { ... };` in all 5 DOF fragment shaders (covering both plain and `ENH_MSAA` variants) and replaced all `uDof.*` references with the direct std140 member names (`uWorldFromNdc`, `uCamRowW`, `uViewport`, `uTarget`, `uHalfTarget`, `uParams`, `uFocusParam`, `uExtra`).
   - Verified GLSL types, swizzles, and std140 layout match C++ `DofUniforms`.

2. **Fixed Anonymous Namespace Nesting (`PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`, marked `// FEAT-DOF1`)**
   - Removed the extra `} // namespace` before `dofDestroy()` while keeping the closing `} // namespace // FEAT-DOF1` at the end of `rd_dof_vk.inc`, so `dofDestroy()` and `dofDraw()` are defined inside `rdgfx_vk::(anonymous namespace)` matching their forward declarations in `rd_gfx_vk.cpp`.

3. **Added `ValueType::Int` Support (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`, marked `// FEAT-DOF1`)**
   - Added `Int` to `enum class ValueType` and handled `ValueType::Int` in profile parsing (`std::strtol`), `applyField` (`std::lround`), and profile saving (`out << *reinterpret_cast<const int *>(base)`), so `dof.mode` loads and saves cleanly.

4. **Audit of DOF1 Edits**
   - Verified `<cmath>` and `<cstdlib>` includes in `rd_enhance_profile.cpp`, `dofDestroy`/`dofDraw` forward declarations and definitions in `rd_gfx_vk.cpp`/`rd_dof_vk.inc`, `DofUniforms` std140 alignment, and `ps2_debug_panel.cpp` control types.

## Verification
- Verified all shader uniform names, namespace braces, `ValueType::Int` branches, and C++/GLSL signatures. Build and game execution were not run per task constraints.

STATUS: DONE
