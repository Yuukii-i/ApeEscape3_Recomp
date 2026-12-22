Task T174

Implemented the `PROBE-T174` pipe-overtake instrumentation across `.cpp` files only (no headers modified, no behaviour change):

1. `PS2Recomp/ps2xRuntime/src/lib/ps2_vif1_interpreter.cpp`:
   - Added `static std::atomic<bool> vpExecBusy{false}` and `static std::atomic<bool> vpBatchOpen{false}` inside the anonymous namespace, plus `extern std::atomic<size_t> g_t174PipeTid;` at global scope.
   - In `vpExecThreadFunc()`: stored `std::hash<std::thread::id>{}(std::this_thread::get_id())` into `g_t174PipeTid` at thread start; set `vpExecBusy` `true` right after `vpPopEvent(ev)` and `false` after the `switch`; set `vpBatchOpen` `true` on `VP_MSCAL` and `false` right after `::ps2xVu1FlushPath1()` / `ps2_gs_async_batch(false)` in `VP_MSCNT`, `VP_GIF2`, `VP_FLUSH`, and `default`.
   - Defined `bool ps2xVpPipeBusy()` at global scope after the anonymous namespace, returning `true` if `vpEventHead != vpEventTail`, `vpExecBusy`, or `vpBatchOpen`.

2. `PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp`:
   - Added `<thread>` and `<functional>` includes.
   - Declared `extern bool ps2xVpPipeBusy();` and defined `g_t174PipeTid`, `g_t174Overtake[4]`, and `g_t174Total[4]` before `PS2Memory::submitGifPacket`.
   - At entry to `PS2Memory::submitGifPacket` (after the null/size guard), for any calling thread whose `std::thread::id` hash differs from `g_t174PipeTid`, incremented `g_t174Total[pathIdx]` and, when `ps2xVpPipeBusy()` is true, incremented `g_t174Overtake[pathIdx]`.

3. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - The `cs_frames.csv` writer (`csLogFrame`, gated on `PS2X_CSLOG=1` via `csLogEnabled()`) lives in `rd_view.cpp` (alongside the T170–T172 columns), so the new columns were added there.
   - Declared `extern std::atomic<uint64_t> g_t174Overtake[4];` and `extern std::atomic<uint64_t> g_t174Total[4];` before `csLogFrame`.
   - Added `t174_ovt_p0..p3` and `t174_tot_p0..p3` to the `logs/cs_frames.csv` header and per-frame row using `exchange(0u, std::memory_order_relaxed)` (and reset in the `!s_fp` branch).

Expected:
If the hypothesis holds, `t174_ovt_p*` will be `> 0` for the non-pipe-thread path (e.g. PATH3 / screen copy path) on frames with cutscene flicker and `~0` otherwise.

STATUS: DONE
