# Task SKIN1b: install order and a valid comparison for the native skin block. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## What the test run showed
- In the game `[skin] blocks=0` with skin on: the NATIVE-SKIN1 block at the top of ps2xEeGfxDecompInstall installs the wrapper at 0x003BA2A0, then the g_entries loop further down installs sub_003BA2A0_decomp over it.
- In the A/B run the ORIGINAL wrote no output at all (RAM stayed 0) and took 27 ms per call: the harness runs without booting the game, so D_CTRL (0x1000E000) exists with bit 0 = 0 and PS2Memory::writeIORegister
  ignores every DMA start (ps2_memory.cpp ~2688). The comparison was therefore meaningless.

## Change (.cpp files only, no headers; mark // NATIVE-SKIN1B)
1. ee_gfx_decomp.cpp: move both native install blocks (pose and skin) out of ps2xEeGfxDecompInstall into a new function `void ps2xNativeModelInstall(PS2Runtime &rt)`. ps2_runtime.cpp: declare it like ps2xEeGfxDecompInstall
   and call it directly after the existing `ps2xEeGfxDecompInstall(*this);` (~line 3395), so it always runs last and wraps whatever is installed (the _decomp version when PS2X_EEDC=1). Check that nothing after that line
   replaces 0x003BA2A0 or 0x003AAFA8 again; if something does, say so in the report and install after it. Log `[native] pose over <a>, skin over <b>` with the two previous function pointers.
2. lean_ab.cpp, native entries only: before EVERY run of either version (reference, native, and each timed round) put the DMA controller in the same clean state: D_CTRL bit 0 = 1, D_STAT status bits cleared and its mask bits 0,
   channels 0x1000D000 and 0x1000D400 idle (CHCR = 0). Completed-DMA causes queued by the original must not pile up between rounds; clear them if there is an accessible way, else say so in the report.
   After the first reference run of a skin capture, log a warning `[leanab] reference wrote no RAM` if the original changed nothing in guest RAM outside its stack.
3. skinBlock_wrapper: if the D_STAT mask enables channel 8 or 9 interrupts (bits 24 or 25 of 0x1000E010), call the previous function even when native is on, because the native version raises no DMA interrupts.
   Count these and add ` irqFallback=%u` to the 5-second `[skin]` line.
4. Leave the skinning arithmetic unchanged.
5. Check braces and declarations before finishing.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task SKIN1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK SKIN1b FINISHED ===` (or `=== TASK SKIN1b BLOCKED ===`) on its own line.
