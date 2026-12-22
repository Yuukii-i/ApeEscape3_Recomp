Task OPT1

## Item 1: `genericConfigStubThunk`
- Lines changed: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` L4605-4669 (`s_boundConfigStubTable`, `s_tracePrintf`, `genericConfigStubThunk`) and L4773-4779 (`registerConfigStubs`).
- Why behaviour is unchanged: `s_boundConfigStubTable` stores pointers to `std::unordered_map` nodes (which remain valid across insertions/rehashes) populated at every `s_boundConfigStubs` write, falling back to `s_boundConfigStubs.find(pc)` outside `[0x100000, PS2_RAM_SIZE)` or unaligned PCs, and `s_tracePrintf` evaluates the same `PS2X_TRACE_PRINTF` env var once at startup.

## Item 2: `dispatchGuestBranch`
- Lines changed: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` L5720-5819 (`dispatchGuestBranchRare`, `dispatchGuestBranch120kReport`, `PS2Runtime::dispatchGuestBranch`).
- Why behaviour is unchanged: `EeProfilerScope`, `ctx->pc = targetPc`, `vf0` reset, `acctDispatch`, and all branch/call control flow remain in the exact same order, while rare replay/count/probe work is outlined into `__declspec(noinline)` `dispatchGuestBranchRare` and the `0x120000`-region block is skipped only after both one-time log messages have been printed.

## Item 3: `EeScheduler::checkpointDue` and `PS2Runtime::eeCheckpointDue`
- Lines changed: `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp` L811-967 (`CkptTlsCache`, `kCkptBatch`, `refreshCheckpointThreadCache`, `EeScheduler::checkpointDue`) and `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` L7925-7951 (`eeCheckpointDueSlow`, `PS2Runtime::eeCheckpointDue`).
- Why behaviour is unchanged: `EeScheduler::checkpointDue` and `PS2Runtime::eeCheckpointDue` evaluate the exact same conditions in the exact same order, with `kCkptBatch` read at namespace scope and the thread-cache refresh, main-loop handler, post-batch slow path, and yield/profiler updates outlined into `__declspec(noinline)` helpers.

## Item 4: `Load32/64/128`, `Store32/64/128`
- Lines changed: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` L7343-7448 (`Load32`, `Load64`, `Load128`) and L7766-7865 (`Store32`, `Store64`, `Store128`).
- Why behaviour is unchanged: `acctFlushForIo` is kept before the scratchpad fast path (because scratchpad addresses `0x70000000..0x70003FFF` mask to `0x10000000..0x10003FFF >= 0x10000000` and therefore flush `g_acctPending`), required 16-byte alignment masking (`vaddr &= ~15u`) precedes `sprFastAddr<__m128i>`, and all non-scratchpad probe/trace/try-catch logic is moved into a `__declspec(noinline)` `Slow` helper per size.

## Item 5: `executeVU0Microprogram`
- Lines changed: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` L6013-6575 (`s_vu0Prog`, `Vu0MicroProbeState`, `vu0MicroProbePre`, `vu0MicroProbePost`, `vu0ProgTracePost`, `PS2Runtime::executeVU0Microprogram`).
- Why behaviour is unchanged: all `probeOn` and `s_vu0Prog` hashing, snapshots, `inVf` copies, and diagnostics are moved into `__declspec(noinline)` cold functions with uninitialized `Vu0MicroProbeState` when probes are off, while `s_exGlobalRdram` update and the VU0 engine selection and execution remain identical.

STATUS: DONE
