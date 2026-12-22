# Task BIG1b: cheaper guest calls, checkpoints and scheduler; hot code packed together (implement this now)

FIRST RULE: use only your file tools (read, search, edit). Do NOT run any terminal command, build, script or the game;
a single attempt ends the whole run. Header edits are intended here (one planned full rebuild). Never open or edit recomp_source/.

You have no search tool: all needed line numbers are given (from before your edits).

## Files (nothing else; base paths PS2Recomp/ps2xRuntime/include and PS2Recomp/ps2xRuntime/src/lib)
ps2_dcall.h, ps2_dcall.cpp, ps2_runtime.h (:457), ps2_runtime.cpp (eeCheckpointDue :8246 and the two thread_local definitions),
runtime/ee_scheduler.h (:430-451), Kernel/EeScheduler.cpp, ps2_memory.cpp (:1297 only), ps2_runtime_macros.h and decomp/ee_gfx_decomp.cpp
(part 0 only), and CMakeLists.txt in the project root (:86-93).

## Ground truth (profile, 21 ms per frame on GameThread)
ps2Dcall 1.22 ms, checkpointDue + eeCheckpointDue 0.83 ms (24,665 call sites, about 4.5 M calls/s, nearly all return false), locks and
clock reads in processPendingEvents / processDueDeadlines about 0.8 ms. `extern thread_local` without constinit makes MSVC emit an
initialisation check at every access. Hot code is spread over 1962 pages in 153 MB.

## Do
0. Finish BIG1a. (a) ps2_runtime_macros.h:870-1150: the ps2RdSlowN / ps2RdSlowPN / ps2RdN / ps2RdPN helpers take `const uint8_t *rdram`, but
   runtime->LoadN needs `uint8_t *`: make all 20 parameters non-const. (b) ee_gfx_decomp.cpp: replace _mm_max_ps -> PS2_VMAX and _mm_min_ps ->
   PS2_VMIN at lines 5010, 17129, 17130, 17297-17300, 17329, 17330, and std::max( -> FPU_MAX_S( at 46309, 46433, 46914, 47036. Nothing else there.
1. Thread locals: declare AND define g_acctPending, g_currentExecutingFunction and the new one below as `constinit thread_local`
   in every place they are declared. All places: ps2_dcall.h:16-17, EeScheduler.cpp:241 and :974, ps2_memory.cpp:1297, ps2_runtime.cpp:5350, :6193, :6281.
2. ps2Dcall: new global `uint32_t g_ps2DcallSlots`, zero until set, then = g_ps2RecompiledFunctionTableSlotCount, or 0 when
   g_ps2DcallSlowMode (keep that flag, others use it). Set it where it cannot run before the values it needs; while 0 every call takes the
   dispatchGuestBranch route, which is correct. Fast path: `slot = (target - base) >> 2; if (slot >= g_ps2DcallSlots) slow;` then the null
   check; one shared slow call in a PS2_NOINLINE function. (End == Base + 4 * SlotCount is verified.) Drop `if (ctx)`. Keep vu0_vf[0], the accounting (+8, flush at 256), save/restore of g_currentExecutingFunction and the return rules.
3. Checkpoints. `constinit thread_local int32_t g_ckptLeft = 0, g_ckptArmed = 0;` (define next to g_acctPending, ps2_runtime.cpp:5350).
   Cycles since the last full check are always `elapsed = g_ckptArmed - g_ckptLeft`.
   ps2_runtime.h:457 becomes inline: `g_ckptLeft -= (int32_t)cycles; if (g_ckptLeft > 0) [[likely]] return false; return eeCheckpointDueFull(cycles);`
   eeCheckpointDueFull (NOINLINE) = today's body of eeCheckpointDue (ps2_runtime.cpp:8246). checkpointDue (EeScheduler.cpp:837-969) starts with
   `elapsed = g_ckptArmed - g_ckptLeft; carried = elapsed - cycles;` and ckptAcc disappears. Every exit sets both variables:
   - dropped call (suppressed/replay in Full, throttle range, main-loop case): g_ckptArmed = carried; g_ckptLeft = 0 (these drop only this call's
     cycles today, and must get a full check every time);
   - batch case (kCkptBatch > cycles, elapsed < kCkptBatch, not pending, not stopping): g_ckptArmed = kCkptBatch; g_ckptLeft = kCkptBatch - elapsed;
     return false;
   - otherwise first set both to 0, then CkptCold::slow(..., elapsed, ...). If it returned false and m_checkpointPending and m_stopRequested are
     both false, kCkptBatch > cycles and g_profCounts is off: both = kCkptBatch.
   With kCkptBatch <= cycles or g_profCounts on, never arm: g_ckptLeft must be 0 after every call (carry through g_ckptArmed if needed).
   Thread pc lookup, throttle test, main-loop test, slow() and all FIX-AU9 rules stay as they are.
   New helper ps2CkptForce(): `if (g_ckptLeft > 0) { g_ckptArmed -= g_ckptLeft; g_ckptLeft = 0; }`. Call it right after the pending flag is set to
   true in EeScheduler.cpp:791, 806, 998, 1876, 2560, 3266 and after :2620 when it stored true.
4. Scheduler. New `std::atomic<uint32_t> m_eventCount{0}` next to m_events: changed only under m_eventMutex, at every push, pop and clear (:497, :805, :2604-2608).
   - processDueDeadlines: after ps2xRpcBlockCheckTimeout, if m_nextDeadlineCycle is 0 or > m_eeCycle, return without clock or lock.
     Check first that every change to m_deadlines is followed by updateNextDeadline (changes: :498, :1863, :2646-2674, :3276); add it where missing.
   - processPendingEvents: take the first lock only if m_eventCount != 0. Replace the second lock: compute pendingWork from the atomics, store
     m_checkpointPending, and if it stored false, re-read m_eventCount and m_stopRequested and store true if either is set. Use seq_cst for these
     and for the poster (push, count++, then pending = true), so no event can be lost.
5. Root CMakeLists.txt, at the ps2EntryRunner MSVC block: `set(PS2X_ORDER_FILE "${CMAKE_CURRENT_SOURCE_DIR}/tools/hot_order.txt" CACHE FILEPATH ...)`;
   if it exists, link option "/ORDER:@<file>" plus "/IGNORE:4037", and add the file to the target's LINK_DEPENDS.

Mark changes // BIG1. Keep comments short.

## Acceptance
Compiles (Claude builds). No change in which events, interrupts or thread switches happen, only up to 1024 cycles later, as the batch
does today. Report: line ranges, a worked example for part 3 (armed 1024, 10 calls of 32, then pending), and anything you were unsure of.

Budget: prefix each step "[call N/60]", stop at 60. DO NOT build, DO NOT run the game, DO NOT commit.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task BIG1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier.
Then end your chat reply with exactly `=== TASK BIG1b FINISHED ===` (or `=== TASK BIG1b BLOCKED ===`) on its own line.
