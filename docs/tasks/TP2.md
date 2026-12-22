# Task TP2 - make the `tp` dev command move the real player object. Implement this now.
Edit ONLY PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp (mark `// DEV-TP2`). No headers.

## Facts (measured 2026-12-19 in our game, western_a, player standing at the start)
- `tp` wrote 0x647B00 and 0x785BC0 for 6 frames, but the player did not move: both are derived copies (look-at point, 17.5 units above the feet).
- The player object was at guest 0x8CEA40 (dynamic address) with vtable 0x006B19A8 at +0x00. Its 4-float vectors with the same x and z (y = feet height) were at +0x40 (x,y,z,1), +0x170 (x,y,z,0), +0x180 (x,y,z,0), +0x190 (x,y,z,1).

## Change
1. Helper `findPlayerObject(rdram)`: scan RAM in 16-byte steps for a word == 0x006B19A8 whose floats at +0x40 and +0x48 are within 1.0 of the x and z at 0x647B00. Return the address, or 0. If several match, take the closest and log the count.
2. `where`: also log `player obj=0x.. feet=x y z` (%.4f) from obj+0x40, and how many objects matched.
3. `tp x y z` now takes FEET coordinates. Find the object once; for this frame and the next 5 write x,y,z (leave the 4th float alone) to obj+0x40, +0x170, +0x180, +0x190; also write x, y+17.5, z to 0x647B00 and 0x785BC0.
   Remove the old exact-match address collection from `tp`. If no object is found log `[dev] tp failed: no player object` and write nothing.
4. `[dev] tp check` 60 frames later logs the feet position (obj+0x40, only if the vtable still matches).

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task TP2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK TP2 FINISHED ===` (or `=== TASK TP2 BLOCKED ===`) on its own line.