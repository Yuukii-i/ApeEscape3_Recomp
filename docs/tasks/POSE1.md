# Task POSE1: one native routine that samples a whole character pose. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Ground truth (measured in the running game)
samplePose = 0x003AAFA8: a0=hdr, a1=out (often scratchpad 0x70000000), a2=flags, f12=time. Returns nothing. Called 19 times per frame, only by a tail jump at 0x0050EFAC. It has no table entry of its own in
readable form: it lies inside recomp_source/sub_003AAE70_0x3aae70.cpp. Its whole body:
  n = u16[hdr+0x14]; if n==0 return; for i in 0..n-1: kf = findKeyframe 0x3AC068(a0 = u32[hdr+0x1C] + i*0xC, a1 = u32[hdr+0x24], f12=time); 0x3ABF68(a0=kf, a1=out + i*0x30, a2=flags, a3=hdr, f12=time).
Per frame that is 390 channels and about 4900 nested guest calls, which is the cost to remove. The tree under it, all readable in PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp as sub_<addr>_decomp:
003AC068, 003ABF68, 003ABAA8, 003ABE60, 003ABDB8, 003ABBD0, 003AB950, 003AB930, 003AB9F0, 003ABA20, 003BDDE0, 003AC370. Only 003AC370 calls further (guest trig 0x41D490, 0x41D628), in about 7 of 389 calls.

## Change (.cpp files only, no headers, no CMake; mark // NATIVE-POSE1)
1. ee_gfx_decomp.cpp: `void samplePose_native(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)`: the whole loop and all steps above as plain static inline C++ helpers with local variables, no PS2_DCALL, no guest
   stack frames, no ctx register traffic per step. Results must be bit-identical: use the same FPU_*/VU0 macros or the same SSE operations in the same order as the _decomp bodies (do not simplify, reorder, or use FMA).
   Read and write guest memory with the same address handling as the _decomp code (out may be scratchpad). Load per-pose constants (table pointers, scale/offset vectors, constants at fixed addresses) once before the
   loop only if nothing the loop writes can change them.
   When 003AC370 reaches its trig path, do that one blend by calling sub_003AC370_decomp's guest path exactly as the original would (arguments in ctx, sp lowered below the entry sp, checkpoint suppressed through
   g_ps2xSuppressCheckpoint and then restored to its PREVIOUS value), then continue natively.
   On return: r2 as the original leaves it (including the n==0, kf==0 and hdr==0 cases); sp, ra, s0-s7, gp, fp, f20-f31 unchanged; ctx->pc = ra. Other registers may differ.
   Find out how guest time is accounted (g_acctPending) in _decomp and generated functions, and add a comparable amount per channel so guest timers do not drift. Say in the report what you found and chose.
2. Install at start-up for address 0x003AAFA8 ONLY (not the resume addresses 0x3AB004/0x3AB01C): keep the previous table function; a wrapper calls the native routine when the global `g_nativePose` is on, else the
   previous function. Default off; env PS2X_NATIVE_POSE=1 turns it on.
3. dev_console.cpp: command `pose on` / `pose off` sets g_nativePose at run time and logs `[pose] native=0|1`. While it is on, log at most every 5 s: `[pose] calls=N channels=M trig=K` (totals since the last line).
4. lean_ab.cpp: second static table of native entries {pc, fn}: {0x003AAFA8, samplePose_native}, used when a capture's pc is in it. No `copy` variant needed. Compare for these entries: pc, r2, r16-r23, r28-r31, f20-f31,
   the whole scratchpad, and all RAM except the 0x1000 bytes below the entry sp. Count differences in other registers separately. Log
   `[leanab] native pc=0x%08x cap=%u table=%.1fns native=%.1fns ratio=%.2f diff=%u scratchregs=%u`, and the first 8 real differences as today. Same timing method as the existing entries; those must keep working unchanged.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task POSE1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK POSE1 FINISHED ===` (or `=== TASK POSE1 BLOCKED ===`) on its own line.
