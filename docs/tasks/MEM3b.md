# Task MEM3b - pointer table: delete without tombstones (backward-shift)

Implement this now. FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY `PS2Recomp/ps2xRuntime/src/lib/render/rd_memprobe.cpp`. NO header changes. DO NOT build, DO NOT run the game, no git. Mark changed lines `// PROBE-MEM3b`.

## Problem
Task MEM3 added a linear-probing pointer table (`s_ptrTable`, `kPtrTableCap`/`kPtrTableMask`, `hashPtr`, `ptrTombstone()`). `onSiteFree` (lines 551-579) marks freed slots with a tombstone that is never cleared. `onSiteFree` runs on EVERY operator delete in the program, and a delete of an untracked pointer (most of them) probes until it finds an empty slot. As tombstones pile up during a long run, every delete in the game probes longer and longer under `s_siteLock`, and the game slows down while it is being measured.

## Change
1. `onSiteFree` (551-579): when the slot holding `p` is found, remove it with standard linear-probing backward-shift deletion instead of a tombstone:
   - Let the freed slot be the hole.
   - Walk j = hole+1, hole+2, ... (masked) until an empty slot (`ptr == nullptr`).
   - For each occupied j, compute its home `h = hashPtr(s_ptrTable[j].ptr)`. If h is cyclically outside (hole, j], move slot j into the hole, and j becomes the new hole.
   - At the end, set the hole to `PtrSlot{nullptr, 0, 0}`.
   - Keep the site/tracked-byte accounting and the `s_siteLiveCntAtomic.fetch_sub` exactly as now.
2. `onSiteAlloc` (497-521): remove all tombstone handling (`firstTomb`, `tomb`). Probe from `hashPtr(p)` until either the slot equals p (re-use it, existing logic) or an empty slot (insert there). Also stop with `++s_siteDrop` when the live count reaches 3/4 of `kPtrTableCap`, so the table never fills.
3. Delete `ptrTombstone()` and any other use of it, so nothing refers to tombstones any more.

## Acceptance
- No tombstone value is left anywhere in the file.
- A delete of an untracked pointer stops at the first empty slot.
- Only rd_memprobe.cpp is changed.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MEM3b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MEM3b FINISHED ===` (or `=== TASK MEM3b BLOCKED ===`) on its own line.
