# Task MEM1: stop memory growth during story movies (implement this now)

Use only file tools. Never run a terminal command. DO NOT run the game, DO NOT build, DO NOT commit.
Edit only these two .cpp files, no headers:
- PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp
- PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp

## Ground truth
- [log] While a story movie plays, process memory grows ~31 MB/s (2.5 -> 5.3 GB in ~95 s) and falls after it.
- Each movie frame is a new 512x512 RGBA copy in `g_contentMap` (rd_texture.cpp ~2600). The only eviction is in
  `ps2xRdTexTickFrame()` (~1687), called once, from `ps2xRdDraw` (rd_view.cpp ~5053), after its early returns
  (~3570 and ~5040). [log] The `[rdtex]` line it prints stops for the whole movie, so it does not run then.
- PCSX2 cannot answer this: it is our own cache.

## Change
1. rd_view.cpp: make `ps2xRdTexTickFrame()` run exactly once per `ps2xRdDraw` call, also when the function leaves
   through an early return. Do not call it twice in one draw. It must run on the same thread as today, after
   `rdgfx::flushBatch()` as today, and must not free a texture the same draw still uses.
2. rd_texture.cpp, eviction inside `ps2xRdTexTickFrame`: an entry is a candidate only when unused for 600 frames,
   so about 10 s of movie (300 MB) can still pile up. When the total is over the budget AND over 1.25x the budget
   after the normal pass, also evict entries unused for at least 120 frames, oldest first, down to the budget.
   Keep the existing bookkeeping (erased ids, epoch, GL texture free) for these entries too.
3. If `ps2xRdDraw` itself is NOT called while a movie is presented (check its callers in
   PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp: lines ~9637, ~9998, ~10214), do not guess: say so in the report
   with file:line, and still do 1 and 2.

Mark changed lines `// FIX-MEM1`. No new log lines, no new environment switches.

## Acceptance (Claude does this)
Memory during new_scene03 stays within ~400 MB of its value before the movie; no missing or flickering textures
after the movie and after a level change.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task MEM1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK MEM1 FINISHED ===` (or `=== TASK MEM1 BLOCKED ===`) on its
own line.
