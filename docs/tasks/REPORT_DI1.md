Task DI1

## Change
File: PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp, lines 942-984, inside `CkptCold::slow`, after `due` is computed and before FIX-AU9. All lines marked `// FIX-DI1`. No header edit, not built, not run.

- 943: switch `PS2X_DI_DEFER` (default on, "0" = old behaviour).
- 946-954: only when `due`, no stop requested, a guest thread is running and `cop0_status & 0x10000` is 0.
- 956-976: safety valve (4,900,000 cycles from the first deferral of the run), counters, log, `return false`.
- 977-981: `[di] gave up pc=0x%x`, max 20 lines; then the old behaviour.
- 984: the run is reset on every non-deferred pass through `slow`. The batch early return never reaches `slow` and is unchanged.
- New contexts (threads and interrupt invocations) start with `cop0_status = 0x00010001` (ps2_runtime.h:171), so they are not deferred by default.

## Point 2: deferred work is not lost
- m_checkpointPending, m_rescheduleRequested and m_timeSliceExpired are not touched.
- Deferred time-slice expiry (m_checkpointPending not set): m_sliceEndCycle is not renewed, so the first `slow` pass after EI sees it expired again and recomputes `due`. If the other ready thread has gone by then, the slice is renewed and m_rescheduleRequested stays set; the next processPendingEvents then requeues the running thread with no higher or equal thread to replace it.
- Caller re-arm: g_ckptArmed = g_ckptLeft = 0 before `slow`. With nothing pending, lines ~1073-1081 arm a normal batch, so the next `slow` pass comes within PS2X_CKPT_BATCH (1024) cycles. With something pending, both stay 0 and every checkpoint takes `slow` until EI (small extra cost, bounded by the DI section or the valve).
- Cycles: `slow` accounts `elapsed` once before the deferral test; from armed = left = 0 the next `elapsed` is only the new cycles. No double counting.

## Point 7: other paths that switch threads or run handlers without honouring EIE (not changed)
1. Dispatcher loop after every guest function return (lines 820-829): processPendingEvents, then a switch if m_rescheduleRequested. This matters for DI1: a time slice deferred here (flag left set) is applied if the guest returns to the dispatcher while still in a DI section.
2. Loop top (line 589): processPendingEvents, which ends in applyPendingPreemption (function at ~2680).
3. Lines 693-707: a pending interrupt invocation is pushed onto the running thread on any loop pass, without testing EIE. A deferred interrupt already queued can run this way after a dispatcher return. Lines 597-628 do the same when no thread is running.
4. Main-loop path (0x0010384C / 0x001037E8): `handleMainLoop` (line ~896, called ~1053) accounts a quarter vblank and calls processPendingEvents directly.
5. Syscalls: transferIfRequested (line 1605; callers in Syscalls/Sync.cpp and Syscalls/Thread.cpp) switches at once when a higher-priority thread is woken with interruptSafe false; blocking calls (sleep, semaphore, event flag, suspend self) switch too; invokeCurrent / invokeCurrentSequence push guest invocations directly.
6. Vblank / INTC / DMAC delivery: processEvent and timer interrupts call dispatchIrq -> queueInvocation from any processPendingEvents caller above; delivery is then by item 3.

Items 1 and 3 are the likely remaining holes if the abort() still happens: both are reached when a function inside the allocator returns to the dispatcher instead of returning natively.

## Part 2: dispatcher holes (same file; not built, not run)
Line numbers here replace those above.

- 124-135: file-level switch, run state (thread_local) and `diValveOpen`, shared by checkpointDue and run().
- 599-628: `diHeld()` in run(), with the `[di] held in dispatcher n= pc=` log (first 10, every 1000th).
- 632 / 739 / 866: processPendingEvents at loop top, the invocation push, and the post-return events plus reschedule block are skipped while held. Flags and queues are untouched.
- 993-1029: checkpointDue uses the shared run.
- Changed from part 1: the run is reset only when EIE is seen on, not on every non-deferred checkpoint. After the valve expires it therefore stays open until EI, so checkpointDue and run() agree and cannot loop.

Checks (from reading the code):
1. A blocking call inside a DI section leaves m_currentThreadId 0, so diHeld is false and everything runs.
2. A wake-up that only sets m_rescheduleRequested (interrupt-safe path) is applied on the first pass with EIE on. A non-interrupt-safe wake of a higher-priority thread still switches at once inside the syscall (transferIfRequested); not changed.
3. Cycles did not advance enough: the run() dispatch call to checkpointDue does not subtract from g_ckptLeft, so its 8 cycles are not counted (0 or 1 cycle per dispatch). Line 868 now accounts kGuestDispatchCycles for each held dispatch.
4. Interrupt contexts from dispatchIrq start with cop0_status 0x00010001. Some other invocations copy the caller's context (MPEG.cpp:1665, SIF.cpp:272, RPC.cpp:2302, System.cpp:415, Thread.cpp:87) and could inherit EIE clear; they are then held for at most 4,900,000 cycles, after which the old behaviour applies. Not stuck.

Still ignoring EIE: `handleMainLoop` (0x0010384C path) and direct syscall switches or invocations.

STATUS: DONE
