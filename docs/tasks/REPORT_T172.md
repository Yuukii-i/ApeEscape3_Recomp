Task T172

## Summary
Implemented `PROBE-T172` (`.cpp` only, no headers) to detect late PATH1/serial writes arriving after an accepted pausefix copy boundary and report `late_kicks,late_maxback` in `logs/cs_frames.csv` when `PS2X_CSLOG=1`. No build or game run was performed.

## Files & Lines Touched
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - Lines 275–277: added file-static `std::atomic<uint32_t>` globals `s_t172CopySerial`, `s_t172LateKicks`, `s_t172LateMaxBack`, and `s_t172LateFrame` (using atomics with relaxed ops because `queueDraw` holds `s_rd2dCapMutex` while `case 0x7f` does not, and `ps2xRdTakeT170BoundStats` is called from the render thread).
  - Lines 2061, 2069–2070: extended `ps2xRdTakeT170BoundStats` with `outLateKicks` and `outLateMaxBack`, atomically exchanging `s_t172LateKicks` and `s_t172LateMaxBack` to `0u`.
  - Lines 6627–6641: in `case 0x7f` (`ps2xRdActive()` branch), when `t164CsLogEnabled()`, checked `ns = newSer & 0x3FFFFFFFu` against `cs = s_t172CopySerial` (`ns != 0u && cs != 0u && ns <= cs && ns + 100000u > cs`), incrementing `s_t172LateKicks` and updating `s_t172LateMaxBack` with `cs - ns`.
  - Lines 7962–7963: in the `isCopyBoundary` / `s_rdPauseFixOn` accepted-copy branch (after `copyAccepted = true;`), stored `bSerial` into `s_t172CopySerial` when `t164CsLogEnabled()`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - Lines 1005: updated `extern void ps2xRdTakeT170BoundStats(...)` declaration with `outLateKicks` and `outLateMaxBack`.
  - Line 1058: appended `late_kicks,late_maxback` to `logs/cs_frames.csv` header.
  - Lines 1210–1212: updated dummy `ps2xRdTakeT170BoundStats` call when `!s_fp`.
  - Lines 1637–1684: fetched `t172LateKicks` and `t172LateMaxBack` via `ps2xRdTakeT170BoundStats` and appended them to `csTailBuf` for `logs/cs_frames.csv`.

STATUS: DONE
