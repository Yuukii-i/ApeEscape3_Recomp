Task T198

Implemented `FIX-T198` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` only (no headers, no CMake, no build/run/commit, keeping all earlier T19x code intact):

1. **Hybrid DoF Z scale (`s_dofZScale`)**:
   - Added `static const float s_dofZScale` in `rd_view.cpp` (read once from `PS2X_DOF_ZSCALE` via `std::getenv` + `std::strtof`, defaulting to `16.0f` when unset/empty/invalid).
   - Passed `g_rdGpu.vpScaleZ * s_dofZScale` and `g_rdGpu.vpOffsetZ * s_dofZScale` to `rdGsZToDepth` at the hybrid DoF call sites in the ordered op collection loop (`kDofMask` at line ~8043, `kDofComposite` `0x44` `C44` at line ~8085, and `kDofComposite` `0x64` FIX-composite at line ~8103). Left `rdGsZToDepth` itself and all other callers unchanged.
2. **`[dofz]` logging**:
   - Added `zScale=%.6g` (`s_dofZScale`) to the `[dofz]` log line.
3. **Modified files**:
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
   - `docs/REPORT.md`

STATUS: DONE
