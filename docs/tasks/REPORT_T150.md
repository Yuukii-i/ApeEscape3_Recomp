Task T150

## Summary
- Added per-presented-frame static counters (`s_csDrawn3d`, `s_csSkipRt`, `s_csSkipNostate`, `s_csSkipFbfeed`, `s_csSkipAtst`, `s_csSkipZtst`, `s_csSkipOther`) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, appended as the 7 final columns (`drawn3d,skip_rt,skip_nostate,skip_fbfeed,skip_atst,skip_ztst,skip_other`) in `logs/cs_frames.csv`, and reset after each CSV row (including when `s_fp` is null).
- Added `csLogSkip` (`logs/cs_skips.csv`, `PS2X_CSLOG=1` only, opened once, 64 KiB buffered, flushed every 1 s alongside `cs_frames.csv`, capped at 200 rows per frame) with header `csv_frame,reason,serial,tex0,count,prim,test,x0,y0,x1,y1`, using `g_rdGpu.frames + 1u` for `csv_frame` and computing rough screen bbox `x0..y1` via `g_rd24Verts`/`g_rd24Idx` (or `0,0,0,0` if unavailable).
- Renderer behaviour is unchanged; only `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` was edited.

## Exact `++` / `+=` Lines in `rd_view.cpp`
- Line 6856: `s_csDrawn3d += rec.batchCount;` — `fg10Replay` path (already-recorded batches drawn in replay).
- Line 6969: `++s_csSkipOther;` — `continue;` at line 6971 (`batch.count == 0u || slot.vao == 0u` at line 6967).
- Line 7096: `++s_csSkipRt;` — `continue;` at line 7098 (`hasDisplayFbp && !ps2xRdIsDisplayFbp(...)` at line 7091).
- Line 7129: `++s_csSkipNostate;` — `continue;` at line 7131 (`!gsOk || !ps2xRdLookupXyoff(...)` at line 7102).
- Line 7147: `++s_csSkipOther;` — `continue;` at line 7149 (`s_abeFilter.active && !draw` at line 7144).
- Line 7162: `++s_csSkipOther;` — `continue;` at line 7164 (`s_texFilter.active && !draw` at line 7159).
- Line 7172: `++s_csSkipFbfeed;` — `continue;` at line 7174 (`((prim >> 4) & 1ull) && ps2xRdIsFbFeedback(...)` at line 7167).
- (DoF skip at lines 7176–7180 `rdDofSkipOn() && rdIsDofSkipBatch(...)`: intentionally not counted in `skip_other` and not logged to `cs_skips.csv`.)
- Line 7192: `++s_csSkipAtst;` — `continue;` at line 7194 (`atst == 0u && afail == 0` at line 7188).
- Line 7202: `++s_csSkipZtst;` — `continue;` at line 7204 (`zte && ztst == 0u` at line 7198).
- Line 7241: `++s_csSkipOther;` — `continue;` at line 7243 (`stateCacheOn`: `!isRdScissorVisible(sc, scOk, fbSize[0], fbSize[1])` at line 7236).
- Line 7356: `++s_csDrawn3d;` — `stateCacheOn` `canMerge` path (batch merged into `pending3d`, `continue;` at line 7361).
- Line 7435: `++s_csSkipOther;` — `continue;` at line 7437 (`stateCacheOn`: `!scVis` from `applyScissor(sc, scOk)` at line 7430).
- Line 7481: `++s_csDrawn3d;` — `stateCacheOn` draw/record path (batch passed all skip checks and reaches `afail` draw or `pending3d` record, `continue;` at line 7555).
- Line 7736: `++s_csSkipOther;` — `continue;` at line 7738 (`!stateCacheOn`: `!scVis` from `applyScissor(sc, scOk)` at line 7730).
- Line 8145: `++s_csDrawn3d;` — `!stateCacheOn` draw path (batch passed all skip checks and reaches `rdDrawElems`).

## Unlisted Skip Points Found
- `batch.count == 0u || slot.vao == 0u` (line 6967, also in `isRd3dBatchDrawable` at line 3118 and `fg10Replay` at line 6705).
- Scissor visibility culling (`s_scissorSkipped`):
  - `stateCacheOn` early check `!isRdScissorVisible(sc, scOk, fbSize[0], fbSize[1])` at line 7236.
  - `stateCacheOn` `!scVis` from `applyScissor(sc, scOk)` at line 7430.
  - `!stateCacheOn` `!scVis` from `applyScissor(sc, scOk)` at line 7730.
  - Also present in `isRd3dBatchDrawable` at line 3147 (`isRdScissorVisible(sc, scOk, fbW, fbH)`).

STATUS: DONE
