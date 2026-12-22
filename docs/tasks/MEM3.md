# Task MEM3 - memory probe: heap vs direct OS memory, and live heap bytes per call site

Implement this now. FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY `PS2Recomp/ps2xRuntime/src/lib/render/rd_memprobe.cpp`. NO header changes. DO NOT build, DO NOT run the game, no git. Mark every added/changed line `// PROBE-MEM3`. Everything is active only when `probeMemLogEnabled()` (PS2X_MEM_LOG=1) is true.

## Ground truth (log play_1220_2305)
`[mem] proc: priv=3023MB`; `[mem] vm: priv=2842MB ... priv>=16MB: cnt=42 sum=1480MB`; only ONE `[mem] big` line (the 16 MB operator-new hook), so the 42 big blocks are NOT operator new. Vulkan totals 971 MB, texture cache 270 MB. About 1.7 GB is unexplained.

## File map (rd_memprobe.cpp, 297 lines)
- 46-132 `ps2xRdMemProbeLogVm()` (above the anonymous namespace; runs every 30 s; VirtualQuery walk; logs at 123-129).
- 136-274 anonymous namespace: `probeMemLogEnabled()` 150, `onBigAlloc` 173-233 (shows how to use CaptureStackBackTrace/SymFromAddr/SymGetLineFromAddr64, `s_symInit`, `t_inAllocHook`), `onBigFree` 235-251, `allocImpl` 253-273.
- 276-296 global operator new/delete overloads; all deletes call `onBigFree(p)` first.

## A. Live bytes per call site (operator new >= PS2X_MEM_SITE_MIN bytes, default 65536)
1. In the anonymous namespace add: a cached env read of PS2X_MEM_SITE_MIN (like probeMemLogEnabled); an SRWLOCK `s_siteLock`; a site table of 4096 slots `{uint64_t hash; void* frames[4]; uint64_t liveBytes; uint32_t liveCnt; uint32_t allocs;}`; a pointer table of 1<<19 slots `{void* ptr; size_t size; uint32_t site;}` with linear probing and a tombstone marker; counters `s_siteDrop` (tables full), `s_siteTrackedBytes`. Static arrays only. NO heap allocation inside the hooks.
2. New `void onSiteAlloc(void* p, size_t sz) noexcept`: return if `!p`, `sz < min`, `t_inAllocHook` or the log is off. Set `t_inAllocHook=true`, `CaptureStackBackTrace(2, 4, frames, nullptr)`, hash the 4 frames, find/insert the site, insert p into the pointer table, update the counters under `s_siteLock`, and reset `t_inAllocHook=false`.
3. New `void onSiteFree(void* p) noexcept`: if p is null or nothing is tracked, return. Otherwise, under the lock, find p in the pointer table, subtract from its site, and tombstone it.
4. In `allocImpl` (line 262) call `onSiteAlloc(p, sz);` next to `onBigAlloc(p, sz);`. In every operator delete (285-296) call `onSiteFree(p);` next to `onBigFree(p);`.
5. Add `void ps2xMemSiteDump()` after the namespace (before `#endif` at 297), and forward-declare it near line 30. In it:
   - Set `t_inAllocHook=true`.
   - Copy the 12 sites with the most liveBytes out under the lock.
   - Release the lock, then resolve symbols (SymInitialize once, as in onBigAlloc).
   - Log one line per site: `[mem] site: live=%.1fMB cnt=%u allocs=%u stack=fn(file:line) <- ...` (4 frames).
   - Log one total line: `[mem] sites: tracked=%.1fMB min=%zu drop=%llu`.
   - Reset `t_inAllocHook=false`.

## B. Heap walk + classify the big private blocks (inside ps2xRdMemProbeLogVm, in the 30 s branch, BEFORE the VirtualQuery loop)
1. Get up to 32 handles with `GetProcessHeaps`, and walk each one:
   - `HeapLock`, then `HeapWalk` with a `PROCESS_HEAP_ENTRY`, then `HeapUnlock`.
   - For `PROCESS_HEAP_REGION` entries: add `Region.dwCommittedSize` to regionCommit, and store {base=lpData, end=Region.lpLastBlock} in a static array of 1024.
   - For `PROCESS_HEAP_ENTRY_BUSY` entries: add cbData to busy, count blocks, and add the bytes to the size buckets <4K, 4K-64K, 64K-1M, >=1M.
   - Do not allocate while a heap is locked.
2. In the VirtualQuery walk, record the AllocationBase and Protect of each >=16 MB private allocation (static array of 128, next to bigSizes). Then split them into inHeap (the base lies inside a stored heap region) and notHeap.
3. Log after line 129: `[mem] heap: heaps=%u regionCommit=%.1fMB busy=%.1fMB blocks=%llu b4K=%.1f b64K=%.1f b1M=%.1f bBig=%.1f | big16 inHeap=%u/%.1fMB notHeap=%u/%.1fMB notHeapTop=[MB@prot,...]` (top 8 notHeap by size, protect as hex).
4. Then call `ps2xMemSiteDump();`.

## Acceptance
- With PS2X_MEM_LOG=1, the 30 s log has the `[mem] heap:`, `[mem] site:` (up to 12) and `[mem] sites:` lines. With the log off, the hooks return at once.
- No recursion: nothing inside the hooks or the walk allocates while tracked or while a heap is locked.
- Only rd_memprobe.cpp is changed.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MEM3`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MEM3 FINISHED ===` (or `=== TASK MEM3 BLOCKED ===`) on its own line.
