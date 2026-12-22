# Task IOP1: run the IOP (sound CPU) on its own thread (implement this now)

FIRST RULE: edit ONLY PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp and PS2Recomp/ps2xRuntime/src/lib/Kernel/Syscalls/RPC.cpp. NO header (.h) changes (state lives in file-scope statics; there is one PS2Runtime). DO NOT build, DO NOT run the game, DO NOT drive PCSX2, no git. Use ONLY file read and file edit tools: NEVER run any terminal/shell command (it is auto-denied and stops you). You have no search tool: use the line numbers given. Mark changed lines `// PERF-IOP1`.

## Why
The IOP is advanced on the game thread: PS2Runtime::advanceIopEeCycles (ps2_runtime.cpp:2550) runs it for EE cycles/8 at every accounting step, and RPCs (handleIopRpc :2537, called from RPC.cpp:1904) run IOP code synchronously. Together 0.75 ms per frame of the game thread (0.64 ms is the sound RPC sid 0x11223344). Later goal (NOT default now): the IOP runs on its own real-time clock so music does not slow when the game drops fps; design for it.

## A. IOP worker (ps2_runtime.cpp)
1. File-scope `struct IopWorker` near line 2509: `std::thread th; std::recursive_mutex mtx; std::condition_variable_any cv; std::atomic<uint64_t> credit{0}; std::atomic<bool> stop{false}; bool started=false;` plus `enum class IopClock {Ee, RealTime}`.
2. Switches read once: `PS2X_IOP_THREAD` (default ON; "0" = old behaviour exactly), `PS2X_IOP_CLOCK` ("realtime" = RealTime, else Ee).
3. Every IOP facade wrapper at lines 2509-2593 (loadIopModule, loadIopModuleBuffer, stopIopModule, selectIopRpcAbi, canBindIopRpc, handleIopRpc, notifyIopSifTransfer, resetIop, iopDebugSnapshot, allocate/free/read/write/zero/isIopMemoryRange) takes `std::lock_guard<std::recursive_mutex>` on the worker mutex when the thread mode is on (lock BEFORE m_iopHost->enterCall). Before calling into the subsystem, handleIopRpc and notifyIopSifTransfer first run any pending credit synchronously (exchange credit to 0, runEeCycles(c)) so the IOP is never behind an RPC/SIF event (same order as today).
4. advanceIopEeCycles: thread mode -> `credit += eeCycles` (relaxed), start the thread lazily on first call, `cv.notify_one()` only when credit crossed 16384. Old mode unchanged.
5. Thread loop: wait on cv with 1 ms timeout; Ee clock: `c = credit.exchange(0)`; RealTime clock: c = elapsed steady_clock since last loop * 294912000 / 1e9 EE cycles (ignore EE credit, but still reset it to 0). Run `m_iopSubsystem->runEeCycles` in chunks of at most 16384 EE cycles, taking and releasing the mutex per chunk (so the EE thread is never blocked long). Name the thread "IOP" (SetThreadDescription) and give it normal priority.
6. Stop and join the thread in PS2Runtime's destructor area (line ~2490-2507) and before resetIop / reset at line 3310 (restart lazily after).
7. Thread safety: read PS2Recomp/ps2xRuntime/src/lib/ps2_iop_host.h (host adapter, recursive m_callMutex) and its .cpp. List in the report every host callback reachable from runEeCycles without an enterCall (sendSifCommand, audioCommand, writeGuest, log, ...) and whether it is safe from another thread; if one touches EE scheduler state without a lock, route it through an existing thread-safe path or make it take the worker mutex. If unsure, say so in the report.

## B. Asynchronous NOWAIT sound RPC (RPC.cpp around 1883-1961)
1. Count RPC modes for sid 0x11223344 (static atomics nowait / wait) and print once every 10 s with ps2xSafeLog: `[iop1] sg2 rpc nowait=N wait=M async=K`.
2. Only when thread mode is on, sid == 0x11223344, `(mode & kSifRpcModeNowait)` and `endFunction == 0`: do not run the RPC inline. Mark the client busy (g_rpc_clients[clientPtr].busy = true under g_rpc_mutex, see SifCheckStatRpc :2309), queue the RpcRequest (copy) to the worker, and return to the guest exactly as the inline path would for a NOWAIT call (same return value, no guest function dispatch). The worker runs handleRpc (under its mutex, with m_iopHost->enterCall(nullptr, rdram)), then on completion clears busy and, if result.signalNowaitCompletion or signalCompletion, signals the completion semaphore through a thread-safe path: post it to the EE side (look at how FIX-T3 delivers delayed replies: s_cid1PendingReplies / s_cid1LatMutex near line 2150; reuse that queue with dueVbl = current) instead of calling signalRpcCompletionSema from the worker.
3. If result.guestFunction != 0 or the server would be dispatched (lines 1963-1978), the async path is NOT allowed: decide this before queuing from the server pointer (server->func != 0 means not allowed) and fall back to the inline path.
4. Env `PS2X_IOP_ASYNC_RPC=0` disables part B only.

## Report
Write docs/REPORT.md: exact changed lines, the callback safety list (A7), and open risks.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task IOP1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK IOP1 FINISHED ===` (or `=== TASK IOP1 BLOCKED ===`) on its own line.
