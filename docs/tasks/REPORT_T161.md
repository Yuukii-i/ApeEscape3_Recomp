Task T161

Implemented `// PROBE-T161` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (gated on `PS2X_CSLOG=1` and `dofDelta > 0ull`, same gate as `cs_batches.csv`):

1. **Where the drawn serial set is built**:
   In `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, inside the 3D draw loop in `ps2xRdDraw` (under `if (csLogEnabled())`, alongside `csScanBatchTris`), at all three drawn-3D sites: the `stateCacheOn` merged-draw path, the `stateCacheOn` non-merged path, and the normal 3D draw path. Each drawn 3D batch records `{batch.kickSerial & 0x3FFFFFFFu, static_cast<uint16_t>(frame & 0x1FFull)}` into `s_csT161Drawn`. In `csLogFrame` (when `dofDelta > 0ull && !s_csT161Drawn.empty()`), `s_csT161Drawn` is used to compute `drawn_lo`/`drawn_hi`, find the most common `frame_fbp`, emit `logs/cs_ranges.csv`, and fill the `s_t161DrawnBits` vector sized `min(drawn_hi - drawn_lo, 20000)`.

2. **2D draws vs 3D gaps**:
   `ps2xRdLookupState(s, ...)` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp` checks for an exact 32-bit `slot.serial == s` match in `g_stateRing`. Because `s` is masked to 30 bits (`& 0x3FFFFFFFu`) while 2D serials use bit 31 (`0x80000000u`, as in `rdRingSlot` in `rd_texture.cpp`), 2D state entries stored with bit 31 set do not match `s` and return `in_ring = 0` from `ps2xRdLookupState`. In addition, `cs_gaps.csv` skips any `in_ring = 1` entry whose `frame & 0x1FF` differs from the most common `frame_fbp` among the frame's drawn 3D batches.

3. **Outputs added**:
   - `logs/cs_ranges.csv` (`csv_frame,run_start,run_end`), capped at 600 runs per DoF frame.
   - `logs/cs_gaps.csv` (`csv_frame,serial,in_ring,tex0,frame_fbp,prim,alpha,tri_hint`), capped at 60 rows per DoF frame, scanning `(drawn_lo, drawn_hi)` capped at 20000 serials and filtering to the frame's most common `frame_fbp`.
   - `logs/cs_frames.csv`: appended `drawn_lo,drawn_hi,gap_total,gap_in_ring,gap_same_fbp` as the last columns (including `CsPendingCsvRow` / `csFlushPendingCsvLocked` for `PS2X_RD_COMPARE=1`).

STATUS: DONE
