Task T169

## Summary (`// PROBE-T169`, `.cpp` only, no headers, gated on `PS2X_CSLOG=1`)

### 1. GS-Side Seen Serial Memory (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`)
- `gs_frontend.cpp:256-273`: Fixed-size (`kT169SeenCap = 8192u`) lock-free atomic ring/direct-mapped tables `g_t169SeenUntagged` and `g_t169SeenTagged`, plus exported plain `extern` lookup functions `ps2xT169SeenUntagged(uint32_t s)` and `ps2xT169SeenTagged(uint32_t s)` (defined before first use).
- `gs_frontend.cpp:6802-6808`: Inside `rdNoteKickBookkeeping`, when `maskedS != 0u` and `t168CsLogEnabled()`, records `maskedS` into `g_t169SeenTagged` (if `isGeomKick`) or `g_t169SeenUntagged` (if `!isGeomKick`).

### 2. Ring Span-Not-In-Ranges Probe (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)
- `rd_view.cpp:968-999`: `extern` declarations for `ps2xT169SeenUntagged` / `ps2xT169SeenTagged`, file handles `s_csT169Fp` / `s_csT169RangesFp`, row structs `T169SpanRow` / `T169RangeRow`, and per-frame counters/vectors.
- `rd_view.cpp:5906-6004`: Inside `candBatches` construction (`needRealign && chosen2dIdx >= 0`), computes `t169_ranges_n`, `t169_ring_slots`, `t169_ring_batches`, counts accepted batches (`t169_in_ranges`), and for batches in overlapping ring slots with `rdSerialInRanges == false` and `ms` within `[sFirst, sLast]`, counts `t169_span_not_in_ranges`, classifies into `t169_nr_untagged` / `t169_nr_tagged` / `t169_nr_neither`, records up to 40 `T169SpanRow` entries with `range_idx_before`, `range_first`, `range_last`, and captures `chosen2d.mainRanges` into `s_t169RangeRows` when `t169_nr_untagged + t169_nr_tagged + t169_nr_neither > 0`.

### 3. CSV Columns and Logs (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)
- `logs/cs_frames.csv` header (`rd_view.cpp:1052`) and `csTailBuf` formatting (`rd_view.cpp:1624-1661`), appended 8 columns:
  `t169_span_not_in_ranges,t169_nr_untagged,t169_nr_tagged,t169_nr_neither,t169_in_ranges,t169_ranges_n,t169_ring_slots,t169_ring_batches`
- `logs/cs_t169.csv` opened at `rd_view.cpp:1123-1129` (`frame,serial_hex,slot,tex0_hex,count,class,range_idx_before,range_first,range_last`), written on DoF frames (`dofDelta > 0ull`, max 40 rows/frame) at `rd_view.cpp:1826-1836`, flushed at `rd_view.cpp:1872`.
- `logs/cs_t169_ranges.csv` opened at `rd_view.cpp:1130-1136` (`frame,idx,first,last`), written when `s_t169RangeRows` is non-empty at `rd_view.cpp:1837-1844`, flushed at `rd_view.cpp:1873`.
- Per-frame state cleared in `!s_fp` (`rd_view.cpp:1193-1202`) and at end of `csLogFrame` (`rd_view.cpp:1845-1854`).

Note: No shell/terminal commands, builds, or runs were executed per instructions.

STATUS: DONE
