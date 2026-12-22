# Task SPAWN1b: correct the arguments of `spawn enemy`. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Ground truth (recorded from a real level load)
createEnemy 0x00180F28: a0 = pointer to a 32-byte INSTANCE name, unique per enemy (the game uses "enemy2", "enemy9"); a1 = pointer to the 32-byte CLASS name ("zak_gnd_nrm");
a2 = pointer to 32 zero bytes; a3 = position; t0 = quaternion; t1 = scale (1,1,1,1). The last three are already right.
Today the class goes into a0 and a1 is empty, so the game builds a wrong object and later calls a null function.

## Change, only in PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp (no headers), marked // DEV-SPAWN1B
1. For enemies: write the instance name "devenemy<k>" (k = the spawn sequence number) into the buffer at sp+0x40 and the class name into the buffer at sp+0x60.
   a0 = sp+0x40, a1 = sp+0x60, a2 = sp+0x80 (zeros). Monkeys stay exactly as they are.
2. Keep logging the class name in the `[spawn] enemy` line and add ` inst=<instance name>`.
3. Change nothing else.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SPAWN1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SPAWN1b FINISHED ===` (or `=== TASK SPAWN1b BLOCKED ===`) on its own line.
