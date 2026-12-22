Task SPAWN1

Implemented dev console commands `spawn monkey [name] [distance]`, `spawn enemy [type] [distance]`, and `count` in `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (marked `// DEV-SPAWN1`), with no header changes and no terminal commands executed.

Summary of changes in `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp`:
- Added `PendingSpawn` queue (`std::deque<PendingSpawn>` guarded by `s_spawnMutex` and `s_spawnPending`) and `s_countPending` atomic flag.
- Added `scanLiveMonkeys` scanning 16-byte-aligned guest RAM for vtable `0x006B1498` with printable `"ape_"` names at `+0x10`, plus `count` command logging `[spawn] live monkeys=<n> names=<...>`.
- Added per-stage monkey type caching (`s_stageMonkeyNames`, `s_stageMonkeyNextIdx`, `readCurrentStageName`, `resolveAutoMonkeyName`) so `spawn monkey` without a name (or `-`) cycles through known stage monkey types even after they are caught, logging `[spawn] no monkey type known here, give a name` if none are known.
- Added `spawn enemy` defaulting to `"zak_gnd_nrm"` and default distance `40.0` for both commands, placing the `k`-th spawn at `k * 60` degrees around `kPlayerPosAddr1` with `y = player y + 5` facing the player, rejecting non-finite player positions.
- Added `SavedGuestRegs` (`saveGuestRegs` / `restoreGuestRegs`) to preserve GPRs, HI/LO/HI1/LO1/SA, FPU, VU0, and delay-slot state across `PS2_DCALL` to `createMonkey` (`0x00315A0C`) / `createEnemy` (`0x00180F28`) on a 16-byte-aligned `0x100`-byte stack frame below `sp`, with `SpawnState::CallingSpawn` resume handling and re-entrancy guards, restoring guest registers and calling `s_origAreaUpdate` with `ctx->pc = kAreaUpdateAddr` afterward.

Not built or run (per task rules).

STATUS: DONE
