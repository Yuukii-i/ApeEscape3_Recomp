Task T152b

## Summary
Moved `csScanBatchTris` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` from its previous location (line 363) to line 2979, immediately after `g_rd24Verts`, `g_rd24Idx`, and `g_rdFogLog` (and well before `ps2xRdDraw` and the first call site at line 7504). The primitive/pointer T152 statics (`s_csTriTotal`, `s_csTriWnp`, `s_csTriWrap`, `s_csTriNan`, `s_csTriHuge`, `s_csTriFp`, `s_csTriRowsFrame`) remain at lines 355-361 so `csLogFrame` (lines 511-612, now shifted to lines 394-495) continues to see them without linkage conflicts or forward declarations. No logic was changed, and no build, game run, shell command, or commit was performed.

## Helper Placement
- Helper (`csScanBatchTris`) now starts at: `rd_view.cpp` line 2979 (ends at line 3096).
- First call site: `rd_view.cpp` line 7504 (inside `ps2xRdDraw`).

## Symbol Declaration Checklist (in `rd_view.cpp`)
- `csLogEnabled`: line 335
- `s_csTriTotal`: line 355
- `s_csTriWnp`: line 356
- `s_csTriWrap`: line 357
- `s_csTriNan`: line 358
- `s_csTriHuge`: line 359
- `s_csTriFp`: line 360
- `s_csTriRowsFrame`: line 361
- `RdVert`: line 815
- `kRdSlotCount`: line 912
- `RdGpuState::pendingVerts`: line 1111
- `RdGpuState::pendingIndices`: line 1112
- `g_rdGpu`: line 1183
- `g_rd24Verts`: line 2973
- `g_rd24Idx`: line 2974
- Standard library headers (`<algorithm>`, `<cstdint>`, `<cstdio>`, `<cmath>`, `<vector>`): lines 14-27

STATUS: DONE
