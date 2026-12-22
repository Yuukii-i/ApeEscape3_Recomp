Task T210

## Changes
- Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` in the `FEAT-RD36` 2D tail-clear loop (`for (size_t k = i2d; k < n2d; ++k)`):
  - `FIX-T210`: Added `s_tailFadeFix` (default on; disabled when `PS2X_RD_TAILFADE_FIX=0`) so batches with ABE enabled (`!abeOff`) are not treated as tail clears and are skipped (`continue`) instead of truncating `n2d`. When `s_big2dLog` is off, ABE-on batches `continue` immediately after `abeOff` is computed.
  - `PROBE-T210`: When `s_big2dLog` (`PS2X_RD_BIG2D=1`) is enabled, evaluates the remaining legacy checks first and logs `[taildrop] call=%u k=%zu n2d=%zu act=%s abe=%d alpha=%llx test=%llx prim=%llx maxA=%02x` (capped at 400 lines per run) with `act=drop` for dropped batches or `act=spared` for ABE-on batches that would otherwise have passed all remaining checks.

## Verification
- Code inspection only (build and runtime execution were not run per task instructions).
- No headers or CMake files were modified.

STATUS: DONE
