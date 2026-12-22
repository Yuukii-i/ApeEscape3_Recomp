Task T152

Implemented per-frame bad-triangle counters and worst-triangle CSV logging in [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp), marked with `// PROBE-T152`. No headers or other files were modified, and no build, game run, or shell command was executed.

## Changes in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
- **CPU vertex/index copy condition** (line 4333): Extended the `g_rd24Verts[idx]` / `g_rd24Idx[idx]` copy condition with `|| csLogEnabled()`.
- **Triangle scan & `logs/cs_tris.csv` logger** (lines 355-480): Added per-frame counters (`s_csTriTotal`, `s_csTriWnp`, `s_csTriWrap`, `s_csTriNan`, `s_csTriHuge`), `s_csTriFp`, `s_csTriRowsFrame`, and `csScanBatchTris(...)`.
  - Opens `logs/cs_tris.csv` buffered (`_IOFBF`, 64 KB) with header `csv_frame,kind,serial,tex0,count,idx0,x0,y0,z0,w0,x1,y1,z1,w1,x2,y2,z2,w2,px0,py0,px1,py1,px2,py2`.
  - Scans index triplets in `[first, first + count)` (supporting 16-bit `g_rd24Idx[slotIdx]`, 32-bit `g_rdGpu.pendingIndices[slotIdx]`, or sequential vertices) when `csLogEnabled()` is true, skipping 2D batches.
  - Computes `primX` / `primY` using `vpA` and `vpB` (`(p[0]*vpA[0] + p[3]*vpA[2]) / p[3]` and `(p[1]*vpA[1] + p[3]*vpA[3]) / p[3]` when `vpB[3] > 0.5f`).
  - Counts `tri_total`, `tri_nan` (any non-finite vertex position component), `tri_wnp` (`pos.w <= 1e-6f`), `tri_wrap` (`primX`/`primY` non-finite or outside `[0, 4096)`), and `tri_huge` (all verts valid and screen bbox width or height > `2x` framebuffer size).
  - Logs up to 40 flagged triangles per frame (`nan`, `wnp`, `wrap`, `huge`) with `csv_frame = g_rdGpu.frames + 1u`.
- **`logs/cs_frames.csv` extension** (lines 535, 551-556, 569, 586, 598-603, 609): Appended `tri_total,tri_wnp,tri_wrap,tri_nan,tri_huge` to the header and per-frame row in `csLogFrame`, reset all five counters and `s_csTriRowsFrame` after each row (and on `!s_fp`), and flushed `s_csTriFp` on the 1-second flush.
- **3D draw loop call sites & `vpA`/`vpB` variable names**:
  - `stateCacheOn` merged path (lines 7503-7504): calls `csScanBatchTris` using `vpA` and `vpB` (defined at lines 7388-7389).
  - `stateCacheOn` non-merged path (lines 7678-7679): calls `csScanBatchTris` before `if (afail != 0)` using `vpA` and `vpB` (defined at lines 7388-7389).
  - Default non-state-cache path (lines 7916-7917, 7938-7939, 8450-8451): captures `vpA` and `vpB` (defined at lines 7936-7937) into `csVpA` and `csVpB`, and calls `csScanBatchTris` right before `if (afail != 0)` / `rdDrawElems(batch.first, batch.count)` using `csVpA` and `csVpB`.

STATUS: DONE
