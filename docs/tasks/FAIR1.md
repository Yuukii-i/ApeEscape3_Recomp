# Task FAIR1 - compile the A/B test file with the same options as the translated game code. Implement this now.
Edit ONLY PS2Recomp/ps2xRuntime/CMakeLists.txt (mark `# DEV-FAIR1`). No other file.

## Fact (checked in build.ninja and the root CMakeLists.txt:60-64)
Translated functions (target recomp_source) are compiled with: /O2 /Ob2 /arch:AVX2 /GS- /Gy /Gw /GF /Oi /Qspectre-, WITHOUT /GL and WITHOUT /fp:fast (default /fp:precise).
src/lib/dev/lean_ab.cpp belongs to the runtime target and gets /GL and /fp:fast, and the profile-guided link then treats its untrained functions as cold. The speed comparison is therefore unfair.

## Change
After the library target that lists src/lib/dev/lean_ab.cpp (line ~430) exists, for MSVC only:
`set_source_files_properties(src/lib/dev/lean_ab.cpp PROPERTIES COMPILE_OPTIONS "/GL-;/fp:precise")`
(the style of the existing call at line ~1166). These options must come after the target's options on the command line; per-source COMPILE_OPTIONS do. Do not change options of any other file.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task FAIR1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK FAIR1 FINISHED ===` (or `=== TASK FAIR1 BLOCKED ===`) on its own line.