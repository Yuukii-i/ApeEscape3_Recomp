Task POSE1b

Removed the stray lone `{` line at line 49529 of `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` inside `ps2xEeGfxDecompInstall(PS2Runtime &rt)`.
Verified by reading lines 49515-49540 that the function now has one opening brace on line 49519, followed by the `if (!g_prevSamplePoseFn)` block (lines 49520-49528), and then `const char *eedc = std::getenv("PS2X_EEDC");` on line 49529.

STATUS: DONE
