Task MEM3b

Implemented tombstone-free linear-probing backward-shift deletion in `PS2Recomp/ps2xRuntime/src/lib/render/rd_memprobe.cpp` (marked `// PROBE-MEM3b`):

1. Removed `ptrTombstone()` and all tombstone references.
2. Updated `onSiteAlloc`: removed `firstTomb` and `tomb` handling, probed until `cur == nullptr` or `cur == p`, and capped new insertions when `s_siteLiveCntAtomic` reaches `(kPtrTableCap * 3u) / 4u` (falling through to `++s_siteDrop`).
3. Updated `onSiteFree`: replaced tombstone marking with backward-shift deletion from `hole = idx`, shifting any occupied slot `j` whose home `hashPtr(s_ptrTable[j].ptr)` is cyclically outside `(hole, j]` into `hole` until an empty slot is reached, then clearing the final `hole` to `PtrSlot{nullptr, 0u, 0u}` while preserving site/tracked-byte accounting and `s_siteLiveCntAtomic.fetch_sub`.

Note: Not built or executed per task rules (file read/edit tools only).

STATUS: DONE
