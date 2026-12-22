Task MEM1b

Implemented classic-branch content cache eviction in:
- PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp
  - Added `uint64_t noteSeq = 0;` to `RdContentEntry` and `uint64_t g_contentNoteSeq = 0ull;` guarded by `g_contentMutex`.
  - Updated `noteSeq = ++g_contentNoteSeq` when inserting or refreshing `lastFrame` on the GS side (`noteGsCidUse` and full decode path in `ps2xRdNoteTexture`).
  - Added `void ps2xRdTexTickClassicFrame()` (main thread only): on every 16th call, if `g_contentBudgetBytes != 0` and total `rgba.capacity()` bytes in `g_contentMap` exceed `1.25x` (`g_contentBudgetBytes + g_contentBudgetBytes / 4ull`), collects entries absent from `g_glByContentId`, sorts by `noteSeq` ascending, protects the 64 highest-`noteSeq` entries, and erases lowest-`noteSeq` entries until total is at or under `g_contentBudgetBytes`. Uses the existing `g_erasedContentIds` / `g_erasedContentOverflow`, `g_contentErasedTotal`, `g_contentEraseEpoch`, `g_regionCidCache`, and `g_replaceFailed` bookkeeping without freeing any GPU texture, modifying `g_texFrame`, or logging.
- PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp
  - Declared `extern void ps2xRdTexTickClassicFrame();` next to `extern bool ps2xRdDraw(...)`.
  - Called `ps2xRdTexTickClassicFrame();` at the start of the `else // RDG3` classic branch in the SDL present path.

Not built or run (file-tools-only constraint).

STATUS: DONE
