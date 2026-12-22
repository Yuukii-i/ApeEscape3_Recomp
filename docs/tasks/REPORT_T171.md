Task T171

## Summary
Implemented producer-vs-GS-consumer serial lag telemetry (`PROBE-T171`) across the VU1 functional kick path, GS frontend copy-boundary logging, and `cs_frames.csv` reporting. No build or game run was performed.

## Files & Lines Touched
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - Line 274: defined `std::atomic<uint32_t> g_t171MaxKickSerial{0u};` at global scope.
  - Lines 1918–1919, 1936–1937, 1945–1946, 1959–1965, 2002: extended `T170BoundRow`, pending stats (`s_t170PendingAheadMax`, `s_t170PendingAheadGt200`), and `t170RecordBoundLocked` to record `producedSerial` and `ahead`, tracking `bnd_ahead_max` and `bnd_ahead_gt200` for accepted copy boundaries (`accepted && isCopyBoundary`).
  - Lines 2024, 2032, 2048: appended `produced_serial,ahead` to `logs/cs_bounds.csv` header and row output in `t170FlushBoundsLocked`.
  - Lines 2055–2064, 2085–2086: extended `ps2xRdTakeT170BoundStats` to return and reset `outAheadMax` and `outAheadGt200`.
  - Lines 7913–7914, 7922–7924, 7968, 8117: in the `isCopyBoundary` / `s_rdPauseFixOn` branch, loaded `g_t171MaxKickSerial` (`relaxed`), computed `copyAhead = (produced > bSerial) ? (produced - bSerial) : 0u`, and passed `(copyProduced, copyAhead)` to `t170RecordBoundLocked` (and `0u, 0u` at the `isFullScreenClear` call site).
- `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc`:
  - Line 86: declared `extern std::atomic<uint32_t> g_t171MaxKickSerial;` at global scope alongside `g_rdKickSerial` before `namespace vu1func`.
  - Lines 2987–2989: in `vu1func::scene::markGeometryKick` (tagged branch after `t_scene.curKickSerial |= 0x40000000u;`), updated `::g_t171MaxKickSerial` with the 30-bit serial via a `relaxed` CAS max-update loop.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - Lines 1002–1004: updated `extern void ps2xRdTakeT170BoundStats(...)` declaration.
  - Line 1057: appended `bnd_ahead_max,bnd_ahead_gt200` to `logs/cs_frames.csv` header.
  - Lines 1208–1210: updated dummy `ps2xRdTakeT170BoundStats` call when `!s_fp`.
  - Lines 1634–1679: fetched `t171AheadMax` and `t171AheadGt200` via `ps2xRdTakeT170BoundStats` and appended them to `csTailBuf` for `cs_frames.csv`.

## Decision Sites
- `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc:2987-2989` (`markGeometryKick`, tagged branch): updates `::g_t171MaxKickSerial` to `max(::g_t171MaxKickSerial, t_scene.curKickSerial & 0x3FFFFFFFu)`. No stage-change reset of `g_rdKickSerial` / `curKickSerial` / `s_rdCurSerial` exists, so `g_t171MaxKickSerial` is not reset.
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:7922-7924` (`GS::queueDraw`, `isCopyBoundary` + `s_rdPauseFixOn` branch): reads `produced = g_t171MaxKickSerial.load(std::memory_order_relaxed)` and computes `copyAhead = (produced > bSerial) ? (produced - bSerial) : 0u`.
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:1959-1965` (`t170RecordBoundLocked`): aggregates `s_t170PendingAheadMax` and `s_t170PendingAheadGt200` over accepted copy boundaries (`accepted && isCopyBoundary`) for `cs_frames.csv`.

STATUS: DONE
