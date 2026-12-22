# Task SKIN1c: save and restore VU0 memory in the function captures. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## What was found
The original sub_003BA2A0 runs the VU0 programs 0xF0, 0x88 and 0xCD0. The A/B run does not boot the game, so VU0 micro memory is all zero there: each program runs empty until a cycle limit (26 ms per call) and the
original outputs only zeros. The capture file holds registers, scratchpad and RAM, but not VU0 memory. So the reference is wrong, not necessarily the native version.

## Change (.cpp files only, no headers; mark // NATIVE-SKIN1C)
1. src/lib/dev/dev_console.cpp ~line 504 (capture writer): write magic "AE3CAP2\0" instead of "AE3CAP1\0", and append after the RAM: PS2_VU0_CODE_SIZE bytes of runtime->memory().getVU0Code() and PS2_VU0_DATA_SIZE bytes of
   getVU0Data(). Use the runtime pointer available there; if there is none, find the proper one, and never write a partly filled file.
2. src/lib/dev/lean_ab.cpp: CaptureData gets initVu0Code and initVu0Data. loadCaptureFile accepts both magics; for AE3CAP1 the two vectors stay empty. For AE3CAP2 a short read is a load failure.
3. lean_ab.cpp, EVERY place that restores a capture before a run (reference, native, timed rounds, and the older table/lean comparison): if the vectors are filled, copy VU0 data back each time. Copy VU0 code back and call
   memory().markVU0CodeModified() only when the code in memory differs from the capture (memcmp), so timed rounds do not include re-classifying the programs. Keep all restoring outside the timed region.
4. Compare VU0 data memory after the reference run and after the native run: differences do not fail the capture, but print their count as ` vu0data=%u` in the result line.
5. A capture of 0x003BA2A0 in the old AE3CAP1 format: log `[leanab] skipped cap=%u: no VU0 memory in file` and do not compare it.
6. Log one line for every capture file that is loaded but not compared, with the reason, and at the end `[leanab] files=%u compared=%u skipped=%u`.
7. Do not change the native skinning code or the wrappers.
8. Check braces and declarations before finishing.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SKIN1c`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SKIN1c FINISHED ===` (or `=== TASK SKIN1c BLOCKED ===`) on its own line.
