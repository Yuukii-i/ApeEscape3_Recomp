# Task TP1 - teleport, capture and A/B replay for speed tests. Implement this now.
Base dir: PS2Recomp/ps2xRuntime/. Mark changes `// DEV-TP1`. Edit only src/lib/dev/dev_console.cpp, the NEW file src/lib/dev/lean_ab.cpp,
one call line in src/lib/ps2_runtime.cpp, and CMakeLists.txt (one line adding lean_ab.cpp next to dev_console.cpp). NO header edits.

## Facts (verified in PCSX2 save states and our code)
- Player position = 3 floats x,y,z at guest 0x647B00, second copy at 0x785BC0. Standing still, the same 12 bytes also exist in the player's own object.
- dev_console.cpp: command thread -> executeCommandLine; devConsoleAreaUpdateWrapper (~234) runs on the GameThread every frame in a level. Pending
  warps are applied there: use the same atomic/pending pattern. All guest RAM access for the new commands happens in that wrapper.
- A generated function is `void f(uint8_t* rdram, R5900Context* ctx, PS2Runtime* runtime)`; direct calls read g_ps2RecompiledFunctionTable[(pc - g_ps2RecompiledFunctionTableBase)>>2]
  (include/ps2_dcall.h). ps2xFnReplay (ps2_runtime.cpp ~8334-9045) already loads RAM, swaps table slots and repeats a function: read it as the model.

## Part 1: dev commands
1. `where`: keep the current output, and add `pos=x y z` (%.4f) plus the first 12 4-byte-aligned RAM addresses whose 12 bytes equal those at 0x647B00.
2. `tp <x> <y> <z>`: collect every 4-byte-aligned address in the 32 MB RAM whose 12 bytes equal those at 0x647B00, plus 0x647B00 and 0x785BC0
   themselves (max 32 addresses; log count and addresses). Write the new position to all of them on this frame and the next 5 frames.
   Log `[dev] tp done` and, 60 frames later, `[dev] tp check pos=x y z`.
3. `cap <hexpc> [skip] [count]` (defaults 200, 4): replace the table slot of hexpc with a thunk. The thunk counts GameThread calls entered with ctx->pc == hexpc;
   after `skip` calls it writes `count` captures, one every 37th call, BEFORE calling the original, to logs/cap/<hexpc>_<k>.bin:
   8-byte magic "AE3CAP1\0", u32 pc, u32 sizeof(R5900Context), the raw R5900Context, 16 KB scratchpad, 32 MB RAM. It always calls the original function.
   After the last one restore the slot and log `[dev] cap <pc> done`. Allow 8 different functions armed at once (8 static thunks). Create logs/cap.

## Part 2: A/B replay (lean_ab.cpp), active only when env PS2X_LEANAB=<dir> is set
- Entry `void ps2xLeanAbRun(PS2Runtime &rt)`, called where ps2_runtime.cpp checks PS2X_FNREPLAY (~9038), on the same thread; afterwards exit the process the same way.
- Registry: `struct LeanAbEntry { uint32_t pc; Fn copy; Fn lean; };` coming from
  `#if __has_include("../../../../../logs/lean/lean_ab_funcs.inc")` -> include it; it defines `static const LeanAbEntry kLeanAb[]`. Otherwise use an empty list and log that.
  Before the include, include ps2_runtime.h, ps2_runtime_macros.h, ps2_dcall.h, ps2_syscalls.h, ps2_stubs.h. Keep the harness code out of the .inc.
- For every <dir>/*.bin whose pc is registered, run 3 variants: `table` (function from the table), `copy`, `lean`. Suppress checkpoints as ps2xFnReplay does,
  but do NOT set g_fnReplayActive (it adds cost). Nested calls run the real functions.
  a) Correctness: load the capture (RAM, scratchpad, ctx), run one variant, then compare with the `table` result: return pc, all GPRs (128 bit), hi/lo (both pairs), sa,
     FPRs, fcr31, FPU acc, VU0 vf/vi/acc/flags/Q, RAM, scratchpad. Ignore only in_delay_slot and branch_pc. Report the first 8 differences.
  b) Undo list: from the `table` run, keep the 64-byte RAM/scratchpad blocks that changed. Before each timed call restore only those blocks and ctx.
  c) Timing: 9 rounds alternating table/copy/lean; each round enough calls for >= 20 ms. Time the restore alone the same way and subtract it. Report the median ns per call.
- If a function returns with a pc different from its $ra (yield or jump), log it and skip timing for that capture.
- Output, one line per capture: `[leanab] pc=0x.. cap=k table=..ns copy=..ns lean=..ns lean/copy=0.xx diff=0|N`, then `[leanab] done`.
## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task TP1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK TP1 FINISHED ===` (or `=== TASK TP1 BLOCKED ===`) on its own line.