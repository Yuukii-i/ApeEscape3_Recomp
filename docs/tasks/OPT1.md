# Task OPT1: trim per-call bookkeeping on the game thread, same behaviour (implement this now)

Use only file tools. Never run a terminal command. DO NOT run the game, DO NOT build, DO NOT commit.
Edit .cpp files ONLY, no headers (a header edit means an hours-long rebuild). Files:
- PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp
- PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp

## Ground truth
Profile on the limiting thread (self time): dispatchGuestBranch 2.1%, checkpointDue 2.6%, eeCheckpointDue 0.5%,
Store128 0.6%, Load128 0.6%, Store32 0.4%, executeVU0Microprogram 0.6%, genericConfigStubThunk 0.3%. PCSX2 cannot
answer this: it is our own code. Every change must keep guest-visible behaviour exactly the same: same cycle
accounting, same return values, same order of side effects, same environment switches.

## Changes (mark lines // PERF-OPT1)
1. `genericConfigStubThunk` (~4622): replace the per-call `s_boundConfigStubs.find(pc)` with a flat pointer table
   indexed by (pc - 0x100000) >> 2, filled where `s_boundConfigStubs` is filled or changed. Keep the map as owner; make
   sure the pointers stay valid. Read the PS2X_TRACE_PRINTF switch once, not through a guarded static per call.
2. `dispatchGuestBranch` (~5698): compute one bool "any rare feature on" from g_fnReplayActive, g_profCounts and
   dispatchAnyProbeEnabled(), and move that work into a noinline cold function. Once the one-time 0x120000-region
   messages have been printed, skip that block. Keep EeProfilerScope, the vf0 reset, acctDispatch and all control flow.
3. `EeScheduler::checkpointDue` (~EeScheduler.cpp, "PERF-KM") and `PS2Runtime::eeCheckpointDue` (~7788): keep the same
   decisions in the same order, but move the thread-cache refresh, the main-loop case and everything after the batch
   early return into noinline cold functions, so the common path is short. Read PS2X_CKPT_BATCH at namespace scope.
4. `Load32/64/128`, `Store32/64/128` (~7250-7720): scratchpad fast path directly after the required alignment mask and
   acctFlushForIo, and the rest (probe counters, probe prints, try/catch) in a noinline cold function per size. Check
   acctFlushForIo first: if it does nothing for scratchpad addresses, the scratchpad path may come before it.
5. `executeVU0Microprogram` (~6019): move all probeOn / s_vu0Prog work (hashing, snapshots, inVf copies) into noinline
   cold functions and do not zero or fill their arrays when the probes are off. Engine choice must stay the same.

If one item cannot be done without changing behaviour, skip it and say why in the report.

## Report
Per item: lines changed, and one sentence on why behaviour is unchanged.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task OPT1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK OPT1 FINISHED ===` (or `=== TASK OPT1 BLOCKED ===`) on its
own line.
