# Task IOP1b: fix one compile error from IOP1 (implement this now)

FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp. No headers. DO NOT build, DO NOT run the game, no git. Mark changed lines `// PERF-IOP1`.

## Error
`ps2_runtime.cpp(2464): error C3861: 'stopIopWorker': identifier not found`. The destructor PS2Runtime::~PS2Runtime() (around line 2464) calls `stopIopWorker()`, but `static void stopIopWorker()` is defined later in the file (in the IOP1 block after line 2509, together with startIopWorker and s_iopWorker).

## Fix
Add a forward declaration `static void stopIopWorker(); // PERF-IOP1` at file scope ABOVE the destructor (just before the line that starts `PS2Runtime::~PS2Runtime()`). Change nothing else. Then read the rest of the IOP1 block once and check, by reading only, for any other name used before its declaration (for example s_iopWorker, isIopThreadEnabled, startIopWorker used above their definitions, including at line ~3474 in loadELF). Add forward declarations for those too if needed (a static object cannot be forward-declared: if s_iopWorker is used above its definition, move the IopWorker struct and s_iopWorker definition up to just above the destructor instead).

## Report
Write docs/REPORT.md listing exactly what you added or moved.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task IOP1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK IOP1b FINISHED ===` (or `=== TASK IOP1b BLOCKED ===`) on its own line.
