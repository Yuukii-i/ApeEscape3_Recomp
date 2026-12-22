Task T164

## Probe Locations (`file:line`)

### `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
- `1591-1776`: Added `ps2xRdGetCsvFrame()` extern, `t164CsLogEnabled()`, `T164N2dRow`, `T164WhyCount`, `s_t164CurRows`/`s_t164CurGeomCount`/`s_t164CurWhy`, `s_t164Pending*`, `s_t164N2dFp`, `t164RecordN2dPushLocked(...)` (capped at 400 rows/frame), `t164FinishFrame()` (writes `logs/cs_n2d.csv` when `geomCount > 0`), and `ps2xRdTakeT164N2dStats(...)`.
- `3354`: Added `t164FinishFrame()` call in `GS::latchHostPresentationFrame()`.
- `7204, 7216-7223`: Added `const char *why` local in `GS::queueDraw()` 2D capture path, set at each serial/primitive classification branch.
- `7664-7671`: Added `t164RecordN2dPushLocked(...)` call right after `s_rd2dBatches.push_back(b2d)` when `t164CsLogEnabled()`.

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
- `583-597`: Added `ps2xRdTakeT164N2dStats(...)` extern, `CsDraws2dLogRow`, `s_csDraws2dRows`, and `s_csDraws2dFp`.
- `933`: Added `n2d_geomtag,n2d_geomtag_why` to `logs/cs_frames.csv` header.
- `982-988`: Opened `logs/cs_draws2d.csv` with header `frame,idx,prim,fbp,x0,y0,x1,y1,tex0_lo_hex,vcount,abe,rgba_first`.
- `1012, 1025-1029`: Cleared `s_csDraws2dRows` and drained `ps2xRdTakeT164N2dStats(...)` when `!s_fp`.
- `1431-1448`: Read `ps2xRdTakeT164N2dStats(n2dGeomTag, n2dGeomTagWhyBuf, ...)` and appended `n2d_geomtag,n2d_geomtag_why` to `csTailBuf`.
- `1508-1518`: Wrote `s_csDraws2dRows` to `logs/cs_draws2d.csv` on DoF frames (`dofDelta > 0ull`).
- `1544, 1590`: Cleared `s_csDraws2dRows` per frame and flushed `s_csDraws2dFp` periodically.
- `7287-7311, 7329, 7621`: Added `recordCsDraw2d()` in `emit2dBatch` and called it at both `++draws2dThisFrame` sites (swirl-mask draw and normal 2D draw, capped at 400 rows/frame).
- `10948-10951`: Added `ps2xRdGetCsvFrame()` returning `g_rdGpu.frames`.

## `why` Branch Names Added (`GS::queueDraw`)
- `ser0_sprite`, `ser0_tri`, `ser0_tristrip`, `ser0_trifan` (when `s_rdCurSerial == 0u`, so `b2d.afterSerial` falls back to `s_rdLastNonZeroSerial`)
- `nongeom_sprite`, `nongeom_tri`, `nongeom_tristrip`, `nongeom_trifan` (when `s_rdCurSerial != 0u` and `!isGeomKick`)
- `unknown` (default fallback)

## Columns Added
- `logs/cs_frames.csv`: `n2d_geomtag`, `n2d_geomtag_why`
- `logs/cs_n2d.csv`: `frame,serial_raw_hex,isGeom,prim,vcount,fbp,tex0_lo_hex,tme,abe,reason`
- `logs/cs_draws2d.csv`: `frame,idx,prim,fbp,x0,y0,x1,y1,tex0_lo_hex,vcount,abe,rgba_first`

STATUS: DONE
