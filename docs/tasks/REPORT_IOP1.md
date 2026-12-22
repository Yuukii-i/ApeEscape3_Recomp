Task IOP1

## Changed Files and Exact Lines
Only the two permitted `.cpp` files were modified (all changed/added lines marked `// PERF-IOP1`; no `.h` files modified; no build/run commands executed):

1. `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`
   - Line 2463: Added `stopIopWorker();` in `PS2Runtime::~PS2Runtime()` before `m_iopSubsystem.reset()` and `m_iopHost.reset()`.
   - Lines 2510-2757: Added `enum class IopClock`, `isIopThreadEnabled()` (`PS2X_IOP_THREAD`, default ON, `"0"` disables), `getIopClockMode()` (`PS2X_IOP_CLOCK`, `"realtime"` vs `Ee`), `struct IopWorker` (`s_iopWorker`), `startIopWorker()` (names thread `"IOP"` via `ThreadNaming::SetCurrentThreadName`, `wait_for` 1 ms, `Ee` credit vs `RealTime` `steady_clock` * 294912000 / 1e9, 16384-cycle chunks under `s_iopWorker.mtx`), and `stopIopWorker()`. Updated all IOP facade wrappers (`loadIopModule`, `loadIopModuleBuffer`, `stopIopModule`, `selectIopRpcAbi`, `canBindIopRpc`, `handleIopRpc`, `notifyIopSifTransfer`, `advanceIopEeCycles`, `resetIop`, `iopDebugSnapshot`, `allocateIopMemory`, `freeIopMemory`, `readIopMemory`, `writeIopMemory`, `zeroIopMemory`, `isIopMemoryRange`) to lock `s_iopWorker.mtx` (before `m_iopHost->enterCall`) when thread mode is enabled, and drained pending `credit` synchronously in `handleIopRpc` and `notifyIopSifTransfer`.
   - Line 3474: Added `stopIopWorker();` before `m_iopSubsystem->reset()` in `PS2Runtime::loadELF()`.

2. `PS2Recomp/ps2xRuntime/src/lib/Kernel/Syscalls/RPC.cpp`
   - Line 55: Added `#include <condition_variable>`.
   - Line 346: Added `uint32_t completionSema = 0;` to `PendingCid1Reply`.
   - Lines 501-508: Updated `deliverCid1Batch` to signal `item.completionSema` on the EE side when non-zero.
   - Lines 1911-2055: Added `PS2X_IOP_THREAD` / `PS2X_IOP_ASYNC_RPC` checks, `s_sg2RpcNowaitCount` / `s_sg2RpcWaitCount` / `s_sg2RpcAsyncCount` atomics and 10 s `[iop1] sg2 rpc nowait=N wait=M async=K` logging, `AsyncSoundRpcWorker` queue/thread (runs `PS2IopTransport::handleRpc(runtime, rdram, nullptr, req)` under `s_iopWorker.mtx` + `enterCall`, clears `g_rpc_clients[clientPtr].busy = false` under `g_rpc_mutex`, and posts completion semaphore via `s_cid1PendingReplies` / `s_cid1LatMutex` with `dueVbl = s_cid1VblankCounter`), and early return for eligible `sid == 0x11223344` NOWAIT calls (`endFunction == 0`, `!server || server->func == 0`, not HLE-handled).

## Host Callback Thread-Safety List (A7)
Callbacks in `PS2IopHostAdapter` (`ps2_iop_host.h` / `ps2_iop_host.cpp`) reachable from `runEeCycles` on the IOP worker thread without `enterCall` (`m_activeRdram == nullptr`, `m_activeContext == nullptr`, `s_iopWorker.mtx` held):
- `readGuest`, `writeGuest`, `zeroGuest`: Fallback to `m_runtime.memory().getRDRAM()`. Safe at the RDRAM pointer level; concurrent writes to addresses simultaneously accessed by EE are unsynchronized if the guest shares buffers without RPC/SIF synchronization.
- `normalizeGuestAddress`: Pure address translation (`ps2ResolveGuestPointer`). Thread-safe.
- `readIopMemory`, `writeIopMemory`, `zeroIopMemory`, `normalizeIopAddress`: Forward to `PS2Runtime` IOP facade wrappers, which lock the recursive `s_iopWorker.mtx`. Thread-safe.
- `allocateIopHandle`: Calls `rpcAllocPacketAddr` / `rpcAllocServerAddr` using RDRAM. Unsure whether those helpers synchronize internally if called concurrently with EE RPCs.
- `allocateGuest`, `freeGuest`: Call `m_runtime.guestMalloc` / `m_runtime.guestFree`. Unsure whether the guest heap allocator is mutex-protected against concurrent EE allocations.
- `audioCommand`: Calls `m_runtime.audioBackend().onSoundCommand(...)`. Designed for audio backend consumption; concurrent calls from IOP thread vs EE thread depend on `audioBackend` internal locking (not inspected).
- `hostPath`, `translateGuestPath`: Read `PS2Runtime::getIoPaths()` and `m_runtime.vfs()`. Safe assuming paths are configured before IOP starts.
- `openHostFile`, `hostFileSize`, `readHostFile`, `closeHostFile`: Protected by `m_hostFileMutex`. Thread-safe.
- `memoryCard`: Calls `ps2_stubs::sceMc*` with a local `R5900Context`. Unsure whether `sceMc*` stubs and `getMemoryCardDebugSnapshot()` are thread-safe if EE also calls MemoryCard stubs.
- `hasGuestFunction`: Calls `m_runtime.hasFunction(address)`. Safe if function table is immutable after load.
- `invokeGuestFunction`: Stub returning `false`. Thread-safe.
- `sendSifCommand`: Calls `ps2_stubs::dispatchSifCommand(rdram, &m_runtime, ...)`. Potentially unsafe if a SIF command handler touches EE scheduler state without a lock (not inspected in `SIF.cpp`).
- `log`: Writes to `std::cerr`. Safe against data races in C++11+, though output may interleave with other threads.

## Open Risks
- Not compiled or executed (per task rules); syntax and build cleanliness are unverified.
- `AsyncSoundRpcWorker` in `RPC.cpp` runs until process exit (`~AsyncSoundRpcWorker` joins on static destruction). If `PS2Runtime` is destroyed before process exit while an async RPC is queued, `isStopRequested()` guards new dequeues, but an already-running `handleRpc` call could race with `PS2Runtime::~PS2Runtime()` if `~PS2Runtime()` does not wait for `RPC.cpp`'s worker.
- `sendSifCommand` called from `runEeCycles` on the IOP thread could touch EE scheduler state if `dispatchSifCommand` is not internally synchronized.
- Completion semaphore posting in `RPC.cpp` reuses `s_cid1PendingReplies` (delivered on `onCid1Vblank` / `flushAllCid1Pending`), so semaphore signaling is deferred until the next VBlank tick rather than immediate.

STATUS: DONE
