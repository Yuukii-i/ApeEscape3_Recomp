Task MEM3

Implemented Task MEM3 in `PS2Recomp/ps2xRuntime/src/lib/render/rd_memprobe.cpp` (all added/changed lines marked `// PROBE-MEM3`, no other code or header files modified):

- **A. Live bytes per call site (`>= PS2X_MEM_SITE_MIN`, default 65536):**
  - Added cached `probeSiteMinBytes()` reading `PS2X_MEM_SITE_MIN`, `SRWLOCK s_siteLock`, static `s_siteTable[4096]`, static `s_ptrTable[1 << 19]` with linear probing and `ptrTombstone()`, plus `s_siteDrop`, `s_siteTrackedBytes`, and `s_siteLiveCntAtomic`.
  - Added `onSiteAlloc(void *p, size_t sz) noexcept` and `onSiteFree(void *p) noexcept` with `t_inAllocHook` and `probeMemLogEnabled()` guards and zero heap allocations inside hooks.
  - Wired `onSiteAlloc(p, sz);` into `allocImpl` and `onSiteFree(p);` into all 12 `operator delete` / `operator delete[]` overloads.
  - Forward-declared and implemented `ps2xMemSiteDump()` to snapshot the top 12 sites by `liveBytes` under `s_siteLock`, release the lock before symbol resolution (`SymInitialize` / `SymFromAddr` / `SymGetLineFromAddr64`), and log `[mem] site:` and `[mem] sites:` lines.
- **B. Heap walk and big private block classification (`ps2xRdMemProbeLogVm`):**
  - Added `GetProcessHeaps` (up to 32 heaps) + `HeapLock` / `HeapWalk` / `HeapUnlock` before the `VirtualQuery` loop when `probeMemLogEnabled()` is true, accumulating `regionCommit`, `busy`, `blocks`, size buckets (`<4K`, `4K-64K`, `64K-1M`, `>=1M`), and storing up to 1024 `PROCESS_HEAP_REGION` `{base, end}` ranges in `s_heapRegions`.
  - Recorded up to 128 `>=16 MB` private allocations (`AllocationBase`, `size`, `Protect`) during the `VirtualQuery` walk, classified them into `inHeap` vs `notHeap`, logged `[mem] heap: ...`, and called `ps2xMemSiteDump()`.

Not built or executed (per task rules: file read/edit tools only, no shell commands).

STATUS: DONE
