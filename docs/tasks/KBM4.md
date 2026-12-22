# Task KBM4 - raw mouse view really on + studio stall probe (one build)

Implement this now. .cpp files only, NO header changes. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Mark lines `// FEAT-KBM4` (part A) or `// PROBE-STALL1` (part B).
All paths below are under PS2Recomp/ps2xRuntime/src/lib/.

## Part A - Kernel/Stubs/Pad.cpp, function ps2xKbmViewOverride (~line 240)
Ground truth: in gameplay the camera list (0x647A78/0x647A7C) holds 2 entries, so the current `count != 1` check makes the
override never run (log had zero `[kbm] raw` lines). Camera object: eye floats at obj+0x30, target at obj+0x40,
yaw target at obj+0x230 (+0x234 is a rate-limited follower: do not use it).
1. Replace the `(end - begin)/4 != 1` check with: count in 1..8. Loop over the entries; pick the FIRST entry whose vtable
   == 0x006B19A8, whose 13 bytes at obj+0x10 equal "player_camera", AND whose eye (obj+0x30) and target (obj+0x40) are
   each within 2.0 (max abs component difference) of the hook's eye and target (target = eye + fwd). If none: return false
   (a cutscene or blend camera is showing).
2. yaw = float at obj+0x230 (not +0x234). Keep the rest (h, newFwd, eye = target - newFwd, the 2 s log).
3. When returning false because no entry matched, log at most once per 2 s: `[kbm] raw skip n=%u` (n = list count).

## Part B - stall probe (env PS2X_STALL_LOG=1, threshold PS2X_STALL_MS default 40; off = zero cost beyond one branch)
1. ps2_memory.cpp: next to `g_waitTicks` (~line 586) define `std::atomic<uint64_t> g_stallTicks[8]{};`. Other files
   declare `extern std::atomic<uint64_t> g_stallTicks[8];` at file scope.
2. Time these waits with __rdtsc() (pattern as the existing g_waitTicks code) and fetch_add into:
   [0] gs/ps2_gif_arbiter.cpp ~479 `cvIdle.wait(... processedPkts >= ticket)`; [1] ps2_memory.cpp ~888 `copyDoneCv.wait`;
   [2] ps2_vif1_interpreter.cpp ~2275 `vpFlushCv.wait`; [3] ps2_runtime.cpp ~2561 `s_iopWorker.cv.wait_for`;
   [4] Kernel/EeScheduler.cpp ~3400 `m_eventCv.wait` and ~3436 `m_eventCv.wait_until` (both into [4]).
3. Kernel/Syscalls/Interrupt.cpp, inside the existing `if (s_syncvLogOn)` frame callback (~line 130), after dtMs is known:
   keep static snapshots of __rdtsc(), g_waitTicks[0..4] and g_stallTicks[0..4]. Estimate tscPerMs = rdtsc delta / dtMs.
   If PS2X_STALL_LOG=1 and dtMs > threshold, log one line (ms values = tick delta / tscPerMs):
   `[stall] ms=%.1f vbl=%llu vsyncWait=%.1f vifFence=%.1f vifQ=%.1f gsIdle=%.1f gsQ=%.1f gsTicket=%.1f copyDone=%.1f vpFlush=%.1f iop=%.1f evWait=%.1f`
   (vbl = resumeTick - previous exit tick; vsyncWait = (t1 - t0) ms; vifFence=[0], vifQ=[1], gsIdle=[2], gsQ=[3] of g_waitTicks).
   Update all snapshots every frame. Cap: at most 2000 `[stall]` lines per run.
   Declare `extern std::atomic<uint64_t> g_waitTicks[8];` there if not visible.

## Acceptance (Claude checks)
- No header changed. Part A: no `!= 1` count check; yaw from +0x230. Part B: 6 timed waits, one `[stall]` format line.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task KBM4`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM4 FINISHED ===` (or `=== TASK KBM4 BLOCKED ===`) on its own line.
