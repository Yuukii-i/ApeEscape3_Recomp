Task T163b

## Changes in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`

Removed the 6 duplicate `{ // PROBE-T163 ... }` `s_csUntagFp` row-writing blocks (13 lines each, 78 lines total removed):
- Lines 3324–3336
- Lines 4762–4774
- Lines 5831–5843
- Lines 9478–9490
- Lines 10096–10108
- Lines 10616–10628

## Verification of Remaining T163 Pieces
Checked `rd_view.cpp` (lines 1–1560 and all 6 duplicate sites) via `read_file`; one copy of each T163 piece remains in `csLogFrame` and its file-scope declarations:
- `ps2xVu1ReadT163Stats`, `ps2xVu1TakeT163UntagEvents`, and `s_csUntagFp` declarations: lines 575–582
- `s_prevT163*` static counters: lines 903–907
- `cs_frames.csv` header `untag_*` columns: line 918
- `logs/cs_untag.csv` `std::fopen` and header: lines 961–967
- `!s_fp` drain call to `ps2xVu1TakeT163UntagEvents`: lines 1004–1007
- Per-frame `ps2xVu1ReadT163Stats`, `utN`/`utSer`/`utPc`/`utH`/`utV`/`utB`/`utRsn`/`utRd`/`utOff`/`utS0` declarations, `ps2xVu1TakeT163UntagEvents` call, `untagPcsBuf`, and `csTailBuf` columns: lines 1370–1416
- Per-frame `s_csUntagFp` row-writing `{ // PROBE-T163 ... }` block: lines 1519–1531
- Periodic `std::fflush(s_csUntagFp)`: line 1545

Note: No build or shell grep was run per task constraints.

STATUS: DONE
