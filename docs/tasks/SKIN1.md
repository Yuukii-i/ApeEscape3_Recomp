# Task SKIN1: native character skinning block (0x003BA2A0). Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Ground truth
sub_003BA2A0_decomp (PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp ~12840) skins one vertex block, 29-43 times per frame. With its VU0 programs 0xF0, 0x88, 0xCD0 (vu/vu0_func.inc run_0f0/run_088/run_cd0)
it costs about 0.7 ms per frame. It copies positions and normals into scratchpad by DMA, clears two output buffers (0x3B9FA8), loops over bone groups and {u32 offset, float weight} pairs, then DMAs both outputs to the
addresses from 0x3BA268. Read those helpers too; all are in the same file. Args: a0/a1 = position/normal buffer descriptors, a2 = output pointer, a3..t0 = group list (0x10 stride), t1/t2 = matrix arrays, t3 = u16 remap.

## Change (.cpp and .inc files only, no headers, no CMake; mark // NATIVE-SKIN1)
1. ee_gfx_decomp.cpp: `skinBlock_native(rdram, ctx, runtime)` does the same work in one go: no PS2_DCALL, no executeVU0Microprogram, no DMA transfers, no guest stack. Read sources straight from guest RAM, accumulate in host
   buffers, write the two outputs (including the same descriptor fields and return value r2 as the original) to guest RAM.
   Results must be bit-identical: reuse the arithmetic of run_0f0/run_088/run_cd0 (same precision, rounding, clamping, order). 0x88 and 0xCD0 are pipelined: the original reads the next pair's accumulator BEFORE it
   writes the previous pair's result. Keep that read/write order, so a vertex that appears in two neighbouring pairs gives the same result. Keep the odd/even end-of-list behaviour too.
   **Generic, nothing hardcoded for this game's models:** vertex count, bone count, group count and pair count come only from the data; no model names or addresses; no fixed-size arrays that a larger model could overflow
   (reusable growing thread_local buffers are fine). The original is limited to 128 vertices per block by its 0x800-byte scratchpad areas; the native version must handle more. Bounds-check offsets against the block.
   Preserved on return: sp, ra, s0-s7, gp, fp, f20-f31, vu0_vf[0], and vf16 as the original leaves it; pc = ra.
   Find out how the runtime treats the DMA channels used (0x1000D000, 0x1000D400) and D_STAT 0x1000E010, and leave the same register state and interrupt effects as the original if other code could see them. Account guest
   cycles comparably (see samplePose_native). Say in the report what you found and chose for both.
2. Install like samplePose: wrapper at 0x003BA2A0 only, resume addresses keep the original, global `g_nativeSkin`, default off, env PS2X_NATIVE_SKIN=1. The wrapper must fall through to the previous function when off.
3. dev_console.cpp: `skin on` / `skin off`, logs `[skin] native=0|1`; while on, at most every 5 s `[skin] blocks=N verts=M pairs=K maxVerts=V`.
4. lean_ab.cpp: add {0x003BA2A0, skinBlock_native} to kNativeAb with a per-entry flag `ignoreScratchpad` = true (the native version does not use it; the pose entry stays false). Count scratchpad differences in
   the log line as `spr=%u` instead of in diff. For r2 of all native entries compare only the low 64 bits; put the upper half in scratchregs.
5. Check braces and that every symbol used is declared before use: the last task failed to build because of one stray `{`.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SKIN1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SKIN1 FINISHED ===` (or `=== TASK SKIN1 BLOCKED ===`) on its own line.
