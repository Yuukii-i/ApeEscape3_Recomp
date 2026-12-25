# Task DI1: no guest thread switch while the guest has interrupts off

Implement this now. Edit ONLY `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`. No header edits. Do NOT build, run the game,
commit, or open C:\reference or logs/.

## Ground truth
- Guest code brackets its allocator with DI/EI: wrappers 0x101584 (malloc) and 0x1015D0 (free) call 0x43FBA0 (DI) and 0x43FBF0 (EI).
  Generated code only clears/sets bit 0x10000 (EIE) of `ctx->cop0_status`.
- Nothing in the scheduler reads cop0_status, while malloc (0x102018) holds 22 `eeCheckpointDue()` sites, so a thread switch or an
  interrupt handler can run in the middle of it. On the console that is impossible.
- Observed: logs/play_1224_2215.txt line 8162, abort() after malloc(64) failed with 436304 bytes free; every link of the free list is
  right except the list head's `bk`. Same end in logs/play_1220_2125.txt line 11252.

## Change (in `EeScheduler::checkpointDue`, local struct `CkptCold::slow`)
1. After `due` is computed and BEFORE the FIX-AU9 block: if `due`, no stop is requested, a guest thread is running, and its
   `activeContext().cop0_status & 0x10000u` is 0, defer: return false. Get the running thread as the time-slice branch does (tls cache,
   else `sched.currentThread()`).
2. Deferring must lose nothing: leave m_checkpointPending, m_rescheduleRequested and m_timeSliceExpired as they are. Make sure a
   deferred time-slice expiry (m_rescheduleRequested set, m_checkpointPending not set) is still acted on at the first checkpoint
   after EI; if it would be recomputed there anyway, say so in the report. Check that the caller's g_ckptArmed / g_ckptLeft handling
   after `due == false` makes the next checkpoint come soon enough, and that cycles are not counted twice.
3. Safety valve: remember m_eeCycle at the first deferral of a run of consecutive deferrals. If more than 4,900,000 cycles pass with
   EIE still off, do not defer (old behaviour) and log `[di] gave up pc=0x%x` (max 20 lines). Reset the run whenever a checkpoint is
   not deferred.
4. Counters: total deferrals, and those whose `g_currentExecutingFunction` or pc is in 0x101584..0x102A00 (allocator). Log
   `[di] deferred total=%llu alloc=%llu pc=0x%x fn=0x%x` with ps2xSafeLog for the first 10 deferrals and then every 1000th.
5. Switch: env `PS2X_DI_DEFER`, default ON, "0" = old behaviour; read once into a static const bool.
6. Mark new lines `// FIX-DI1`. The hot path (batch early return) must not change.
7. Report, without changing them, any OTHER path that switches threads or runs guest interrupt handlers without going through
   `checkpointDue` (for example the 0x0010384C main-loop path, syscalls that wake a higher-priority thread, vblank delivery).

## How to finish (always, also after errors)
Write docs/tasks/REPORT_DI1.md: first line `Task DI1`, what changed with line numbers, the answers to 2 and 7, last line exactly
`STATUS: DONE` or `STATUS: BLOCKED - <one line why>`.
