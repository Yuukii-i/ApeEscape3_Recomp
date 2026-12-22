Task T153c

## Summary
Gated the T153 classic GS vs. rd triangle oracle behind `g_ps2xOracleActive` so it only runs during the cutscene DoF scene, and replaced the mutex + `std::map<uint32_t, std::vector<OracleTri>>` store on the GS side with a lock-free fixed-capacity ring buffer.

## Changes
- **Global gate (`gs_frontend.cpp`, `rd_view.cpp`)**:
  - Defined `std::atomic<bool> g_ps2xOracleActive{false}` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` and declared `extern std::atomic<bool> g_ps2xOracleActive` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`.
  - When `rdIsDofSkipBatch(...)` returns `true` in `GS::queueDraw` and `rdOracleEnabled()` is `true`, `rdOracleNoteDofMatch()` records the current `steady_clock` millisecond timestamp in `s_oracleLastDofMatchMs` and sets `g_ps2xOracleActive` to `true`.
  - `rdOracleUpdateGate(s_rdCurSerial)` runs in `GS::queueDraw` when `rdOracleEnabled()` is `true`: if `g_ps2xOracleActive` is `true` and `curSerial` changed since the last check, it compares `steady_clock::now()` against `s_oracleLastDofMatchMs` and clears `g_ps2xOracleActive` to `false` once `now - lastDofMatch >= 1500 ms`.
  - When `PS2X_RD_ORACLE` is not `1` (or `PS2X_CSLOG` is not `1`), `rdOracleEnabled()` is `false`, `g_ps2xOracleActive` remains `false`, and no oracle code runs.

- **GS-side ring buffer (`gs_frontend.cpp`)**:
  - Ring capacity: `kOracleRingCap = 262144u` (`OracleTri s_oracleRing[262144]`), indexed via `(idx & (kOracleRingCap - 1u))` with `std::atomic<uint64_t> s_oracleWriteIdx{0ull}` and `std::atomic<uint32_t> s_oracleCompleteSerial{0u}`, with no mutex and no per-serial vectors.
  - `rdOracleRecordDraw` is only called when `rdOracleEnabled()` and `g_ps2xOracleActive` are both `true`; it writes each triangle to `s_oracleRing` and publishes `s_oracleWriteIdx` with release semantics.
  - `ps2xRdOracleGsTris` returns `false` if `!rdOracleEnabled()` or `!g_ps2xOracleActive`; otherwise it scans `s_oracleRing` backwards from `s_oracleWriteIdx` (up to `kOracleRingCap` entries), stopping once `entry.serial < sMin` or `entry.serial == 0u`, collects entries in `[sMin, sMax]`, and reverses them into `out`.

- **rd-side gating and comparison cap (`rd_view.cpp`)**:
  - Added `rdOracleGateActive()` (`rdOracleEnabled() && g_ps2xOracleActive.load(std::memory_order_relaxed)`).
  - In `csScanBatchTris`, hoisted `const bool orcGateOn = rdOracleGateActive();` outside the triangle loop so `s_orcRdTris.push_back(ot)` is skipped completely when the gate is `false`.
  - In `csLogFrame`, gated the oracle comparison and `logs/cs_oracle.csv` output on `rdOracleGateActive()`, leaving `orc_rd..orc_attr_diff` as `0` in `logs/cs_frames.csv` when the gate is `false`.
  - Capped comparison at `6000` rd triangles per frame (`kMaxOrcRdCmp = 6000u`); when `s_orcRdTris.size() > 6000u`, only the first `6000` triangles are compared and a `capped` row is written to `logs/cs_oracle.csv`, preserving all existing CSV columns and formats.

## Added Per-Triangle Cost When Gate Is False
- **When `PS2X_RD_ORACLE != 1`**: zero (`rdOracleEnabled()` is a `static const bool` evaluated once at startup).
- **When `PS2X_RD_ORACLE == 1` and `g_ps2xOracleActive == false`**:
  - GS side: no clock reads (`rdOracleUpdateGate` returns immediately on `!g_ps2xOracleActive`), no mutexes, no allocations, and `rdOracleRecordDraw` is skipped (one relaxed atomic load per `queueDraw` primitive).
  - rd side: `rdOracleGateActive()` is hoisted outside the triangle loop in `csScanBatchTris` (one relaxed atomic load per batch, **zero** per-triangle cost), and `csLogFrame` skips matching with one relaxed atomic load per frame.

## Verification
- Not built or run per task instructions (`Do NOT run the game, shell commands or a build.`). Verified edits by reading back all modified sections in `gs_frontend.cpp` and `rd_view.cpp`.

STATUS: DONE