# Task VBL1 - deliver late vblanks on real time (catch-up) + late-vblank probe

Implement this now. FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`. NO header changes (add new state as file-scope statics, not class members). DO NOT build, DO NOT run the game, no git. Mark changed lines `// FIX-VBL1`.

## Ground truth (log play_1221_1420, TV studio)
- In slow stretches the guest gets only 50-56 vblanks/s, while every frame still waits exactly 1 vblank. Frame gaps run 18-20 ms on average, max 30-44 ms. Clean stretches: 60-61/s, max 18 ms.
- The game thread is not CPU-bound there (~315 ms/s inside guest code).
- A real PS2 raises 60 vblanks per real second no matter what the CPU does. Here a vblank fires only when the counted EE cycles (`m_eeCycle`) reach its `deadlineCycle` (line 2707) AND host time reaches `hostDeadline` (host lock, 2711-2719). When real time passes without cycles being counted (blocking waits, slow code), the vblank comes late. Then 2834-2838 rebase the host grid to "now", so that time is lost for good.

## Code map (EeScheduler.cpp)
- `processDueDeadlines()` 2678; early return at 2681-2685 when `m_nextDeadlineCycle > m_eeCycle`.
- The VBlankStart branch inside the due loop: 2758-2845. `lateMs` at 2831; the next vblank is scheduled at 2834-2844 (`nextHost`, `scheduleEvent(... VBlankStart ...)`).
- `accountCycles(uint32_t)` 1011 advances cycles, EE timers and IOP together. The idle wait at 3315-3323 shows how a large cycle advance is done in uint32 steps.
- The fence wait time is available as `extern "C" uint64_t ps2x_ft2_waitTicks(int idx);` (ps2_memory.cpp:587; idx 0 = vif1_fence TSC ticks, idx 5 = count). Declare it at the top of EeScheduler.cpp.

## A. Catch-up (switch `PS2X_VBLANK_CATCHUP`, default ON, `0` = exact old code paths)
1. File-scope statics: `s_vblNextHostNs` (atomic int64, steady_clock ns of the next VBlankStart's hostDeadline) and `s_vblNextCycle` (atomic uint64, its deadlineCycle). Set both wherever a VBlankStart is scheduled: line 2842 and the first schedule at line ~544 (read the code there).
2. At the early return (2681-2685), when the switch is on and the deadline is not due yet:
   - Every 64th call only (thread_local counter), read `steady_clock::now()`.
   - If `now >= s_vblNextHostNs + 1 ms` and `m_eeCycle < s_vblNextCycle`, advance the missing cycles with `accountCycles` in uint32 steps (as at 3318-3323), count one catch-up and add the advanced cycles to a counter, then continue into the normal due processing instead of returning.
3. Line 2834-2838: when the switch is on, keep the grid (`nextHost = scheduled.hostDeadline + kVBlankPeriod`), and rebase to `now + kVBlankPeriod` only if more than 100 ms behind. When the switch is off, keep the old rule.

## B. Probe (env `PS2X_VBL_LOG=1`, once per real second, from the VBlankStart branch)
At each VBlankStart, record lateMs and the fence ticks since the previous VBlankStart (from `ps2x_ft2_waitTicks(0)`; convert TSC to ms by comparing `__rdtsc()` with steady_clock over the 1 s window).
Log: `[vbl] n=%u late2=%u late5=%u lateMax=%.1f catchups=%u catchupMs=%.1f fenceMsLate=%.1f fenceMsOk=%.1f`, where:
- n = vblanks in the window;
- late2/late5 = vblanks more than 2 / 5 ms late;
- catchupMs = catch-up cycles converted at 294912 cycles per ms;
- fenceMsLate / fenceMsOk = fence ms summed over the periods before late (>2 ms) vs on-time vblanks.

## Acceptance
- With PS2X_VBLANK_CATCHUP=0 the scheduling code paths are exactly the old ones.
- The `[vbl]` line appears once per second only when PS2X_VBL_LOG=1.
- The extra cost on the hot early-return path is one thread_local counter test per call when the switch is on; it is zero work when off.
- Only EeScheduler.cpp is changed.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task VBL1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK VBL1 FINISHED ===` (or `=== TASK VBL1 BLOCKED ===`) on its own line.
