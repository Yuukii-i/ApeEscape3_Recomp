Task T149

## Summary
Added 4 diagnostic columns (`fb_total`, `fb_zero`, `fb_stale`, `kick_state_changes`) to the end of `logs/cs_frames.csv` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, gated on `PS2X_CSLOG=1` and marked with `// PROBE-T149`.

## Changes in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
- **Line 332**: Added `extern std::atomic<uint32_t> g_rdStateChangesInKick;`.
- **Lines 335-345**: Added `csLogEnabled()` (checking `PS2X_CSLOG == "1"`) and file-local per-presented-frame counters `s_csFbTotal`, `s_csFbZero`, `s_csFbStale`.
- **Lines 355-409**: Updated `csLogFrame`:
  - Uses `csLogEnabled()` at line 355.
  - Added `static uint32_t s_prevKickStateChanges = 0u;` at line 362.
  - Appended `fb_total,fb_zero,fb_stale,kick_state_changes` to the CSV header at line 371.
  - Added non-destructive delta computation for `g_rdStateChangesInKick` at lines 386-388 (`kickChgCur = g_rdStateChangesInKick.load(std::memory_order_relaxed)`, `kickChgDelta = (kickChgCur >= s_prevKickStateChanges) ? (kickChgCur - s_prevKickStateChanges) : kickChgCur`, `s_prevKickStateChanges = kickChgCur`).
  - Appended `,%u,%u,%u,%u` and `s_csFbTotal, s_csFbZero, s_csFbStale, kickChgDelta` to the row `std::fprintf` at lines 391-406.
  - Reset `s_csFbTotal`, `s_csFbZero`, `s_csFbStale` to `0u` after each `csLogFrame` row at lines 407-409 (and on `!s_fp` at lines 376-378).
- **Lines 6887-6899**: In the 3D draw loop `!gsOk` fallback branch, when `csLogEnabled()` is true:
  - `s_csFbTotal` is incremented at line 6892.
  - `ps2xRdE8eSlotSerial(batch.kickSerial)` is queried at line 6893.
  - `s_csFbZero` is incremented at line 6895 when `slotSerial == 0u`.
  - `s_csFbStale` is incremented at line 6897 when `slotSerial != 0u && slotSerial != batch.kickSerial`.

## Verification
- Verified edits by reading back `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (lines 330-425 and 6875-6915).
- No build, shell commands, or game runs were executed per task instructions.

STATUS: DONE
