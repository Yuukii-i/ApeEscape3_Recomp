# Task LEAN3 - let the game run the tested fast functions. Implement this now.
Edit ONLY PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp and one call line in PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp. Mark `// DEV-LEAN3`. No headers, no CMake.

## Facts
- lean_ab.cpp includes logs/lean/lean_ab_funcs.inc (generated locally), which defines `kLeanAb[] = {pc, copy, lean}`. The A/B run proved that `lean` gives results identical to the table function.
- Calls go through g_ps2RecompiledFunctionTable (ps2_dcall.h). A function can own several slots: its start and resume addresses inside it all point to the same function pointer. `lean` has the same
  `switch (ctx->pc)` resume cases as the original, so it can serve all of them.
- Functions rewritten by hand (ee_gfx_decomp.cpp) and dev hooks are installed with replaceFunction; they must not be overwritten.

## Change
1. `void ps2xLeanInstall(PS2Runtime &rt)`: does nothing unless env PS2X_LEAN is set and not "0". PS2X_LEAN=1 installs every entry of kLeanAb; PS2X_LEAN=<hex,hex,...> only those pcs (no 0x prefix needed).
   For each entry: orig = rt.lookupFunction(pc). Skip and log if null. Then for every slot from pc up to pc+0x8000 (stay inside the table) whose pointer == orig, install `lean` with replaceFunction (or the same
   mechanism it uses). Stop scanning a function after 0x2000 bytes without a matching slot.
   If orig is a hand-rewritten function or a thunk, do not replace it. Find out by reading how they are registered, and compare against the generated function pointer if that is available; state in the report how
   you detect it.
2. Call it once at start-up on the main path, after all other replacements are installed and before guest code runs. Not in the PS2X_LEANAB or PS2X_FNREPLAY paths.
3. Log `[lean] installed N functions, M slots` and one line per skipped entry with the reason.
4. With PS2X_LEAN unset, behaviour must be exactly as before.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task LEAN3`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK LEAN3 FINISHED ===` (or `=== TASK LEAN3 BLOCKED ===`) on its own line.