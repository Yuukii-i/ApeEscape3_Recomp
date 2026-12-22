Task T175

Implemented the temporary stopgap fix (`// FIX-T175`) across two `.cpp` files without modifying any headers, building, running, or committing:

1. `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
   - Defined `std::atomic<int64_t> g_fixT175PipeOffUntilMs{0};` and `bool ps2xVifPipeSuppressed()` at global scope before first use (lines 83-102).
   - `ps2xVifPipeSuppressed()` reads `PS2X_FIX_T175` once into a `static const bool` (disables suppression when `PS2X_FIX_T175=0`), compares `steady_clock` milliseconds since epoch against `g_fixT175PipeOffUntilMs` (relaxed load), and logs edge transitions to `stderr` (`[FIX-T175] vif1 pipe off (DoF scene)` / `[FIX-T175] vif1 pipe on`).
   - At the `isDofBatch` site (lines 7640-7644), stores `nowMs + 2500` into `g_fixT175PipeOffUntilMs` with `std::memory_order_relaxed`.

2. `PS2Recomp/ps2xRuntime/src/lib/ps2_vif1_interpreter.cpp`
   - Declared `extern bool ps2xVifPipeSuppressed();` near the other externs (line 37).
   - Appended `&& !ps2xVifPipeSuppressed()` to the `vpOn` expression (line 2794).

STATUS: DONE
