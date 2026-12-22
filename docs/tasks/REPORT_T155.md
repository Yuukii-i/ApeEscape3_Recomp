Task T155

Implemented the `PROBE-T155` 3D draw-order serial inversion probe in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (only file edited; no headers modified, no build/run/commit performed).

Summary of changes:
1. Added per-frame `PROBE-T155` tracking state (`CsOrderInvRow`, `s_csOrdBatches`, `s_csOrdInv`, `s_csOrdInvMax`, `s_csOrdInvRows[12]`, `s_csOrdInvRowCount`, `s_csOrderFp`) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`.
2. In `ps2xRdDraw` (default non-state-cache 3D draw loop), gated behind `csLogEnabled()` (`PS2X_CSLOG=1`):
   - Tracked previous drawn 3D batch's masked serial (`batch.kickSerial & 0x3FFFFFFFu`).
   - Counted `s_csOrdBatches`, `s_csOrdInv` (`ordCur < csOrdPrevSerial`), and `s_csOrdInvMax` (max `csOrdPrevSerial - ordCur`).
   - Buffered up to 12 inversion rows per frame (`idx`, `prev_serial`, `serial`, `tex0 & (0x3FFFFFFFFull | (0xFFFFFFull << 37))`, `batch.count / 3u`).
3. In `csLogFrame`:
   - Appended `ord_batches,ord_inv,ord_inv_max` as the last columns of `logs/cs_frames.csv` (header and rows).
   - Opened `logs/cs_order.csv` with header `csv_frame,idx,prev_serial,serial,tex0,count`, wrote the buffered inversion rows (at most 12 per frame) when `dofDelta > 0ull`, flushed `s_csOrderFp` on the 1-second flush cadence, and reset all `s_csOrd*` per-frame state.

Functions touched:
- `ps2xRdDraw` (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)
- `csLogFrame` (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)

STATUS: DONE
