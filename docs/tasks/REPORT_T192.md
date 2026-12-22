Task T192

## 1. Implementation (`gs_frontend.cpp` only, `// PROBE-T192`)
- Added `rdT192Mask()` (reads `PS2X_T192` once, default `7`, masked to `0x7`) and `rdClassifyDofBatch(...)` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - `1` (`COPY/DOWNSAMPLE`): textured (`tme=1`, `psm=0`), `frame.fbp == 0x150`, `(tbp0 & 31) == 0`, `srcFbp != 0x150` matching display FBP.
  - `2` (`COMPOSITE`): textured (`tme=1`, `psm=0`), `tbp0 == 0x2A00`, `tw == 10`, `th == 10`.
  - `4` (`MASK`): untextured (`tme=0`), first branch of `rdIsDofSkipBatch` (`abe=1`, `alpha=0x64` / `fix=0`, `(test & 0x300F) == 0x1001`).
- In `GS::queueDraw`, when `rdDofSkipOn()` and `isDofBatch` are true, batches are dropped via the exact T144 early path (`g_rdDofSkippedCount` + `ps2xRdRecordDofSkip` when `t164CsLogEnabled()`, skipping the `else` block) whenever `!rdDofNativeOn()` OR `(dofType != 0u && (rdT192Mask() & dofType) == 0u)`.

## 2. Admitted vs Dropped 2D Batch Differences (Code Reading, `gs_frontend.cpp`)
Note: Line numbers below refer to `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` as read prior to the `+50` net lines added by this probe (`+47` at `rdIsDofSkipBatch`, `+3` at `queueDraw`).

What runs for BOTH admitted and dropped DoF batches:
- `rdCensusRecordDraw` (`7482-7483`), `rdNoteKickBookkeeping` (`7484`), `rdOracle*` (`7485-7490`), `t156RecordDraw` (`7491-7492`), `rdGsDrawLogRecord` (`7493-7494`), `rtt0RecordDraw` (`7495-7496`), `g_ps2xCsDofMatchedTotal` + `rdOracleNoteDofMatch` (`7647-7652`).
- Display-FBP census (`s_censusDisplayFbp` updated in `present` at `5108-5109`; read at `7643`).

What ONLY runs for an ADMITTED 2D batch (`else` branch at `7683-8213`, skipped by T144 drop at `7653-7682`):
1. **Vertex expansion (`7685-7743`)**: expands sprite (2->6 verts) or tri/strip/fan (3 verts) into `triVerts[6]` with `xyoffset`, `tex0.tw/th`, `q` divide, and `fog`.
2. **Texture noting / `ps2xRdNoteDraw` (`7745-7758`)**: when `prim.tme` is set, increments `s_rd2dTexCounter` (if `PS2X_RD_2DUNIQTEX != 0`, else uses `s_rdCurSerial`) and calls `ps2xRdNoteDraw(texSerial, rawTex0, rawTexa, m_localMemoryStorage, ps2xRdActiveClut())`.
3. **`Rd2DBatch` packing & serial/UI-layer assignment (`7760-7774`)**: sets `b2d.afterSerial = (s_rdCurSerial != 0u) ? s_rdCurSerial : s_rdLastNonZeroSerial`, `b2d.texSerial`, `b2d.prim` (with `s_uiCurLayer` in bits 48..55), `tex0`, `texa`, `clamp`, `tex1`, `alpha`, `test`, `frame`, `zbuf`, `scissor`. (`s_rdLastNonZeroSerial` is only read, not modified.)
4. **Clear / Copy / SwapArm / Fx / Cut-gate checks (`7776-8188`)**:
   - `wantClearCheck` (`7788`), `wantCopyCheck` (`7809`), `wantSwapArmCheck` (`7810`), `wantFxCheck` (`7817`), `cg0` (`7818`), and `fxActive` (`7864`) are all explicitly gated on `!isDofBatch` (`FIX-T181`). Thus `isFullScreenClear`, `isCopyBoundary`, `isSwapCopyArm`, `isFxCandidate`, `s_rdBoundaries`, `s_rdCopyArmed`, and `s_rdFxWrittenFbps`/`s_rdFxPending` are NOT triggered for DoF batches.
5. **2D batch/vertex buffer push (`7863`, `7941-7942`, `8189-8190`)**: acquires `s_rd2dCapMutex`, sets `b2d.first`/`b2d.count`, and appends to `s_rd2dVerts` and `s_rd2dBatches` (plus optional `s_rd2dFba` at `8199`, `s_rdCutSeqRecs` at `8200-8212`, and `t164RecordN2dPushLocked` at `8191-8198`).

## 3. Which Differences Could Make `rd` Show a Black Picture
- **`ps2xRdNoteDraw` (`7757`) [Primary suspect for `COPY/DOWNSAMPLE` (bit 1) & `COMPOSITE` (bit 2)]**: Both are textured (`prim.tme == 1`) and call `ps2xRdNoteDraw` with framebuffer-backed `tex0` (`tbp0` = display FBP for COPY/DOWNSAMPLE, `0x2A00` for COMPOSITE). Even if `rd` skips drawing the batch, `ps2xRdNoteDraw` updates `rd` texture/VRAM/FB-feedback tracking state for those VRAM addresses.
- **Presence of DoF `Rd2DBatch` entries in `s_rd2dBatches` / published frames (`8189-8190`) [Suspect for any admitted type, including untextured `MASK` (bit 4)]**: Admitted batches enter `s_rd2dBatches` and are published to `rd`. Any `rd` pre-pass or batch-list scan that inspects `Rd2DBatch` metadata before/outside the draw-skip check (e.g. RT/FB-feedback dependency detection, `afterSerial` ordering, or `s_rd2dBatches.empty()`/`back()`/`front()` checks in `present` at `3870-3871`, `3908`, `4015`) sees these batches when admitted and does not see them when dropped.
- **Not suspects**: Clear/copy/swap-arm/FX/boundary detection (`7788-8188`, already gated on `!isDofBatch` by FIX-T181), `s_rdLastNonZeroSerial` (read-only at `7761`), and display-FBP census (runs outside the drop/admit branch).

STATUS: DONE
