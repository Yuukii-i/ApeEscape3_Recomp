# Task STALL2 - probe: what the EE does during a hitch, and when black frames happen

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Probe only, no behaviour change. Edit only
PS2Recomp/ps2xRuntime/src/lib/probe_prof.cpp, PS2Recomp/ps2xRuntime/src/lib/Kernel/Syscalls/Interrupt.cpp,
PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp. NO header changes (extern "C" declarations in the .cpp files).
Mark new lines // PROBE-STALL2.

## Ground truth
- TV studio: every 10-20 s one vblank gap of 200-480 ms ([stall] line, Interrupt.cpp:187, PS2X_STALL_LOG=1). All
  its wait columns are ~0, so the EE thread is busy (not waiting) for those ms. The user sees jitter, a few
  fully black frames and a noise pattern on the TV screens at the same moments.
- rd_view.cpp:2837 counts frames without main-scene draws (noMainFrames); log play_1222_1546 shows bursts of
  60-230 per 5 s, but nothing tells us when, so they cannot be matched to the hitches.
- PS2X_PROF_EE=1 sampler (probe_prof.cpp eeSamplerWorker ~763) takes ~1000 samples/s of the EE thread and only
  prints 5-second totals.

## What to build (all timestamps = ms since process start, one shared steady_clock origin, e.g. a function
`extern "C" double ps2xProbeNowMs()` defined once in probe_prof.cpp)
1. Interrupt.cpp [stall] line: prefix `t=%.0f` (ms at the end of the gap). Also call
   `extern "C" void ps2xProbeMarkStall(double endMs, double gapMs)` when a stall is logged.
2. probe_prof.cpp: store a timestamp (ms) in every EeSample. ps2xProbeMarkStall stores (endMs, gapMs) in a small
   lock-free or mutex ring (16 entries). In the sampler loop (not only at the 5 s dump), when a marked stall's
   end is at least 50 ms in the past, print once:
   `[eestall] t=<endMs> ms=<gap> n=<samples in window>` then `[eestall] owner: a=N b=N ...` (top 8 guest owners),
   `[eestall] leaf: ...` (top 8 leaves), `[eestall] wait: ...` (top 5 wait chains, same rules as the 5 s lists),
   using only samples with time in [endMs-gapMs, endMs]. Keep the samples of the last 2 s available for this
   (do not clear them before a pending stall is printed).
3. rd_view.cpp next to line 2837: group consecutive frames with serialCnt==0 into runs and print one line when a
   run ends: `[blk] t=<start ms> frames=<run length> 2d=<2D verts of the first frame>`; skip runs longer than 120
   frames (menus/loading) except one summary `[blk] long t= frames=`. Only when PS2X_STALL_LOG=1.
4. No other change. Everything off unless PS2X_STALL_LOG=1 (and PS2X_PROF_EE=1 for [eestall]).

## Acceptance (Claude)
- A studio run prints [stall], [eestall] and [blk] lines with comparable t= values.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STALL2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STALL2 FINISHED ===` (or `=== TASK STALL2 BLOCKED ===`)
on its own line.
