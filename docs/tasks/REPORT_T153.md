Task T153

## Summary
Implemented the T153 triangle oracle (`// PROBE-T153`) comparing classic GS geometry triangles against the 3D triangles drawn by the new renderer (`rd`), gated on `PS2X_RD_ORACLE=1` AND `PS2X_CSLOG=1`, editing only `gs/gs_frontend.cpp` and `render/rd_view.cpp`.

## Files & Functions Added / Modified
1. [gs_frontend.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp)
   - Added `#include <map>` and `struct OracleTri` (`serial`, `tex0`, `xi[3]`, `yi[3]`, `rgba[3][4]`, `u[3]`, `v[3]`).
   - Added `rdOracleEnabled()`, `s_oracleMtx`, `s_oracleMap`, `s_oracleLatestSerial`, `s_oracleCompleteSerial`.
   - Added `rdOracleRecordDraw(...)` and `bool ps2xRdOracleGsTris(uint32_t sMin, uint32_t sMax, std::vector<OracleTri> &out, uint32_t &completeSerial)`.
   - Hooked `rdOracleRecordDraw` inside `GS::queueDraw(const GSPrimitiveBatch &batch)` immediately after `rdNoteKickBookkeeping(...)`.
2. [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp)
   - Declared matching `struct OracleTri` and `extern bool ps2xRdOracleGsTris(...)`.
   - Added `rdOracleEnabled()`, `orcCanonHash(...)`, `orcTriMatchRot(...)`, `orcTriAttrDiff(...)`, `orcWriteRow(...)`.
   - Updated `csScanBatchTris(...)` to push drawn 3D triangles into `s_orcRdTris` (using `px[c]*16`, `py[c]*16` rounded with `std::lround`, `rgba`, `uv`, `tex0`, `serial & 0x3FFFFFFFu`).
   - Updated `ps2xRdDraw(...)` to clear `s_orcRdTris` / `s_csOrcRowsFrame` per presented frame, reset `s_orcRangeSMin` / `s_orcRangeSMax` on `g_rdNeedGpuReset`, and update `s_orcRangeSMin..s_orcRangeSMax` from `chosen2d.mainRanges` when a composition is committed.
   - Updated `csLogFrame(...)` to query `ps2xRdOracleGsTris`, skip when `completeSerial < s_orcRangeSMax`, perform canonical-hash + linear-fallback multiset matching (3 rotations, `+-2/16` px), append `orc_rd,orc_gs,orc_match,orc_rd_extra,orc_gs_missing,orc_attr_diff` to `logs/cs_frames.csv`, and write up to 40 rows/frame (`match_sample`, `rd_extra`, `gs_missing`, `attr`) to buffered `logs/cs_oracle.csv`.

## GS Hook & Strip/Fan Assembly Assumptions
- **GS hook location**: `GS::queueDraw` right after `rdNoteKickBookkeeping` (`isGeomKick = (s_rdCurSerial & 0x40000000u) != 0u`, `maskedS = s_rdCurSerial & 0x3FFFFFFFu`).
- **Strip/fan assembly**: `GS::vertexKick(bool drawing)` only invokes `queueDraw` when `drawing` is true (ADC / `XYZ3` / `XYZF3` no-draw kicks have `drawing == false` and do not call `queueDraw`) and `m_vtxCount >= 3`. At the moment `queueDraw` runs, `m_vtxQueue[0..2]` already hold the 3 vertices of the current triangle for `GS_PRIM_TRIANGLE`, `GS_PRIM_TRISTRIP`, and `GS_PRIM_TRIFAN`, before `vertexKick` shifts `m_vtxQueue` for the next strip/fan vertex.
- **Colour & UV conventions**: Flat shading (`!prim.iip`) takes `rgba` from `m_vtxQueue[2]`, matching `queueDraw`'s 2D path. When `prim.tme` is set, `prim.fst` uses `(u/16)/texW`, `(v/16)/texH`; otherwise it uses `s/q`, `t/q`.

STATUS: DONE
