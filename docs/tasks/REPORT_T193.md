Task T193

Implemented FIX-T193 in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (no headers modified, no build/run/commit performed):
1. Added per-frame `frameHasDofComposite` detection before 2D/swirl processing, scanning `g_rdGpu.local2dBatches` for any non-empty batch with `rdClassifyDofBatch(b.prim, b.tex0, b.frame, b.alpha, b.test) == kDofComposite` when `rdDofNative2dOn()` is true.
2. Excluded `kDofMask` batches from swirl mask handling when `rdDofNative2dOn() && frameHasDofComposite` is true at both `isRdSwirlMask` call sites:
   - In `draw2dUntil`, `kDofMask` batches are no longer captured into `swirlMask2d` / skipped as `"swirl-mask"`, allowing them to reach the `dofKind0 != kDofNone` (`"dof-mask-skip"`) path.
   - In the end-of-frame `swirlMask2d` collector, `kDofMask` batches are skipped (not pushed to `swirlMask2d`, and thus never drawn via `g_rdSwirlMaskDraw = true`).
   - Frames without `rdDofNative2dOn()` or without `frameHasDofComposite` keep identical swirl behaviour.
3. Left `PROBE-T192` untouched.
4. Added `s_dofLogSwirlExcl` counter (incremented per excluded mask in the `swirlMask2d` collector) and `swirl_excl=%u` to the `[dof]` log line in `rdLogDofStats300()`.

STATUS: DONE
