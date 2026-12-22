# Task CLEAN1: remove the test code from the uncommitted cutscene/boss/film work

Repo: C:\ApeEscape3_Recomp\PS2Recomp (submodule, branch develop). About 8300 uncommitted added lines (`git diff`), most of them probes. Goal: the
diff that remains contains only working fixes, readable enough for a pull request. The game must behave EXACTLY as it does now with no PS2X_* test
switch set. A full backup is in C:\ApeEscape3_Recomp\backups\pre_cleanup_1218_1423: read-only for you.

## Rules
- DO NOT build, run the game, commit, stash, checkout, reset or reformat. Only change lines that are part of the uncommitted diff; code in HEAD stays
  as it is, except where you restore a HEAD line that a probe had changed.
- Do not touch any .h file (a header edit rebuilds for hours). `rd_gfx.h` keeps its one uncommitted change (DepthFunc::Less).
- NEVER delete by label alone. Tags lie: some `PROBE-` lines carry real behaviour. Before removing a block decide: does it change drawing, state, order,
  timing or memory with default settings? If yes it is a fix: keep it and change the tag to FIX-. If you cannot tell, keep it and list it.
- Do not touch tools/, docs/ (except your report) or the parent repo.

## Keep (behaviour)
- T144/T146 skipping the game's own depth-of-field draws, including the untextured destination-alpha masks (tagged PROBE-T146, but they fix a black screen).
- T180 (VU1 self-check serial fix). T183. T191/T193/T194/T196/T196b/T198/T198b/T223: hybrid focus blur, and everything it uses.
- T199e/T200*/T201*: letterbox bars in their final form (guest bytes 0x74B226 && 0x6493C0), plus PS2X_RD_BARS and PS2X_BARS_ROWS.
- T203 idle fix, T210 tail fade, T216 trim direction, T217/T217b cut-in stretch, T220, T221, T222/T222b/T224 with their settings.
- Off switches of the kept fixes stay. PS2X_DOF_DEBUG and PS2X_DOF_ZLOG stay (needed for an open focus bug), but tidy.

## Remove
- Every probe, counter, CSV/PNG/log writer, key toggle and buffer of T145-T221 whose only purpose was measuring, with its PS2X_* switch, e.g.
  CSLOG, CS_FRAMES, ORACLE, COMPARE, T165_SKIP, T167, T173_DRAIN, T182_LOG, T185, T188, T192, CUTIN_*, BIG2D, LATCH_LOG, LSEL_LOG, FATES, BATCHLOG, DUMP2D, FILMLOG,
  RD_ZQ, RD_TEXSTRICT, RD_2DUNIQTEX, RD_SPLIT, VK_FRAMES, DOFLOG, BARS_LOG. With a switch gone, keep the code path that is the default today.
- T215 (TAILSKIP) and T218 (FILMFIX): they turned out unnecessary. Restore the HEAD behaviour there, but check first that T210, T216, T217 and T220 do not depend on them.
  If they do, keep the needed part and report it.
- T154 (strict merge, MERGE_LOOSE): it did not help, so restore HEAD behaviour, unless FIX-T180 or later code relies on it (then keep it and say so).
- Leftovers of refuted attempts: the native copy-chain blur (T181-T190) where the hybrid blur does not use it, T175, T157.
- Uniform members left unused in the dof_* shaders (T191 masks/comps), only if the C++ struct and all dof shaders stay in step.
- shaders/water_bay.frag: nothing refers to it. Do not delete it; leave it untracked and mention it.

## Method
Work file by file: gs_frontend.cpp, ps2_gif_arbiter.cpp, ps2_vif1_interpreter.cpp, ps2_memory.cpp, EeScheduler.cpp, ps2_sdl_platform.cpp, ps2_vu1_core.cpp,
vu1_func.inc, rd_texture.cpp, rd_gfx_vk.cpp, rd_dof_vk.inc, shaders, rd_view.cpp last. Make a probe's users and its declarations disappear together, across
files (grep every removed global, extern, env name and function). After each file compare `git diff` for it with the Keep list. Comments that remain: short, say why,
no task diary. One tag per block is enough.
At the end: grep that no removed name is still referenced, that braces and #if blocks balance, and that every kept switch is still read.

## Report
docs/tasks/REPORT_CLEAN1.md (max 80 lines): per file lines before/after, every kept PROBE-tagged behaviour and why, every place where default behaviour could have
changed, anything you could not decide. First line `Task CLEAN1`, last line `STATUS: DONE` or `STATUS: BLOCKED - <why>`.
