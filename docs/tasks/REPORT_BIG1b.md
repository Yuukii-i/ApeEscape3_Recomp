Task BIG1b

## Summary of Changes

### Part 0: Finish BIG1a
- `PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h` (lines 870-1055): Changed `const uint8_t *rdram` to `uint8_t *rdram` across all 20 `ps2RdSlow8/16/32/64/128`, `ps2Rd8/16/32/64/128`, `ps2RdSlowP8/16/32/64/128`, and `ps2RdP8/16/32/64/128` helpers.
- `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` (lines 5010, 17129-17130, 17297-17300, 17329-17330, 46309, 46433, 46914, 47036): Replaced `_mm_max_ps` -> `PS2_VMAX`, `_mm_min_ps` -> `PS2_VMIN`, and `std::max(` -> `FPU_MAX_S(`.

### Part 1: `constinit thread_local`
- `PS2Recomp/ps2xRuntime/include/ps2_dcall.h` (lines 18-19): `extern constinit thread_local` for `g_acctPending` and `g_currentExecutingFunction`.
- `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp` (line 241 and `extern` before `accountCycles`): `constinit thread_local` for `g_currentExecutingFunction` and `g_acctPending`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp` (line 1297): `extern constinit thread_local uint32_t g_currentExecutingFunction;`.
- `PS2Recomp/ps2xRuntime/include/ps2_runtime.h` (lines 53-54): `extern constinit thread_local int32_t g_ckptLeft; extern constinit thread_local int32_t g_ckptArmed;`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` (lines 5350-5351, 6194, 6282): `constinit thread_local` definitions for `g_acctPending`, `g_ckptLeft`, `g_ckptArmed`, and `extern constinit thread_local` for `g_currentExecutingFunction`.

### Part 2: `ps2Dcall`
- `PS2Recomp/ps2xRuntime/include/ps2_dcall.h` (lines 16-77): Added `g_ps2DcallSlots` and `PS2_NOINLINE ps2DcallSlow(...)`. Updated `ps2Dcall` to compute `slot = (target - g_ps2RecompiledFunctionTableBase) >> 2`, branch to `ps2DcallSlow` if `slot >= g_ps2DcallSlots` or `fn == nullptr`, and dropped `if (ctx)`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_dcall.cpp` (lines 61-72): Defined `uint32_t g_ps2DcallSlots = 0u;` and `PS2_NOINLINE bool ps2DcallSlow(...)`.
- `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp` (`EeScheduler::reset`): Set `g_ps2DcallSlots = g_ps2DcallSlowMode ? 0u : g_ps2RecompiledFunctionTableSlotCount;` (runs after all dynamic initializers and before any guest code).

### Part 3: Checkpoints
- `PS2Recomp/ps2xRuntime/include/ps2_runtime.h` (lines 45-54, 466-475): Defined `PS2_NOINLINE` fallback macro if not yet defined, declared `g_ckptLeft` and `g_ckptArmed`, made `eeCheckpointDue(uint32_t cycles)` inline (`g_ckptLeft -= (int32_t)cycles; if (g_ckptLeft > 0) [[likely]] return false; return eeCheckpointDueFull(cycles);`), and declared `PS2_NOINLINE bool eeCheckpointDueFull(uint32_t cycles) noexcept;`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` (lines 5351, 8247-8267): Defined `g_ckptLeft = 0, g_ckptArmed = 0;` and implemented `eeCheckpointDueFull`, carrying `(g_ckptArmed - g_ckptLeft) - cycles` into `g_ckptArmed` with `g_ckptLeft = 0` when suppressed/replaying.
- `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`:
  - Added `ps2CkptForce()` and called it after setting `m_checkpointPending` to `true` at `requestStop`, `postEvent`, `accountCycles`, `queueInvocation`, `requestPreemptionIfHigher`, `processPendingEvents` (when `pendingWork` is true), and `waitVSync`.
  - Removed `ckptAcc` from `CkptTlsCache`.
  - Rewrote `EeScheduler::checkpointDue` to compute `elapsed = g_ckptArmed - g_ckptLeft` and `carried = elapsed - cycles`, handle dropped/throttle/main-loop exits with `g_ckptArmed = carried; g_ckptLeft = 0;`, handle batch exit with `g_ckptArmed = kCkptBatch; g_ckptLeft = kCkptBatch - elapsed;`, and otherwise clear both to `0` before `CkptCold::slow(..., elapsed, ...)` and re-arm both to `kCkptBatch` only if `!due && !pending && !stopping && kCkptBatch > cycles && !g_profCounts`.

### Part 4: Scheduler
- `PS2Recomp/ps2xRuntime/include/runtime/ee_scheduler.h` (line 440): Added `std::atomic<uint32_t> m_eventCount{0};` next to `m_events`.
- `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`:
  - Updated `m_eventCount` under `m_eventMutex` in `reset()` (`store(0u)`), `postEvent()` (`fetch_add(1u, seq_cst)`), and `processPendingEvents()` (`store(0u, seq_cst)`).
  - Added missing `updateNextDeadline()` after `m_deadlines.clear()` in `reset()`.
  - `processDueDeadlines()`: After `ps2xRpcBlockCheckTimeout`, returns early without clock read or mutex lock if `m_nextDeadlineCycle` is `0` or `> m_eeCycle`.
  - `processPendingEvents()`: Takes first `m_eventMutex` lock only when `m_eventCount != 0`; replaced second lock with `seq_cst` atomic evaluation of `pendingWork`, `m_checkpointPending.store(pendingWork, seq_cst)`, and re-check of `m_eventCount` and `m_stopRequested` when `!pendingWork`.

### Part 5: Root `CMakeLists.txt`
- `CMakeLists.txt` (lines 88-93): In the `ps2EntryRunner` `MSVC` block, added `PS2X_ORDER_FILE` cache variable (`${CMAKE_CURRENT_SOURCE_DIR}/tools/hot_order.txt`) and, if it exists, `/ORDER:@${PS2X_ORDER_FILE}`, `/IGNORE:4037`, and `LINK_DEPENDS` property append.

## Worked Example for Part 3
1. Initial armed state (after a slow check returned `false`, `!pending`, `!stopping`, `kCkptBatch = 1024 > 32`, `!g_profCounts`):
   `g_ckptArmed = 1024`, `g_ckptLeft = 1024`.
2. Ten calls to `eeCheckpointDue(32)`:
   Each call executes `g_ckptLeft -= 32` and sees `g_ckptLeft > 0`, returning `false` inline without calling `eeCheckpointDueFull`.
   After 10 calls: `g_ckptLeft = 1024 - 320 = 704`, `g_ckptArmed = 1024`.
   Elapsed cycles since last full check = `g_ckptArmed - g_ckptLeft = 1024 - 704 = 320`.
3. `m_checkpointPending` becomes `true` and `ps2CkptForce()` runs on the EE thread:
   Since `g_ckptLeft = 704 > 0`, `g_ckptArmed -= 704` (`1024 - 704 = 320`) and `g_ckptLeft = 0`.
4. Next call `eeCheckpointDue(32)`:
   - Inline `eeCheckpointDue(32)` does `g_ckptLeft -= 32` -> `g_ckptLeft = -32 <= 0`, calling `eeCheckpointDueFull(32)` -> `checkpointDue(32)`.
   - `elapsed = g_ckptArmed - g_ckptLeft = 320 - (-32) = 352`.
   - `carried = 352 - 32 = 320`.
   - `m_checkpointPending` is `true`, so the batch fast path is skipped.
   - Both `g_ckptArmed` and `g_ckptLeft` are set to `0`, and `CkptCold::slow(..., 352, ...)` accounts all 352 cycles and returns `true`.
   - Since `due` is `true`, both remain `0`.

## Notes / Uncertainties
- Not compiled or run per task instructions (file tools only; no terminal commands executed).
- `g_ps2DcallSlots` is set in `EeScheduler::reset()`, which runs before guest execution begins; any hypothetical caller of `ps2Dcall` without `EeScheduler::reset()` would safely take the `ps2DcallSlow` (`dispatchGuestBranch`) route while `g_ps2DcallSlots == 0`.

STATUS: DONE
