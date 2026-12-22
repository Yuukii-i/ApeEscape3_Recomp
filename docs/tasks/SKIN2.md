# Task SKIN2: turn the native pose and skinning code on by default. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

Both routines are bit-identical to the original in all captures (56 of 56) and saved 1.0-1.4 ms per frame in the user's test.

## Change (.cpp files only, no headers; mark // NATIVE-SKIN2)
1. src/lib/decomp/ee_gfx_decomp.cpp (PS2Recomp/ps2xRuntime): g_nativePose and g_nativeSkin are on by default. PS2X_NATIVE_POSE=0 and PS2X_NATIVE_SKIN=0 turn them off; any other value or no value leaves them on.
2. The A/B harness (src/lib/dev/lean_ab.cpp, PS2X_LEANAB) must still compare native against the previous function, and function captures (dev console `cap`) must still capture the original inputs: check that neither depends on the old
   default, and fix it if one does.
3. Console commands `pose on|off` and `skin on|off` keep working. Log the state once at start: `[native] pose=1 skin=1`.
4. Nothing else changes. Check braces and declarations before finishing.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SKIN2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SKIN2 FINISHED ===` (or `=== TASK SKIN2 BLOCKED ===`) on its own line.
