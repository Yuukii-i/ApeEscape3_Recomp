# Task SPAWN1: dev console commands to spawn one monkey or one enemy. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Goal
A load test: the user adds monkeys and enemies one at a time and we measure the cost of each. Spawning only. No counters, AI, save or difficulty changes.

## File
Only PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp. NO header changes. Mark changes // DEV-SPAWN1.

## Ground truth (from a live recording of a level load and the game's code; hardware-independent, no PCSX2 needed)
- createMonkey = 0x00315A0C. a0 = pointer to 32-byte zero-padded name (e.g. "ape_sea_01"); a1 = position, a full 128-bit register with 4 floats
  (x,y,z,1.0); a2 = rotation quaternion, 128-bit (x,y,z,w), facing is (0, sin(h/2), 0, cos(h/2)); a3 = int 0; t0 = t1 = t2 = 0 (r8, r9, r10). Returns the object in v0, 0 if refused.
- createEnemy = 0x00180F28. a0 = pointer to 32-byte zero-padded type (e.g. "zak_gnd_nrm"); a1 and a2 = pointers to two 32-byte buffers of zeros;
  a3 = position 128-bit (x,y,z,1.0); t0 (r8) = quaternion 128-bit; t1 (r9) = scale 128-bit (1,1,1,1).
- A live monkey object: 16-byte aligned, u32 vtable 0x006B1498 at +0x00, its name (char[32]) at +0x10, position (4 floats) at +0x30.
- Player position: 3 floats at kPlayerPosAddr1.

## Commands
1. `spawn monkey [name] [distance]`. Without a name (or with name `-`): collect the names of live monkey objects in guest RAM (scan as described; require a
   printable name starting with "ape_") and take the next one in turn on each use, so repeated spawns cycle through the types in this level.
   Remember the names per stage, so it still works after they are caught. If none is known, log `[spawn] no monkey type known here, give a name` and do nothing.
2. `spawn enemy [type] [distance]`. Default type "zak_gnd_nrm".
3. `count`: log `[spawn] live monkeys=<n> names=<...>` from the same scan.
Default distance 40.0 game units. Put the k-th spawn at angle k*60 degrees around the player, y = player y + 5, facing the player.
Reject non-finite player positions with a log line.

## How to call guest code
Copy the proven pattern of the pending warp in devConsoleAreaUpdateWrapper: run on the game thread before the original area update, own stack space below sp
(use 0x100 bytes, 16-byte aligned), ra = kAreaUpdateAddr, ctx->pc = target, PS2_DCALL, and a resume state for when the call returns false (it yielded) and the wrapper is
entered again with ctx->pc == kAreaUpdateAddr. While a spawn is in progress no other spawn or warp may start.
IMPORTANT difference from warp: after the spawn returns, the ORIGINAL area update must still run normally for this frame with the original arguments. So save the whole integer
register state (all 32 ctx->r, plus hi/lo and the FPU and VU0 registers if R5900Context copies easily; a saved copy of the guest registers is fine) before the call, restore it afterwards,
set ctx->pc = kAreaUpdateAddr and call s_origAreaUpdate. Do not restore scheduler or cycle fields. Study how the warp resume works and make sure a yield inside the spawn cannot
re-enter it as a fresh call. Handle one pending request per frame; queue the rest (std::deque behind a mutex).
Log `[spawn] monkey|enemy '<name>' at x y z -> obj=0x%08x live monkeys=<n>` after each call.

## Acceptance
With no spawn command, behaviour is unchanged. Each command creates at most one object and the game keeps running.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SPAWN1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SPAWN1 FINISHED ===` (or `=== TASK SPAWN1 BLOCKED ===`) on its own line.
