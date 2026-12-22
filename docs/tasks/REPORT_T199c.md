Task T199c

Implemented `PROBE-T199c` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` inside `GS::queueDraw` (no headers, no CMake, no build/run/commit, earlier `PROBE-T199`/`FIX-T199` code preserved):

1. **Trigger & Filter (`PS2X_BARS_LOG=1`, `s_barsLogOn`)**:
   - Evaluates every draw kick with `batch.vertexCount > 0u` after `XYOFFSET` subtraction (`ofx / 16.0f`, `ofy / 16.0f`).
   - Matches any draw kick whose bounding box `[bx0, by0, bx1, by1]` satisfies `(by1 <= 48.0f) || (by0 >= 392.0f) || (by0 < 40.0f && by1 > 400.0f)`.
   - Deduplicates by `(prim, fbp, rounded bbox (ix0, iy0, ix1, iy1), tex0, alpha, fateId)` in `s_bandSeen`.
   - Prints the first 80 distinct matches, and every 300 frames (`curF % 300 == 0` via `ps2xRdGetCsvFrame()`) prints the total count of distinct keys seen.

2. **Exact Log Format**:
   - Per distinct draw kick (first 80):
     `[band] #%u prim=0x%llx tme=%d abe=%d fbp=0x%x bbox=(%d,%d,%d,%d) nv=%u rgba0=0x%08x alpha=0x%llx test=0x%llx tex0=(tbp=0x%x tw=%u th=%u psm=0x%x) sc=(%u,%u,%u,%u) fate=%s\n`
     - `fate` values: `admitted`, `dropped:isGeomKick`, `dropped:point_line`, `dropped:dropDof`, `not_2d:prim_vtx`, `not_2d:rd_inactive`.
   - Every 300 frames:
     `[band] frame=%llu distinct=%zu\n`

STATUS: DONE
