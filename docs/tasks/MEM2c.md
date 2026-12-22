# Task MEM2c - move rdForgetTexParams out of the anonymous namespace (link fix)

Implement this now. Use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). DO NOT build, DO NOT run the game, DO NOT commit.

## Problem (ground truth from the linker)
`error LNK2001: unresolved external symbol "void __cdecl rdForgetTexParams(unsigned int)"` referenced from rd_texture.cpp.
Cause: in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` the function added by task MEM2b (lines 1569-1572,
marked `// FIX-MEM2b`) sits inside the anonymous `namespace {` that opens at line 839 and closes at line 1852
(`} // namespace`). Functions in an anonymous namespace are internal, so rd_texture.cpp cannot link to it.

## Change (rd_view.cpp only)
1. Delete the 4 lines 1569-1572 (`void rdForgetTexParams(...) // FIX-MEM2b` through `} // FIX-MEM2b`).
2. Insert the same function right AFTER the line `} // namespace` at line 1852 (before the blank line and
   `static std::atomic<int8_t> s_rdViewOnCache{-1}; // PERF-PF1`), outside any namespace:
```
void rdForgetTexParams(unsigned int texId) // FIX-MEM2b
{ // FIX-MEM2b
    g_rdc.invalidateTex(texId); // FIX-MEM2b
} // FIX-MEM2b
```
`g_rdc` is declared inside the anonymous namespace in the same file, so it stays visible here (same translation unit).
Do not touch rd_texture.cpp (its `extern void rdForgetTexParams(unsigned int texId);` at line 30 is correct). No header changes.

## Acceptance
- `rdForgetTexParams` appears exactly once in rd_view.cpp, after line `} // namespace` (the one that closes the namespace opened at 839) and not inside any namespace.
- No other lines changed.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MEM2c`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MEM2c FINISHED ===` (or `=== TASK MEM2c BLOCKED ===`) on its own line.
