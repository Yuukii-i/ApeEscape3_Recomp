# Task SPAWN1c: spawn enemies through the game's own complete spawner. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Ground truth (recorded from a real level load, plus the game's code)
createEnemy 0x00180F28 only builds the object. The game then also starts it; without that the enemy calls a null function on its first update (crash at 0x004B2678).
The complete spawner is spawnEnemyRecord = 0x004C30E4: a0 is ignored (pass the record address), a1 = pointer to a 0x60-byte, 16-byte-aligned record. It returns nothing useful in v0.
Record layout (all seen in a real load):
  +0x00 char[32] instance name, unique ("enemy2"); +0x20 position 4 floats (x,y,z,1); +0x30 quaternion 4 floats (x,y,z,w); +0x40 scale 4 floats (1,1,1,0);
  +0x50 u32 0; +0x54 u32 parameter count = 2; +0x58 u32 0; +0x5C u32 pointer to the parameter array: 2 entries of char[32], entry 0 = class name ("zak_gnd_nrm"), entry 1 = all zeros.

## Change, only in PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp (no headers), marked // DEV-SPAWN1C
1. For enemies call 0x004C30E4 instead of 0x00180F28. Build the record and the parameter array in the stack area below sp: enlarge the frame to 0x180 bytes (16-byte aligned),
   leave the lowest 0x40 bytes free as today, put the record at sp+0x40 and the parameter array at sp+0xC0. Clear both completely first.
   a0 = a1 = sp+0x40. Keep the instance name "devenemy<k>", the position and the facing as they are. Monkeys keep their call and arguments unchanged.
2. The enemy log line: replace `obj=0x%08x` with `done`, since there is no object to return.
3. Change nothing else.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SPAWN1c`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SPAWN1c FINISHED ===` (or `=== TASK SPAWN1c BLOCKED ===`) on its own line.
