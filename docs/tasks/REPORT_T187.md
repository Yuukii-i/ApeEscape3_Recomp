Task T187

## Changes Made
Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`.cpp` only, no headers modified):

1. **FIX-T187** (restored pre-T181 DoF skip at both 3D sites regardless of `PS2X_RD_DOF`, while keeping T181 native handling at 2D sites):
   - `isRd3dBatchDrawable`: removed `!rdDofNativeOn()` from `if (rdDofSkipOn() && rdIsDofSkipBatch(prim, gsTex0, frame, gsAlpha, gsTest))`.
   - 3D draw loop in `ps2xRdDraw`: removed `!rdDofNativeOn()` from `if (rdDofSkipOn() && rdIsDofSkipBatch(prim, tex0, frame, alpha, test))`.

2. **PROBE-T187** (3D DoF-matched batch counters + sample log):
   - Added `s_dofLog3dCopy`, `s_dofLog3dComp`, `s_dofLog3dMask`, `s_dofLog3dOther`, `s_dofLog3dSamples`, and helper `rdRecordDof3dHit(...)`.
   - Called `rdRecordDof3dHit(...)` at both 3D DoF skip sites, classifying each matched batch via `rdClassifyDofBatch(prim, tex0, frame, alpha, test)`.
   - Updated all three `[dof]` 300-frame log lines in `ps2xRdDraw` to append `d3copy=%u d3comp=%u d3mask=%u d3other=%u`.
   - Logged the first 5 matched 3D batches once as `[dof3d] kind=%d prim=0x%llx tex0=0x%llx frame=0x%llx alpha=0x%llx test=0x%llx count=%u`.

## Notes
- Per task instructions, the game was not built, run, or committed.

STATUS: DONE
