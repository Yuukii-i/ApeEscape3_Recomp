Task VBL1

Implemented real-time VBlank catch-up (`PS2X_VBLANK_CATCHUP`, default ON, `0` = exact old code paths) and the 1 s late-VBlank probe (`PS2X_VBL_LOG=1`) in `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp` (all changed lines marked `// FIX-VBL1`; no header changes, no terminal commands run):

1. **File-scope state & declaration**:
   - Declared `extern "C" uint64_t ps2x_ft2_waitTicks(int idx);` at the top of `EeScheduler.cpp`.
   - Added `s_vblCatchupOn`, `s_vblLogOn`, `s_vblNextHostNs`, `s_vblNextCycle`, `s_vblCatchupCount`, `s_vblCatchupCycles`, and the 1 s probe window accumulators as file-scope statics.
2. **Next VBlank tracking**:
   - Updated `s_vblNextCycle` and `s_vblNextHostNs` when scheduling the initial `VBlankStart` and each subsequent `VBlankStart` in `processDueDeadlines()`.
3. **Early-return catch-up (`processDueDeadlines`)**:
   - When `s_vblCatchupOn` is off (or `nextDeadline == 0u`), returns immediately with zero extra work.
   - When on, checks `steady_clock::now()` every 64th call via a `thread_local` counter; if `now >= s_vblNextHostNs + 1 ms` and `m_eeCycle < s_vblNextCycle`, advances the missing cycles via `accountCycles` in `uint32_t` steps, increments the catch-up count and cycle counters, and falls through into normal due processing.
4. **VBlank grid & probe (`VBlankStart` branch)**:
   - When `s_vblCatchupOn` is on, preserves `nextHost = scheduled.hostDeadline + kVBlankPeriod` and rebases to `now + kVBlankPeriod` only if more than 100 ms behind; when off, preserves the original rebase rule.
   - When `PS2X_VBL_LOG=1`, logs `[vbl] n=%u late2=%u late5=%u lateMax=%.1f catchups=%u catchupMs=%.1f fenceMsLate=%.1f fenceMsOk=%.1f` once per real second using `__rdtsc()` vs `steady_clock` over the window and `294912` cycles/ms for `catchupMs`.

STATUS: DONE
