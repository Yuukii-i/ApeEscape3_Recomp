# Task KBM4b - fix compile error in EeScheduler.cpp

Implement this now. Edit ONLY PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp. No headers.
Use ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit.

## Problem
EeScheduler.cpp(26): error C2039: 'atomic': is not a member of 'std' (line 26 `extern std::atomic<uint64_t> g_stallTicks[8];`
comes before any <atomic> include), then g_stallTicks undeclared at ~3404 and ~3443.

## Change
After line 2 (`#include <cstdlib>`) add two lines:
`#include <atomic> // PROBE-STALL1` and `#include <intrin.h> // PROBE-STALL1`. Nothing else.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task KBM4b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM4b FINISHED ===` (or `=== TASK KBM4b BLOCKED ===`) on its own line.
