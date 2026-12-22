# Task DRAW1: native version of the material and pass setup 0x3BBB50. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Ground truth
0x3BBB50 and everything below it costs about 0.9 ms per frame on the game thread, spread over about 25 small functions and their call overhead. It prepares one draw (camera block, material GS/VIF data, lights, object header) as DMA/VIF
packets in RAM. The readable versions are in PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp as sub_00XXXXXX_decomp. Call tree from a recording:
3BBB50 -> 3B3CE0, 3B7950 (-> 3B7A00 -> 3B3CE0, 3AFC28 -> 3B40F8, 3AFB28), 3BBB10, 3BBB28, 3BB8E8
3BB8E8 -> 3B3D80, 3BBDC8 (-> 3BD2F0, 3BDC30, 3AFD98), 3BBF80 (-> 3BD048, 3BD238, 3A9690, 3A9680, 3A94C8, 3A94C0, 3AFD98), 3BC278, 3BC770, 3BCC50, 3AFB68, 3AFD98
docs/EE_GFX_DATA_MODEL.md describes the structures. Earlier native routines to copy the style from: samplePose_native and skinBlock_native (same file, NATIVE-POSE1 / NATIVE-SKIN1, installed in ps2xNativeModelInstall).

## Change (.cpp files only, no headers; mark // NATIVE-DRAW1)
1. ee_gfx_decomp.cpp: `drawSetup_native` = the whole tree as plain C++: static inline helpers with normal arguments and return values, direct RAM access, no guest register or guest stack traffic between helpers, no dispatch, no
   checkpoints inside. It must write exactly the same bytes to RAM as the original (packets, allocator pointers, lists, flags) in all output the original leaves behind, except its own dead stack frame.
2. Never guess. For every path you cannot port exactly (indirect call through a pointer, yield, unknown callee, IO register access, odd alignment) test its condition BEFORE the first RAM write and call the previous function instead.
   If such a path can only be recognised later, call the original child function for that part with the registers set up as it expects. List every such path in the report.
3. Nothing hardcoded for this game's characters: counts, sizes and pointers come from the data.
4. On return: pc = ra, v0 and all callee-saved registers, sp, gp and the VU0/FPU state that callers read as in the original. Look at all callers (3B5048, 3B5508, 3B5368 and others in the file) to see which other registers they read after
   the call and set those too. Cycle accounting: one call like the other native routines, about 10 guest cycles per 4 instructions executed by the original path; say how you estimated it.
5. Wrapper `drawSetup_wrapper`, installed in ps2xNativeModelInstall; g_nativeDraw, env PS2X_NATIVE_DRAW=1 turns it on, DEFAULT OFF. Resume entries (ctx->pc != 0x3BBB50) always go to the previous function.
6. dev_console.cpp: `draw on|off`, and every 5 seconds `[draw] calls=%llu native=%llu fallback=%llu` with the three most common fallback reasons.
7. lean_ab.cpp: add 0x003BBB50 to the native A/B entries. It must pass with diff=0 on RAM outside the dead stack frame; scratchpad is compared normally.
8. Check braces, forward declarations and name clashes before finishing.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task DRAW1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK DRAW1 FINISHED ===` (or `=== TASK DRAW1 BLOCKED ===`) on its own line.
