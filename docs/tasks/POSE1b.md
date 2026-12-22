# Task POSE1b: remove one stray brace. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work.**

The build fails: PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp(49519): fatal error C1075: '{': no matching token found.
In `void ps2xEeGfxDecompInstall(PS2Runtime &rt)` the new NATIVE-POSE1 `if` block (lines 49520-49528) is followed at line 49529 by a line that contains only `{`, directly before `const char *eedc = std::getenv("PS2X_EEDC");`.
That is the old opening brace of the function, left over by the edit.

## Change
Delete that single line (the lone `{` at line 49529). Change nothing else in any file.
Then view the lines around it and confirm that the function has one opening brace, the `if (!g_prevSamplePoseFn)` block, and then the `eedc` line.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task POSE1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK POSE1b FINISHED ===` (or `=== TASK POSE1b BLOCKED ===`) on its own line.
