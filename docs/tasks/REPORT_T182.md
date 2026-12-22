Task T182

Implemented `PROBE-T182` DoF batch and blit CSV logging in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` only (no header changes, no build/run/commit):

- Added `t182DofLogEnabled()` (checks `PS2X_T182_LOG=1`), `t182OpenDofLog()`, and `t182CloseDofLog()` (registered with `std::atexit` and flushes every 200 rows or at 3000 rows) writing to `logs/dof_ops.csv` with a max of 3000 rows on frames where `(g_rdGpu.frames % 120u) == 0u`.
- Added `logT182DofBatch(idx, b, kind)` logging all 26 required columns (`frame,idx,kind,prim,frame_reg,tex0,alpha,test,zbuf,count,px0,py0,px1,py1,u0,v0,u1,v1,tw,th,rgba0,a_min,a_max,z0,fix,date_blend`) for batches classified as DoF (`kind` 1..3, or 9 if `rdDofNativeOn()` is false) as well as any 2D batch where `rdIsDofSkipBatch(...)` is true, `fbp == 0x150`, or `tbp0 == 0x2A00`.
- Hooked `logT182DofBatch` into both `draw2dUntil` and the `deferred2d` loop.
- Updated `execDofCopy(idx, b)` to log each `rdgfx::blitTextureRegion` call as `frame,idx,blit,srcTex,sx0,sy0,sx1,sy1,dstTex,dx0,dy0,dx1,dy1,ok`.

STATUS: DONE
