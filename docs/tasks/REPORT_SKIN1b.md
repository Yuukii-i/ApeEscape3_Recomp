Task SKIN1b

Summary of changes (all marked `// NATIVE-SKIN1B`, `.cpp` files only):

1. `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` and `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`:
   - Moved both native install blocks (pose `0x003AAFA8` and skin `0x003BA2A0`) out of `ps2xEeGfxDecompInstall` into `void ps2xNativeModelInstall(PS2Runtime &rt)`.
   - Added log `[native] pose over %p, skin over %p` with `g_prevSamplePoseFn` and `g_prevSkinBlockFn`.
   - Declared `extern void ps2xNativeModelInstall(PS2Runtime &);` in `ps2_runtime.cpp` and called `ps2xNativeModelInstall(*this);` directly after `ps2xEeGfxDecompInstall(*this);`.
   - Verified the remainder of `PS2Runtime::loadELF` after line 3395: no subsequent `replaceFunction` / `registerFunction` call touches `0x003BA2A0` or `0x003AAFA8`.

2. `PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`:
   - In the `NativeAbEntry` path, added `resetDmaState` to set `D_CTRL` (`0x1000E000`) to `0x1`, clear `D_STAT` (`0x1000E010`) status and mask bits (`0`), set channels `0x1000D000` and `0x1000D400` CHCR to `0`, and drain queued completed-DMA causes via `rt.memory().consumeCompletedDmacCauses()`.
   - Invoked `resetDmaState()` before the reference run, before the native correctness run, and inside `restoreUndo()` (so it runs before every timed calibration/measurement call and its cost is included in `restoreMed`).
   - Added a post-reference check for skin captures (`0x003BA2A0`) that logs `[leanab] reference wrote no RAM (pc=0x%08x cap=%u)` if no guest RAM outside `[skipLo, skipHi)` changed.

3. `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` and `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp`:
   - Updated `skinBlock_wrapper` to check `runtime->memory().m_ioRegisters` for `0x1000E010` bits 24 or 25 (`(1u << 24u) | (1u << 25u)`); when set, increments `g_nativeSkinIrqFallback` and falls through to `g_prevSkinBlockFn`.
   - Added `extern std::atomic<uint32_t> g_nativeSkinIrqFallback;` in `dev_console.cpp` and appended ` irqFallback=%u` to the 5-second `[skin]` log line.

4. Skinning arithmetic left unchanged. Braces and declarations verified across all four modified files. Not built or run (per task rules).

STATUS: DONE
