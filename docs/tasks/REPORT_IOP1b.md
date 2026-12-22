Task IOP1b

## Changes
- File: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`
  - Added forward declaration `static void stopIopWorker(); // PERF-IOP1` at file scope just above `PS2Runtime::~PS2Runtime()` (line 2456), resolving `C3861: 'stopIopWorker': identifier not found` at the call site inside `PS2Runtime::~PS2Runtime()`.
- Checked the rest of the `PERF-IOP1` block (lines 2509-2756 and `loadELF` around line 3474): all other uses of `s_iopWorker`, `isIopThreadEnabled`, `getIopClockMode`, `startIopWorker`, and `stopIopWorker` occur after their definitions, so no additional forward declarations or moves were needed.

STATUS: DONE
