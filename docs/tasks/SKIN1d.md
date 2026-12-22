# Task SKIN1d: carry the leftover W of the normal matrix in the native skin block. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## What was found (valid comparison, 48 captures)
The only RAM difference is the W word of the second output (normals): the original writes a nonzero value, native writes 0. Cause: VU0 program 0xF0 writes only xyz of vf12, vf13, vf14 (run_0f0 in src/lib/vu/vu0_func.inc:
`_mm_blend_ps(ctx->vu0_vf[12], ..., 0x7)`), so their W keeps the value from before the function. Programs 0x88 and 0xCD0 use all four lanes of vf12..vf14 and never write them. The W values are therefore constant for the whole call.

## Change: only PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp, mark // NATIVE-SKIN1D
1. skinBlock_native: at entry, before anything can change them, save ctx->vu0_vf[12], [13] and [14].
2. After each skinRun0f0 call, set lane W of normMat[0], [1], [2] to lane W of the saved vf12, vf13, vf14 (`_mm_blend_ps(normMat[i], saved[i], 0x8)`), bit for bit, xyz unchanged.
3. Check that skinRunAccum computes lane W of the normal output exactly like run_088 / run_cd0 do (all four lanes, including the final `+ normAcc` step), and that no later code masks or clears it. Fix it if not.
4. Check that native leaves W of ctx->vu0_vf[12..14] as it was at entry.
5. Nothing else changes. Check braces and declarations before finishing.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SKIN1d`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SKIN1d FINISHED ===` (or `=== TASK SKIN1d BLOCKED ===`) on its own line.
