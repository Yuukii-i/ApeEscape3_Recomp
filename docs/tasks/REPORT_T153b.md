Task T153b

## Root Cause
`rd_view.cpp` failed to compile with MSVC C3861 (`'rdFnvMixBytes': identifier not found`) in `orcCanonHash` because `rdFnvMixBytes` was defined later in `rd_view.cpp` inside the unnamed `namespace { ... }` (previously line 1434).

## Changes Made
- Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (marked `// PROBE-T153`):
  - Moved `static inline void rdFnvMixBytes(uint64_t &h, const void *data, size_t len)` from the unnamed namespace (previously line 1434) to global scope at lines 371-379, immediately before `orcCanonHash` (line 381). Moving the `static inline` definition to global scope rather than forward-declaring at global scope avoids a linkage mismatch with the unnamed-namespace definition, and keeps it visible to both `orcCanonHash` and `rdComputeBatchKeys` (line 1446).
  - No logic was changed.

## Identifier Order Audit

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (post-edit line numbers)
- `csLogEnabled`: declared/defined at line 335; used in `csLogSkip` (497), `csLogFrame` (530), `csScanBatchTris` (3229), and 3D draw loop (7356, 7416, 7787, 7962, 8734).
- `struct OracleTri`: declared at line 343; used in `ps2xRdOracleGsTris` (353), `s_orcRdTris` (365), `orcCanonHash` (381), `orcTriMatchRot` (407), `orcTriAttrDiff` (428), `orcWriteRow` (446), `csLogFrame` (587), `csScanBatchTris` (3327).
- `ps2xRdOracleGsTris`: `extern` declared at line 353; used in `csLogFrame` (590).
- `rdOracleEnabled`: defined at line 354; used in `csLogFrame` (573), `csScanBatchTris` (3325), `ps2xRdDraw` (4000).
- `s_orcRdTris`: declared at line 365; used in `csLogFrame` (568, 593, 602, etc.), `csScanBatchTris` (3342), `ps2xRdDraw` (4002).
- `s_orcRangeSMin`, `s_orcRangeSMax`: declared at lines 366-367; used in `csLogFrame` (589-591), `ps2xRdDraw` (4941-4942).
- `s_csOrcFp`, `s_csOrcRowsFrame`: declared at lines 368-369; used in `orcWriteRow` (448, 450), `csLogFrame` (569, 580, 665, 738, 745), `ps2xRdDraw` (4003).
- `rdFnvMixBytes`: defined at line 371; used in `orcCanonHash` (401-402), `rdComputeBatchKeys` (1450-1475).
- `orcCanonHash`: defined at line 381; used in `csLogFrame` (598, 604).
- `orcTriMatchRot`: defined at line 407; used in `csLogFrame` (611, 636).
- `orcTriAttrDiff`: defined at line 428; used in `csLogFrame` (659).
- `orcWriteRow`: defined at line 446; used in `csLogFrame` (671, 676, 680, 685).
- `s_csTriTotal`, `s_csTriWnp`, `s_csTriWrap`, `s_csTriNan`, `s_csTriHuge`, `s_csTriFp`, `s_csTriRowsFrame`: declared at lines 484-490; used in `csLogFrame` (562-567, 731-736, 744) and `csScanBatchTris` (3236-3240, 3279, 3321-3324, 3345-3351).
- `csLogFrame`: defined at line 522; uses `g_ps2xCsDofMatchedTotal` (330), `g_rdFrameIsClassic` (331), `g_rdStateChangesInKick` (332), `ps2xRdOrderGet` (333), `g_ps2xCsClassic` (327), `g_ps2xCsSplitOff` (329), `s_csFbTotal`/`Zero`/`Stale` (472-474), `s_csDrawn3d`/`Skip*` (475-483); called in `ps2xRdDraw` (5547, and end of frame).
- `csScanBatchTris`: defined at line 3225; uses `kRdSlotCount` (1166), `g_rdGpu` (1437), `g_rd24Verts` (3219), `g_rd24Idx` (3220); called in `ps2xRdDraw` (7788, 7963, 8735).

### `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
- `struct OracleTri`: declared at line 6484.
- `rdOracleEnabled`: defined at line 6495; used in `ps2xRdOracleGsTris` (6575) and `GS::queueDraw` (6639).
- Oracle store (`s_oracleMtx`, `s_oracleMap`, `s_oracleLatestSerial`, `s_oracleCompleteSerial`): declared at lines 6507-6510.
- `rdOracleRecordDraw`: defined at line 6512; called in `GS::queueDraw` (6640).
- `ps2xRdOracleGsTris`: defined at line 6572 (after `OracleTri`, `rdOracleEnabled`, and the store).
- No ordering issues found in `gs_frontend.cpp`.

## Verification
- Build/game execution not run per task constraints; verified by code inspection.

STATUS: DONE
