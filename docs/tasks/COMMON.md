# Common rules for every task in docs/tasks (read first, then do the task file)
Implement the task NOW, fully, in code. DO NOT run the game, DO NOT use ninja/cmake/any build, DO NOT COMMIT, do not drive PCSX2.
You cannot compile here: double-check every name, binding, uniform member, std140 layout (static_assert on the C++ struct),
function signature and namespace. Run only light syntax checks if you have them.
Project: Ape Escape 3 PS2 recomp, runtime in PS2Recomp/ps2xRuntime (src/lib/render/*, shaders/*, src/lib/ps2_debug_panel.cpp).
Context to read first: docs/superpowers/specs/2026-11-27-enhanced-graphics-design.md (design + status of every effect), and as
patterns: rd_enhance.h (settings structs), rd_enhance_profile.cpp (SETTING_FIELD, per zone ini in PS2X_ENH_DIR, hot reload),
rd_enhance_vk.inc / rd_dof_vk.inc / rd_water_vk.inc (passes), rd_lamps.cpp (lamps, *.lights.ini), shaders/fx_effects.frag
(EnhFxUniforms). The Vulkan declarations in rd_gfx_vk.cpp (anonymous namespaces) must match the definitions in the .inc files.
Rules:
- New behaviour defaults OFF (or equal to today's look). Existing ini files must keep loading unchanged.
- Every tunable is a SETTING_FIELD (per zone/level ini, hot reload) plus an F1 panel control placed ABOVE the
  `if (changed) ps2xEnhanceSetSettings(s);` line in ps2_debug_panel.cpp. Editor tools save with the existing buttons.
- Header edits only in rd_enhance.h, rd_lamps.h (and others only if the task names them). Prefer .cpp/.inc/shader edits.
- Mark every changed block with a `// FEAT-<TASKID>` comment. Keep the added GPU cost small (a few tenths of a ms).
- Never commit or write game-derived data (textures, dumps, raw instruction words) into the repo or docs.
- Keep it simple and finish: if one sub-point is impossible without running the game, implement the rest, add a clear
  `// TODO-<TASKID>` and list it in the report under "Not done".
- Report: write docs/reports/REPORT_<TASKID>.md (first line `Task <TASKID>`; list files and what changed, how to test in
  game in 5 lines, settings names, Not done; last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <why>`; never write STATUS earlier).
  Then end your chat reply with `=== TASK <TASKID> FINISHED ===` (or `=== TASK <TASKID> BLOCKED ===`) on its own line.
  If an error or limit stops you, resume and finish.
