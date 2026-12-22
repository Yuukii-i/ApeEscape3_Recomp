# Task OPT3: tool that makes a lean copy of hot translated functions (implement this now)

Use only file tools. Never run a terminal command. DO NOT run the game, DO NOT build, DO NOT commit.
Create ONE new file: tools/lean_hot.py (Python 3, standard library only). Do NOT edit recomp_source yourself: Claude runs
the tool. Read recomp_source/sub_003BF9A0_0x3bf9a0.cpp and recomp_source/sub_00101618_0x101618.cpp to learn the exact
shape of the generated code.

## Ground truth
- Every guest instruction has a label and a `case` in the function's entry `switch (ctx->pc)`. In a sample of 2500 functions all
  46768 are registered entry points, but at most 45% are branch targets or call return points. Because of the switch
  the compiler cannot keep values in registers across instructions. PCSX2 cannot answer this: it is our generated code.
- `default: break;` in that switch runs the function from its top, so simply deleting a case would be wrong.
- Functions are found by address in register_functions.cpp by their C++ name. That file must not change, and no .cpp file may be
  added to or removed from recomp_source (it would reshuffle the unity build and rebuild everything).

## What the tool does, per function file
1. Rename the original function in the same file to `<name>_full` (static, `__declspec(noinline)`), body byte-for-byte unchanged.
2. Emit a lean function under the original name and signature: same body, but the entry switch keeps only these cases:
   the function start, every call return point (fallthrough address of PS2_DCALL / dispatchGuestBranch), and every
   address assigned to ctx->pc just before a `return` after eeCheckpointDue. The switch gets
   `default: <name>_full(rdram_in, ctx_in, runtime); return;` and comes before any other statement that has effects.
3. Delete labels no longer used by a `goto` or a kept case. Keep all statements, their order and all PROBE lines.
4. If the function uses anything the tool does not recognise (computed goto, a second switch on ctx->pc, a macro
   containing a label), leave that file unchanged and print why.
5. Mark the output with one line `// PERF-OPT3 lean copy` so a second run skips the file (idempotent).

## Command line
`python tools/lean_hot.py --list <file with one hex function address per line> --backup <dir> [--dry] [--restore]`
--backup copies each original file before writing; --restore copies them back. --dry writes nothing. Print per function:
cases before and after, labels removed, or the skip reason, then totals. Keep line endings and encoding of the files.
Also create docs/tasks/opt3_list.txt with: 3bf9a0 441f70 101618 102018 26831c 52028c 51f6bc 35ab88 2805b8 27b8dc 4dd1ec 16ba50

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task OPT3`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK OPT3 FINISHED ===` (or `=== TASK OPT3 BLOCKED ===`) on its
own line.
