# Task MEM1b: movie frames use the classic branch, so evict there too (implement this now)

Use only file tools. Never run a terminal command. DO NOT run the game, DO NOT build, DO NOT commit.
Edit only these two .cpp files, no headers:
- PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp
- PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp
Keep everything from Task MEM1 (marked FIX-MEM1) as it is.

## Ground truth
- [log] During the story movie every presented frame is classic (classicFrames climbs ~30/s, rdFrames stands still),
  so `ps2xRdDraw` is never called and MEM1 alone does not help. PCSX2 cannot answer this: it is our own cache.
- The movie frames are RGBA copies in `g_contentMap` (rd_texture.cpp) that never got a GPU texture, so they have
  no entry in `g_glByContentId`.
- `rdgfx_vk::freeTexture` destroys the image at once when no frame is active, which is unsafe here.

## Change
1. rd_texture.cpp: add `uint64_t noteSeq = 0` to `RdContentEntry` and a counter guarded by `g_contentMutex`. Set
   noteSeq to ++counter wherever the GS side inserts a content entry or refreshes its lastFrame in the full decode
   path (~2600-2640).
2. rd_texture.cpp: add `void ps2xRdTexTickClassicFrame()`. Main thread only. On every 16th call, if the budget is
   not 0 and the total rgba bytes in `g_contentMap` exceed 1.25x the budget: erase entries that have NO entry in
   `g_glByContentId`, lowest noteSeq first, until the total is at or under the budget. Never erase the 64 entries
   with the highest noteSeq. Use the same bookkeeping as the existing eviction (g_erasedContentIds with its
   overflow rule, g_contentErasedTotal, g_contentEraseEpoch, then g_regionCidCache and g_replaceFailed outside the
   lock). It must NOT free any GPU texture, must NOT change `g_texFrame`, and must NOT print anything.
3. ps2_runtime.cpp: in the SDL present path, at the start of the `else // RDG3` classic branch (~10305), call it
   once per presented frame. Declare it `extern` next to `extern bool ps2xRdDraw` (line ~21), under the same
   preprocessor conditions as that branch needs.

Mark changed lines `// FIX-MEM1b`. No new environment switches.

## Acceptance (Claude does this)
Memory during new_scene03 stays within ~400 MB of its value before the movie; movie picture correct; no missing
textures after the movie.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task MEM1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK MEM1b FINISHED ===` (or `=== TASK MEM1b BLOCKED ===`) on
its own line.
