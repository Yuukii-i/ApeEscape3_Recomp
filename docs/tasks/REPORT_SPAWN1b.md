Task SPAWN1b

## Summary of Changes
- Modified `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (marked `// DEV-SPAWN1B`):
  - Added `s_activeEnemyInstName[32]` to hold the enemy instance name `"devenemy<k>"` formatted from the spawn sequence number `k`.
  - In `start_pending_spawn`: for enemies (`!req.isMonkey`), wrote `s_activeEnemyInstName` (`"devenemy<k>"`) to `sp+0x40` (`a0`), `s_activeSpawnName` (the class name) to `sp+0x60` (`a1`), and zeros to `sp+0x80` (`a2`). Monkey spawning remains unchanged.
  - In `resume_after_spawn`: kept the `[spawn] monkey` log format unchanged, and updated the `[spawn] enemy` log line to keep the class name and add ` inst=<instance name>`.

STATUS: DONE
