Task T107
- rd_scenery.cpp: declared all ps2xLevelHold* functions at global scope before the anonymous namespace, removed block-scope externs inside the anonymous namespace (and redundant block-scope extern for ps2xLevelHoldQueryReady), and qualified internal calls with `::`.
- rd_gfx_vk.cpp: declared `float ps2xLevelHoldOverlayAlpha();` at global scope before `namespace rdgfx_vk`, removed the 4 block-scope externs inside `rdgfx_vk`, and updated all 4 calls to `::ps2xLevelHoldOverlayAlpha()`.
- Verified ps2xLevelHold* declarations in ps2_runtime.cpp and Kernel/EeScheduler.cpp are at global scope, matching their global-scope definitions.
- No shell commands or builds run (per task rules).
STATUS: DONE
