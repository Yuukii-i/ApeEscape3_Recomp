Task SPAWN1c

Updated `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (marked `// DEV-SPAWN1C`):
- Replaced `kCreateEnemyFn` (`0x00180F28u`) with `kSpawnEnemyRecordFn` (`0x004C30E4u`).
- Enlarged the spawn stack frame in `devConsoleAreaUpdateWrapper` (`start_pending_spawn`) to `0x180u` bytes (16-byte aligned), leaving the lowest `0x40` bytes free.
- For enemies, cleared the `0x60`-byte record at `sp + 0x40u` and the `0x40`-byte parameter array (2 x `char[32]`) at `sp + 0xC0u`, populated the record (`+0x00` `"devenemy<k>"`, `+0x20` `(sx, sy, sz, 1.0f)`, `+0x30` `(0.0f, qy, 0.0f, qw)`, `+0x40` `(1.0f, 1.0f, 1.0f, 0.0f)`, `+0x50` `0`, `+0x54` `2`, `+0x58` `0`, `+0x5C` `sp + 0xC0u`) and parameter entry 0 (`s_activeSpawnName`), and set `a0 = a1 = sp + 0x40u`.
- Kept monkey spawning call and arguments unchanged.
- Updated the enemy spawn log line in `resume_after_spawn` to print `done` instead of `obj=0x%08x`.
- Did not build or run the game (per instructions).

STATUS: DONE
