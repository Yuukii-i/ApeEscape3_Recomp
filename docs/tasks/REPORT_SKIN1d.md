Task SKIN1d

- Updated `skinBlock_native` in `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` (marked `// NATIVE-SKIN1D`):
  1. Saved `ctx->vu0_vf[12]`, `ctx->vu0_vf[13]`, and `ctx->vu0_vf[14]` at entry to `savedNormW[3]` before anything can modify them.
  2. After `skinRun0f0(mat1, mat2, posMat, normMat)`, copied lane W from `savedNormW[i]` into `normMat[i]` via `_mm_blend_ps(normMat[i], savedNormW[i], 0x8)` for `i = 0..2`, leaving xyz unchanged.
  3. Verified `skinRunAccum` (both the AVX2 double fast path and scalar fallback) computes all 4 lanes including lane W and the final `+ normAcc` step identically to `run_088` / `run_cd0`, and no subsequent code in `skinBlock_native` masks or clears lane W of `s_normOut`.
  4. Verified `skinBlock_native` does not modify `ctx->vu0_vf[12..14]`, leaving their W lanes as at entry.
  5. Verified braces and declarations.

STATUS: DONE
