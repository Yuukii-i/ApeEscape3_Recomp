Task T179

Implemented the `PROBE-T179` GIF packet ordering probe in `PS2Recomp/ps2xRuntime/src/lib/gs/ps2_gif_arbiter.cpp` (no header changes, no build/run/commit).

Changes made (all gated on `t179On()` reading `PS2X_CSLOG=1` once, and marked `// PROBE-T179`):
1. Added `<chrono>`, `<functional>`, `<unordered_map>`, and `extern uint32_t ps2xRdGetCsvFrame();`.
2. Added file-static `t179On()`, `t179Tid()`, `T179Meta`, `s_t179Seq`, `s_t179M`, `s_t179Map`, `g_t179SortSwaps`, `g_t179Unknown`, and thread-local `t_t179CoFirst`, `t_t179CoLast`, `t_t179CoPath`.
3. Added `t179MapInsert()` with a 200,000-entry cap (clears and logs once if exceeded).
4. Instrumented `GifArbiter::submit` (seq assignment + Route 1 coalesce tracking, Route 2 large Path1 insertion, Route 3 `m_queue` insertion) and `gsCoalesceSeal()` (inserting coalesced buffer metadata before moving).
5. Instrumented `GifArbiter::drain()` to increment `g_t179SortSwaps` (relaxed atomic) once per drain call when `std::stable_sort` reorders packets.
6. Added `t179OnWorkerPop()` and called it in both the single-pop and batch-pop loops of `gsAsyncWorker()`, erasing entries from `s_t179Map`, counting `g_t179Unknown` on misses, tracking `s_lastLast` and `s_prevMeta`, and logging inversions (`meta.first < s_lastLast`) to `logs/cs_gsorder.csv` (opened once with header, flushed every 32 rows).

STATUS: DONE
